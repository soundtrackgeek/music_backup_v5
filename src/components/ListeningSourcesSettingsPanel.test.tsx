import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { ListeningSourcesSettingsPanel } from "./ListeningSourcesSettingsPanel";
import {
  clearListeningSource,
  configureListeningSource,
  getListeningOverview,
  syncListeningSource,
  type ListeningOverview,
} from "../backend/listening";

vi.mock("../backend/listening", () => ({
  clearListeningSource: vi.fn(),
  configureListeningSource: vi.fn(),
  getListeningOverview: vi.fn(),
  syncListeningSource: vi.fn(),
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

beforeEach(() => {
  vi.mocked(getListeningOverview).mockResolvedValue(overview);
});
afterEach(() => vi.resetAllMocks());

it("saves an account before syncing and reports the sync summary", async () => {
  const saved = {
    ...overview,
    sources: [overview.sources[0], source("listenbrainz", "ListenBrainz", "brainz"), overview.sources[2]],
  };
  vi.mocked(configureListeningSource).mockImplementation(async () => {
    vi.mocked(getListeningOverview).mockResolvedValue(saved);
    return saved;
  });
  vi.mocked(syncListeningSource).mockResolvedValue({
    source: "listenbrainz", fetched: 10, inserted: 8, duplicates: 2, totalPlays: 128, matchedPlays: 96,
    message: "ListenBrainz: 8 new plays, 2 already known.",
  });
  render(<ListeningSourcesSettingsPanel />);
  await screen.findByLabelText("ListenBrainz user name");
  const card = () => screen.getByRole("article", { name: "ListenBrainz listening source" });
  const syncButton = () => card().querySelector<HTMLButtonElement>(".primary-button")!;
  const saveButton = () => within(card()).getByRole("button", { name: "Save" });
  await waitFor(() => {
    fireEvent.change(screen.getByLabelText("ListenBrainz user name"), { target: { value: "brainz" } });
    expect(saveButton()).toBeEnabled();
  });
  expect(syncButton()).toBeDisabled();
  fireEvent.click(saveButton());
  await waitFor(() =>
    expect(configureListeningSource).toHaveBeenCalledWith({ source: "listenbrainz", username: "brainz", token: null, clearToken: false }),
  );
  await waitFor(() => expect(syncButton()).toBeEnabled());
  fireEvent.click(syncButton());
  expect(await screen.findByRole("status")).toHaveTextContent("8 new plays");
  expect(syncListeningSource).toHaveBeenCalledWith("listenbrainz");
});

it("asks for confirmation before removing a source's plays", async () => {
  vi.mocked(clearListeningSource).mockResolvedValue({ ...overview, totalPlays: 0 });
  render(<ListeningSourcesSettingsPanel />);
  fireEvent.click((await screen.findAllByRole("button", { name: "Remove plays" }))[0]);
  expect(clearListeningSource).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: "Confirm removing 120 Last.fm plays" }));
  await waitFor(() => expect(clearListeningSource).toHaveBeenCalledWith("lastfm"));
});

it("shows provider failures", async () => {
  vi.mocked(syncListeningSource).mockRejectedValue(new Error("Last.fm error 6: User not found"));
  render(<ListeningSourcesSettingsPanel />);
  fireEvent.click(await screen.findByRole("button", { name: "Sync new plays" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("User not found");
});
