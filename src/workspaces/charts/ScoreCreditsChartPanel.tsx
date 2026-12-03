import { useEffect, useState, type ReactNode } from "react";
import {
  ArrowDown,
  ArrowUp,
  BookOpen,
  Clapperboard,
  Film,
  RefreshCw,
  Search,
  Tv,
  Users,
  X,
} from "lucide-react";
import {
  getTmdbPersonChart,
  getTmdbScoreAlbums,
  getTmdbScoreSyncStatus,
  startTmdbScoreCredits,
} from "../../backend/tmdb";
import {
  controlActivityJob,
  jobActions,
  listActivityJobs,
  listenToActivityJobs,
  type ActivityJob,
  type JobAction,
} from "../../backend/activity";
import {
  CompletenessRangeCriterion,
  GenreListCriterion,
} from "../../components/catalog/SearchCriteria";
import { isTauriRuntime } from "../../backend/tauriClient";
import { formatNumber } from "../../app/display";
import type {
  TmdbPersonChartRow,
  TmdbScoreAlbumRow,
  TmdbScoreSyncStatus,
} from "../../bindings";

export type ScoreCreditsFilterSeed = {
  personId?: number | null;
  personName?: string | null;
  roleGroup?: string | null;
};

type Props = {
  contentControl: ReactNode;
  catalogRefreshKey: number;
  seed?: ScoreCreditsFilterSeed | null;
  onClearSeed?: () => void;
  onOpenAlbum: (albumId: string) => void;
};

const SCORE_GENRE_OPTIONS = [
  "Action",
  "Animation",
  "Anime",
  "Comedy",
  "Documentary",
  "Drama",
  "Fantasy",
  "Horror",
  "Sci-Fi",
  "Thriller",
  "TV",
  "Western",
];

const ROLE_OPTIONS = [
  { value: "all", label: "All roles" },
  { value: "actor", label: "Actors" },
  { value: "director", label: "Directors" },
  { value: "creator", label: "Creators (TV)" },
  { value: "writer", label: "Writers" },
  { value: "screenplay", label: "Screenplay" },
  { value: "novel", label: "Novel / Book" },
] as const;

const PERSON_SORT_OPTIONS = [
  { value: "albumCount", label: "Score count" },
  { value: "averageAlbumScore", label: "Avg album score" },
  { value: "averageRating", label: "Avg rating" },
  { value: "lovedTracks", label: "Loved tracks" },
  { value: "fiveStarTracks", label: "5★ tracks" },
  { value: "basedOnBookCount", label: "Book adaptations" },
  { value: "name", label: "Name" },
] as const;

const ALBUM_SORT_OPTIONS = [
  { value: "albumScore", label: "Album score" },
  { value: "rating", label: "Rating" },
  { value: "year", label: "Year" },
  { value: "lovedTracks", label: "Loved tracks" },
  { value: "title", label: "Title" },
] as const;

function formatRating(rating: number | null | undefined) {
  if (rating == null) return "";
  return `${(rating / 20).toFixed(1)}★`;
}

export function parseScoreCreditTerms(raw: string): string[] {
  const seen = new Set<string>();
  const terms: string[] = [];
  for (const part of raw.split(/[,;]/)) {
    const trimmed = part.trim();
    const key = trimmed.toLowerCase();
    if (trimmed && !seen.has(key)) {
      seen.add(key);
      terms.push(trimmed);
    }
  }
  return terms;
}

export function removeScoreCreditTerm(raw: string, indexToRemove: number): string {
  const remaining = parseScoreCreditTerms(raw).filter(
    (_, index) => index !== indexToRemove,
  );
  return remaining.join(", ");
}

export function ScoreCreditsChartPanel({
  contentControl,
  catalogRefreshKey,
  seed,
  onClearSeed,
  onOpenAlbum,
}: Props) {
  const desktop = isTauriRuntime();
  const [viewMode, setViewMode] = useState<"people" | "albums">("people");
  const [roleGroup, setRoleGroup] = useState<string>("all");
  const [mediaType, setMediaType] = useState<"all" | "movie" | "tv">("all");
  const [basedOnBookOnly, setBasedOnBookOnly] = useState(false);
  const [deduplicateByTitle, setDeduplicateByTitle] = useState(false);
  const [search, setSearch] = useState("");
  const [composer, setComposer] = useState("");
  const [genres, setGenres] = useState<string[]>([]);
  const [excludedGenres, setExcludedGenres] = useState<string[]>([]);
  const [yearFrom, setYearFrom] = useState("");
  const [yearTo, setYearTo] = useState("");
  const [completenessMin, setCompletenessMin] = useState(0);
  const [completenessMax, setCompletenessMax] = useState(100);
  const [minAlbums, setMinAlbums] = useState("1");
  const [personSortBy, setPersonSortBy] = useState("albumCount");
  const [albumSortBy, setAlbumSortBy] = useState("albumScore");
  const [sortDirection, setSortDirection] = useState<"desc" | "asc">("desc");
  const [drilldownSortBy, setDrilldownSortBy] = useState("albumScore");
  const [drilldownSortDir, setDrilldownSortDir] = useState<"desc" | "asc">("desc");

  const [syncStatus, setSyncStatus] = useState<TmdbScoreSyncStatus | null>(null);
  const [activityJobs, setActivityJobs] = useState<ActivityJob[]>([]);
  const [peopleRows, setPeopleRows] = useState<TmdbPersonChartRow[]>([]);
  const [peopleTotal, setPeopleTotal] = useState(0);
  const [albumRows, setAlbumRows] = useState<TmdbScoreAlbumRow[]>([]);
  const [albumTotal, setAlbumTotal] = useState(0);
  const [selectedPerson, setSelectedPerson] = useState<{
    id: number;
    name: string;
  } | null>(null);
  const [personAlbums, setPersonAlbums] = useState<TmdbScoreAlbumRow[]>([]);
  const [loading, setLoading] = useState(false);
  const [personAlbumsLoading, setPersonAlbumsLoading] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const [syncMessage, setSyncMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [reloadTick, setReloadTick] = useState(0);

  // Apply external navigation seed (e.g. clicking Sylvester Stallone on an album)
  useEffect(() => {
    if (!seed) return;
    if (seed.personId && seed.personName) {
      setSelectedPerson({ id: seed.personId, name: seed.personName });
      setSearch(seed.personName);
      setViewMode("people");
    } else if (seed.personName) {
      setSearch(seed.personName);
      setViewMode("people");
    }
    if (seed.roleGroup) {
      setRoleGroup(seed.roleGroup);
    }
    onClearSeed?.();
  }, [seed, onClearSeed]);

  useEffect(() => {
    if (!desktop) return;
    let cancelled = false;
    void getTmdbScoreSyncStatus()
      .then((status) => {
        if (!cancelled) setSyncStatus(status);
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [desktop, catalogRefreshKey, reloadTick]);

  const parsedYearFrom = yearFrom.trim() ? Number(yearFrom.trim()) : null;
  const parsedYearTo = yearTo.trim() ? Number(yearTo.trim()) : null;
  const parsedMinAlbums = minAlbums.trim() ? Number(minAlbums.trim()) : 1;
  const searchTerms = parseScoreCreditTerms(search);

  // Query People leaderboard or Matched Scores list
  useEffect(() => {
    if (!desktop) return;
    let cancelled = false;
    const timer = window.setTimeout(() => {
      setLoading(true);
      setError(null);
      if (viewMode === "people") {
        void getTmdbPersonChart({
          roleGroup,
          mediaType: mediaType === "all" ? null : mediaType,
          basedOnBookOnly,
          deduplicateByTitle,
          search: search.trim() || null,
          composer: composer.trim() || null,
          genre: null,
          genres: genres.length > 0 ? genres : null,
          excludedGenres: excludedGenres.length > 0 ? excludedGenres : null,
          yearFrom: Number.isFinite(parsedYearFrom) ? parsedYearFrom : null,
          yearTo: Number.isFinite(parsedYearTo) ? parsedYearTo : null,
          completenessMin: completenessMin > 0 ? completenessMin : null,
          completenessMax: completenessMax < 100 ? completenessMax : null,
          minAlbums: Number.isFinite(parsedMinAlbums) ? parsedMinAlbums : 1,
          sortBy: personSortBy,
          sortDirection,
          limit: 150,
        })
          .then((res) => {
            if (!cancelled) {
              setPeopleRows(res.rows);
              setPeopleTotal(res.totalCount);
            }
          })
          .catch((err) => {
            if (!cancelled) {
              setError(err instanceof Error ? err.message : String(err));
            }
          })
          .finally(() => {
            if (!cancelled) setLoading(false);
          });
      } else {
        void getTmdbScoreAlbums({
          tmdbPersonId: null,
          personName: null,
          roleGroup,
          mediaType: mediaType === "all" ? null : mediaType,
          basedOnBookOnly,
          deduplicateByTitle,
          search: search.trim() || null,
          composer: composer.trim() || null,
          genre: null,
          genres: genres.length > 0 ? genres : null,
          excludedGenres: excludedGenres.length > 0 ? excludedGenres : null,
          yearFrom: Number.isFinite(parsedYearFrom) ? parsedYearFrom : null,
          yearTo: Number.isFinite(parsedYearTo) ? parsedYearTo : null,
          completenessMin: completenessMin > 0 ? completenessMin : null,
          completenessMax: completenessMax < 100 ? completenessMax : null,
          sortBy: albumSortBy,
          sortDirection,
          limit: 250,
        })
          .then((res) => {
            if (!cancelled) {
              setAlbumRows(res.rows);
              setAlbumTotal(res.totalCount);
            }
          })
          .catch((err) => {
            if (!cancelled) {
              setError(err instanceof Error ? err.message : String(err));
            }
          })
          .finally(() => {
            if (!cancelled) setLoading(false);
          });
      }
    }, 150);

    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [
    desktop,
    viewMode,
    roleGroup,
    mediaType,
    basedOnBookOnly,
    deduplicateByTitle,
    search,
    composer,
    genres,
    excludedGenres,
    parsedYearFrom,
    parsedYearTo,
    completenessMin,
    completenessMax,
    parsedMinAlbums,
    personSortBy,
    albumSortBy,
    sortDirection,
    catalogRefreshKey,
    reloadTick,
  ]);

  // Query selected person's scores
  useEffect(() => {
    if (!desktop || !selectedPerson) {
      setPersonAlbums([]);
      return;
    }
    let cancelled = false;
    setPersonAlbumsLoading(true);
    void getTmdbScoreAlbums({
      tmdbPersonId: selectedPerson.id,
      personName: null,
      roleGroup,
      mediaType: mediaType === "all" ? null : mediaType,
      basedOnBookOnly,
      deduplicateByTitle,
      search: null,
      composer: composer.trim() || null,
      genre: null,
      genres: genres.length > 0 ? genres : null,
      excludedGenres: excludedGenres.length > 0 ? excludedGenres : null,
      yearFrom: Number.isFinite(parsedYearFrom) ? parsedYearFrom : null,
      yearTo: Number.isFinite(parsedYearTo) ? parsedYearTo : null,
      completenessMin: completenessMin > 0 ? completenessMin : null,
      completenessMax: completenessMax < 100 ? completenessMax : null,
      sortBy: drilldownSortBy,
      sortDirection: drilldownSortDir,
      limit: 200,
    })
      .then((res) => {
        if (!cancelled) setPersonAlbums(res.rows);
      })
      .catch(() => {
        if (!cancelled) setPersonAlbums([]);
      })
      .finally(() => {
        if (!cancelled) setPersonAlbumsLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [
    desktop,
    selectedPerson,
    roleGroup,
    mediaType,
    basedOnBookOnly,
    deduplicateByTitle,
    composer,
    genres,
    excludedGenres,
    parsedYearFrom,
    parsedYearTo,
    completenessMin,
    completenessMax,
    drilldownSortBy,
    drilldownSortDir,
    reloadTick,
  ]);

  useEffect(() => {
    if (!desktop) return;
    let disposed = false;
    let release: (() => void) | undefined;
    let previousState = "";
    let lastRefresh = Date.now();
    let revision = 0;

    void listenToActivityJobs((next) => {
      if (disposed) return;
      revision += 1;
      setActivityJobs(next);
      const job = next.find((item) => item.kind === "tmdbScoreCredits");
      const state = job?.state ?? "";
      const changed = state !== previousState;
      previousState = state;
      if (
        job &&
        (changed ||
          (job.state === "running" && Date.now() - lastRefresh > 5000))
      ) {
        lastRefresh = Date.now();
        setReloadTick((t) => t + 1);
      }
    })
      .then(async (stop) => {
        if (disposed) {
          stop();
          return;
        }
        release = stop;
        const seen = revision;
        const initial = await listActivityJobs();
        if (!disposed && revision === seen) setActivityJobs(initial);
      })
      .catch(() => undefined);

    return () => {
      disposed = true;
      release?.();
    };
  }, [desktop]);

  const activeSyncJob =
    activityJobs.find(
      (job) =>
        job.kind === "tmdbScoreCredits" &&
        ["queued", "running", "pausing", "paused", "cancelling"].includes(
          job.state,
        ),
    ) ?? null;
  const activeSyncActions = activeSyncJob ? jobActions(activeSyncJob) : [];

  async function handleSync(limit: number) {
    setSyncing(true);
    setError(null);
    setSyncMessage(null);
    try {
      await startTmdbScoreCredits(limit, false);
      setActivityJobs(await listActivityJobs());
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setSyncing(false);
    }
  }

  async function handleSyncControl(action: JobAction) {
    if (!activeSyncJob) return;
    setSyncing(true);
    setError(null);
    try {
      setActivityJobs(await controlActivityJob(activeSyncJob.id, action));
      setReloadTick((t) => t + 1);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setSyncing(false);
    }
  }

  return (
    <div className="score-credits-chart-workspace">
      <section className="query-panel chart-builder score-credits-builder">
        <div className="search-row">
          <div className="search-input">
            <Search size={18} />
            <input
              type="text"
              aria-label={
                viewMode === "people"
                  ? "Search or compare actors, directors, creators, or writers"
                  : "Search score titles, composers, or people"
              }
              placeholder={
                viewMode === "people"
                  ? "Find or compare people (comma-separated, e.g. Sylvester Stallone, Arnold Schwarzenegger)..."
                  : "Search matched scores, composers, or people (comma-separated)..."
              }
              value={search}
              onChange={(e) => setSearch(e.target.value)}
            />
            {search ? (
              <button
                type="button"
                className="icon-button compact"
                aria-label="Clear search"
                onClick={() => setSearch("")}
              >
                <X size={14} />
              </button>
            ) : null}
          </div>
          {contentControl}
        </div>

        {searchTerms.length > 1 ? (
          <div
            className="score-credits-compare-bar"
            role="group"
            aria-label="Compared search terms"
          >
            <span className="score-credits-compare-label">
              Comparing ({searchTerms.length}):
            </span>
            {searchTerms.map((term, index) => (
              <span key={term.toLowerCase()} className="score-compare-chip">
                <span>{term}</span>
                <button
                  type="button"
                  aria-label={`Remove ${term}`}
                  onClick={() => setSearch(removeScoreCreditTerm(search, index))}
                >
                  <X size={12} />
                </button>
              </span>
            ))}
          </div>
        ) : null}

        <div className="score-credits-toolbar">
          <div className="segmented-control" role="tablist" aria-label="Score credits view">
            <button
              type="button"
              role="tab"
              aria-selected={viewMode === "people"}
              className={viewMode === "people" ? "active" : ""}
              onClick={() => setViewMode("people")}
            >
              <Users size={15} />
              <span>People Charts ({formatNumber(peopleTotal)})</span>
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={viewMode === "albums"}
              className={viewMode === "albums" ? "active" : ""}
              onClick={() => setViewMode("albums")}
            >
              <Clapperboard size={15} />
              <span>
                Matched Scores (
                {formatNumber(
                  viewMode === "albums"
                    ? albumTotal
                    : (syncStatus?.matchedAlbums ?? albumTotal),
                )}
                )
              </span>
            </button>
          </div>

          <div className="score-credits-role-pills" role="group" aria-label="Role filter">
            {ROLE_OPTIONS.map((opt) => (
              <button
                key={opt.value}
                type="button"
                className={`score-role-pill${roleGroup === opt.value ? " active" : ""}`}
                onClick={() => setRoleGroup(opt.value)}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>

        <div className="score-credits-genre-row">
          <GenreListCriterion
            label="Genres"
            values={genres}
            onChange={setGenres}
            genreOptions={SCORE_GENRE_OPTIONS}
            placeholder="Action, Sci-Fi, TV"
          />
          <GenreListCriterion
            label="Exclude genres"
            values={excludedGenres}
            onChange={setExcludedGenres}
            genreOptions={SCORE_GENRE_OPTIONS}
            placeholder="Horror, Documentary"
          />
          <CompletenessRangeCriterion
            minValue={completenessMin}
            maxValue={completenessMax}
            className="chart-slider"
            onChange={(range) => {
              setCompletenessMin(range.min);
              setCompletenessMax(range.max);
            }}
          />
        </div>

        <div className="score-credits-filters">
          <label className="criterion">
            <span>Media</span>
            <select
              aria-label="Media type filter"
              value={mediaType}
              onChange={(e) =>
                setMediaType(e.target.value as "all" | "movie" | "tv")
              }
            >
              <option value="all">Movies &amp; TV</option>
              <option value="movie">Movies only</option>
              <option value="tv">TV series only</option>
            </select>
          </label>

          <label className="criterion">
            <span>Composer</span>
            <input
              type="text"
              placeholder="e.g. Jerry Goldsmith, John Williams"
              value={composer}
              onChange={(e) => setComposer(e.target.value)}
            />
          </label>

          <label className="criterion">
            <span>Year from</span>
            <input
              type="number"
              placeholder="1970"
              value={yearFrom}
              onChange={(e) => setYearFrom(e.target.value)}
            />
          </label>

          <label className="criterion">
            <span>Year to</span>
            <input
              type="number"
              placeholder="2026"
              value={yearTo}
              onChange={(e) => setYearTo(e.target.value)}
            />
          </label>

          {viewMode === "people" ? (
            <label className="criterion">
              <span>Min scores</span>
              <input
                type="number"
                min={1}
                value={minAlbums}
                onChange={(e) => setMinAlbums(e.target.value)}
              />
            </label>
          ) : null}

          <label className="criterion">
            <span>Sort by</span>
            <select
              aria-label="Sort score credits by"
              value={viewMode === "people" ? personSortBy : albumSortBy}
              onChange={(e) =>
                viewMode === "people"
                  ? setPersonSortBy(e.target.value)
                  : setAlbumSortBy(e.target.value)
              }
            >
              {(viewMode === "people"
                ? PERSON_SORT_OPTIONS
                : ALBUM_SORT_OPTIONS
              ).map((opt) => (
                <option key={opt.value} value={opt.value}>
                  {opt.label}
                </option>
              ))}
            </select>
          </label>

          <button
            type="button"
            className="secondary-button compact score-sort-dir-btn"
            onClick={() =>
              setSortDirection((dir) => (dir === "desc" ? "asc" : "desc"))
            }
          >
            {sortDirection === "desc" ? (
              <>
                <ArrowDown size={14} /> Desc
              </>
            ) : (
              <>
                <ArrowUp size={14} /> Asc
              </>
            )}
          </button>

          <button
            type="button"
            className={`score-book-toggle${basedOnBookOnly ? " active" : ""}`}
            aria-pressed={basedOnBookOnly}
            onClick={() => setBasedOnBookOnly((v) => !v)}
          >
            <BookOpen size={15} />
            <span>Based on a book</span>
          </button>

          <label
            className={`score-dedupe-checkbox${deduplicateByTitle ? " active" : ""}`}
            title="Count each movie or TV series once (collapses multiple seasons, episode albums, and expanded editions into the highest-scoring album)"
          >
            <input
              type="checkbox"
              checked={deduplicateByTitle}
              onChange={(e) => setDeduplicateByTitle(e.target.checked)}
            />
            <span>One credit per movie/TV show</span>
          </label>

          {genres.length > 0 ||
          excludedGenres.length > 0 ||
          yearFrom !== "" ||
          yearTo !== "" ||
          composer !== "" ||
          mediaType !== "all" ||
          basedOnBookOnly ||
          deduplicateByTitle ||
          completenessMin > 0 ||
          completenessMax < 100 ||
          minAlbums !== "1" ? (
            <button
              type="button"
              className="ghost-button compact score-sort-dir-btn"
              onClick={() => {
                setGenres([]);
                setExcludedGenres([]);
                setYearFrom("");
                setYearTo("");
                setComposer("");
                setMediaType("all");
                setBasedOnBookOnly(false);
                setDeduplicateByTitle(false);
                setCompletenessMin(0);
                setCompletenessMax(100);
                setMinAlbums("1");
              }}
            >
              <X size={14} />
              <span>Reset filters</span>
            </button>
          ) : null}
        </div>

        {syncStatus ? (
          <div className="score-credits-sync-bar">
            <span>
              TMDB coverage:{" "}
              <strong>
                {formatNumber(syncStatus.matchedAlbums)} /{" "}
                {formatNumber(syncStatus.eligibleAlbums)}
              </strong>{" "}
              movie &amp; TV scores ({formatNumber(syncStatus.movieMatches)}{" "}
              movies, {formatNumber(syncStatus.tvMatches)} TV,{" "}
              {formatNumber(syncStatus.basedOnBookMatches)} based on a book) ·{" "}
              {formatNumber(syncStatus.pendingAlbums)} pending
            </span>
            <div className="score-credits-sync-actions">
              {activeSyncJob ? (
                <>
                  {activeSyncActions.includes("pause") ? (
                    <button
                      type="button"
                      className="secondary-button compact"
                      disabled={syncing}
                      onClick={() => void handleSyncControl("pause")}
                    >
                      Pause
                    </button>
                  ) : null}
                  {activeSyncActions.includes("resume") ? (
                    <button
                      type="button"
                      className="primary-button compact"
                      disabled={syncing}
                      onClick={() => void handleSyncControl("resume")}
                    >
                      Continue
                    </button>
                  ) : null}
                  {activeSyncActions.includes("cancel") ? (
                    <button
                      type="button"
                      className="secondary-button compact"
                      disabled={syncing}
                      onClick={() => void handleSyncControl("cancel")}
                    >
                      Cancel
                    </button>
                  ) : null}
                </>
              ) : syncStatus.pendingAlbums > 0 ? (
                <>
                  <button
                    type="button"
                    className="secondary-button compact"
                    disabled={!desktop || syncing}
                    onClick={() => void handleSync(50)}
                  >
                    <RefreshCw size={14} />
                    <span>Sync 50 scores</span>
                  </button>
                  <button
                    type="button"
                    className="primary-button compact"
                    disabled={!desktop || syncing}
                    onClick={() => void handleSync(0)}
                  >
                    <Clapperboard size={14} />
                    <span>
                      {`Sync all (${formatNumber(syncStatus.pendingAlbums)})`}
                    </span>
                  </button>
                </>
              ) : null}
            </div>
          </div>
        ) : null}

        {activeSyncJob ? (
          <div className="track-singles-current" aria-label="TMDB score sync progress">
            <span>
              <strong>
                {formatNumber(activeSyncJob.completed)} /{" "}
                {formatNumber(activeSyncJob.total)}
              </strong>{" "}
              scores checked
              {activeSyncJob.etaSeconds && activeSyncJob.etaSeconds > 0
                ? activeSyncJob.etaSeconds < 60
                  ? " · under a minute left"
                  : activeSyncJob.etaSeconds < 3600
                    ? ` · about ${Math.round(activeSyncJob.etaSeconds / 60)} min left`
                    : ` · about ${Math.floor(activeSyncJob.etaSeconds / 3600)} h ${Math.round((activeSyncJob.etaSeconds % 3600) / 60)} min left`
                : ""}
            </span>
            {activeSyncJob.total > 0 ? (
              <progress
                aria-label="TMDB score sync progress"
                max={activeSyncJob.total}
                value={activeSyncJob.completed}
              />
            ) : null}
            {activeSyncJob.message ? <p>{activeSyncJob.message}</p> : null}
          </div>
        ) : null}

        {syncMessage ? (
          <p role="status" className="success-message">
            {syncMessage}
          </p>
        ) : null}
        {error ? (
          <p role="alert" className="error-message">
            {error}
          </p>
        ) : null}
      </section>

      {viewMode === "people" ? (
        <div className="score-credits-split">
          <section className="results-panel score-credits-table-panel">
            {loading && peopleRows.length === 0 ? (
              <p className="empty-state">Loading score credit charts...</p>
            ) : peopleRows.length === 0 ? (
              <p className="empty-state">
                {(syncStatus?.matchedAlbums ?? 0) === 0
                  ? "No scores matched with TMDB yet. Click Sync scores above (or configure TMDB in Settings > Providers) to build director, creator, writer, and actor charts."
                  : "No people match the current filters."}
              </p>
            ) : (
              <div className="score-credits-table" role="table" aria-label="Score credits leaderboard">
                <div className="score-credits-row head" role="row">
                  <span role="columnheader">#</span>
                  <span role="columnheader">Person</span>
                  <span role="columnheader">Roles</span>
                  <span role="columnheader">Scores</span>
                  <span role="columnheader">Book</span>
                  <span role="columnheader">Avg Score</span>
                  <span role="columnheader">Avg Rating</span>
                  <span role="columnheader">Loved</span>
                  <span role="columnheader">Top Composers</span>
                </div>
                {peopleRows.map((row, index) => {
                  const isSelected = selectedPerson?.id === row.tmdbPersonId;
                  return (
                    <div
                      key={row.tmdbPersonId}
                      role="row"
                      tabIndex={0}
                      className={`score-credits-row selectable${isSelected ? " selected" : ""}`}
                      onClick={() =>
                        setSelectedPerson({
                          id: row.tmdbPersonId,
                          name: row.personName,
                        })
                      }
                      onKeyDown={(e) => {
                        if (e.key === "Enter" || e.key === " ") {
                          e.preventDefault();
                          setSelectedPerson({
                            id: row.tmdbPersonId,
                            name: row.personName,
                          });
                        }
                      }}
                    >
                      <span role="cell">{index + 1}</span>
                      <span role="cell" className="score-person-cell">
                        <strong>{row.personName}</strong>
                        {row.sampleTitles.length > 0 ? (
                          <small>{row.sampleTitles.join(" · ")}</small>
                        ) : null}
                      </span>
                      <span role="cell" className="score-roles-cell">
                        {row.roles.join(", ")}
                      </span>
                      <span role="cell">
                        <strong>{formatNumber(row.albumCount)}</strong>
                        {row.tvCount > 0 ? (
                          <small className="score-sub-count">
                            {" "}
                            ({row.movieCount}M/{row.tvCount}TV)
                          </small>
                        ) : null}
                      </span>
                      <span role="cell">
                        {row.basedOnBookCount > 0 ? (
                          <span className="score-book-pill">
                            {row.basedOnBookCount}
                          </span>
                        ) : (
                          "—"
                        )}
                      </span>
                      <span role="cell">
                        {row.averageAlbumScore == null
                          ? "—"
                          : row.averageAlbumScore.toFixed(2)}
                      </span>
                      <span role="cell">
                        {formatRating(row.averageRating) || "—"}
                      </span>
                      <span role="cell">{formatNumber(row.lovedTracks)}</span>
                      <span role="cell" className="score-composers-cell">
                        {row.topComposers.join(", ")}
                      </span>
                    </div>
                  );
                })}
              </div>
            )}
          </section>

          {selectedPerson ? (
            <section
              className="results-panel score-person-drilldown"
              aria-label={`Scores featuring ${selectedPerson.name}`}
            >
              <header className="score-drilldown-header">
                <div>
                  <h3>{selectedPerson.name}</h3>
                  <p>
                    {personAlbumsLoading
                      ? "Loading scores..."
                      : `${formatNumber(personAlbums.length)} matching score${personAlbums.length === 1 ? "" : "s"}`}
                  </p>
                </div>
                <div className="score-drilldown-controls">
                  <select
                    aria-label="Sort person scores by"
                    value={drilldownSortBy}
                    onChange={(e) => setDrilldownSortBy(e.target.value)}
                  >
                    {ALBUM_SORT_OPTIONS.map((opt) => (
                      <option key={opt.value} value={opt.value}>
                        {opt.label}
                      </option>
                    ))}
                  </select>
                  <button
                    type="button"
                    className="secondary-button compact"
                    aria-label="Toggle person scores sort direction"
                    onClick={() =>
                      setDrilldownSortDir((dir) =>
                        dir === "desc" ? "asc" : "desc",
                      )
                    }
                  >
                    {drilldownSortDir === "desc" ? (
                      <>
                        <ArrowDown size={13} /> Desc
                      </>
                    ) : (
                      <>
                        <ArrowUp size={13} /> Asc
                      </>
                    )}
                  </button>
                  <button
                    type="button"
                    className="ghost-button compact"
                    onClick={() => setSelectedPerson(null)}
                  >
                    <X size={14} />
                    <span>Close</span>
                  </button>
                </div>
              </header>

              <div className="score-drilldown-list">
                {personAlbums.map((item) => (
                  <button
                    key={item.albumId}
                    type="button"
                    className="score-drilldown-card"
                    onClick={() => onOpenAlbum(item.albumId)}
                  >
                    <div className="score-drilldown-card-main">
                      <div className="score-drilldown-card-title">
                        <span className="score-media-badge">
                          {item.mediaType === "tv" ? (
                            <Tv size={11} />
                          ) : (
                            <Film size={11} />
                          )}
                          {item.mediaType === "tv" ? "TV" : "Movie"}
                        </span>
                        <strong>{item.album}</strong>
                        {item.releaseYear ?? item.year ? (
                          <span className="score-year-tag">
                            ({item.releaseYear ?? item.year})
                          </span>
                        ) : null}
                        {item.basedOnBook ? (
                          <span className="score-book-badge">
                            <BookOpen size={11} />
                            Book
                          </span>
                        ) : null}
                      </div>
                      <div className="score-drilldown-card-meta">
                        <span>{item.albumArtistDisplay ?? "Unknown composer"}</span>
                        {item.matchedPersonRoles.length > 0 ? (
                          <span>· {item.matchedPersonRoles.join(", ")}</span>
                        ) : null}
                        {item.directors.length > 0 ? (
                          <span>· Dir: {item.directors.slice(0, 2).join(", ")}</span>
                        ) : item.creators.length > 0 ? (
                          <span>· Created by: {item.creators.slice(0, 2).join(", ")}</span>
                        ) : null}
                      </div>
                    </div>
                    <div className="score-drilldown-card-stats">
                      {item.albumScore != null ? (
                        <strong>{item.albumScore.toFixed(2)}</strong>
                      ) : null}
                      <small>
                        {[
                          item.effectiveAlbumRating != null
                            ? formatRating(item.effectiveAlbumRating)
                            : null,
                          item.lovedTracks > 0
                            ? `♥ ${formatNumber(item.lovedTracks)}`
                            : null,
                        ]
                          .filter(Boolean)
                          .join(" · ")}
                      </small>
                    </div>
                  </button>
                ))}
              </div>
            </section>
          ) : null}
        </div>
      ) : (
        <section className="results-panel score-credits-table-panel">
          {loading && albumRows.length === 0 ? (
            <p className="empty-state">Loading matched scores...</p>
          ) : albumRows.length === 0 ? (
            <p className="empty-state">
              No matched scores found for the current filters.
            </p>
          ) : (
            <div className="score-credits-table albums-mode" role="table" aria-label="Matched movie and TV scores">
              <div className="score-credits-row head" role="row">
                <span role="columnheader">#</span>
                <span role="columnheader">Score / Title</span>
                <span role="columnheader">Composer</span>
                <span role="columnheader">Type</span>
                <span role="columnheader">Year</span>
                <span role="columnheader">Director / Creator</span>
                <span role="columnheader">Book / Novel</span>
                <span role="columnheader">Score</span>
                <span role="columnheader">Rating</span>
              </div>
              {albumRows.map((row, index) => (
                <div
                  key={row.albumId}
                  role="row"
                  tabIndex={0}
                  className="score-credits-row selectable"
                  onClick={() => onOpenAlbum(row.albumId)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      onOpenAlbum(row.albumId);
                    }
                  }}
                >
                  <span role="cell">{index + 1}</span>
                  <span role="cell" className="score-person-cell">
                    <strong>{row.album}</strong>
                    {row.tmdbTitle && row.tmdbTitle !== row.album ? (
                      <small>TMDB: {row.tmdbTitle}</small>
                    ) : null}
                  </span>
                  <span role="cell">{row.albumArtistDisplay ?? ""}</span>
                  <span role="cell">
                    <span className="score-media-badge">
                      {row.mediaType === "tv" ? "TV" : "Movie"}
                    </span>
                  </span>
                  <span role="cell">{row.releaseYear ?? row.year ?? ""}</span>
                  <span role="cell">
                    {row.directors.length > 0
                      ? row.directors.slice(0, 2).join(", ")
                      : row.creators.slice(0, 2).join(", ")}
                  </span>
                  <span role="cell">
                    {row.basedOnBook ? (
                      <span className="score-book-badge">
                        <BookOpen size={11} />
                        {row.novelAuthors.length > 0
                          ? row.novelAuthors[0]
                          : "Based on a book"}
                      </span>
                    ) : (
                      "—"
                    )}
                  </span>
                  <span role="cell">
                    {row.albumScore == null ? "—" : row.albumScore.toFixed(2)}
                  </span>
                  <span role="cell">
                    {formatRating(row.effectiveAlbumRating) || "—"}
                  </span>
                </div>
              ))}
            </div>
          )}
        </section>
      )}
    </div>
  );
}
