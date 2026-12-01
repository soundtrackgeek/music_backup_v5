import { useEffect, useState } from "react";
import { Clapperboard, RefreshCw, ShieldCheck, Trash2 } from "lucide-react";
import {
  deleteTmdbCredentials,
  getTmdbCredentialStatus,
  getTmdbScoreSyncStatus,
  saveTmdbCredentials,
  syncTmdbScoreCredits,
  testTmdbConnection,
} from "../backend/tmdb";
import { isTauriRuntime } from "../backend/tauriClient";
import { formatNumber } from "../app/display";
import type { TmdbCredentialStatus, TmdbScoreSyncStatus } from "../bindings";

export function TmdbSettingsPanel() {
  const desktop = isTauriRuntime();
  const [status, setStatus] = useState<TmdbCredentialStatus | null>(null);
  const [syncStatus, setSyncStatus] = useState<TmdbScoreSyncStatus | null>(null);
  const [readAccessToken, setReadAccessToken] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  async function refreshStatus() {
    const [cred, sync] = await Promise.all([
      getTmdbCredentialStatus(),
      getTmdbScoreSyncStatus(),
    ]);
    setStatus(cred);
    setSyncStatus(sync);
  }

  useEffect(() => {
    let cancelled = false;
    void Promise.all([getTmdbCredentialStatus(), getTmdbScoreSyncStatus()])
      .then(([cred, sync]) => {
        if (!cancelled) {
          setStatus(cred);
          setSyncStatus(sync);
        }
      })
      .catch((err) => {
        if (!cancelled) setError(String(err));
      });
    return () => {
      cancelled = true;
    };
  }, []);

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
        const out = await syncTmdbScoreCredits(50, false);
        setMessage(out.message);
        await refreshStatus();
      } else {
        const out = await syncTmdbScoreCredits(0, false);
        setMessage(out.message);
        await refreshStatus();
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(null);
    }
  }

  const canSave =
    readAccessToken.trim().length > 0 || apiKey.trim().length > 0;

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
          disabled={!desktop || !!busy || !status?.configured}
          onClick={() => void run("sync50")}
        >
          <RefreshCw size={16} />
          {busy === "sync50" ? "Syncing scores" : "Sync 50 scores"}
        </button>
        <button
          className="secondary-button"
          type="button"
          disabled={
            !desktop ||
            !!busy ||
            !status?.configured ||
            (syncStatus?.pendingAlbums ?? 0) === 0
          }
          onClick={() => void run("syncAll")}
        >
          <Clapperboard size={16} />
          {busy === "syncAll"
            ? "Syncing all"
            : `Sync all pending (${formatNumber(syncStatus?.pendingAlbums ?? 0)})`}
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
            creators, writers, and top-billed actors). Credits are stored
            permanently in your local database.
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
