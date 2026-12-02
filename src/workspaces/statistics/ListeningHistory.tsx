import { useCallback, useEffect, useRef, useState } from "react";
import { Clock3, Headphones, Library, ListMusic } from "lucide-react";
import { Metric } from "../../components/catalog/CatalogValues";
import {
  getListeningList,
  getListeningOverview,
  type ListeningList,
  type ListeningOverview,
  type ListeningRow,
} from "../../backend/listening";
import { formatNumber, formatPercent, formatTrackRating } from "../../app/display";
import "./ListeningHistory.css";

const LISTS: { id: ListeningList; label: string; description: string; periodic: boolean }[] = [
  { id: "topTracks", label: "Most played", description: "Library tracks with the most plays.", periodic: true },
  { id: "topAlbums", label: "Top albums", description: "Albums ranked by plays across their tracks.", periodic: true },
  { id: "topArtists", label: "Top artists", description: "Performing artists ranked by plays, with same-name profiles kept separate.", periodic: true },
  { id: "topGenres", label: "Top genres", description: "Catalog genres ranked by plays across matched tracks.", periodic: true },
  { id: "recent", label: "Recent plays", description: "Every imported play, newest first.", periodic: true },
  { id: "rediscover", label: "Rediscover", description: "5★ tracks you have not played in three years.", periodic: false },
  { id: "neverPlayedFavorites", label: "Unplayed 5★", description: "5★ tracks with no play in your imported history.", periodic: false },
  { id: "leastPlayedAlbums", label: "Least played 4★+", description: "Albums rated 4★ or higher, fewest plays first.", periodic: false },
  { id: "unmatched", label: "Unmatched plays", description: "Plays without a confident library match, including ambiguous same-name artists.", periodic: true },
];

const PERIODS: { days: number | null; label: string }[] = [
  { days: null, label: "All time" },
  { days: 30, label: "Last 30 days" },
  { days: 90, label: "Last 90 days" },
  { days: 365, label: "Last 12 months" },
];

function formatPlayedAt(seconds: number | null | undefined) {
  if (seconds == null) return "Never";
  return new Intl.DateTimeFormat(undefined, { dateStyle: "medium" }).format(new Date(seconds * 1000));
}

function errorText(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

export function ListeningHistory({ onOpenAlbum, onOpenArtist }: { onOpenAlbum: (albumId: string) => void; onOpenArtist?: (artistId: string, artistName: string) => void }) {
  const [overview, setOverview] = useState<ListeningOverview | null>(null);
  const [list, setList] = useState<ListeningList>("topTracks");
  const [periodDays, setPeriodDays] = useState<number | null>(null);
  const [rows, setRows] = useState<ListeningRow[]>([]);
  const [loadingRows, setLoadingRows] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const request = useRef(0);

  const loadOverview = useCallback(async () => {
    try {
      setOverview(await getListeningOverview());
    } catch (loadError) {
      setError(errorText(loadError));
    }
  }, []);

  const loadRows = useCallback(async () => {
    const id = ++request.current;
    const selected = LISTS.find((entry) => entry.id === list);
    setLoadingRows(true);
    try {
      const next = await getListeningList(list, selected?.periodic ? periodDays : null, 100);
      if (id === request.current) setRows(next);
    } catch (loadError) {
      if (id === request.current) setError(errorText(loadError));
    } finally {
      if (id === request.current) setLoadingRows(false);
    }
  }, [list, periodDays]);

  useEffect(() => {
    void loadOverview();
  }, [loadOverview]);
  useEffect(() => {
    void loadRows();
  }, [loadRows]);

  const selected = LISTS.find((entry) => entry.id === list) ?? LISTS[0];
  const matchedShare = overview && overview.totalPlays > 0 ? overview.matchedPlays / overview.totalPlays : null;
  const peakMonth = Math.max(1, ...(overview?.months.map((month) => month.plays) ?? [1]));
  const isAlbumList = list === "topAlbums" || list === "leastPlayedAlbums";
  const isArtistList = list === "topArtists";
  const isGenreList = list === "topGenres";

  return (
    <div className="listening-history">
      <section className="metric-grid" aria-label="Listening summary">
        <Metric label="Plays" value={formatNumber(overview?.totalPlays ?? 0)} tone="teal" icon={Headphones} />
        <Metric
          label="Matched to library"
          value={matchedShare == null ? "–" : formatPercent(matchedShare)}
          tone="amber"
          icon={Library}
        />
        <Metric label="Tracks played" value={formatNumber(overview?.playedTracks ?? 0)} icon={ListMusic} />
        <Metric label="Last 30 days" value={formatNumber(overview?.playsLast30Days ?? 0)} icon={Clock3} />
      </section>

      {error ? <p className="error-message" role="alert">{error}</p> : null}

      {overview && overview.months.length > 0 ? (
        <section className="stats-panel" aria-label="Plays per month">
          <div className="panel-heading compact">
            <div>
              <h2>Plays per month</h2>
              <p>
                {formatNumber(overview.playsLast365Days)} plays in the last 12 months · history since{" "}
                {formatPlayedAt(overview.firstPlayedAt)}
              </p>
            </div>
          </div>
          <ol className="listening-months">
            {overview.months.map((month) => (
              <li key={month.month} title={`${month.month}: ${formatNumber(month.plays)} plays`}>
                <span className="listening-month-bar" style={{ height: `${Math.max(4, (month.plays / peakMonth) * 100)}%` }} />
                <span className="listening-month-label">{month.month.slice(2)}</span>
              </li>
            ))}
          </ol>
        </section>
      ) : null}

      <section className="stats-panel listening-lists" aria-label="Listening insights">
        <div className="listening-list-tabs" role="tablist" aria-label="Listening lists">
          {LISTS.map((entry) => (
            <button key={entry.id} type="button" role="tab" aria-selected={entry.id === list} onClick={() => setList(entry.id)}>
              {entry.label}
            </button>
          ))}
        </div>
        <div className="listening-list-toolbar">
          <p>{selected.description}</p>
          {selected.periodic ? (
            <label>
              <span>Period</span>
              <select
                aria-label="Listening period"
                value={periodDays ?? ""}
                onChange={(event) => setPeriodDays(event.target.value ? Number(event.target.value) : null)}
              >
                {PERIODS.map((period) => (
                  <option key={period.label} value={period.days ?? ""}>
                    {period.label}
                  </option>
                ))}
              </select>
            </label>
          ) : null}
        </div>
        {loadingRows && rows.length === 0 ? <p>Loading…</p> : null}
        {!loadingRows && rows.length === 0 ? (
          <p className="listening-empty">
            {overview?.totalPlays ? "Nothing to show for this list yet." : "Configure a listening source in Settings › Providers and sync to import your plays."}
          </p>
        ) : null}
        {rows.length > 0 ? (
          <table className="listening-table">
            <thead>
              <tr>
                <th scope="col">#</th>
                <th scope="col">{isAlbumList ? "Album" : isArtistList ? "Artist" : isGenreList ? "Genre" : "Title"}</th>
                {isArtistList || isGenreList ? null : <th scope="col">Artist</th>}
                {isAlbumList || isArtistList || isGenreList ? null : <th scope="col">Album</th>}
                {isArtistList || isGenreList ? null : <th scope="col">Rating</th>}
                <th scope="col">{list === "recent" ? "Source" : "Plays"}</th>
                <th scope="col">{list === "recent" ? "Played" : "Last played"}</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row, index) => (
                <tr key={row.key}>
                  <td>{index + 1}</td>
                  <td>{isArtistList ? <ListeningArtist row={row} onOpen={onOpenArtist} /> : row.title}</td>
                  {isArtistList || isGenreList ? null : <td><ListeningArtist row={row} onOpen={onOpenArtist} /></td>}
                  {isAlbumList || isArtistList || isGenreList ? null : (
                    <td>
                      {row.albumId ? (
                        <button type="button" className="listening-link" onClick={() => onOpenAlbum(row.albumId!)}>
                          {row.album}
                        </button>
                      ) : (
                        row.album
                      )}
                    </td>
                  )}
                  {isArtistList || isGenreList ? null : (
                    <td>
                      {isAlbumList && row.albumId ? (
                        <button
                          type="button"
                          className="listening-link"
                          aria-label={`Open ${row.title}`}
                          onClick={() => onOpenAlbum(row.albumId!)}
                        >
                          {row.rating == null ? "Open" : `${formatTrackRating(row.rating)}★`}
                        </button>
                      ) : row.rating == null ? (
                        ""
                      ) : (
                        `${formatTrackRating(row.rating)}★`
                      )}
                    </td>
                  )}
                  <td>{list === "recent" ? row.source : formatNumber(row.plays)}</td>
                  <td>{formatPlayedAt(row.lastPlayedAt)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : null}
      </section>
    </div>
  );
}

function ListeningArtist({ row, onOpen }: { row: ListeningRow; onOpen?: (id: string, name: string) => void }) {
  return <span className="listening-artist">
    {row.artistId && onOpen ? <button type="button" className="listening-link" aria-label={`Open artist ${row.artist}${row.artistDisambiguation ? ` (${row.artistDisambiguation})` : ""}`} onClick={() => onOpen(row.artistId!, row.artist)}>{row.artist}</button> : row.artist}
    {row.artistDisambiguation ? <small>{row.artistDisambiguation}</small> : null}
  </span>;
}
