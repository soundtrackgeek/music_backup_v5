import { useEffect, useState } from "react";
import {
  BookOpen,
  CheckCircle2,
  Clapperboard,
  Film,
  RefreshCw,
  Search,
  Tv,
  X,
} from "lucide-react";
import {
  clearAlbumTmdbMatch,
  fetchAlbumTmdbCredits,
  getAlbumTmdbCredits,
  searchTmdbTitles,
  setAlbumTmdbMatch,
} from "../backend/tmdb";
import { isTauriRuntime } from "../backend/tauriClient";
import type {
  AlbumTmdbCreditsResponse,
  TmdbCreditPerson,
  TmdbSearchCandidate,
} from "../bindings";

type Props = {
  albumId: string;
  onOpenPerson?: (personId: number, personName: string, roleGroup?: string) => void;
};

function CreditChipList({
  label,
  people,
  showJob = false,
  showCharacter = false,
  onOpenPerson,
}: {
  label: string;
  people: TmdbCreditPerson[];
  showJob?: boolean;
  showCharacter?: boolean;
  onOpenPerson?: (personId: number, personName: string, roleGroup?: string) => void;
}) {
  if (people.length === 0) return null;
  return (
    <div className="score-credits-group">
      <span className="score-credits-group-label">{label}</span>
      <div className="score-credits-chips">
        {people.map((person) => {
          const subtitle = showJob
            ? person.job
            : showCharacter && person.characterName
              ? person.characterName
              : null;
          return (
            <button
              key={`${person.roleGroup}:${person.tmdbPersonId}:${person.job}`}
              type="button"
              className="score-credit-chip"
              title={
                subtitle
                  ? `${person.personName} — ${subtitle}`
                  : person.personName
              }
              onClick={() =>
                onOpenPerson?.(
                  person.tmdbPersonId,
                  person.personName,
                  person.roleGroup,
                )
              }
            >
              <span>{person.personName}</span>
              {subtitle ? <small>{subtitle}</small> : null}
            </button>
          );
        })}
      </div>
    </div>
  );
}

export function ScoreCreditsPanel({ albumId, onOpenPerson }: Props) {
  const desktop = isTauriRuntime();
  const [data, setData] = useState<AlbumTmdbCreditsResponse | null>(null);
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [pickerOpen, setPickerOpen] = useState(false);
  const [searchQuery, setSearchQuery] = useState("");
  const [searchMediaType, setSearchMediaType] = useState<"all" | "movie" | "tv">("all");
  const [candidates, setCandidates] = useState<TmdbSearchCandidate[]>([]);
  const [searching, setSearching] = useState(false);

  useEffect(() => {
    if (!desktop || !albumId) return;
    let cancelled = false;
    setLoading(true);
    setError(null);
    setPickerOpen(false);
    setCandidates([]);
    void getAlbumTmdbCredits(albumId)
      .then((response) => {
        if (!cancelled) {
          setData(response);
          setSearchQuery(response.albumTitle ?? "");
        }
      })
      .catch((err) => {
        if (!cancelled) setError(err instanceof Error ? err.message : String(err));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [albumId, desktop]);

  if (!desktop) return null;
  if (loading && !data) return null;
  if (data && !data.eligibleScore && !data.matchInfo) return null;

  async function handleFetch(forceRefresh: boolean) {
    setBusy(true);
    setError(null);
    try {
      const next = await fetchAlbumTmdbCredits(albumId, forceRefresh);
      setData(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function handleSearch() {
    if (!searchQuery.trim()) return;
    setSearching(true);
    setError(null);
    try {
      const results = await searchTmdbTitles(
        searchQuery.trim(),
        searchMediaType === "all" ? null : searchMediaType,
        null,
      );
      setCandidates(results);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setSearching(false);
    }
  }

  async function handlePick(candidate: TmdbSearchCandidate) {
    setBusy(true);
    setError(null);
    try {
      const mediaType = candidate.mediaType === "tv" ? "tv" : "movie";
      const next = await setAlbumTmdbMatch(albumId, mediaType, candidate.tmdbId);
      setData(next);
      setPickerOpen(false);
      setCandidates([]);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function handleClear(ignore: boolean) {
    setBusy(true);
    setError(null);
    try {
      const next = await clearAlbumTmdbMatch(albumId, ignore);
      setData(next);
      setPickerOpen(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  const match = data?.matchInfo;
  const isMatched = match?.status === "matched";

  return (
    <section className="detail-card score-credits-panel" aria-label="Film and TV score credits">
      <div className="score-credits-header">
        <div className="score-credits-title">
          <Clapperboard size={16} />
          <h3>Film &amp; TV Credits</h3>
        </div>
        <div className="score-credits-actions">
          <button
            type="button"
            className="ghost-button compact"
            disabled={busy}
            title="Fetch or refresh from TMDB"
            onClick={() => void handleFetch(true)}
          >
            <RefreshCw size={14} />
            <span>{isMatched ? "Refresh" : "Match TMDB"}</span>
          </button>
          <button
            type="button"
            className="ghost-button compact"
            disabled={busy}
            onClick={() => setPickerOpen((open) => !open)}
          >
            <Search size={14} />
            <span>{pickerOpen ? "Close" : "Change"}</span>
          </button>
        </div>
      </div>

      {error ? <p className="error-message">{error}</p> : null}

      {isMatched && match ? (
        <div className="score-credits-body">
          <div className="score-credits-match-meta">
            <span className="score-media-badge">
              {match.mediaType === "tv" ? <Tv size={12} /> : <Film size={12} />}
              {match.mediaType === "tv" ? "TV Series" : "Movie"}
            </span>
            <strong>
              {match.tmdbTitle}
              {match.releaseYear ? ` (${match.releaseYear})` : ""}
            </strong>
            {match.basedOnBook ? (
              <span className="score-book-badge" title="Adapted from a novel or book">
                <BookOpen size={12} />
                Based on a book
              </span>
            ) : null}
            {match.composerMatched ? (
              <span
                className="score-verified-badge"
                title="Album artist matches TMDB composer credit"
              >
                <CheckCircle2 size={12} />
                Composer verified
              </span>
            ) : null}
          </div>

          <CreditChipList
            label="Directors"
            people={data.directors}
            onOpenPerson={onOpenPerson}
          />
          <CreditChipList
            label="Creators"
            people={data.creators}
            onOpenPerson={onOpenPerson}
          />
          <CreditChipList
            label="Writers"
            people={data.writers}
            showJob
            onOpenPerson={onOpenPerson}
          />
          <CreditChipList
            label="Top Billed Cast"
            people={data.actors}
            showCharacter
            onOpenPerson={onOpenPerson}
          />
        </div>
      ) : (
        <p className="score-credits-empty">
          {match?.status === "unmatched"
            ? "No automatic TMDB match found. Click Change to search manually."
            : match?.status === "ignored"
              ? "Marked as not a movie or TV score."
              : "Not yet matched with TMDB. Click Match TMDB to fetch director, writer, and cast credits."}
        </p>
      )}

      {pickerOpen ? (
        <div className="score-credits-picker">
          <div className="score-credits-picker-row">
            <input
              type="text"
              value={searchQuery}
              placeholder="Search TMDB movie or TV title..."
              onChange={(e) => setSearchQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  void handleSearch();
                }
              }}
            />
            <select
              aria-label="TMDB media type"
              value={searchMediaType}
              onChange={(e) =>
                setSearchMediaType(e.target.value as "all" | "movie" | "tv")
              }
            >
              <option value="all">Movie &amp; TV</option>
              <option value="movie">Movie</option>
              <option value="tv">TV</option>
            </select>
            <button
              type="button"
              className="secondary-button compact"
              disabled={searching || !searchQuery.trim()}
              onClick={() => void handleSearch()}
            >
              {searching ? "Searching..." : "Search"}
            </button>
          </div>

          {candidates.length > 0 ? (
            <ul className="score-credits-candidates">
              {candidates.slice(0, 8).map((cand) => (
                <li key={`${cand.mediaType}:${cand.tmdbId}`}>
                  <button
                    type="button"
                    className="score-credits-candidate-btn"
                    disabled={busy}
                    onClick={() => void handlePick(cand)}
                  >
                    <span className="score-media-badge">
                      {cand.mediaType === "tv" ? "TV" : "Movie"}
                    </span>
                    <span className="score-candidate-title">
                      {cand.title}
                      {cand.releaseYear ? ` (${cand.releaseYear})` : ""}
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          ) : null}

          <div className="score-credits-picker-footer">
            {match ? (
              <button
                type="button"
                className="ghost-button compact"
                disabled={busy}
                onClick={() => void handleClear(false)}
              >
                <X size={13} />
                Clear match
              </button>
            ) : null}
            <button
              type="button"
              className="ghost-button compact"
              disabled={busy}
              onClick={() => void handleClear(true)}
            >
              Mark not a movie/TV score
            </button>
          </div>
        </div>
      ) : null}
    </section>
  );
}
