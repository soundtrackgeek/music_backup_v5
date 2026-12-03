import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  ScoreCreditsChartPanel,
  parseScoreCreditTerms,
  removeScoreCreditTerm,
} from "./ScoreCreditsChartPanel";

const getTmdbPersonChartMock = vi.fn();
const getTmdbScoreAlbumsMock = vi.fn();
const getTmdbScoreSyncStatusMock = vi.fn();

vi.mock("../../backend/tauriClient", () => ({
  isTauriRuntime: () => true,
}));

vi.mock("../../backend/tmdb", () => ({
  getTmdbPersonChart: (...args: unknown[]) => getTmdbPersonChartMock(...args),
  getTmdbScoreAlbums: (...args: unknown[]) => getTmdbScoreAlbumsMock(...args),
  getTmdbScoreSyncStatus: (...args: unknown[]) =>
    getTmdbScoreSyncStatusMock(...args),
  startTmdbScoreCredits: vi.fn(),
}));

vi.mock("../../backend/activity", () => ({
  controlActivityJob: vi.fn(),
  jobActions: () => [],
  listActivityJobs: () => Promise.resolve([]),
  listenToActivityJobs: () => Promise.resolve(() => undefined),
}));

beforeEach(() => {
  getTmdbPersonChartMock.mockReset();
  getTmdbScoreAlbumsMock.mockReset();
  getTmdbScoreSyncStatusMock.mockReset();

  getTmdbScoreSyncStatusMock.mockResolvedValue({
    eligibleAlbums: 20502,
    matchedAlbums: 18147,
    unmatchedAlbums: 0,
    ignoredAlbums: 0,
    pendingAlbums: 0,
    movieMatches: 14852,
    tvMatches: 3295,
    basedOnBookMatches: 4009,
    totalPeople: 9500,
  });

  getTmdbPersonChartMock.mockResolvedValue({
    totalCount: 3,
    rows: [
      {
        tmdbPersonId: 1100,
        personName: "Arnold Schwarzenegger",
        profilePath: null,
        roles: ["Actor"],
        albumCount: 12,
        movieCount: 12,
        tvCount: 0,
        basedOnBookCount: 2,
        averageAlbumScore: 20.5,
        averageRating: 90,
        lovedTracks: 18,
        fiveStarTracks: 9,
        totalTracks: 120,
        topComposers: ["Alan Silvestri", "Brad Fiedel"],
        sampleTitles: ["Predator", "Terminator 2"],
      },
      {
        tmdbPersonId: 16483,
        personName: "Sylvester Stallone",
        profilePath: null,
        roles: ["Actor"],
        albumCount: 10,
        movieCount: 10,
        tvCount: 0,
        basedOnBookCount: 1,
        averageAlbumScore: 19.2,
        averageRating: 88,
        lovedTracks: 14,
        fiveStarTracks: 7,
        totalTracks: 100,
        topComposers: ["Jerry Goldsmith", "Bill Conti"],
        sampleTitles: ["First Blood", "Rocky"],
      },
      {
        tmdbPersonId: 62,
        personName: "Bruce Willis",
        profilePath: null,
        roles: ["Actor"],
        albumCount: 8,
        movieCount: 8,
        tvCount: 0,
        basedOnBookCount: 1,
        averageAlbumScore: 18.4,
        averageRating: 86,
        lovedTracks: 11,
        fiveStarTracks: 5,
        totalTracks: 80,
        topComposers: ["Michael Kamen"],
        sampleTitles: ["Die Hard"],
      },
    ],
  });

  getTmdbScoreAlbumsMock.mockResolvedValue({
    totalCount: 2,
    rows: [],
  });
});

describe("ScoreCreditsChartPanel multi-person comparisons", () => {
  it("parses and removes comma- and semicolon-separated search terms", () => {
    expect(
      parseScoreCreditTerms(
        "arnold schwarzenegger,sylvester stallone,bruce willis",
      ),
    ).toEqual(["arnold schwarzenegger", "sylvester stallone", "bruce willis"]);

    expect(
      parseScoreCreditTerms(
        " Arnold Schwarzenegger ; Sylvester Stallone, arnold schwarzenegger, ",
      ),
    ).toEqual(["Arnold Schwarzenegger", "Sylvester Stallone"]);

    expect(
      removeScoreCreditTerm(
        "arnold schwarzenegger,sylvester stallone,bruce willis",
        1,
      ),
    ).toBe("arnold schwarzenegger, bruce willis");
  });

  it("shows comparison chips for multiple actors and removes one cleanly", async () => {
    render(
      <ScoreCreditsChartPanel
        contentControl={<div>tabs</div>}
        catalogRefreshKey={0}
        onOpenAlbum={vi.fn()}
      />,
    );

    const searchInput = screen.getByLabelText(
      "Search or compare actors, directors, creators, or writers",
    );

    fireEvent.change(searchInput, {
      target: {
        value: "arnold schwarzenegger,sylvester stallone,bruce willis",
      },
    });

    expect(screen.getByText("Comparing (3):")).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "Remove sylvester stallone" }),
    ).toBeTruthy();

    await waitFor(() => {
      expect(getTmdbPersonChartMock).toHaveBeenLastCalledWith(
        expect.objectContaining({
          search: "arnold schwarzenegger,sylvester stallone,bruce willis",
        }),
      );
    });

    expect(screen.getByText("Arnold Schwarzenegger")).toBeTruthy();
    expect(screen.getByText("Sylvester Stallone")).toBeTruthy();
    expect(screen.getByText("Bruce Willis")).toBeTruthy();

    fireEvent.click(
      screen.getByRole("button", { name: "Remove sylvester stallone" }),
    );

    expect((searchInput as HTMLInputElement).value).toBe(
      "arnold schwarzenegger, bruce willis",
    );
    expect(screen.getByText("Comparing (2):")).toBeTruthy();
  });

  it("shows filtered Matched Scores count when viewing albums mode", async () => {
    render(
      <ScoreCreditsChartPanel
        contentControl={<div>tabs</div>}
        catalogRefreshKey={0}
        onOpenAlbum={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByRole("tab", { name: /Matched Scores/i }));

    await waitFor(() => {
      expect(
        screen.getByRole("tab", { name: "Matched Scores (2)" }),
      ).toBeTruthy();
    });
  });
});
