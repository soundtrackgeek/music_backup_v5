import { useCallback, useEffect, useState } from "react";
import { Headphones, RefreshCw, Save, Trash2 } from "lucide-react";
import {
  clearListeningSource,
  configureListeningSource,
  getListeningOverview,
  syncListeningSource,
  type ListeningOverview,
  type ListeningSourceStatus,
} from "../backend/listening";
import { formatNumber } from "../app/display";
import "./ListeningSourcesSettingsPanel.css";

function errorText(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

export function ListeningSourcesSettingsPanel() {
  const [overview, setOverview] = useState<ListeningOverview | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  const loadOverview = useCallback(async () => {
    try {
      setOverview(await getListeningOverview());
    } catch (loadError) {
      setError(errorText(loadError));
    }
  }, []);

  useEffect(() => {
    void loadOverview();
  }, [loadOverview]);

  async function afterSourceChange(action: () => Promise<string | null>) {
    setError(null);
    setMessage(null);
    try {
      setMessage(await action());
      await loadOverview();
    } catch (actionError) {
      setError(errorText(actionError));
      void loadOverview();
    }
  }

  return (
    <section className="settings-panel listening-sources-settings-panel" aria-label="Listening sources">
      <div className="panel-heading compact">
        <div>
          <h2>Listening sources</h2>
          <p>
            Plays are matched using file, album and artist evidence. Reports from two sources within ten minutes
            count once when their evidence agrees; ambiguous artists remain unresolved.
          </p>
        </div>
        <Headphones size={18} />
      </div>

      {error ? <p className="error-message" role="alert">{error}</p> : null}
      {message ? <p className="listening-message" role="status">{message}</p> : null}

      <div className="listening-source-grid">
        {overview?.sources.map((source) => (
          <ListeningSourceCard
            key={source.source}
            source={source}
            onSave={(username, token, clearToken) =>
              afterSourceChange(async () => {
                setOverview(await configureListeningSource({ source: source.source, username, token, clearToken }));
                return `${source.label} account saved.`;
              })
            }
            onSync={() => afterSourceChange(async () => (await syncListeningSource(source.source)).message)}
            onClear={() =>
              afterSourceChange(async () => {
                setOverview(await clearListeningSource(source.source));
                return `${source.label} plays removed.`;
              })
            }
          />
        ))}
      </div>
    </section>
  );
}

function ListeningSourceCard({
  source,
  onSave,
  onSync,
  onClear,
}: {
  source: ListeningSourceStatus;
  onSave: (username: string, token: string | null, clearToken: boolean) => Promise<void>;
  onSync: () => Promise<void>;
  onClear: () => Promise<void>;
}) {
  const [username, setUsername] = useState(source.username);
  const [token, setToken] = useState("");
  const [busy, setBusy] = useState<"save" | "sync" | "clear" | null>(null);
  const [confirmClear, setConfirmClear] = useState(false);
  useEffect(() => setUsername(source.username), [source.username]);

  async function run(action: "save" | "sync" | "clear", task: () => Promise<void>) {
    setBusy(action);
    setConfirmClear(false);
    try {
      await task();
      if (action === "save") setToken("");
    } finally {
      setBusy(null);
    }
  }

  const isAurora = source.source === "aurora";
  const usernameChanged = username.trim() !== source.username;
  return (
    <article className="listening-source" aria-label={`${source.label} listening source`}>
      <header>
        <strong>{source.label}</strong>
        <span>
          {formatNumber(source.plays)} plays
          {source.lastSyncedAt ? ` · updated ${new Date(source.lastSyncedAt).toLocaleString()}` : ""}
        </span>
      </header>
      {isAurora ? (
        <p>Aurora sends plays to Music Library through the bridge. No account is needed.</p>
      ) : (
        <>
          <label className="criterion">
            <span>User name</span>
            <input
              aria-label={`${source.label} user name`}
              value={username}
              spellCheck={false}
              disabled={busy !== null}
              onChange={(event) => setUsername(event.target.value)}
            />
          </label>
          {source.source === "listenbrainz" ? (
            <label className="criterion">
              <span>User token (optional)</span>
              <input
                type="password"
                aria-label="ListenBrainz user token"
                autoComplete="new-password"
                value={token}
                placeholder={source.tokenConfigured ? "Stored in the system keychain" : "Only needed for private listens"}
                disabled={busy !== null}
                onChange={(event) => setToken(event.target.value)}
              />
            </label>
          ) : (
            <p className="listening-note">Uses the Last.fm API key from Last.fm metadata above.</p>
          )}
        </>
      )}
      {source.lastError ? <p className="error-message">{source.lastError}</p> : null}
      <div className="listening-source-actions">
        {isAurora ? null : (
          <>
            <button
              type="button"
              className="secondary-button"
              disabled={busy !== null || (!usernameChanged && !token.trim())}
              onClick={() => void run("save", () => onSave(username, token.trim() || null, false))}
            >
              <Save size={16} />
              <span>{busy === "save" ? "Saving" : "Save"}</span>
            </button>
            <button
              type="button"
              className="primary-button"
              disabled={busy !== null || !source.username || usernameChanged}
              onClick={() => void run("sync", onSync)}
            >
              <RefreshCw size={16} />
              <span>{busy === "sync" ? "Syncing" : source.newestPlayedAt ? "Sync new plays" : "Import history"}</span>
            </button>
          </>
        )}
        {source.source === "listenbrainz" && source.tokenConfigured ? (
          <button
            type="button"
            className="secondary-button"
            disabled={busy !== null}
            onClick={() => void run("save", () => onSave(source.username, null, true))}
          >
            <span>Forget token</span>
          </button>
        ) : null}
        <button
          type="button"
          className="secondary-button"
          disabled={busy !== null || source.plays === 0}
          aria-label={confirmClear ? `Confirm removing ${formatNumber(source.plays)} ${source.label} plays` : undefined}
          onClick={() => (confirmClear ? void run("clear", onClear) : setConfirmClear(true))}
        >
          <Trash2 size={16} />
          <span>
            {busy === "clear" ? "Removing" : confirmClear ? `Remove ${formatNumber(source.plays)} plays?` : "Remove plays"}
          </span>
        </button>
      </div>
    </article>
  );
}
