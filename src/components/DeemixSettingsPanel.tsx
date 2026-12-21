import { useEffect, useState } from "react";
import {
  CircleCheck,
  FolderOpen,
  Radio,
  ShieldCheck,
  Trash2,
} from "lucide-react";

import {
  deleteDeemixArl,
  getDeemixCredentialStatus,
  isTauriRuntime,
  saveDeemixArl,
  selectDeemixDownloadDirectory,
  testDeemixConnection,
} from "../backend";
import { useDeemixUnavailable } from "../app/deemixAvailability";
import type {
  DeemixConnectionTest,
  DeemixCredentialStatus,
  DeemixDownloadOrganization,
  DeemixDownloadQuality,
} from "../types";

function sourceLabel(status: DeemixCredentialStatus | null) {
  return status?.configured
    ? "Tidal session stored securely in Windows Credential Manager"
    : "Not signed in to Tidal";
}

function capabilityLabel(connection: DeemixConnectionTest) {
  if (connection.canStreamLossless) return "Lossless available";
  if (connection.canStreamHq) return "High quality available";
  return "Connected";
}

type DeemixSettingsPanelProps = {
  downloadPath?: string;
  onDownloadPathChange?: (
    path: string,
  ) => Promise<boolean | void> | boolean | void;
  quality?: DeemixDownloadQuality;
  fallback?: boolean;
  organization?: DeemixDownloadOrganization;
  onQualityChange?: (
    quality: DeemixDownloadQuality,
  ) => Promise<boolean | void> | boolean | void;
  onFallbackChange?: (
    fallback: boolean,
  ) => Promise<boolean | void> | boolean | void;
  onOrganizationChange?: (
    organization: DeemixDownloadOrganization,
  ) => Promise<boolean | void> | boolean | void;
};

export function DeemixSettingsPanel({
  downloadPath = "",
  onDownloadPathChange,
  quality = "mp3_320",
  organization = "flat_artist_album_year",
  onQualityChange,
  fallback = true,
  onFallbackChange,
  onOrganizationChange,
}: DeemixSettingsPanelProps) {
  const desktopRuntime = isTauriRuntime();
  const deemixUnavailable = useDeemixUnavailable();
  const [status, setStatus] = useState<DeemixCredentialStatus | null>(null);
  const [connection, setConnection] = useState<DeemixConnectionTest | null>(null);
  const [busyAction, setBusyAction] = useState<
    "save" | "test" | "remove" | "folder" | "preference" | null
  >(null);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void getDeemixCredentialStatus()
      .then((nextStatus) => {
        if (!cancelled) setStatus(nextStatus);
      })
      .catch((statusError) => {
        if (!cancelled) {
          setError(
            statusError instanceof Error
              ? statusError.message
              : String(statusError),
          );
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  async function saveCredential() {
    setBusyAction("save");
    setError(null);
    setMessage(null);
    try {
      const nextConnection = await saveDeemixArl("");
      setStatus({ configured: true, source: "windowsCredentialManager" });
      setConnection(nextConnection);
      setMessage("Signed in to Tidal.");
    } catch (saveError) {
      setError(saveError instanceof Error ? saveError.message : String(saveError));
    } finally {
      setBusyAction(null);
    }
  }

  async function testConnection() {
    setBusyAction("test");
    setError(null);
    setMessage(null);
    try {
      const nextConnection = await testDeemixConnection();
      setConnection(nextConnection);
      setMessage(nextConnection.message);
    } catch (testError) {
      setConnection(null);
      setError(testError instanceof Error ? testError.message : String(testError));
    } finally {
      setBusyAction(null);
    }
  }

  async function removeCredential() {
    setBusyAction("remove");
    setError(null);
    setMessage(null);
    try {
      const nextStatus = await deleteDeemixArl();
      setStatus(nextStatus);
      setConnection(null);
      setMessage("Signed out of Tidal.");
    } catch (removeError) {
      setError(
        removeError instanceof Error ? removeError.message : String(removeError),
      );
    } finally {
      setBusyAction(null);
    }
  }

  async function chooseDownloadFolder() {
    setBusyAction("folder");
    setError(null);
    setMessage(null);
    try {
      const selected = await selectDeemixDownloadDirectory(downloadPath);
      if (selected) {
        const saved = await onDownloadPathChange?.(selected);
        if (saved !== false) setMessage("Tidal download folder saved.");
      }
    } catch (folderError) {
      setError(
        folderError instanceof Error ? folderError.message : String(folderError),
      );
    } finally {
      setBusyAction(null);
    }
  }

  async function clearDownloadFolder() {
    setBusyAction("folder");
    setError(null);
    setMessage(null);
    try {
      const saved = await onDownloadPathChange?.("");
      if (saved !== false) setMessage("Tidal download folder cleared.");
    } catch (folderError) {
      setError(
        folderError instanceof Error ? folderError.message : String(folderError),
      );
    } finally {
      setBusyAction(null);
    }
  }

  async function saveQuality(nextQuality: DeemixDownloadQuality) {
    setBusyAction("preference");
    setError(null);
    setMessage(null);
    try {
      const saved = await onQualityChange?.(nextQuality);
      if (saved !== false) setMessage("Tidal audio quality saved.");
    } catch (preferenceError) {
      setError(
        preferenceError instanceof Error
          ? preferenceError.message
          : String(preferenceError),
      );
    } finally {
      setBusyAction(null);
    }
  }

  async function saveFallback(enabled: boolean) {
    setBusyAction("preference");
    setError(null);
    setMessage(null);
    try {
      const saved = await onFallbackChange?.(enabled);
      if (saved !== false) setMessage("Tidal AAC fallback saved.");
    } catch (preferenceError) {
      setError(
        preferenceError instanceof Error
          ? preferenceError.message
          : String(preferenceError),
      );
    } finally {
      setBusyAction(null);
    }
  }

  async function saveOrganization(
    nextOrganization: DeemixDownloadOrganization,
  ) {
    setBusyAction("preference");
    setError(null);
    setMessage(null);
    try {
      const saved = await onOrganizationChange?.(nextOrganization);
      if (saved !== false) setMessage("Tidal folder organization saved.");
    } catch (preferenceError) {
      setError(
        preferenceError instanceof Error
          ? preferenceError.message
          : String(preferenceError),
      );
    } finally {
      setBusyAction(null);
    }
  }

  const isBusy = busyAction !== null;
  return (
    <section className="settings-panel deemix-settings-panel">
      <div className="panel-heading compact">
        <div>
          <h2>Tidal</h2>
          <p>{sourceLabel(status)}</p>
        </div>
        <Radio size={18} />
      </div>

      {deemixUnavailable ? (
        <p className="error-message deemix-public-api-notice" role="status">
          {deemixUnavailable}
        </p>
      ) : null}

      <div className="deemix-preference-grid">
        <label className="criterion">
          <span>Audio quality</span>
          <select
            aria-label="Tidal audio quality"
            value={quality}
            disabled={isBusy}
            onChange={(event) =>
              void saveQuality(event.target.value as DeemixDownloadQuality)
            }
          >
            <option value="flac">FLAC · lossless</option>
            <option value="mp3_320">MP3 · 320 kbps</option>
            <option value="mp3_128">MP3 · 128 kbps</option>
          </select>
        </label>
        <label className="criterion">
          <span>AAC fallback</span>
          <select aria-label="AAC fallback" disabled={isBusy || quality === "flac"}
            value={quality !== "flac" && fallback ? "allow" : "strict"}
            onChange={(event) => void saveFallback(event.target.value === "allow")}>
            <option value="allow">Allow AAC for MP3</option>
            <option value="strict">Lossless input only</option>
          </select>
        </label>
        <label className="criterion">
          <span>Folder organization</span>
          <select
            aria-label="Tidal folder organization"
            value={organization}
            disabled={isBusy}
            onChange={(event) =>
              void saveOrganization(
                event.target.value as DeemixDownloadOrganization,
              )
            }
          >
            <option value="flat_artist_album_year">
              Artist - Album (Year)
            </option>
            <option value="artist_album_year_folders">
              Artist / Album (Year)
            </option>
          </select>
        </label>
      </div>

      <div className="deemix-download-toolbar">
        <label className="criterion deemix-download-field">
          <span>Download folder</span>
          <div className="ai-key-input">
            <FolderOpen size={16} />
            <input
              type="text"
              aria-label="Tidal download folder"
              value={downloadPath}
              readOnly
              placeholder="Choose where future Tidal downloads will go"
            />
          </div>
        </label>
        <button
          className="secondary-button"
          type="button"
          disabled={!desktopRuntime || isBusy}
          onClick={() => void chooseDownloadFolder()}
        >
          <FolderOpen size={16} />
          <span>{busyAction === "folder" ? "Choosing" : "Browse"}</span>
        </button>
        <button
          className="secondary-button"
          type="button"
          disabled={!desktopRuntime || isBusy || !downloadPath}
          onClick={() => void clearDownloadFolder()}
        >
          <Trash2 size={16} />
          <span>Clear</span>
        </button>
      </div>

      <div className="deemix-settings-toolbar">
        <button
          className="primary-button"
          type="button"
          disabled={!desktopRuntime || isBusy || Boolean(deemixUnavailable)}
          onClick={() => void saveCredential()}
        >
          <ShieldCheck size={16} />
          <span>{busyAction === "save" ? "Finish in your browser…" : "Sign in to Tidal"}</span>
        </button>
        <button
          className="secondary-button"
          type="button"
          disabled={!desktopRuntime || isBusy || !status?.configured}
          onClick={() => void testConnection()}
        >
          <Radio size={16} />
          <span>{busyAction === "test" ? "Testing" : "Test connection"}</span>
        </button>
        <button
          className="secondary-button"
          type="button"
          disabled={!desktopRuntime || isBusy || !status?.configured}
          onClick={() => void removeCredential()}
        >
          <Trash2 size={16} />
          <span>{busyAction === "remove" ? "Removing" : "Sign out"}</span>
        </button>
      </div>

      <div className="ai-settings-notes deemix-settings-notes">
        <span>Sign in through your browser. This app keeps its own session in Windows Credential Manager.</span>
        <span>AAC fallback allows lossy conversion to MP3. FLAC always requires lossless audio. Encrypted or unavailable tracks stop the album download.</span>
      </div>

      {!desktopRuntime ? (
        <p className="error-message">
          Secure Tidal credential storage is available in the Tauri desktop app.
        </p>
      ) : null}
      {error ? <p className="error-message">{error}</p> : null}
      {connection ? (
        <div className="deemix-account-card" aria-label="Connected Tidal account">
          <CircleCheck size={18} />
          <div>
            <strong>{connection.accountName}</strong>
            <span>
              Tidal user {connection.userId}
              {connection.country ? ` · ${connection.country}` : ""}
              {` · ${capabilityLabel(connection)}`}
            </span>
          </div>
        </div>
      ) : null}
      {message ? <p className="success-message">{message}</p> : null}
    </section>
  );
}
