import { describe, expect, it } from "vitest";
import type { BrowseRow, BrowseView } from "../types";
import { emptyChartLiveFilters, filterRankedChartRows, type ChartLiveFilters } from "./chartLiveFilters";

const rows = [
  { title: "Halo", album: "I Am", displayArtist: "Beyoncé", albumArtistDisplay: "Beyoncé", year: 2008, canonicalGenre: "Pop" },
  { title: "Theme", album: "Tales From ’85", displayArtist: "Brad Breeck", albumArtistDisplay: "Various Artists", year: 1985, canonicalGenre: "TV" },
  { title: null, album: null, displayArtist: null, albumArtistDisplay: null, year: null, canonicalGenre: null },
  { title: "Run", album: "Runner", displayArtist: "Brad Breeck", albumArtistDisplay: "Brad Breeck", year: 1989, canonicalGenre: "TV" },
] as BrowseRow[];

function ranks(filters: Partial<ChartLiveFilters>, view: BrowseView = "albums") {
  return filterRankedChartRows(rows, { ...emptyChartLiveFilters, ...filters }, view).map(({ rank }) => rank);
}

describe("filterRankedChartRows", () => {
  it("keeps every row when the filters are blank", () => {
    expect(ranks({ album: "  " })).toEqual([1, 2, 3, 4]);
  });

  it("keeps original ranks and combines filters", () => {
    expect(ranks({ genre: "tv" })).toEqual([2, 4]);
    expect(ranks({ genre: "tv", album: "run" })).toEqual([4]);
  });

  it("ignores accents and apostrophe style", () => {
    expect(ranks({ artist: "beyonce" })).toEqual([1]);
    expect(ranks({ album: "from '85" })).toEqual([2]);
  });

  it("matches partial years and ranges", () => {
    expect(ranks({ year: "198" })).toEqual([2, 4]);
    expect(ranks({ year: "1980-1985" })).toEqual([2]);
    expect(ranks({ year: "1986-" })).toEqual([1, 4]);
    expect(ranks({ year: "1986-19" })).toEqual([1, 4]);
  });

  it("uses the track artist for tracks and ignores the track filter for albums", () => {
    expect(ranks({ artist: "breeck" }, "tracks")).toEqual([2, 4]);
    expect(ranks({ artist: "breeck" })).toEqual([4]);
    expect(ranks({ track: "halo" }, "tracks")).toEqual([1]);
    expect(ranks({ track: "halo" })).toEqual([1, 2, 3, 4]);
  });
});
