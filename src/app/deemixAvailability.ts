import { useEffect, useSyncExternalStore } from "react";
import { getDeemixPublicApiStatus } from "../backend";
import type { DeemixPublicApiStatus } from "../types";

// Share the local helper status between provider panels.
const CLOSED_MESSAGE_MARKER = "Tidal helper is unavailable";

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
      // The probe itself failing says nothing about Tidal: leave the actions
      // enabled and let them report their own errors.
    })
    .finally(() => {
      pending = null;
    });
  return pending;
}

/** True for the error Tidal commands return when the helper is missing. */
export function isDeemixClosedError(message: string | null | undefined): boolean {
  return Boolean(message?.includes(CLOSED_MESSAGE_MARKER));
}

/** Call with a Tidal command's error so every panel learns about a closure at once. */
export function noteDeemixError(message: string | null | undefined) {
  if (!isDeemixClosedError(message)) return;
  publish({ available: false, message: message ?? null, checkedAt: new Date().toISOString() });
}

/**
 * The message to show when Tidal can't be used, or null while it can (or
 * before the first check has answered).
 */
export function useDeemixUnavailable(): string | null {
  const current = useSyncExternalStore(subscribe, () => status);
  useEffect(() => {
    if (status === null) void refreshDeemixAvailability();
  }, []);
  if (!current || current.available) return null;
  return current.message ?? "Tidal helper is unavailable, so Tidal can't search or download.";
}

export function resetDeemixAvailabilityForTests() {
  status = null;
  pending = null;
  listeners.clear();
}
