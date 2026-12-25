import { useEffect, useRef, useState } from "react";
import { autoResolveArtist, listArtists } from "../../backend";
import type { ArtistAutoResolveResult } from "../../bindings";
import type { ArtistListRequest, ArtistSummary } from "../../types";

// The backend stops contacting a busy provider for 20 seconds; wait just past that.
const BUSY_WAIT_SECONDS = 21;
const MAX_BUSY_WAITS = 3;
type Target = Pick<ArtistSummary, "id" | "name">;

export function useArtistAutoResolve(request: ArtistListRequest, onUpdated: (id: string) => void) {
  const [count, setCount] = useState("10");
  const [running, setRunning] = useState(false);
  const [stopping, setStopping] = useState(false);
  const [current, setCurrent] = useState("");
  const [total, setTotal] = useState(0);
  const [results, setResults] = useState<ArtistAutoResolveResult[]>([]);
  const [completed, setCompleted] = useState(0);
  const [retryIn, setRetryIn] = useState(0);
  const [message, setMessage] = useState("");
  const active = useRef(false);
  const cancelled = useRef(false);
  const wake = useRef<(() => void) | null>(null);
  const onUpdatedRef = useRef(onUpdated);
  useEffect(() => { onUpdatedRef.current = onUpdated; }, [onUpdated]);
  useEffect(() => () => { cancelled.current = true; wake.current?.(); }, []);
  const amount = Number(count);
  const validCount = Number.isInteger(amount) && amount >= 1 && amount <= 1000;
  const validYears = request.yearFrom == null || request.yearTo == null || request.yearFrom <= request.yearTo;

  function stop() {
    cancelled.current = true;
    setStopping(true);
    wake.current?.();
  }

  // Counts down until the provider may be tried again; stop() ends it early.
  async function waitForProvider() {
    const until = Date.now() + BUSY_WAIT_SECONDS * 1000;
    while (!cancelled.current) {
      const left = until - Date.now();
      if (left <= 0) break;
      setRetryIn(Math.ceil(left / 1000));
      await new Promise<void>((resolve) => {
        const timer = window.setTimeout(resolve, Math.min(1000, left));
        wake.current = () => { window.clearTimeout(timer); resolve(); };
      });
      wake.current = null;
    }
    setRetryIn(0);
  }

  // Returns null when stopped while waiting, leaving the artist untried.
  async function resolveArtist(artist: Target): Promise<ArtistAutoResolveResult | null> {
    for (let waits = 0; ; waits++) {
      let result: ArtistAutoResolveResult;
      try {
        result = await autoResolveArtist(artist.id);
        result = { ...result, artistName: result.artistName || artist.name };
      } catch (error) {
        return { artistId: artist.id, artistName: artist.name, status: "failed", candidates: [],
          message: error instanceof Error ? error.message : String(error) };
      }
      if (result.status !== "busy" || waits >= MAX_BUSY_WAITS) return result;
      await waitForProvider();
      if (cancelled.current) return null;
    }
  }

  async function findTargets(): Promise<Target[]> {
    // Freeze the whole ordered queue before saving anything: resolving artists
    // can shrink the filtered list and must not cause paged targets to be skipped.
    const targets: Target[] = [];
    const seen = new Set<string>();
    let offset = 0;
    while (targets.length < amount && !cancelled.current) {
      const page = await listArtists({ ...request, missingMbidOnly: true, offset, limit: Math.min(500, amount - targets.length) });
      for (const artist of page.rows) {
        if (!seen.has(artist.id) && !artist.musicBrainzMbid?.trim()) {
          seen.add(artist.id);
          targets.push(artist);
        }
      }
      offset += page.rows.length;
      if (!page.rows.length || offset >= page.total) break;
    }
    return targets;
  }

  async function start() {
    if (active.current || !validCount || !validYears) return;
    setResults([]);
    await run(findTargets);
  }

  async function retryFailed() {
    const failed = results.filter((row) => row.status === "failed");
    if (active.current || !failed.length) return;
    await run(async () => failed.map((row) => ({ id: row.artistId, name: row.artistName })));
  }

  async function run(loadTargets: () => Promise<Target[]>) {
    active.current = true;
    cancelled.current = false;
    setRunning(true);
    setStopping(false);
    setCompleted(0);
    setTotal(0);
    setCurrent("");
    setMessage("Finding artists without an MBID…");
    let done = 0;
    let gaveUp = false;
    try {
      const targets = await loadTargets();
      setTotal(targets.length);
      setMessage(targets.length ? "" : "No artists without an MBID match the current filters.");
      for (const artist of targets) {
        if (cancelled.current) break;
        setCurrent(artist.name);
        const resolved = await resolveArtist(artist);
        if (!resolved) break;
        gaveUp = resolved.status === "busy";
        const result = gaveUp ? { ...resolved, status: "failed" } : resolved;
        done++;
        setCompleted(done);
        // A retried artist replaces its earlier row in place.
        setResults((previous) => previous.some((row) => row.artistId === result.artistId)
          ? previous.map((row) => row.artistId === result.artistId ? result : row)
          : [...previous, result]);
        if (result.status === "updated") onUpdatedRef.current(artist.id);
        if (gaveUp) break;
      }
      if (gaveUp) setMessage(`MusicBrainz is still busy or unreachable. Stopped after ${done} of ${targets.length} artists; the rest were not tried. Try again later.`);
      else if (cancelled.current) setMessage(`Stopped after ${done} of ${targets.length} artists. Completed updates are saved.`);
      else if (targets.length) setMessage(`Finished checking ${done} ${done === 1 ? "artist" : "artists"}.`);
    } catch (error) {
      setMessage(`Could not prepare the batch: ${error instanceof Error ? error.message : String(error)}`);
    } finally {
      active.current = false;
      setRunning(false);
      setStopping(false);
      setCurrent("");
    }
  }

  return { count, setCount, running, stopping, current, total, completed, retryIn, results, message, validCount, validYears, start, retryFailed, stop };
}
