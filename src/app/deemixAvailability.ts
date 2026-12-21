import { useEffect, useSyncExternalStore } from "react";
import { getDeemixPublicApiStatus } from "../backend";
import type { DeemixPublicApiStatus } from "../types";

// Deemix finds albums through Deezer's public API, which Deezer closes in
// January 2027. The backend probes it (and remembers a closure for an hour);
// this module shares one answer between every Deemix panel so each can
// disable its Deemix actions and say why instead of failing on click.

const CLOSED_MESSAGE_MARKER = "Deezer's public API is unavailable";

let status: DeemixPublicApiStatus | null = null;
let pending: Promise<void> | null = null;
const listeners = new Set<() => void>();

function publish(next: DeemixPublicApiStatus) {
  status = next;
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** Asks the backend again, unless a check is already under way. */
export function refreshDeemixAvailability(): Promise<void> {
  pending ??= getDeemixPublicApiStatus()
    .then(publish)
    .catch(() => {
      // The probe itself failing says nothing about Deezer: leave the actions
      // enabled and let them report their own errors.
    })
    .finally(() => {
      pending = null;
    });
  return pending;
}

/** True for the error Deemix commands return once Deezer's public API is closed. */
export function isDeemixClosedError(message: string | null | undefined): boolean {
  return Boolean(message?.includes(CLOSED_MESSAGE_MARKER));
}

/** Call with a Deemix command's error so every panel learns about a closure at once. */
export function noteDeemixError(message: string | null | undefined) {
  if (!isDeemixClosedError(message)) return;
  publish({ available: false, message: message ?? null, checkedAt: new Date().toISOString() });
}

/**
 * The message to show when Deemix can't be used, or null while it can (or
 * before the first check has answered).
 */
export function useDeemixUnavailable(): string | null {
  const current = useSyncExternalStore(subscribe, () => status);
  useEffect(() => {
    if (status === null) void refreshDeemixAvailability();
  }, []);
  if (!current || current.available) return null;
  return current.message ?? "Deezer's public API is unavailable, so Deemix can't search or download.";
}

export function resetDeemixAvailabilityForTests() {
  status = null;
  pending = null;
  listeners.clear();
}
