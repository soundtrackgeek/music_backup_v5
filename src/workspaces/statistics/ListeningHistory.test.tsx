import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { ListeningHistory } from "./ListeningHistory";
import {
  getListeningList,
  getListeningOverview,
  type ListeningOverview,
  type ListeningRow,
} from "../../backend/listening";

vi.mock("../../backend/listening", () => ({
  getListeningList: vi.fn(),
  getListeningOverview: vi.fn(),
}));

const source = (id: "lastfm" | "listenbrainz" | "aurora", label: string, username = "", plays = 0) => ({
  source: id, label, username, tokenConfigured: false, plays, newestPlayedAt: plays ? 1_790_000_000 : null,
  lastSyncedAt: null, lastError: null,
});
const overview: ListeningOverview = {
  sources: [source("lastfm", "Last.fm", "listener", 120), source("listenbrainz", "ListenBrainz"), source("aurora", "Aurora")],
  totalPlays: 120, matchedPlays: 90, playedTracks: 40, firstPlayedAt: 1_700_000_000, lastPlayedAt: 1_790_000_000,
  playsLast30Days: 12, playsLast365Days: 100, months: [{ month: "2026-09", plays: 30 }, { month: "2026-10", plays: 12 }],
};
const row: ListeningRow = {
  artistId: "kate bush", artistDisambiguation: null, key: "1", title: "Running Up That Hill", artist: "Kate Bush", album: "Hounds of Love", albumId: "hounds",
  trackId: 1, rating: 100, plays: 42, lastPlayedAt: 1_790_000_000, source: null,
};

beforeEach(() => {
  vi.mocked(getListeningOverview).mockResolvedValue(overview);
  vi.mocked(getListeningList).mockResolvedValue([row]);
});
afterEach(() => vi.resetAllMocks());

it("labels separate same-name profiles and opens the selected ID", async () => {
  const open = vi.fn();
  vi.mocked(getListeningList).mockResolvedValue([
    { ...row, key: "first", title: "Creed", artist: "Creed", artistId: "creed", artistDisambiguation: "First group" },
    { ...row, key: "second", title: "Creed", artist: "Creed", artistId: "artist:second", artistDisambiguation: "Second group" },
    { ...row, key: "unresolved", title: "Same song", artist: "The Kids", artistId: null, artistDisambiguation: "Unresolved artist" },
  ]);
  render(<ListeningHistory onOpenAlbum={vi.fn()} onOpenArtist={open} />);
  fireEvent.click(screen.getByRole("tab", { name: "Top artists" }));
  expect(await screen.findByText("First group")).toBeVisible();
  expect(screen.getByText("Second group")).toBeVisible();
  fireEvent.click(screen.getByRole("button", { name: "Open artist Creed (Second group)" }));
  expect(open).toHaveBeenCalledWith("artist:second", "Creed");
  expect(screen.getByText("Unresolved artist")).toBeVisible();
  expect(screen.queryByRole("button", { name: /Open artist The Kids/ })).not.toBeInTheDocument();
});

it("lists top genres next to top artists without artist or album columns", async () => {
  vi.mocked(getListeningList).mockResolvedValue([
    { ...row, key: "art pop", title: "Art Pop", artist: "", artistId: null, album: null, albumId: null, trackId: null, rating: null, plays: 84 },
    { ...row, key: "post-rock", title: "Post-Rock", artist: "", artistId: null, album: null, albumId: null, trackId: null, rating: null, plays: 21 },
  ]);
  render(<ListeningHistory onOpenAlbum={vi.fn()} />);
  const tabs = screen.getAllByRole("tab").map((tab) => tab.textContent);
  expect(tabs.indexOf("Top genres")).toBe(tabs.indexOf("Top artists") + 1);

  fireEvent.click(screen.getByRole("tab", { name: "Top genres" }));
  await waitFor(() => expect(getListeningList).toHaveBeenLastCalledWith("topGenres", null, 100));
  expect(await screen.findByText("Art Pop")).toBeVisible();
  expect(screen.getByRole("columnheader", { name: "Genre" })).toBeVisible();
  expect(screen.queryByRole("columnheader", { name: "Artist" })).not.toBeInTheDocument();
  expect(screen.queryByRole("columnheader", { name: "Album" })).not.toBeInTheDocument();
  expect(screen.queryByRole("columnheader", { name: "Rating" })).not.toBeInTheDocument();
  expect(screen.queryByRole("region", { name: "Listening sources" })).not.toBeInTheDocument();
});

it("summarizes plays, lists top tracks, and opens albums", async () => {
  const open = vi.fn();
  render(<ListeningHistory onOpenAlbum={open} />);
  expect(await screen.findByText("Running Up That Hill")).toBeInTheDocument();
  expect(screen.getByText("75.0%")).toBeInTheDocument();
  expect(getListeningList).toHaveBeenCalledWith("topTracks", null, 100);
  fireEvent.click(screen.getByRole("button", { name: "Hounds of Love" }));
  expect(open).toHaveBeenCalledWith("hounds");

  fireEvent.change(screen.getByLabelText("Listening period"), { target: { value: "30" } });
  await waitFor(() => expect(getListeningList).toHaveBeenLastCalledWith("topTracks", 30, 100));

  // Rediscovery ignores the period: it is always "not played in three years".
  fireEvent.click(screen.getByRole("tab", { name: "Rediscover" }));
  await waitFor(() => expect(getListeningList).toHaveBeenLastCalledWith("rediscover", null, 100));
  expect(screen.queryByLabelText("Listening period")).not.toBeInTheDocument();
});
