import { useEffect, useRef, useState } from "react";
import { Clapperboard, Pause, Play, RefreshCw, ShieldCheck, Square, Trash2 } from "lucide-react";
import {
  deleteTmdbCredentials,
  getTmdbCredentialStatus,
  getTmdbScoreSyncStatus,
  saveTmdbCredentials,
  startTmdbScoreCredits,
  testTmdbConnection,
} from "../backend/tmdb";
import {
  controlActivityJob,
  jobActions,
  listActivityJobs,
  listenToActivityJobs,
  type ActivityJob,
  type JobAction,
} from "../backend/activity";
import { isTauriRuntime } from "../backend/tauriClient";
import { formatNumber } from "../app/display";
import type { TmdbCredentialStatus, TmdbScoreSyncStatus } from "../bindings";

const JOB_KIND = "tmdbScoreCredits";
const OPEN_STATES = ["queued", "running", "pausing", "paused", "cancelling"];
const STATUS_REFRESH_MS = 4000;

function formatEta(seconds: number | null | undefined): string | null {
  if (seconds == null || seconds <= 0) return null;
  if (seconds < 60) return "under a minute left";
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return `about ${minutes} min left`;
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  return `about ${hours} h${rest ? ` ${rest} min` : ""} left`;
}

const STATE_LABEL: Record<string, string> = {
  queued: "waiting to start",
  running: "running",
  pausing: "pausing after current score",
  paused: "paused",
  cancelling: "cancelling after current score",
  cancelled: "cancelled",
  failed: "stopped",
  completed: "finished",
};

export function TmdbSettingsPanel() {
  const desktop = isTauriRuntime();
  const [status, setStatus] = useState<TmdbCredentialStatus | null>(null);
  const [syncStatus, setSyncStatus] = useState<TmdbScoreSyncStatus | null>(null);
  const [jobs, setJobs] = useState<ActivityJob[]>([]);
  const [readAccessToken, setReadAccessToken] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const live = useRef(true);
  const lastStatusAt = useRef(0);

  async function refreshSyncStatus() {
    lastStatusAt.current = Date.now();
    try {
      const next = await getTmdbScoreSyncStatus();
      if (live.current) setSyncStatus(next);
    } catch {
      // ignore transient refresh errors
    }
  }

  useEffect(() => {
    live.current = true;
    let disposed = false;
    let release: (() => void) | undefined;
    let previousState = "";
    let revision = 0;

    void Promise.all([getTmdbCredentialStatus(), getTmdbScoreSyncStatus()])
      .then(([cred, sync]) => {
        if (!disposed) {
          setStatus(cred);
          setSyncStatus(sync);
          lastStatusAt.current = Date.now();
        }
      })
      .catch((err) => {
        if (!disposed) setError(String(err));
      });

    if (desktop) {
      void listenToActivityJobs((next) => {
        if (disposed) return;
        revision += 1;
        setJobs(next);
        const job = next.find((item) => item.kind === JOB_KIND);
        const state = job?.state ?? "";
        const changed = state !== previousState;
        previousState = state;
        if (
          job &&
          (changed ||
            (job.state === "running" &&
              Date.now() - lastStatusAt.current > STATUS_REFRESH_MS))
        ) {
          void refreshSyncStatus();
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
          if (!disposed && revision === seen) setJobs(initial);
        })
        .catch(() => undefined);
    }

    return () => {
      disposed = true;
      live.current = false;
      release?.();
    };
  }, [desktop]);

  const tmdbJobs = jobs.filter((job) => job.kind === JOB_KIND);
  const current =
    tmdbJobs.find((job) => OPEN_STATES.includes(job.state)) ?? null;
  const latest =
    current ??
    [...tmdbJobs].sort((left, right) => right.id - left.id)[0] ??
    null;
  const actions = latest ? jobActions(latest) : [];
  const eta = latest && current ? formatEta(latest.etaSeconds) : null;
  const percent =
    latest && latest.total > 0
      ? ((latest.completed / latest.total) * 100).toFixed(1)
      : null;

  async function run(action: "save" | "test" | "remove" | "sync50" | "syncAll") {
    setBusy(action);
    setError(null);
    setMessage(null);
    try {
      if (action === "save") {
        const next = await saveTmdbCredentials({
          readAccessToken: readAccessToken.trim() || null,
          apiKey: apiKey.trim() || null,
        });
        setStatus(next);
        setReadAccessToken("");
        setApiKey("");
        setMessage("TMDB credentials validated and stored securely.");
      } else if (action === "remove") {
        const next = await deleteTmdbCredentials();
        setStatus(next);
        setReadAccessToken("");
        setApiKey("");
        setMessage(
          next.source === "environment"
            ? "Stored credentials removed. The development .env credentials are still available."
            : "Stored TMDB credentials removed.",
        );
      } else if (action === "test") {
        setMessage((await testTmdbConnection()).message);
      } else if (action === "sync50") {
        await startTmdbScoreCredits(50, false);
        const updated = await listActivityJobs();
        if (live.current) setJobs(updated);
      } else {
        await startTmdbScoreCredits(0, false);
        const updated = await listActivityJobs();
        if (live.current) setJobs(updated);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      if (live.current) setBusy(null);
    }
  }

  async function control(action: JobAction) {
    if (!latest) return;
    setBusy(action);
    setError(null);
    try {
      const next = await controlActivityJob(latest.id, action);
      if (live.current) setJobs(next);
      void refreshSyncStatus();
    } catch (err) {
      if (live.current) {
        setError(err instanceof Error ? err.message : String(err));
      }
    } finally {
      if (live.current) setBusy(null);
    }
  }

  const canSave =
    readAccessToken.trim().length > 0 || apiKey.trim().length > 0;
  const syncButtonsDisabled =
    !desktop || !!busy || !status?.configured || current !== null;

  return (
    <section className="settings-panel tmdb-settings-panel">
      <div className="panel-heading compact">
        <div>
          <h2>Score credits · TMDB</h2>
          <p>
            {status?.source === "environment"
              ? "Using development .env TMDB credentials"
              : status?.configured
                ? "Credentials stored securely in Windows Credential Manager"
                : "Directors, creators, writers (Screenplay & Novel), and top-billed actors for movie and TV scores"}
          </p>
        </div>
        <Clapperboard size={18} />
      </div>

      <div className="fanart-settings-fields">
        <label className="criterion">
          <span>API Read Access Token (v4 Bearer)</span>
          <input
            type="password"
            aria-label="TMDB API Read Access Token"
            autoComplete="new-password"
            spellCheck={false}
            value={readAccessToken}
            disabled={!desktop || !!busy}
            placeholder={
              status?.readAccessTokenConfigured
                ? "Enter replacement Read Access Token"
                : "Paste TMDB Read Access Token"
            }
            onChange={(e) => setReadAccessToken(e.target.value)}
          />
        </label>
        <label className="criterion">
          <span>API Key (v3, optional fallback)</span>
          <input
            type="password"
            aria-label="TMDB API Key"
            autoComplete="new-password"
            spellCheck={false}
            value={apiKey}
            disabled={!desktop || !!busy}
            placeholder={
              status?.apiKeyConfigured
                ? "Enter replacement API key"
                : "Paste TMDB API key"
            }
            onChange={(e) => setApiKey(e.target.value)}
          />
        </label>
      </div>

      {latest ? (
        <div className="track-singles-current" aria-label="TMDB score sync job">
          <strong>
            TMDB score sync · {STATE_LABEL[latest.state] ?? latest.state}
          </strong>
          <span>
            {latest.total > 0
              ? `${formatNumber(latest.completed)} of ${formatNumber(latest.total)} scores checked (${percent}%)`
              : "Preparing score queue…"}
            {eta ? ` · ${eta}` : ""}
          </span>
          {latest.total > 0 ? (
            <progress
              aria-label="TMDB score sync progress"
              max={latest.total}
              value={latest.completed}
            />
          ) : null}
          {latest.message ? <p>{latest.message}</p> : null}
          {latest.error ? (
            <p className="error-message" role="alert">
              {latest.error}
            </p>
          ) : null}
          {actions.length > 0 ? (
            <div className="lastfm-settings-actions">
              {actions.includes("pause") ? (
                <button
                  className="secondary-button"
                  type="button"
                  disabled={!!busy}
                  onClick={() => void control("pause")}
                >
                  <Pause size={15} />
                  <span>Pause</span>
                </button>
              ) : null}
              {actions.includes("resume") ? (
                <button
                  className="secondary-button"
                  type="button"
                  disabled={!!busy}
                  onClick={() => void control("resume")}
                >
                  <Play size={15} />
                  <span>Continue</span>
                </button>
              ) : null}
              {actions.includes("retry") ? (
                <button
                  className="secondary-button"
                  type="button"
                  disabled={!!busy}
                  onClick={() => void control("retry")}
                >
                  <Play size={15} />
                  <span>Continue</span>
                </button>
              ) : null}
              {actions.includes("cancel") ? (
                <button
                  className="secondary-button"
                  type="button"
                  disabled={!!busy}
                  onClick={() => void control("cancel")}
                >
                  <Square size={14} />
                  <span>Cancel</span>
                </button>
              ) : null}
            </div>
          ) : null}
        </div>
      ) : null}

      <div className="fanart-settings-actions">
        <button
          className="primary-button"
          type="button"
          disabled={!desktop || !!busy || !canSave}
          onClick={() => void run("save")}
        >
          <ShieldCheck size={16} />
          {busy === "save" ? "Validating" : "Save & test"}
        </button>
        <button
          className="secondary-button"
          type="button"
          disabled={!desktop || !!busy || !status?.configured}
          onClick={() => void run("test")}
        >
          {busy === "test" ? "Testing" : "Test connection"}
        </button>
        <button
          className="secondary-button"
          type="button"
          disabled={syncButtonsDisabled}
          onClick={() => void run("sync50")}
        >
          <RefreshCw size={16} />
          Sync 50 scores
        </button>
        <button
          className="secondary-button"
          type="button"
          disabled={
            syncButtonsDisabled || (syncStatus?.pendingAlbums ?? 0) === 0
          }
          onClick={() => void run("syncAll")}
        >
          <Clapperboard size={16} />
          {`Sync all pending (${formatNumber(syncStatus?.pendingAlbums ?? 0)})`}
        </button>
        <button
          className="secondary-button"
          type="button"
          disabled={
            !desktop ||
            !!busy ||
            status?.source !== "windowsCredentialManager"
          }
          onClick={() => void run("remove")}
        >
          <Trash2 size={16} />
          Remove
        </button>
      </div>

      {syncStatus ? (
        <div className="ai-settings-notes">
          <span>
            Eligible movie &amp; TV scores (excluding video games):{" "}
            <strong>{formatNumber(syncStatus.eligibleAlbums)}</strong> · Matched:{" "}
            <strong>{formatNumber(syncStatus.matchedAlbums)}</strong> (
            {formatNumber(syncStatus.movieMatches)} movies,{" "}
            {formatNumber(syncStatus.tvMatches)} TV,{" "}
            {formatNumber(syncStatus.basedOnBookMatches)} based on a book) ·
            Pending: <strong>{formatNumber(syncStatus.pendingAlbums)}</strong> ·
            Unmatched:{" "}
            <strong>{formatNumber(syncStatus.unmatchedAlbums)}</strong>
          </span>
          <span>
            Indexed people:{" "}
            <strong>{formatNumber(syncStatus.totalPeople)}</strong> (directors,
            creators, writers, and top-billed actors). Every processed score is
            saved immediately so you can pause or cancel and resume later.
          </span>
        </div>
      ) : null}

      <div className="ai-settings-notes">
        <span>
          This product uses the TMDB API but is not endorsed or certified by
          TMDB.
        </span>
        {import.meta.env.DEV ? (
          <span>
            Development builds can use TMDB_API_READACCESSTOKEN or TMDB_API_KEY
            in .env.
          </span>
        ) : null}
      </div>

      {!desktop ? (
        <p className="error-message">
          TMDB score credits and secure credentials are available in the desktop
          app.
        </p>
      ) : null}
      {error ? (
        <p role="alert" className="error-message">
          {error}
        </p>
      ) : null}
      {message ? (
        <p role="status" className="success-message">
          {message}
        </p>
      ) : null}
    </section>
  );
}
