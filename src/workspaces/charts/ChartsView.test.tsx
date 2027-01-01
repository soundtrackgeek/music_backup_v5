import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { createChartConfig } from "../../app/requests";
import type { BrowseRow } from "../../types";
import { ChartsView } from "./ChartsView";

vi.mock("../../components/NaturalLanguageQueryPanel", () => ({ NaturalLanguageQueryPanel: () => null }));
vi.mock("../../components/CurrentViewQuestionPanel", () => ({ CurrentViewQuestionPanel: () => null }));

const rows = [
  { id: "1", albumId: "1", album: "War Machine", albumArtistDisplay: "Dmitri Golovko", year: 2026, canonicalGenre: "Sci-Fi" },
  { id: "2", albumId: "2", album: "Replaced", albumArtistDisplay: "Igor Gritsay", year: 2026, canonicalGenre: "Video Game" },
  { id: "3", albumId: "3", album: "Avatar: Season 2", albumArtistDisplay: "Takeshi Furukawa", year: 2027, canonicalGenre: "TV" },
] as BrowseRow[];

function renderCharts(viewMode: string) {
  const model = {
    chartConfig: { ...createChartConfig("albums"), viewMode },
    chartResponse: { view: "albums", rows, total: 248 },
    chartTotal: 248,
    chartRows: rows.length,
    savedCharts: [],
    genreSuggestionOptions: [],
    originCountryOptions: [],
    settings: { countryFlagDisplay: "flag" },
    currentChartCompletenessRange: { min: 100, max: 100 },
    currentChartGridCoverSize: 180,
    chartTableSort: null,
    setChartConfig: vi.fn(),
    setChartTableSort: vi.fn(),
    updateChartFilters: vi.fn(),
  };
  render(<ChartsView model={model as unknown as Parameters<typeof ChartsView>[0]["model"]} />);
  return model;
}

describe("ChartsView live filters", () => {
  it.each([["table", "3"], ["compact", "3"], ["grid", "#3"]])(
    "keeps the chart rank in %s view",
    (viewMode, rank) => {
      const model = renderCharts(viewMode);

      fireEvent.change(screen.getByLabelText("Filter shown rows by album"), { target: { value: "avatar" } });

      expect(screen.getByText("1 of 3 shown rows match")).toBeTruthy();
      expect(screen.getByText("Avatar: Season 2")).toBeTruthy();
      expect(screen.queryByText("War Machine")).toBeNull();
      const results = screen.getByRole("region", { name: "Chart results" });
      expect([...results.querySelectorAll("*")].some((node) => node.textContent === rank)).toBe(true);
      expect(model.setChartConfig).not.toHaveBeenCalled();
      expect(model.updateChartFilters).not.toHaveBeenCalled();
    },
  );

  it("explains an empty result and restores the chart on clear", () => {
    renderCharts("table");

    fireEvent.change(screen.getByLabelText("Filter shown rows by artist"), { target: { value: "nobody" } });
    expect(screen.getByText("No shown albums match these filters.")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Clear row filters" }));
    expect(screen.getByText("3 shown from 248 matches")).toBeTruthy();
    expect(screen.getByText("War Machine")).toBeTruthy();
  });
});
