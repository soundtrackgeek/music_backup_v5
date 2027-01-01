use super::*;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// A very broad filter still returns a page the table can draw at once.
const MAX_MATCHED_ROWS: usize = 500;

#[cfg(not(test))]
pub fn filter_chart_for_app(
    app: &AppHandle,
    request: BrowseRequest,
    filters: ChartLiveFilters,
) -> Result<ChartFilterResponse> {
    listening_browse::read(app, listening_browse::requested(&request), open_search, |conn| {
        filter_chart(conn, &request, &filters)
    })
}

/// Find rows anywhere in a chart and report their place in the full ranking.
/// The request limit is ignored: it only decides how much of the chart is shown unfiltered.
pub(crate) fn filter_chart(
    conn: &Connection,
    request: &BrowseRequest,
    filters: &ChartLiveFilters,
) -> Result<ChartFilterResponse> {
    let view = normalize_view(&request.view);
    let is_tracks = view == "tracks";
    let matcher = Matcher::new(filters, is_tracks);

    // Walk the ranking with only the filterable columns, then load full rows for the matches.
    let columns = if is_tracks {
        "CAST(t.id AS TEXT), t.title, t.album, t.display_artist, t.year, t.canonical_genre"
    } else {
        "a.id, NULL, a.album, a.album_artist_display, a.year, a.canonical_genre"
    };
    let history = listening_browse::has_filters(&request.filters)
        || listening_browse::has_order(&request.sort);
    let (where_sql, values) =
        build_where_clause(is_tracks, &request.search_text, &request.filters);
    let sql = format!(
        "SELECT {columns} {}{} {where_sql} {}",
        browse_from_clause(is_tracks),
        listening_browse::join(is_tracks, history),
        order_clause(is_tracks, &request.sort),
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut ranking = stmt
        .query(params_from_iter(values.iter()))
        .context("Could not rank the chart")?;
    let mut matches: Vec<(String, u32)> = Vec::new();
    let mut total = 0;
    let mut rank = 0;
    while let Some(row) = ranking.next()? {
        rank += 1;
        if matcher.matches(row)? {
            total += 1;
            if matches.len() < MAX_MATCHED_ROWS {
                matches.push((row.get(0)?, rank));
            }
        }
    }
    if matches.is_empty() {
        return Ok(ChartFilterResponse { rows: Vec::new(), total });
    }

    let mut page = BrowseRequest {
        view,
        limit: matches.len() as u32,
        include_listening_history: listening_browse::requested(request),
        ..BrowseRequest::default()
    };
    if is_tracks {
        page.filters.track_ids = matches.iter().filter_map(|(id, _)| id.parse().ok()).collect();
    } else {
        page.filters.album_ids = matches.iter().map(|(id, _)| id.clone()).collect();
    }
    let mut rows = search_library(conn, page, MAX_MATCHED_ROWS as u32)?
        .rows
        .into_iter()
        .map(|row| (row.id.clone(), row))
        .collect::<HashMap<_, _>>();
    Ok(ChartFilterResponse {
        rows: matches
            .into_iter()
            .filter_map(|(id, rank)| rows.remove(&id).map(|row| RankedChartRow { rank, row }))
            .collect(),
        total,
    })
}

/// Same rules as `filterRankedChartRows` in `src/app/chartLiveFilters.ts`.
struct Matcher {
    /// Column index and folded text.
    text: Vec<(usize, String)>,
    year: Option<YearFilter>,
}

enum YearFilter {
    Prefix(String),
    Range(i64, i64),
}

impl Matcher {
    fn new(filters: &ChartLiveFilters, is_tracks: bool) -> Self {
        let track = if is_tracks { filters.track.as_str() } else { "" };
        let text = [(1, track), (2, &filters.album), (3, &filters.artist), (5, &filters.genre)]
            .into_iter()
            .map(|(column, value)| (column, fold(value)))
            .filter(|(_, value)| !value.is_empty())
            .collect();
        Self { text, year: YearFilter::parse(filters.year.trim()) }
    }

    fn matches(&self, row: &rusqlite::Row<'_>) -> Result<bool> {
        if let Some(filter) = &self.year {
            let Some(year) = row.get::<_, Option<i64>>(4)? else {
                return Ok(false);
            };
            let matched = match filter {
                YearFilter::Prefix(prefix) => year.to_string().starts_with(prefix),
                YearFilter::Range(from, to) => (*from..=*to).contains(&year),
            };
            if !matched {
                return Ok(false);
            }
        }
        for (column, wanted) in &self.text {
            let value = row.get::<_, Option<String>>(*column)?.unwrap_or_default();
            if !fold(&value).contains(wanted) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl YearFilter {
    fn parse(input: &str) -> Option<Self> {
        if input.is_empty() {
            return None;
        }
        let digits = |value: &str| value.bytes().all(|byte| byte.is_ascii_digit());
        if let Some((from, to)) = input.split_once(['-', '–']) {
            let (from, to) = (from.trim_end(), to.trim_start());
            if from.len() == 4 && digits(from) && digits(to) {
                // An end year that is still being typed leaves the range open.
                let end = if to.len() == 4 { to.parse().ok()? } else { i64::MAX };
                return Some(Self::Range(from.parse().ok()?, end));
            }
        }
        Some(Self::Prefix(input.to_string()))
    }
}

fn fold(value: &str) -> String {
    let folded = value
        .nfd()
        .filter(|character| !is_combining_mark(*character))
        .map(|character| match character {
            '‘' | '’' | '`' | '´' => '\'',
            other => other,
        })
        .collect::<String>()
        .to_lowercase();
    folded.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_support::*;

    fn charted() -> (Connection, BrowseRequest) {
        let conn = seeded_connection();
        for index in 1..=120 {
            let id = format!("rank-{index}");
            let album = if index == 90 { "Élan’s Avatar" } else { "Filler" };
            let year = if index > 100 { 2027 } else { 2026 };
            insert_test_album(&conn, &id, "Composer", album, year, 1);
            conn.execute(
                "UPDATE albums SET album_score = ?2, canonical_genre = 'TV' WHERE id = ?1",
                params![id, 10_000.0 - f64::from(index)],
            )
            .unwrap();
        }
        let request = BrowseRequest {
            sort: BrowseSort { field: "albumScore".into(), direction: "desc".into() },
            limit: 50,
            ..BrowseRequest::default()
        };
        (conn, request)
    }

    fn ranks(response: &ChartFilterResponse) -> Vec<u32> {
        response.rows.iter().map(|row| row.rank).collect()
    }

    #[test]
    fn finds_rows_below_the_limit_with_their_chart_rank() {
        let (conn, request) = charted();
        let filters = ChartLiveFilters { album: "elan's avatar".into(), ..Default::default() };
        let response = filter_chart(&conn, &request, &filters).unwrap();
        assert_eq!(ranks(&response), [90]);
        assert_eq!(response.rows[0].row.album.as_deref(), Some("Élan’s Avatar"));

        let mut full = request.clone();
        full.limit = 500;
        let position = search_library(&conn, full, 500)
            .unwrap()
            .rows
            .iter()
            .position(|row| row.id == "rank-90");
        assert_eq!(position, Some(89));
    }

    #[test]
    fn year_filters_cover_the_whole_chart() {
        let (conn, request) = charted();
        for (year, genre) in [("2027", "tv"), ("2027-", "TV"), ("2027-2028", "")] {
            let filters =
                ChartLiveFilters { year: year.into(), genre: genre.into(), ..Default::default() };
            let response = filter_chart(&conn, &request, &filters).unwrap();
            assert_eq!(response.total, 20, "{year}");
            assert_eq!(ranks(&response), (101..=120).collect::<Vec<_>>());
        }
    }

    #[test]
    fn filters_tracks_by_title() {
        let (conn, mut request) = charted();
        request.view = "tracks".into();
        request.sort = BrowseSort { field: "title".into(), direction: "asc".into() };
        let all = search_library(&conn, request.clone(), 50).unwrap().rows;
        let last = all.last().unwrap();
        let filters =
            ChartLiveFilters { track: last.title.clone().unwrap(), ..Default::default() };
        let response = filter_chart(&conn, &request, &filters).unwrap();
        let found = response.rows.iter().find(|row| row.row.id == last.id).unwrap();
        assert_eq!(found.rank as usize, all.len());
    }
}
