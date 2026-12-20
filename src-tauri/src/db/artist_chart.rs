//! Artist rankings for the Charts page: which artists have the most albums, tracks,
//! five-star tracks, loved tracks, charted albums or tracks, fully rated albums,
//! or the highest average album score.
//!
//! Albums and tracks are filtered through the same `build_where_clause` the Albums
//! and Tracks charts use, so genre, year, country and artist-info filters mean the
//! same thing here. Albums are credited to their Album Artist; tracks are credited to
//! the track's own Artist (`display_artist`), since a single is by the performer even
//! on a compilation. Each side is aggregated per artist and joined afterwards.

use super::search::{build_where_clause, browse_from_clause, escape_like};
use super::*;
use crate::identity::{artist_key, loose_artist_key};
use serde::{Deserialize, Serialize};

pub(crate) const ARTIST_CHART_METRICS: [&str; 10] = [
    "albums",
    "tracks",
    "fiveStarTracks",
    "lovedTracks",
    "chartedAlbums",
    "chartedTracks",
    "completeAlbums",
    "averageAlbumScore",
    "playCount",
    "lastPlayed",
];

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtistChartRequest {
    #[serde(default = "default_artist_chart_metric")]
    pub metric: String,
    #[serde(default = "default_artist_chart_direction")]
    #[specta(type = crate::wire_enums::BrowseSortDirection)]
    pub direction: String,
    #[serde(default)]
    pub search_text: String,
    /// Genre, year, country and artist-info filters shared with the album and track charts.
    #[serde(default)]
    pub filters: BrowseFilters,
    /// Years to leave out. Either bound may be empty for an open-ended exclusion.
    #[serde(default)]
    pub excluded_year_from: Option<i32>,
    #[serde(default)]
    pub excluded_year_to: Option<i32>,
    /// Chart sources that make an album "charted": billboard, officialUk, vgLista.
    #[serde(default = "default_album_chart_sources")]
    pub album_chart_sources: Vec<String>,
    /// Chart sources that make a track "charted": billboard, officialUk, vgLista,
    /// tiISkuddet, norsktoppen.
    #[serde(default = "default_single_chart_sources")]
    pub single_chart_sources: Vec<String>,
    /// Published Charts series (for example "Mainstream Rock Tracks") whose matched
    /// library tracks also count as charted. Empty by default.
    #[serde(default)]
    pub published_chart_sources: Vec<String>,
    #[serde(default)]
    pub min_albums: Option<i64>,
    #[serde(default)]
    pub max_albums: Option<i64>,
    /// Percent of an album's tracks that must be rated for the album to count as
    /// "rated" in the rated-albums measure (default 100).
    #[serde(default)]
    pub rated_threshold_percent: Option<f64>,
    /// Hide artists with fewer rated albums than this.
    #[serde(default)]
    pub min_complete_albums: Option<i64>,
    /// Hide artists with more rated albums than this.
    #[serde(default)]
    pub max_complete_albums: Option<i64>,
    /// When true, `average_album_score` only averages albums that meet
    /// `rated_threshold_percent` (100% by default), ignoring explicit album
    /// ratings on less-rated albums.
    #[serde(default)]
    pub score_only_rated_albums: bool,
    #[serde(default)]
    pub include_various_artists: bool,
    /// When true, the year range and the excluded years only pick which artists
    /// appear (an album or track in those years). Their counts then cover their
    /// whole career, so a rated album from another decade still counts.
    #[serde(default)]
    pub years_pick_artists: bool,
    /// When true, collaborating artist credits (separated by `&`, `and`, `,`,
    /// `;`, or whitespace-adjacent `/` / `+`) are split so each individual
    /// artist receives the credit's albums, tracks, chart hits, and scores.
    #[serde(default)]
    pub separate_artists: bool,
    #[serde(default = "default_artist_chart_limit")]
    pub limit: u32,
    #[serde(default)]
    pub offset: u32,
}

impl Default for ArtistChartRequest {
    fn default() -> Self {
        Self {
            metric: default_artist_chart_metric(),
            direction: default_artist_chart_direction(),
            search_text: String::new(),
            filters: BrowseFilters::default(),
            excluded_year_from: None,
            excluded_year_to: None,
            album_chart_sources: default_album_chart_sources(),
            single_chart_sources: default_single_chart_sources(),
            published_chart_sources: Vec::new(),
            min_albums: None,
            max_albums: None,
            rated_threshold_percent: None,
            min_complete_albums: None,
            max_complete_albums: None,
            score_only_rated_albums: false,
            include_various_artists: false,
            years_pick_artists: false,
            separate_artists: false,
            limit: default_artist_chart_limit(),
            offset: 0,
        }
    }
}

fn default_artist_chart_metric() -> String {
    "albums".to_string()
}

fn default_artist_chart_direction() -> String {
    "desc".to_string()
}

fn default_artist_chart_limit() -> u32 {
    50
}

fn default_album_chart_sources() -> Vec<String> {
    ["billboard", "officialUk", "vgLista"]
        .map(String::from)
        .to_vec()
}

fn default_single_chart_sources() -> Vec<String> {
    [
        "billboard",
        "officialUk",
        "vgLista",
        "tiISkuddet",
        "norsktoppen",
    ]
    .map(String::from)
    .to_vec()
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtistChartRow {
    pub rank: i64,
    pub artist_key: String,
    pub artist_name: String,
    pub album_count: i64,
    pub track_count: i64,
    pub five_star_tracks: i64,
    pub loved_tracks: i64,
    pub charted_albums: i64,
    pub charted_tracks: i64,
    pub complete_albums: i64,
    pub average_album_score: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub play_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_played_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArtistChartResponse {
    pub metric: String,
    pub rows: Vec<ArtistChartRow>,
    pub total: i64,
    pub limit: u32,
    pub offset: u32,
}

#[cfg(not(test))]
pub fn artist_chart_for_app(
    app: &AppHandle,
    request: ArtistChartRequest,
) -> Result<ArtistChartResponse> {
    listening_browse::read(app, artist_history_requested(&request), open_read, |conn| {
        artist_chart(conn, request, 500)
    })
}

pub(super) fn artist_history_requested(request: &ArtistChartRequest) -> bool {
    matches!(request.metric.trim(), "playCount" | "lastPlayed")
        || listening_browse::has_filters(&request.filters)
}

pub(crate) fn artist_chart(
    conn: &Connection,
    request: ArtistChartRequest,
    max_limit: u32,
) -> Result<ArtistChartResponse> {
    let metric = request.metric.trim().to_string();
    let order_column = metric_column(&metric)
        .ok_or_else(|| anyhow!("Unknown artist chart ranking: {}", request.metric))?;
    let direction = if request.direction.eq_ignore_ascii_case("asc") {
        "ASC"
    } else {
        "DESC"
    };
    let limit = request.limit.clamp(1, max_limit);
    let offset = request.offset;

    // With `years_pick_artists`, the years only choose the artists (the `active`
    // flag below); the counts are built without them, so they cover the whole career.
    let years_pick_artists = request.years_pick_artists
        && (request.filters.year_from.is_some()
            || request.filters.year_to.is_some()
            || request.excluded_year_from.is_some()
            || request.excluded_year_to.is_some());
    let mut stats_filters = BrowseFilters {
        play_count_min: None,
        play_count_max: None,
        last_played_from: None,
        last_played_to: None,
        not_played_within_days: None,
        ..request.filters.clone()
    };
    if request.separate_artists {
        clear_artist_metadata_filters(&mut stats_filters);
    }
    let (stats_excluded_from, stats_excluded_to) = if years_pick_artists {
        stats_filters.year_from = None;
        stats_filters.year_to = None;
        (None, None)
    } else {
        (request.excluded_year_from, request.excluded_year_to)
    };
    let (album_where, mut album_values) = build_where_clause(false, "", &stats_filters);
    let (track_where, mut track_values) = build_where_clause(true, "", &stats_filters);
    let album_where = with_year_exclusion(
        album_where,
        &mut album_values,
        "a.year",
        stats_excluded_from,
        stats_excluded_to,
    );
    let track_where = with_year_exclusion(
        track_where,
        &mut track_values,
        "t.year",
        stats_excluded_from,
        stats_excluded_to,
    );

    // Inlined (not bound) so the SELECT-list placeholder order stays unchanged; the
    // value is a clamped f64, never user text. The epsilon absorbs float rounding.
    let rated_threshold = request
        .rated_threshold_percent
        .filter(|value| value.is_finite())
        .unwrap_or(100.0)
        .clamp(1.0, 100.0)
        / 100.0
        - 1e-9;
    let score_expr = if request.score_only_rated_albums {
        format!("CASE WHEN a.rating_completeness >= {rated_threshold:.9} THEN a.album_score END")
    } else {
        "a.album_score".to_string()
    };
    let average_album_score_sql = format!("AVG({score_expr})");
    let album_key = catalog_artist_key_sql("a.album_artist_display");
    let track_artist = "COALESCE(NULLIF(TRIM(t.display_artist), ''), t.album_artist_display)";
    let track_key = artist_key_sql(track_artist);
    let album_charted = charted_sql(
        &request.album_chart_sources,
        &[
            ("billboard", "a.billboard_rank"),
            ("officialUk", "a.official_uk_rank"),
            ("vgLista", "a.vg_lista_rank"),
        ],
    );
    let published_ids = if request.published_chart_sources.is_empty() {
        None
    } else {
        let hits = super::artist_chart_published::published_chart_hits(conn)?;
        super::artist_chart_published::track_ids_json(&hits, &request.published_chart_sources)
    };
    let track_charted = charted_sql(
        &request.single_chart_sources,
        &[
            ("billboard", "t.billboard_single_rank"),
            ("officialUk", "t.official_uk_rank"),
            ("vgLista", "t.vg_lista_rank"),
            ("tiISkuddet", "t.ti_i_skuddet_rank"),
            ("norsktoppen", "t.norsktoppen_rank"),
        ],
    );
    // Published Charts hits are bound as one JSON id list. It is a SELECT-list
    // placeholder of track_stats, so it sits between the album and track WHERE values.
    let track_charted = if published_ids.is_some() {
        format!("({track_charted} OR t.id IN (SELECT value FROM json_each(?)))")
    } else {
        track_charted
    };
    let track_select_values: Vec<Value> = published_ids.map(Value::Text).into_iter().collect();
    // 1 when the album or track falls in the chosen years. The aggregation already
    // reads every row, so this costs no extra pass. Years are i32s, never user text,
    // so they are inlined to keep the placeholder order unchanged.
    let in_years = |field: &str| -> String {
        if !years_pick_artists {
            return "1".to_string();
        }
        let mut parts = Vec::new();
        if let Some(from) = request.filters.year_from {
            parts.push(format!("{field} >= {from}"));
        }
        if let Some(to) = request.filters.year_to {
            parts.push(format!("{field} <= {to}"));
        }
        let mut excluded = Vec::new();
        if let Some(from) = request.excluded_year_from {
            excluded.push(format!("{field} >= {from}"));
        }
        if let Some(to) = request.excluded_year_to {
            excluded.push(format!("{field} <= {to}"));
        }
        if !excluded.is_empty() {
            parts.push(format!("NOT COALESCE(({}), 0)", excluded.join(" AND ")));
        }
        format!("CASE WHEN {} THEN 1 ELSE 0 END", parts.join(" AND "))
    };
    let album_active = in_years("a.year");
    let track_active = in_years("t.year");
    let history_requested = artist_history_requested(&request);
    let track_history = listening_browse::join(true, history_requested);
    let (play_total, last_played) = if history_requested {
        ("SUM(COALESCE(history.plays, 0))", "MAX(history.last_played)")
    } else {
        ("NULL", "NULL")
    };
    let album_from = browse_from_clause(false);
    // Same joins as the track browse query, but artist origin and info follow the
    // track's Artist so the artist-info filters judge the credited artist.
    let track_from = format!(
        "FROM tracks t LEFT JOIN albums a ON a.id = t.album_id LEFT JOIN album_covers c ON c.album_id = t.album_id LEFT JOIN musicbrainz_artist_origin_countries origin ON origin.local_artist_key = {track_key} LEFT JOIN musicbrainz_artist_infos info ON info.local_artist_key = {track_key} LEFT JOIN music_doctor_track_quality q ON q.file_path = t.file_path AND q.filename = t.filename LEFT JOIN music_doctor_album_quality aq ON aq.album_id = a.id"
    );

    if request.separate_artists {
        let album_sql = format!(
            "SELECT
                {album_key} AS artist_key,
                COALESCE(MIN(NULLIF(TRIM(a.album_artist_display), '')), 'Unknown Artist') AS artist_name,
                COUNT(*) AS album_count,
                SUM(CASE WHEN a.rating_completeness >= {rated_threshold:.9} THEN 1 ELSE 0 END) AS complete_albums,
                SUM(CASE WHEN {album_charted} THEN 1 ELSE 0 END) AS charted_albums,
                COALESCE(SUM({score_expr}), 0.0) AS score_sum,
                COUNT({score_expr}) AS score_count,
                MAX({album_active}) AS active
            {album_from} {album_where}
            GROUP BY artist_key"
        );
        let track_sql = format!(
            "SELECT
                {track_key} AS artist_key,
                COALESCE(MIN(NULLIF(TRIM({track_artist}), '')), 'Unknown Artist') AS artist_name,
                COUNT(*) AS track_count,
                SUM(CASE WHEN t.normalized_rating >= 100 THEN 1 ELSE 0 END) AS five_star_tracks,
                SUM(CASE WHEN t.love = 'L' THEN 1 ELSE 0 END) AS loved_tracks,
                SUM(CASE WHEN {track_charted} THEN 1 ELSE 0 END) AS charted_tracks,
                {play_total} AS play_count,
                {last_played} AS last_played,
                MAX({track_active}) AS active
            {track_from}{track_history} {track_where}
            GROUP BY artist_key"
        );
        let mut full_track_values = track_select_values;
        full_track_values.extend(track_values);
        return artist_chart_separated(
            conn,
            &request,
            metric,
            order_column,
            direction == "ASC",
            limit,
            offset,
            years_pick_artists,
            history_requested,
            &album_sql,
            &album_values,
            &track_sql,
            &full_track_values,
        );
    }

    let cte = format!(
        "
        WITH album_stats AS (
            SELECT
                {album_key} AS artist_key,
                COALESCE(MIN(NULLIF(TRIM(a.album_artist_display), '')), 'Unknown Artist') AS artist_name,
                COUNT(*) AS album_count,
                SUM(CASE WHEN a.rating_completeness >= {rated_threshold:.9} THEN 1 ELSE 0 END) AS complete_albums,
                SUM(CASE WHEN {album_charted} THEN 1 ELSE 0 END) AS charted_albums,
                {average_album_score_sql} AS average_album_score,
                MAX({album_active}) AS active
            {album_from} {album_where}
            GROUP BY artist_key
        ),
        track_stats AS (
            SELECT
                {track_key} AS artist_key,
                COALESCE(MIN(NULLIF(TRIM({track_artist}), '')), 'Unknown Artist') AS artist_name,
                COUNT(*) AS track_count,
                SUM(CASE WHEN t.normalized_rating >= 100 THEN 1 ELSE 0 END) AS five_star_tracks,
                SUM(CASE WHEN t.love = 'L' THEN 1 ELSE 0 END) AS loved_tracks,
                SUM(CASE WHEN {track_charted} THEN 1 ELSE 0 END) AS charted_tracks,
                {play_total} AS play_count,
                {last_played} AS last_played,
                MAX({track_active}) AS active
            {track_from}{track_history} {track_where}
            GROUP BY artist_key
        ),
        combined AS (
            SELECT
                k.artist_key AS artist_key,
                COALESCE(al.artist_name, tr.artist_name) AS artist_name,
                COALESCE(al.album_count, 0) AS album_count,
                COALESCE(tr.track_count, 0) AS track_count,
                COALESCE(tr.five_star_tracks, 0) AS five_star_tracks,
                COALESCE(tr.loved_tracks, 0) AS loved_tracks,
                COALESCE(al.charted_albums, 0) AS charted_albums,
                COALESCE(tr.charted_tracks, 0) AS charted_tracks,
                COALESCE(al.complete_albums, 0) AS complete_albums,
                al.average_album_score AS average_album_score,
                tr.play_count AS play_count,
                tr.last_played AS last_played,
                MAX(COALESCE(al.active, 0), COALESCE(tr.active, 0)) AS active
            FROM (
                SELECT artist_key FROM album_stats
                UNION
                SELECT artist_key FROM track_stats
            ) k
            LEFT JOIN album_stats al ON al.artist_key = k.artist_key
            LEFT JOIN track_stats tr ON tr.artist_key = k.artist_key
        )"
    );

    let mut outer_conditions = Vec::new();
    let mut outer_values: Vec<Value> = Vec::new();
    listening_browse::add_filters(&mut outer_conditions, &mut outer_values, &request.filters, true);
    if years_pick_artists {
        outer_conditions.push("active = 1".to_string());
    }
    let search = request.search_text.trim();
    if !search.is_empty() {
        outer_conditions.push("artist_name LIKE ? ESCAPE '\\'".to_string());
        outer_values.push(Value::Text(format!("%{}%", escape_like(search))));
    }
    if let Some(min_albums) = request.min_albums.filter(|value| *value > 0) {
        outer_conditions.push("album_count >= ?".to_string());
        outer_values.push(Value::Integer(min_albums));
    }
    if let Some(max_albums) = request.max_albums.filter(|value| *value >= 0) {
        outer_conditions.push("album_count <= ?".to_string());
        outer_values.push(Value::Integer(max_albums));
    }
    if let Some(max_complete) = request.max_complete_albums.filter(|value| *value >= 0) {
        outer_conditions.push("complete_albums <= ?".to_string());
        outer_values.push(Value::Integer(max_complete));
    }
    if let Some(min_complete) = request.min_complete_albums.filter(|value| *value > 0) {
        outer_conditions.push("complete_albums >= ?".to_string());
        outer_values.push(Value::Integer(min_complete));
    }
    if !request.include_various_artists {
        outer_conditions.push(
            "LOWER(TRIM(artist_name)) NOT IN ('various artists', 'various', 'va', 'v.a.')"
                .to_string(),
        );
    }
    let outer_where = if outer_conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", outer_conditions.join(" AND "))
    };

    let order_column = if order_column == "play_count" { "COALESCE(play_count, 0)" } else { order_column };
    let mut count_values = album_values.clone();
    count_values.extend(track_select_values.iter().cloned());
    count_values.extend(track_values.iter().cloned());
    count_values.extend(outer_values.iter().cloned());
    let mut row_values = album_values;
    row_values.extend(track_select_values);
    row_values.extend(track_values);
    row_values.extend(outer_values);
    row_values.push(Value::Integer(i64::from(limit)));
    row_values.push(Value::Integer(i64::from(offset)));
    let sql = format!(
        "{cte}
        SELECT
            artist_key, artist_name, album_count, track_count, five_star_tracks,
            loved_tracks, charted_albums, charted_tracks, complete_albums,
            average_album_score, COUNT(*) OVER () AS total_rows, play_count, last_played
        FROM combined {outer_where}
        ORDER BY ({order_column} IS NULL), {order_column} {direction},
            album_count DESC, track_count DESC, artist_name COLLATE NOCASE ASC
        LIMIT ? OFFSET ?"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut position = i64::from(offset);
    // The window COUNT rides along with the page, so the aggregation runs once
    // instead of once for the page and again for the total.
    let mut total: Option<i64> = None;
    let rows = stmt
        .query_map(params_from_iter(row_values.iter()), |row| {
            position += 1;
            total = Some(row.get(10)?);
            Ok(ArtistChartRow {
                rank: position,
                artist_key: row.get(0)?,
                artist_name: row.get(1)?,
                album_count: row.get(2)?,
                track_count: row.get(3)?,
                five_star_tracks: row.get(4)?,
                loved_tracks: row.get(5)?,
                charted_albums: row.get(6)?,
                charted_tracks: row.get(7)?,
                complete_albums: row.get(8)?,
                average_album_score: row.get(9)?,
                play_count: row.get::<_, Option<i64>>(11)?.or_else(|| history_requested.then_some(0)),
                last_played_at: row.get(12)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()
        .context("Could not load artist chart results")?;

    // A page past the end has no rows to carry the total, so count separately.
    let total = match total {
        Some(total) => total,
        None if offset == 0 => 0,
        None => conn
            .query_row(
                &format!("{cte} SELECT COUNT(*) FROM combined {outer_where}"),
                params_from_iter(count_values.iter()),
                |row| row.get(0),
            )
            .context("Could not count artist chart results")?,
    };

    Ok(ArtistChartResponse {
        metric,
        rows,
        total,
        limit,
        offset,
    })
}

fn metric_column(metric: &str) -> Option<&'static str> {
    Some(match metric {
        "albums" => "album_count",
        "tracks" => "track_count",
        "fiveStarTracks" => "five_star_tracks",
        "lovedTracks" => "loved_tracks",
        "chartedAlbums" => "charted_albums",
        "chartedTracks" => "charted_tracks",
        "completeAlbums" => "complete_albums",
        "averageAlbumScore" => "average_album_score",
        "playCount" => "play_count",
        "lastPlayed" => "last_played",
        _ => return None,
    })
}

#[derive(Debug, Default)]
struct CombinedArtistStats {
    artist_key: String,
    artist_name: String,
    has_solo_name: bool,
    album_count: i64,
    track_count: i64,
    five_star_tracks: i64,
    loved_tracks: i64,
    charted_albums: i64,
    charted_tracks: i64,
    complete_albums: i64,
    score_sum: f64,
    score_count: i64,
    play_count: Option<i64>,
    last_played_at: Option<i64>,
    active: bool,
}

impl CombinedArtistStats {
    fn average_album_score(&self) -> Option<f64> {
        (self.score_count > 0).then(|| self.score_sum / self.score_count as f64)
    }

    fn apply_name(&mut self, name: String, is_solo: bool) {
        if self.artist_name.is_empty()
            || (is_solo && !self.has_solo_name)
            || (is_solo == self.has_solo_name && name < self.artist_name)
        {
            self.artist_name = name;
            self.has_solo_name = is_solo;
        }
    }
}

/// Split a collaborating artist credit into individual display names while
/// preserving each artist's original spelling and case.
///
/// Splits on `&`, `,`, `;`, whitespace-adjacent `/` or `+`, and the standalone
/// word `and` (case-insensitive). Empty parts and duplicate artist keys within
/// the same credit are removed.
pub(crate) fn split_artist_names(value: &str) -> Vec<String> {
    let chars: Vec<char> = value.chars().collect();
    let mut raw_segments = Vec::new();
    let mut current = String::new();
    for (index, &ch) in chars.iter().enumerate() {
        let prev_ws = index > 0 && chars[index - 1].is_whitespace();
        let next_ws = index + 1 < chars.len() && chars[index + 1].is_whitespace();
        let is_delim = matches!(ch, '&' | ',' | ';')
            || (matches!(ch, '/' | '+') && (prev_ws || next_ws));
        if is_delim {
            raw_segments.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    raw_segments.push(current);

    let mut names = Vec::new();
    let mut seen_keys = std::collections::HashSet::new();
    for segment in raw_segments {
        let words: Vec<&str> = segment.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let mut start = 0;
        // Oxford comma form: "A, B, and C" leaves a leading "and" after the comma.
        if !names.is_empty() && words[0].eq_ignore_ascii_case("and") && words.len() > 1 {
            start = 1;
        }
        for index in start..words.len() {
            if words[index].eq_ignore_ascii_case("and")
                && start < index
                && index + 1 < words.len()
            {
                push_split_artist(&words[start..index], &mut names, &mut seen_keys);
                start = index + 1;
            }
        }
        push_split_artist(&words[start..], &mut names, &mut seen_keys);
    }
    names
}

fn push_split_artist(
    words: &[&str],
    names: &mut Vec<String>,
    seen_keys: &mut std::collections::HashSet<String>,
) {
    if words.is_empty() {
        return;
    }
    let name = words.join(" ");
    let key = artist_key(&name);
    if !name.is_empty() && seen_keys.insert(key) {
        names.push(name);
    }
}

/// Well-known bands, groups, and solo artists whose names contain separators
/// (`,`, `&`, `and`, `+`) and should not be split when **Separate artists** is
/// enabled, even if MusicBrainz metadata has not been fetched yet.
const PROTECTED_BAND_NAMES: &[&str] = &[
    // Comma + conjunction names
    "Earth, Wind & Fire",
    "Blood, Sweat & Tears",
    "Emerson, Lake & Palmer",
    "Crosby, Stills, Nash & Young",
    "Crosby, Stills & Nash",
    "Peter, Paul and Mary",
    "Hamilton, Joe Frank & Reynolds",
    "Dave Dee, Dozy, Beaky, Mick & Tich",
    "The Good, the Bad & the Queen",
    "Up, Bustle & Out",
    "Tyler, The Creator",
    // Bands and classic duos using &, and, or +
    "Simon & Garfunkel",
    "Hall & Oates",
    "Daryl Hall & John Oates",
    "Kool & The Gang",
    "Sly & The Family Stone",
    "Huey Lewis & The News",
    "Echo & The Bunnymen",
    "Mumford & Sons",
    "Belle and Sebastian",
    "Brooks & Dunn",
    "Hootie & The Blowfish",
    "Katrina & The Waves",
    "Martha & The Vandellas",
    "Gladys Knight & The Pips",
    "Smokey Robinson & The Miracles",
    "The Mamas & The Papas",
    "KC & The Sunshine Band",
    "Love and Rockets",
    "The Jesus and Mary Chain",
    "Siouxsie and the Banshees",
    "Tom Petty and the Heartbreakers",
    "Derek and the Dominos",
    "Adam and the Ants",
    "Gerry and the Pacemakers",
    "Iron & Wine",
    "Above & Beyond",
    "Chase & Status",
    "Big & Rich",
    "Dan + Shay",
    "Florence + The Machine",
    "Mike + The Mechanics",
    "C+C Music Factory",
    "Tegan and Sara",
    "Angus & Julia Stone",
    "Fitz and the Tantrums",
    "Matt and Kim",
    "Noah and the Whale",
    "The Head and the Heart",
    "Edward Sharpe and the Magnetic Zeros",
    "Catfish and the Bottlemen",
    "Marina and the Diamonds",
    "Godley & Creme",
    "Kruder & Dorfmeister",
    "Seals & Crofts",
    "Loggins & Messina",
    "England Dan & John Ford Coley",
    "Sam & Dave",
    "Sonny & Cher",
    "Captain & Tennille",
    "Peaches & Herb",
    "Ashford & Simpson",
    "Jan & Dean",
    "Brewer & Shipley",
    "Delaney & Bonnie",
    "Ike & Tina Turner",
    "Booker T. & The M.G.'s",
    "Dr. Hook & The Medicine Show",
    "Bill Haley & His Comets",
    "Buddy Holly & The Crickets",
    "Frankie Valli & The Four Seasons",
    "Dion & The Belmonts",
    "Paul Revere & The Raiders",
    "Tommy James & The Shondells",
    "Jay & The Americans",
    "Harold Melvin & The Blue Notes",
    "Marky Mark & The Funky Bunch",
    "Lisa Lisa & Cult Jam",
    "Lloyd Cole and the Commotions",
    "Big Brother & The Holding Company",
    "Me First and the Gimme Gimmes",
    "Jason and the Scorchers",
    "The Sea and Cake",
    "St. Paul & The Broken Bones",
    "Nathaniel Rateliff & The Night Sweats",
    "Sharon Jones & The Dap-Kings",
    "Toots & The Maytals",
    "Rufus & Chaka Khan",
    "Gary Lewis & The Playboys",
    "Gary Puckett & The Union Gap",
    "Sam the Sham & The Pharaohs",
    "Mitch Ryder & The Detroit Wheels",
    "Little Anthony & The Imperials",
    "Jr. Walker & The All Stars",
    "Bob Marley & The Wailers",
    "Bruce Springsteen & The E Street Band",
    "Nick Cave & The Bad Seeds",
    "Prince & The Revolution",
    "Elvis Costello & The Attractions",
    "Joan Jett & The Blackhearts",
    "Bob Seger & The Silver Bullet Band",
    "Ian Dury & The Blockheads",
    "George Thorogood & The Destroyers",
    "Stevie Ray Vaughan & Double Trouble",
    "Neil Young & Crazy Horse",
    "Jokke & Valentinerne",
    "Leevi and the Leavings",
    "Hatfield and the North",
    "Dr. Teeth and the Electric Mayhem",
    "Peter & Gordon",
    "Chad & Jeremy",
    "Richard & Linda Thompson",
    "McFadden & Whitehead",
    "Womack & Womack",
    "Rene & Angela",
    "Rob Base & DJ E-Z Rock",
    "Eric B. & Rakim",
    "DJ Jazzy Jeff & The Fresh Prince",
    "Chas & Dave",
    "Maddie & Tae",
    "K-Ci & JoJo",
    "B.B. & Q. Band",
];

fn protected_band_keys() -> &'static std::collections::HashSet<String> {
    static KEYS: std::sync::OnceLock<std::collections::HashSet<String>> =
        std::sync::OnceLock::new();
    KEYS.get_or_init(|| {
        PROTECTED_BAND_NAMES
            .iter()
            .map(|name| loose_artist_key(name))
            .collect()
    })
}

fn load_protected_group_keys(
    conn: &Connection,
    candidate_raw_keys: &[String],
) -> Result<std::collections::HashMap<String, String>> {
    if candidate_raw_keys.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let json = serde_json::to_string(candidate_raw_keys)?;
    let mut stmt = conn.prepare(
        "SELECT info.local_artist_key, COALESCE(info.display_artist, '')
         FROM json_each(?) k
         INNER JOIN musicbrainz_artist_infos info ON info.local_artist_key = k.value
         WHERE NULLIF(TRIM(info.mbid), '') IS NOT NULL
           AND LOWER(TRIM(COALESCE(info.artist_type, ''))) = 'group'",
    )?;
    let rows = stmt
        .query_map([json], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()
        .context("Could not load MusicBrainz group names for separated artist chart")?;
    Ok(rows
        .into_iter()
        .map(|(local_key, display_artist)| (local_key, loose_artist_key(&display_artist)))
        .collect())
}

fn is_protected_artist(
    raw_key: &str,
    name: &str,
    mb_groups: &std::collections::HashMap<String, String>,
) -> bool {
    let loose = loose_artist_key(name);
    if protected_band_keys().contains(loose.as_str()) {
        return true;
    }
    mb_groups
        .get(raw_key)
        .is_some_and(|group_loose| group_loose == &loose)
}

fn might_contain_separator(value: &str) -> bool {
    value
        .chars()
        .any(|ch| matches!(ch, '&' | ',' | ';' | '/' | '+'))
        || value
            .split_whitespace()
            .any(|word| word.eq_ignore_ascii_case("and"))
}

fn split_artist_targets(
    raw_key: &str,
    raw_name: &str,
    mb_groups: &std::collections::HashMap<String, String>,
) -> Vec<(String, String, bool)> {
    let trimmed = raw_name.trim();
    if is_protected_artist(raw_key, trimmed, mb_groups) {
        return vec![(raw_key.to_string(), trimmed.to_string(), true)];
    }

    if raw_name.contains(';') {
        let mut results = Vec::new();
        let mut seen_keys = std::collections::HashSet::new();
        for segment in raw_name.split(';') {
            let seg = segment.trim();
            if seg.is_empty() {
                continue;
            }
            let seg_key = artist_key(seg);
            if is_protected_artist(&seg_key, seg, mb_groups) {
                if seen_keys.insert(seg_key.clone()) {
                    results.push((seg_key, seg.to_string(), true));
                }
                continue;
            }
            for name in split_artist_names(seg) {
                let key = artist_key(&name);
                if seen_keys.insert(key.clone()) {
                    results.push((key, name, false));
                }
            }
        }
        return if results.is_empty() {
            vec![(raw_key.to_string(), raw_name.to_string(), true)]
        } else {
            results
        };
    }

    let names = split_artist_names(raw_name);
    if names.is_empty() {
        vec![(raw_key.to_string(), raw_name.to_string(), true)]
    } else if names.len() == 1 && artist_key(&names[0]) == artist_key(raw_name) {
        vec![(raw_key.to_string(), names.into_iter().next().unwrap(), true)]
    } else {
        names
            .into_iter()
            .map(|name| (artist_key(&name), name, false))
            .collect()
    }
}

fn clear_artist_metadata_filters(filters: &mut BrowseFilters) {
    filters.origin_country_codes.clear();
    filters.excluded_origin_country_codes.clear();
    filters.missing_origin_country = false;
    filters.artist_type.clear();
    filters.artist_gender.clear();
    filters.artist_born_year_from = None;
    filters.artist_born_year_to = None;
    filters.artist_died = false;
    filters.artist_died_year_from = None;
    filters.artist_died_year_to = None;
    filters.artist_founded_year_from = None;
    filters.artist_founded_year_to = None;
    filters.artist_dissolved = false;
    filters.artist_dissolved_year_from = None;
    filters.artist_dissolved_year_to = None;
}

fn filter_keys_by_artist_metadata(
    conn: &Connection,
    keys: &[String],
    filters: &BrowseFilters,
) -> Result<Option<std::collections::HashSet<String>>> {
    let mut conditions = Vec::new();
    let mut values: Vec<Value> = Vec::new();
    super::search::add_origin_country_conditions(
        &mut conditions,
        &mut values,
        &filters.origin_country_codes,
        &filters.excluded_origin_country_codes,
        filters.missing_origin_country,
    );
    super::search::add_artist_info_conditions(&mut conditions, &mut values, filters);
    if conditions.is_empty() {
        return Ok(None);
    }
    if keys.is_empty() {
        return Ok(Some(std::collections::HashSet::new()));
    }
    let keys_json = serde_json::to_string(keys)?;
    let mut params = Vec::with_capacity(values.len() + 1);
    params.push(Value::Text(keys_json));
    params.extend(values);
    let sql = format!(
        "SELECT k.value
         FROM json_each(?) k
         LEFT JOIN musicbrainz_artist_origin_countries origin ON origin.local_artist_key = k.value
         LEFT JOIN musicbrainz_artist_infos info ON info.local_artist_key = k.value
         WHERE {}",
        conditions.join(" AND ")
    );
    let mut stmt = conn.prepare(&sql)?;
    let allowed = stmt
        .query_map(params_from_iter(params.iter()), |row| {
            row.get::<_, String>(0)
        })?
        .collect::<rusqlite::Result<std::collections::HashSet<_>>>()
        .context("Could not filter separated artists by artist metadata")?;
    Ok(Some(allowed))
}

fn matches_listening_filters(
    entry: &CombinedArtistStats,
    filters: &BrowseFilters,
    now_utc: i64,
) -> bool {
    let plays = entry.play_count.unwrap_or(0);
    if let Some(min) = filters.play_count_min {
        if plays < min.max(0) {
            return false;
        }
    }
    if let Some(max) = filters.play_count_max {
        if plays > max.max(0) {
            return false;
        }
    }
    if let Some(day) = filters
        .last_played_from
        .as_deref()
        .and_then(|value| chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
    {
        let start = day
            .and_hms_opt(0, 0, 0)
            .map(|dt| dt.and_utc().timestamp())
            .unwrap_or(0);
        if entry.last_played_at.is_none_or(|ts| ts < start) {
            return false;
        }
    }
    if let Some(day) = filters
        .last_played_to
        .as_deref()
        .and_then(|value| chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
    {
        let end = day
            .succ_opt()
            .and_then(|next| next.and_hms_opt(0, 0, 0))
            .map(|dt| dt.and_utc().timestamp())
            .unwrap_or(i64::MAX);
        if entry.last_played_at.is_none_or(|ts| ts >= end) {
            return false;
        }
    }
    if let Some(days) = filters.not_played_within_days {
        let cutoff = now_utc - i64::from(days) * 86_400;
        if entry.last_played_at.is_some_and(|ts| ts >= cutoff) {
            return false;
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn artist_chart_separated(
    conn: &Connection,
    request: &ArtistChartRequest,
    metric: String,
    order_column: &str,
    ascending: bool,
    limit: u32,
    offset: u32,
    years_pick_artists: bool,
    history_requested: bool,
    album_sql: &str,
    album_values: &[Value],
    track_sql: &str,
    track_values: &[Value],
) -> Result<ArtistChartResponse> {
    let album_rows = {
        let mut stmt = conn.prepare(album_sql)?;
        let rows = stmt
            .query_map(params_from_iter(album_values.iter()), |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, f64>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, i64>(7)? != 0,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()
            .context("Could not load album stats for separated artist chart")?;
        rows
    };

    let track_rows = {
        let mut stmt = conn.prepare(track_sql)?;
        let rows = stmt
            .query_map(params_from_iter(track_values.iter()), |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, Option<i64>>(6)?,
                    row.get::<_, Option<i64>>(7)?,
                    row.get::<_, i64>(8)? != 0,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()
            .context("Could not load track stats for separated artist chart")?;
        rows
    };

    let mut candidate_group_keys = std::collections::HashSet::new();
    let collect_candidates = |raw_key: &str, raw_name: &str, set: &mut std::collections::HashSet<String>| {
        if !might_contain_separator(raw_name) {
            return;
        }
        set.insert(raw_key.to_string());
        if raw_name.contains(';') {
            for segment in raw_name.split(';') {
                let seg = segment.trim();
                if !seg.is_empty() && might_contain_separator(seg) {
                    set.insert(artist_key(seg));
                }
            }
        }
    };
    for (raw_key, raw_name, ..) in &album_rows {
        collect_candidates(raw_key, raw_name, &mut candidate_group_keys);
    }
    for (raw_key, raw_name, ..) in &track_rows {
        collect_candidates(raw_key, raw_name, &mut candidate_group_keys);
    }
    let candidate_list: Vec<String> = candidate_group_keys.into_iter().collect();
    let mb_groups = load_protected_group_keys(conn, &candidate_list)?;

    let mut combined: std::collections::HashMap<String, CombinedArtistStats> =
        std::collections::HashMap::new();

    for (raw_key, raw_name, albums, complete, charted, score_sum, score_count, active) in album_rows
    {
        for (key, name, is_solo) in split_artist_targets(&raw_key, &raw_name, &mb_groups) {
            let entry = combined
                .entry(key.clone())
                .or_insert_with(|| CombinedArtistStats {
                    artist_key: key,
                    ..Default::default()
                });
            entry.apply_name(name, is_solo);
            entry.album_count += albums;
            entry.complete_albums += complete;
            entry.charted_albums += charted;
            entry.score_sum += score_sum;
            entry.score_count += score_count;
            entry.active |= active;
        }
    }

    for (raw_key, raw_name, tracks, five_star, loved, charted, play_count, last_played, active) in
        track_rows
    {
        for (key, name, is_solo) in split_artist_targets(&raw_key, &raw_name, &mb_groups) {
            let entry = combined
                .entry(key.clone())
                .or_insert_with(|| CombinedArtistStats {
                    artist_key: key,
                    ..Default::default()
                });
            entry.apply_name(name, is_solo);
            entry.track_count += tracks;
            entry.five_star_tracks += five_star;
            entry.loved_tracks += loved;
            entry.charted_tracks += charted;
            if history_requested {
                entry.play_count = Some(entry.play_count.unwrap_or(0) + play_count.unwrap_or(0));
                entry.last_played_at = match (entry.last_played_at, last_played) {
                    (Some(left), Some(right)) => Some(left.max(right)),
                    (left, right) => left.or(right),
                };
            }
            entry.active |= active;
        }
    }

    let search = request.search_text.trim().to_lowercase();
    let min_albums = request.min_albums.filter(|value| *value > 0);
    let max_albums = request.max_albums.filter(|value| *value >= 0);
    let min_complete = request.min_complete_albums.filter(|value| *value > 0);
    let max_complete = request.max_complete_albums.filter(|value| *value >= 0);
    let now_utc = chrono::Utc::now().timestamp();

    let mut items: Vec<CombinedArtistStats> = combined
        .into_values()
        .filter(|entry| {
            if years_pick_artists && !entry.active {
                return false;
            }
            if !search.is_empty() && !entry.artist_name.to_lowercase().contains(&search) {
                return false;
            }
            if let Some(min) = min_albums {
                if entry.album_count < min {
                    return false;
                }
            }
            if let Some(max) = max_albums {
                if entry.album_count > max {
                    return false;
                }
            }
            if let Some(min) = min_complete {
                if entry.complete_albums < min {
                    return false;
                }
            }
            if let Some(max) = max_complete {
                if entry.complete_albums > max {
                    return false;
                }
            }
            if !request.include_various_artists
                && matches!(
                    entry.artist_name.trim().to_lowercase().as_str(),
                    "various artists" | "various" | "va" | "v.a."
                )
            {
                return false;
            }
            if history_requested && !matches_listening_filters(entry, &request.filters, now_utc) {
                return false;
            }
            true
        })
        .collect();

    let candidate_keys: Vec<String> = items.iter().map(|entry| entry.artist_key.clone()).collect();
    if let Some(allowed) =
        filter_keys_by_artist_metadata(conn, &candidate_keys, &request.filters)?
    {
        items.retain(|entry| allowed.contains(&entry.artist_key));
    }

    let compare_opt_i64 = |a: Option<i64>, b: Option<i64>| match (a, b) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(_), None) => std::cmp::Ordering::Less,
        (Some(x), Some(y)) => {
            if ascending {
                x.cmp(&y)
            } else {
                y.cmp(&x)
            }
        }
    };
    let compare_i64 = |x: i64, y: i64| {
        if ascending {
            x.cmp(&y)
        } else {
            y.cmp(&x)
        }
    };

    items.sort_by(|left, right| {
        let primary = match order_column {
            "album_count" => compare_i64(left.album_count, right.album_count),
            "track_count" => compare_i64(left.track_count, right.track_count),
            "five_star_tracks" => compare_i64(left.five_star_tracks, right.five_star_tracks),
            "loved_tracks" => compare_i64(left.loved_tracks, right.loved_tracks),
            "charted_albums" => compare_i64(left.charted_albums, right.charted_albums),
            "charted_tracks" => compare_i64(left.charted_tracks, right.charted_tracks),
            "complete_albums" => compare_i64(left.complete_albums, right.complete_albums),
            "average_album_score" => match (left.average_album_score(), right.average_album_score())
            {
                (None, None) => std::cmp::Ordering::Equal,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (Some(_), None) => std::cmp::Ordering::Less,
                (Some(x), Some(y)) => {
                    let ord = x.total_cmp(&y);
                    if ascending { ord } else { ord.reverse() }
                }
            },
            "play_count" => compare_i64(
                left.play_count.unwrap_or(0),
                right.play_count.unwrap_or(0),
            ),
            "last_played" => compare_opt_i64(left.last_played_at, right.last_played_at),
            _ => std::cmp::Ordering::Equal,
        };
        primary
            .then_with(|| right.album_count.cmp(&left.album_count))
            .then_with(|| right.track_count.cmp(&left.track_count))
            .then_with(|| {
                left.artist_name
                    .to_lowercase()
                    .cmp(&right.artist_name.to_lowercase())
            })
    });

    let total = items.len() as i64;
    let rows = items
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .enumerate()
        .map(|(index, entry)| {
            let average_album_score = entry.average_album_score();
            ArtistChartRow {
                rank: i64::from(offset) + index as i64 + 1,
                artist_key: entry.artist_key,
                average_album_score,
                artist_name: entry.artist_name,
                album_count: entry.album_count,
                track_count: entry.track_count,
                five_star_tracks: entry.five_star_tracks,
                loved_tracks: entry.loved_tracks,
                charted_albums: entry.charted_albums,
                charted_tracks: entry.charted_tracks,
                complete_albums: entry.complete_albums,
                play_count: entry
                    .play_count
                    .or_else(|| history_requested.then_some(0)),
                last_played_at: entry.last_played_at,
            }
        })
        .collect();

    Ok(ArtistChartResponse {
        metric,
        rows,
        total,
        limit,
        offset,
    })
}

/// SQL predicate that is true when any enabled source has a rank. No enabled source
/// means nothing counts as charted.
fn charted_sql(selected: &[String], sources: &[(&str, &str)]) -> String {
    let columns = sources
        .iter()
        .filter(|(name, _)| selected.iter().any(|item| item == name))
        .map(|(_, column)| format!("{column} IS NOT NULL"))
        .collect::<Vec<_>>();
    if columns.is_empty() {
        "0".to_string()
    } else {
        format!("({})", columns.join(" OR "))
    }
}

/// Appends "year is outside the excluded range" to a `build_where_clause` result.
/// Rows without a year are kept, since nothing places them inside the range.
fn with_year_exclusion(
    where_sql: String,
    values: &mut Vec<Value>,
    field: &str,
    from: Option<i32>,
    to: Option<i32>,
) -> String {
    let mut inside = Vec::new();
    if let Some(from) = from {
        inside.push(format!("{field} >= ?"));
        values.push(Value::Integer(i64::from(from)));
    }
    if let Some(to) = to {
        inside.push(format!("{field} <= ?"));
        values.push(Value::Integer(i64::from(to)));
    }
    if inside.is_empty() {
        return where_sql;
    }
    let condition = format!("NOT COALESCE(({}), 0)", inside.join(" AND "));
    if where_sql.is_empty() {
        format!("WHERE {condition}")
    } else {
        format!("{where_sql} AND {condition}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_support::*;

    /// Two artists with distinct album and track profiles on top of the seeded
    /// Pet Shop Boys album (1 album, 1 five-star loved track, no chart entries).
    fn artist_chart_connection() -> Connection {
        let conn = seeded_connection();
        insert_test_album(&conn, "a:1", "Alpha", "First", 1980, 3);
        insert_test_album(&conn, "a:2", "Alpha", "Second", 1990, 3);
        insert_test_album(&conn, "z:1", "Zulu", "Only", 2001, 3);
        conn.execute_batch(
            "UPDATE albums SET billboard_rank = 7 WHERE id = 'a:1';
             UPDATE albums SET vg_lista_rank = 3, rating_completeness = 0.5, album_score = 50 WHERE id = 'a:2';
             UPDATE albums SET genre_normalized = 'jazz', canonical_genre = 'Jazz', album_score = 300 WHERE id = 'z:1';",
        )
        .unwrap();
        for (album, artist, title, rating, love, norsktoppen) in [
            ("a:1", "Alpha", "A1", 100, "L", Some(4)),
            ("a:1", "Alpha", "A2", 100, "", None),
            ("a:2", "Alpha", "A3", 60, "L", None),
            ("z:1", "Zulu", "Z1", 100, "", Some(1)),
        ] {
            conn.execute(
                "INSERT INTO tracks (
                    import_run_id, album_id, album_unique_id, display_artist,
                    album_artist_display, album, title, canonical_genre, genre_normalized,
                    love, normalized_rating, year, release_year, time_seconds,
                    file_path, filename, row_hash, norsktoppen_rank
                ) SELECT 1, id, album_unique_id, ?2, ?2, album, ?3, canonical_genre,
                    genre_normalized, ?4, ?5, year, release_year, 200,
                    'D:\\Music', ?3 || '.mp3', ?3, ?6 FROM albums WHERE id = ?1",
                params![album, artist, title, love, rating, norsktoppen],
            )
            .unwrap();
        }
        conn
    }

    fn names(response: &ArtistChartResponse) -> Vec<&str> {
        response
            .rows
            .iter()
            .map(|row| row.artist_name.as_str())
            .collect()
    }

    fn request(metric: &str) -> ArtistChartRequest {
        ArtistChartRequest {
            metric: metric.to_string(),
            ..Default::default()
        }
    }

    fn row<'a>(response: &'a ArtistChartResponse, name: &str) -> &'a ArtistChartRow {
        response
            .rows
            .iter()
            .find(|row| row.artist_name == name)
            .unwrap_or_else(|| panic!("{name} missing from artist chart"))
    }

    #[test]
    fn ranks_artists_by_each_count_metric() {
        let conn = artist_chart_connection();
        let albums = artist_chart(&conn, request("albums"), 500).unwrap();
        assert_eq!(names(&albums)[0], "Alpha");
        assert_eq!(row(&albums, "Alpha").album_count, 2);
        assert_eq!(row(&albums, "Alpha").track_count, 3);
        assert_eq!(row(&albums, "Alpha").five_star_tracks, 2);
        assert_eq!(row(&albums, "Alpha").loved_tracks, 2);
        assert_eq!(row(&albums, "Alpha").complete_albums, 1);
        assert_eq!(albums.rows[0].rank, 1);

        let five_star = artist_chart(&conn, request("fiveStarTracks"), 500).unwrap();
        assert_eq!(names(&five_star)[0], "Alpha");
        let loved = artist_chart(&conn, request("lovedTracks"), 500).unwrap();
        assert_eq!(row(&loved, "Pet Shop Boys").loved_tracks, 1);
        assert_eq!(row(&loved, "Zulu").loved_tracks, 0);
    }

    #[test]
    fn charted_counts_follow_the_selected_sources() {
        let conn = artist_chart_connection();
        let defaults = artist_chart(&conn, request("chartedAlbums"), 500).unwrap();
        assert_eq!(row(&defaults, "Alpha").charted_albums, 2);
        assert_eq!(row(&defaults, "Alpha").charted_tracks, 1);
        assert_eq!(row(&defaults, "Zulu").charted_tracks, 1);

        let mut billboard_only = request("chartedAlbums");
        billboard_only.album_chart_sources = vec!["billboard".to_string()];
        billboard_only.single_chart_sources = vec!["vgLista".to_string()];
        let narrowed = artist_chart(&conn, billboard_only, 500).unwrap();
        assert_eq!(row(&narrowed, "Alpha").charted_albums, 1);
        assert_eq!(row(&narrowed, "Alpha").charted_tracks, 0);

        let mut none = request("chartedAlbums");
        none.album_chart_sources.clear();
        let nothing = artist_chart(&conn, none, 500).unwrap();
        assert_eq!(row(&nothing, "Alpha").charted_albums, 0);
    }

    #[test]
    fn average_album_score_ranks_by_mean_and_honours_minimum_albums() {
        let conn = artist_chart_connection();
        let ranked = artist_chart(&conn, request("averageAlbumScore"), 500).unwrap();
        assert_eq!(names(&ranked)[0], "Zulu");
        assert_eq!(row(&ranked, "Alpha").average_album_score, Some(75.0));

        let mut minimum = request("averageAlbumScore");
        minimum.min_albums = Some(2);
        let filtered = artist_chart(&conn, minimum, 500).unwrap();
        assert_eq!(names(&filtered), vec!["Alpha"]);
        assert_eq!(filtered.total, 1);
    }

    #[test]
    fn minimum_complete_albums_hides_artists_below_the_threshold() {
        let conn = artist_chart_connection();
        let mut any = request("completeAlbums");
        any.min_complete_albums = Some(1);
        let kept = artist_chart(&conn, any, 500).unwrap();
        assert!(kept.rows.iter().all(|row| row.complete_albums >= 1));
        assert_eq!(kept.total as usize, kept.rows.len());

        let mut impossible = request("completeAlbums");
        impossible.min_complete_albums = Some(1000);
        let none = artist_chart(&conn, impossible, 500).unwrap();
        assert!(none.rows.is_empty());
        assert_eq!(none.total, 0);
    }

    #[test]
    fn published_chart_sources_add_matched_tracks_to_charted_tracks() {
        let conn = artist_chart_connection();
        conn.execute(
            "INSERT INTO published_chart_books (id, book, chart, first_week, last_week, weekly_charts, row_count, first_page, last_page) VALUES (90, '1990_us_singles', 'Mainstream Rock Tracks', '1990-01-06', '1990-01-13', 2, 2, '', '')",
            [],
        )
        .unwrap();
        for (row, week, artist, title) in [
            (1, "1990-01-06", "Alpha", "A3"),
            (2, "1990-01-13", "Alpha", "A3"),
            (3, "1990-01-06", "Nobody Else", "A1"),
        ] {
            conn.execute("INSERT INTO published_chart_entries (book_id, source_row, week_ending, position, artist, title, last_week, weeks_on_chart, entry_status, movement, number_one_marker, label, format, catalogue_number, release_type, duration, peak_position, entry_date, peak_date, bpi_award, source_page) VALUES (90, ?1, ?2, 5, ?3, ?4, '', '', '', '', '', '', '', '', '', '', '', '', '', '', '')", params![row, week, artist, title]).unwrap();
        }

        let plain = artist_chart(&conn, request("chartedTracks"), 500).unwrap();
        // A1 is already charted through Norsktoppen.
        assert_eq!(row(&plain, "Alpha").charted_tracks, 1);

        let mut with_rock = request("chartedTracks");
        with_rock.published_chart_sources = vec!["Mainstream Rock Tracks".to_string()];
        let counted = artist_chart(&conn, with_rock, 500).unwrap();
        assert_eq!(row(&counted, "Alpha").charted_tracks, 2);

        let mut other_chart = request("chartedTracks");
        other_chart.published_chart_sources = vec!["Modern Rock Tracks".to_string()];
        let none = artist_chart(&conn, other_chart, 500).unwrap();
        assert_eq!(row(&none, "Alpha").charted_tracks, 1);
    }

    #[test]
    fn uk_published_charts_match_printed_version_tags_and_pick_up_newly_added_tracks() {
        let conn = artist_chart_connection();
        conn.execute(
            "INSERT INTO published_chart_books (id, book, chart, first_week, last_week, weekly_charts, row_count, first_page, last_page) VALUES (91, '1985_uk_singles', 'NME Singles Chart', '1985-01-05', '1985-01-12', 2, 3, '', '')",
            [],
        )
        .unwrap();
        let chart = |row: i64, week: &str, artist: &str, title: &str| {
            conn.execute("INSERT INTO published_chart_entries (book_id, source_row, week_ending, position, artist, title, last_week, weeks_on_chart, entry_status, movement, number_one_marker, label, format, catalogue_number, release_type, duration, peak_position, entry_date, peak_date, bpi_award, source_page) VALUES (91, ?1, ?2, 7, ?3, ?4, '', '', '', '', '', '', '', '', '', '', '', '', '', '', '')", params![row, week, artist, title]).unwrap();
        };
        // The books print the single's version in parentheses; the library has the plain title.
        chart(1, "1985-01-05", "Alpha", "A3 (Radio Edit)");
        chart(2, "1985-01-12", "Alpha", "A3 (Radio Edit)");
        chart(3, "1985-01-12", "Alpha", "A4 (Extended Remix)");

        let mut uk = request("chartedTracks");
        uk.published_chart_sources = vec!["NME Singles Chart".to_string()];
        let counted = artist_chart(&conn, uk.clone(), 500).unwrap();
        // A1 is charted through Norsktoppen already; A3 now counts through the NME chart.
        assert_eq!(row(&counted, "Alpha").charted_tracks, 2);

        // A track added later (an Inbox import) is matched to the chart without any relinking.
        conn.execute(
            "INSERT INTO tracks (
                import_run_id, album_id, album_unique_id, display_artist,
                album_artist_display, album, title, canonical_genre, genre_normalized,
                love, normalized_rating, year, release_year, time_seconds,
                file_path, filename, row_hash
            ) SELECT 1, id, album_unique_id, 'Alpha', 'Alpha', album, 'A4', canonical_genre,
                genre_normalized, '', 80, year, release_year, 200,
                'D:\\Music', 'A4.mp3', 'A4' FROM albums WHERE id = 'a:2'",
            [],
        )
        .unwrap();
        let after_import = artist_chart(&conn, uk, 500).unwrap();
        assert_eq!(row(&after_import, "Alpha").charted_tracks, 3);
    }

    #[test]
    fn maximum_albums_and_rated_albums_hide_artists_above_the_limit() {
        let conn = artist_chart_connection();
        // Alpha has two albums; the seeded Pet Shop Boys and Zulu have one each.
        let mut few = request("albums");
        few.max_albums = Some(1);
        let few = artist_chart(&conn, few, 500).unwrap();
        assert!(names(&few).contains(&"Zulu"));
        assert!(!names(&few).contains(&"Alpha"));
        assert!(few.rows.iter().all(|row| row.album_count <= 1));

        let mut range = request("albums");
        range.min_albums = Some(2);
        range.max_albums = Some(2);
        assert_eq!(names(&artist_chart(&conn, range, 500).unwrap()), vec!["Alpha"]);

        let mut none = request("completeAlbums");
        none.max_complete_albums = Some(0);
        let none = artist_chart(&conn, none, 500).unwrap();
        assert!(none.rows.iter().all(|row| row.complete_albums == 0));
        assert!(!names(&none).contains(&"Alpha"));
        assert_eq!(none.total as usize, none.rows.len());
    }

    #[test]
    fn rated_threshold_changes_what_counts_as_a_rated_album() {
        let conn = artist_chart_connection();
        let strict = artist_chart(&conn, request("completeAlbums"), 500).unwrap();
        assert_eq!(row(&strict, "Alpha").complete_albums, 1);

        // Alpha's other album is 50% rated, so a 50% threshold counts both albums.
        let mut loose = request("completeAlbums");
        loose.rated_threshold_percent = Some(50.0);
        let loose = artist_chart(&conn, loose, 500).unwrap();
        assert_eq!(row(&loose, "Alpha").complete_albums, 2);

        let mut minimum = request("completeAlbums");
        minimum.rated_threshold_percent = Some(50.0);
        minimum.min_complete_albums = Some(2);
        let filtered = artist_chart(&conn, minimum, 500).unwrap();
        assert_eq!(names(&filtered), vec!["Alpha"]);
    }

    #[test]
    fn score_only_rated_albums_restricts_average_album_score_to_threshold() {
        let conn = artist_chart_connection();
        insert_test_album(&conn, "p:1", "Partial Only", "Half", 1995, 3);
        conn.execute(
            "UPDATE albums SET rating_completeness = 0.5, album_score = 90 WHERE id = 'p:1'",
            [],
        )
        .unwrap();

        // By default, Alpha averages both a:1 (100% rated, score 100) and a:2 (50% rated, score 50).
        let all = artist_chart(&conn, request("averageAlbumScore"), 500).unwrap();
        assert_eq!(row(&all, "Alpha").average_album_score, Some(75.0));
        assert_eq!(row(&all, "Partial Only").average_album_score, Some(90.0));

        // Restricting Avg score to rated albums (default 100%) excludes a:2 and p:1.
        let mut strict = request("averageAlbumScore");
        strict.score_only_rated_albums = true;
        let strict = artist_chart(&conn, strict, 500).unwrap();
        assert_eq!(row(&strict, "Alpha").average_album_score, Some(100.0));
        assert_eq!(row(&strict, "Partial Only").average_album_score, None);

        // Lowering the rated threshold to 50% brings the 50%-rated albums back into the average.
        let mut loose = request("averageAlbumScore");
        loose.score_only_rated_albums = true;
        loose.rated_threshold_percent = Some(50.0);
        let loose = artist_chart(&conn, loose, 500).unwrap();
        assert_eq!(row(&loose, "Alpha").average_album_score, Some(75.0));
        assert_eq!(row(&loose, "Partial Only").average_album_score, Some(90.0));
    }

    #[test]
    fn genre_and_year_filters_include_and_exclude() {
        let conn = artist_chart_connection();
        let mut jazz = request("albums");
        jazz.filters.genres = vec!["jazz".to_string()];
        assert_eq!(names(&artist_chart(&conn, jazz, 500).unwrap()), vec!["Zulu"]);

        let mut no_jazz = request("albums");
        no_jazz.filters.excluded_genres = vec!["jazz".to_string()];
        let without = artist_chart(&conn, no_jazz, 500).unwrap();
        assert!(!names(&without).contains(&"Zulu"));

        let mut year_range = request("albums");
        year_range.filters.year_from = Some(1985);
        year_range.filters.year_to = Some(1995);
        let included = artist_chart(&conn, year_range, 500).unwrap();
        assert_eq!(row(&included, "Alpha").album_count, 1);

        let mut excluded = request("albums");
        excluded.excluded_year_from = Some(1985);
        excluded.excluded_year_to = Some(1995);
        let outside = artist_chart(&conn, excluded, 500).unwrap();
        assert_eq!(row(&outside, "Alpha").album_count, 1);
        assert_eq!(row(&outside, "Alpha").track_count, 2);
    }

    #[test]
    fn years_can_pick_artists_while_counts_cover_the_whole_career() {
        let conn = artist_chart_connection();
        // Alpha's 1990 album is half rated; the fully rated one is from 1980.
        let mut by_album = request("albums");
        by_album.filters.year_from = Some(1985);
        by_album.filters.year_to = Some(1995);
        by_album.max_complete_albums = Some(0);
        let by_album = artist_chart(&conn, by_album, 500).unwrap();
        assert_eq!(row(&by_album, "Alpha").album_count, 1);

        let mut career = request("albums");
        career.filters.year_from = Some(1985);
        career.filters.year_to = Some(1995);
        career.years_pick_artists = true;
        let whole = artist_chart(&conn, career.clone(), 500).unwrap();
        // Zulu has no album or track in the range; Pet Shop Boys (1987) does.
        assert_eq!(names(&whole), vec!["Alpha", "Pet Shop Boys"]);
        assert_eq!(row(&whole, "Alpha").album_count, 2);
        assert_eq!(row(&whole, "Alpha").track_count, 3);
        assert_eq!(row(&whole, "Alpha").complete_albums, 1);
        assert_eq!(whole.total, 2);

        // The 1980 rated album now counts, so "no rated albums" leaves Alpha out.
        career.max_complete_albums = Some(0);
        assert!(artist_chart(&conn, career, 500).unwrap().rows.is_empty());

        // Excluded years pick artists the same way: Alpha still has its 1980 album.
        let mut outside = request("albums");
        outside.excluded_year_from = Some(1985);
        outside.excluded_year_to = Some(2010);
        outside.years_pick_artists = true;
        let outside = artist_chart(&conn, outside, 500).unwrap();
        assert!(!names(&outside).contains(&"Zulu"));
        assert_eq!(row(&outside, "Alpha").album_count, 2);
    }

    #[test]
    fn searches_names_paginates_and_hides_various_artists() {
        let conn = artist_chart_connection();
        insert_test_album(&conn, "va:1", "Various Artists", "Hits", 1999, 3);
        let hidden = artist_chart(&conn, request("albums"), 500).unwrap();
        assert!(!names(&hidden).contains(&"Various Artists"));
        let mut shown = request("albums");
        shown.include_various_artists = true;
        assert!(names(&artist_chart(&conn, shown, 500).unwrap()).contains(&"Various Artists"));

        let mut search = request("albums");
        search.search_text = "alp".to_string();
        assert_eq!(names(&artist_chart(&conn, search, 500).unwrap()), vec!["Alpha"]);

        let mut page = request("albums");
        page.limit = 1;
        page.offset = 1;
        let second = artist_chart(&conn, page, 500).unwrap();
        assert_eq!(second.rows.len(), 1);
        assert_eq!(second.rows[0].rank, 2);
        assert_eq!(second.total, 3);
    }

    #[test]
    fn tracks_are_credited_to_their_artist_and_albums_to_the_album_artist() {
        let conn = artist_chart_connection();
        // A track on Alpha's album performed by Zulu counts for Zulu, not Alpha.
        conn.execute(
            "UPDATE tracks SET display_artist = 'Zulu' WHERE title = 'A3'",
            [],
        )
        .unwrap();
        let tracks = artist_chart(&conn, request("tracks"), 500).unwrap();
        assert_eq!(row(&tracks, "Alpha").track_count, 2);
        assert_eq!(row(&tracks, "Zulu").track_count, 2);
        assert_eq!(row(&tracks, "Zulu").loved_tracks, 1);
        assert_eq!(row(&tracks, "Alpha").album_count, 2);
        assert_eq!(row(&tracks, "Zulu").album_count, 1);
    }

    #[test]
    fn artist_info_filters_apply_and_unknown_metrics_are_rejected() {
        let conn = artist_chart_connection();
        insert_test_artist_info(&conn, "Alpha", "Person", Some("male"), Some(1950), None, false);
        let mut people = request("albums");
        people.filters.artist_type = "person".to_string();
        assert_eq!(names(&artist_chart(&conn, people, 500).unwrap()), vec!["Alpha"]);

        assert!(artist_chart(&conn, request("nonsense"), 500).is_err());
    }

    #[test]
    fn split_artist_names_handles_all_collaboration_separators() {
        assert_eq!(
            split_artist_names("Brian Tyler & Breton Vivian"),
            vec!["Brian Tyler", "Breton Vivian"]
        );
        assert_eq!(
            split_artist_names("Harold Faltermeyer, Hans Zimmer & Lorne Balfe"),
            vec!["Harold Faltermeyer", "Hans Zimmer", "Lorne Balfe"]
        );
        assert_eq!(
            split_artist_names("Mahito Yokota, Toru Minegishi, Yasuaki Iwata & Koji Kondo"),
            vec!["Mahito Yokota", "Toru Minegishi", "Yasuaki Iwata", "Koji Kondo"]
        );
        assert_eq!(
            split_artist_names("Felix Erskine And Lukas Burton"),
            vec!["Felix Erskine", "Lukas Burton"]
        );
        assert_eq!(
            split_artist_names("Leopold Ross; Nick Chuba"),
            vec!["Leopold Ross", "Nick Chuba"]
        );
        assert_eq!(
            split_artist_names("A, B, and C"),
            vec!["A", "B", "C"]
        );
        assert_eq!(
            split_artist_names("A, B, & C"),
            vec!["A", "B", "C"]
        );
        assert_eq!(split_artist_names("DAVE/ TEMS"), vec!["DAVE", "TEMS"]);
        assert_eq!(
            split_artist_names("Queen + David Bowie"),
            vec!["Queen", "David Bowie"]
        );
        assert_eq!(split_artist_names("AC/DC"), vec!["AC/DC"]);
        assert_eq!(
            split_artist_names("And You Will Know Us by the Trail of Dead"),
            vec!["And You Will Know Us by the Trail of Dead"]
        );
        assert_eq!(
            split_artist_names("Brian Tyler & brian tyler"),
            vec!["Brian Tyler"]
        );
        assert!(split_artist_names("   ").is_empty());
    }

    #[test]
    fn separate_artists_merges_collaborations_into_individual_artists() {
        let conn = seeded_connection();
        insert_test_album(&conn, "bt:1", "Brian Tyler", "Solo", 2015, 2);
        insert_test_album(
            &conn,
            "bt:2",
            "Brian Tyler & Breton Vivian",
            "Collab",
            2020,
            2,
        );
        insert_test_album(
            &conn,
            "hz:1",
            "Harold Faltermeyer, Hans Zimmer & Lorne Balfe",
            "Top Gun",
            2022,
            1,
        );
        insert_test_album(
            &conn,
            "mk:1",
            "Mahito Yokota, Toru Minegishi, Yasuaki Iwata & Koji Kondo",
            "Mario",
            2017,
            1,
        );
        insert_test_album(
            &conn,
            "fl:1",
            "Felix Erskine And Lukas Burton",
            "Score",
            2021,
            1,
        );
        insert_test_album(
            &conn,
            "ln:1",
            "Leopold Ross; Nick Chuba",
            "Shogun",
            2024,
            1,
        );
        insert_test_album(&conn, "dup:1", "Brian Tyler & brian tyler", "Dup", 2019, 1);

        conn.execute_batch(
            "UPDATE albums SET album_score = 80, rating_completeness = 1.0, billboard_rank = 10 WHERE id = 'bt:1';
             UPDATE albums SET album_score = 100, rating_completeness = 0.5 WHERE id = 'bt:2';
             UPDATE albums SET album_score = 60, rating_completeness = 1.0 WHERE id = 'dup:1';",
        )
        .unwrap();
        for (album, artist, title, rating, love) in [
            ("bt:1", "Brian Tyler", "T1", 100, "L"),
            ("bt:2", "Brian Tyler & Breton Vivian", "T2", 100, ""),
            ("ln:1", "Leopold Ross; Nick Chuba", "T3", 80, "L"),
        ] {
            conn.execute(
                "INSERT INTO tracks (
                    import_run_id, album_id, album_unique_id, display_artist,
                    album_artist_display, album, title, canonical_genre, genre_normalized,
                    love, normalized_rating, year, release_year, time_seconds,
                    file_path, filename, row_hash
                ) SELECT 1, id, album_unique_id, ?2, ?2, album, ?3, canonical_genre,
                    genre_normalized, ?4, ?5, year, release_year, 200,
                    'D:\\Music', ?3 || '.mp3', ?3 FROM albums WHERE id = ?1",
                params![album, artist, title, love, rating],
            )
            .unwrap();
        }

        // Default leaves collaborations unsplit.
        let unsplit = artist_chart(&conn, request("albums"), 500).unwrap();
        assert_eq!(row(&unsplit, "Brian Tyler").album_count, 1);
        assert_eq!(row(&unsplit, "Brian Tyler & Breton Vivian").album_count, 1);

        // Separating artists merges solo + collab + duplicate-free credit.
        let mut sep = request("albums");
        sep.separate_artists = true;
        let result = artist_chart(&conn, sep, 500).unwrap();
        let bt = row(&result, "Brian Tyler");
        assert_eq!(bt.album_count, 3);
        assert_eq!(bt.complete_albums, 2);
        assert_eq!(bt.charted_albums, 1);
        assert_eq!(bt.track_count, 2);
        assert_eq!(bt.five_star_tracks, 2);
        assert_eq!(bt.loved_tracks, 1);
        assert_eq!(bt.average_album_score, Some(80.0));

        let bv = row(&result, "Breton Vivian");
        assert_eq!(bv.album_count, 1);
        assert_eq!(bv.track_count, 1);
        assert_eq!(bv.average_album_score, Some(100.0));

        for name in [
            "Harold Faltermeyer",
            "Hans Zimmer",
            "Lorne Balfe",
            "Mahito Yokota",
            "Toru Minegishi",
            "Yasuaki Iwata",
            "Koji Kondo",
            "Felix Erskine",
            "Lukas Burton",
            "Leopold Ross",
            "Nick Chuba",
        ] {
            assert_eq!(row(&result, name).album_count, 1, "{name}");
        }
        assert_eq!(row(&result, "Leopold Ross").loved_tracks, 1);
        assert_eq!(row(&result, "Nick Chuba").loved_tracks, 1);
        assert!(
            !names(&result).contains(&"Brian Tyler & Breton Vivian"),
            "collab entry should be split"
        );

        // score_only_rated_albums excludes bt:2 (50% rated) from Brian Tyler's average.
        let mut rated_only = request("averageAlbumScore");
        rated_only.separate_artists = true;
        rated_only.score_only_rated_albums = true;
        let rated_result = artist_chart(&conn, rated_only, 500).unwrap();
        assert_eq!(row(&rated_result, "Brian Tyler").average_album_score, Some(70.0));
        assert_eq!(row(&rated_result, "Breton Vivian").average_album_score, None);

        // Artist metadata filters evaluate each separated artist individually.
        insert_test_artist_info(&conn, "Brian Tyler", "Person", Some("male"), Some(1972), None, false);
        let mut people = request("albums");
        people.separate_artists = true;
        people.filters.artist_type = "person".to_string();
        let people_result = artist_chart(&conn, people, 500).unwrap();
        assert_eq!(names(&people_result), vec!["Brian Tyler"]);
        assert_eq!(row(&people_result, "Brian Tyler").album_count, 3);

        // years_pick_artists marks split artists active when their collab falls in range.
        let mut career = request("albums");
        career.separate_artists = true;
        career.years_pick_artists = true;
        career.filters.year_from = Some(2020);
        career.filters.year_to = Some(2020);
        let career_result = artist_chart(&conn, career, 500).unwrap();
        assert_eq!(row(&career_result, "Brian Tyler").album_count, 3);
        assert_eq!(row(&career_result, "Breton Vivian").album_count, 1);
        assert!(!names(&career_result).contains(&"Hans Zimmer"));
    }

    #[test]
    fn separate_artists_keeps_known_bands_and_musicbrainz_groups_intact() {
        let conn = seeded_connection();
        insert_test_album(&conn, "ewf:1", "Earth, Wind & Fire", "Raise!", 1981, 2);
        insert_test_album(&conn, "sg:1", "Simon & Garfunkel", "Bridge", 1970, 2);
        insert_test_album(&conn, "fm:1", "Florence + The Machine", "Lungs", 2009, 2);
        insert_test_album(&conn, "mm:1", "Mike + The Mechanics", "Living Years", 1988, 2);
        insert_test_album(&conn, "ewfc:1", "Earth, Wind & Fire; Brian Tyler", "Mashup", 2020, 1);
        insert_test_album(&conn, "bt:1", "Brian Tyler", "Solo", 2015, 1);
        // Custom band only identified as a Group via MusicBrainz metadata.
        insert_test_album(&conn, "mb:1", "North, South & East", "Debut", 2022, 1);
        insert_test_artist_info(&conn, "North, South & East", "Group", None, Some(2020), None, false);
        // Collaboration wrongly linked to a different group name should still split.
        insert_test_album(&conn, "wrong:1", "Alpha & Beta", "Collab", 2023, 1);
        conn.execute(
            "INSERT INTO musicbrainz_artist_infos (
                local_artist_key, display_artist, mbid, artist_type, review_state,
                source, created_at, updated_at
            ) VALUES ('alpha & beta', 'Some Other Group', 'mbid-other', 'Group', 'imported',
                'musicbrainz-live', '2026-01-01', '2026-01-01')",
            [],
        )
        .unwrap();

        let mut sep = request("albums");
        sep.separate_artists = true;
        let result = artist_chart(&conn, sep, 500).unwrap();
        let all_names = names(&result);

        assert_eq!(row(&result, "Earth, Wind & Fire").album_count, 2);
        assert_eq!(row(&result, "Brian Tyler").album_count, 2);
        assert_eq!(row(&result, "Simon & Garfunkel").album_count, 1);
        assert_eq!(row(&result, "Florence + The Machine").album_count, 1);
        assert_eq!(row(&result, "Mike + The Mechanics").album_count, 1);
        assert_eq!(row(&result, "North, South & East").album_count, 1);
        assert!(!all_names.contains(&"Earth"));
        assert!(!all_names.contains(&"Wind"));
        assert!(!all_names.contains(&"Fire"));
        assert!(!all_names.contains(&"Simon"));
        assert!(!all_names.contains(&"Garfunkel"));
        assert!(!all_names.contains(&"Florence"));
        assert!(!all_names.contains(&"Mike"));
        assert!(!all_names.contains(&"The Mechanics"));
        assert!(!all_names.contains(&"North"));

        assert_eq!(row(&result, "Alpha").album_count, 1);
        assert_eq!(row(&result, "Beta").album_count, 1);
        assert!(!all_names.contains(&"Alpha & Beta"));
    }
}
