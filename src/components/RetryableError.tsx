import { RefreshCw } from "lucide-react";

/** A failed catalog query, with a way to run it again without restarting the app. */
export function RetryableError({
  message,
  onRetry,
}: {
  message: string | null;
  onRetry: () => void;
}) {
  if (!message) return null;
  return (
    <div className="error-message retryable-error" role="alert">
      <span>{message}</span>
      <button className="secondary-button" type="button" onClick={onRetry}>
        <RefreshCw size={14} aria-hidden="true" />
        <span>Retry</span>
      </button>
    </div>
  );
}
