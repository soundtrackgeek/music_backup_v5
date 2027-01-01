import type { BrowseRow, BrowseView } from "../types";

/** Text typed in the chart heading. It narrows the ranking without renumbering it. */
export type ChartLiveFilters = {
  track: string;
  album: string;
  artist: string;
  year: string;
  genre: string;
};

export type RankedChartRow = { row: BrowseRow; rank: number };

export const emptyChartLiveFilters: ChartLiveFilters = {
  track: "",
  album: "",
  artist: "",
  year: "",
  genre: "",
};

export function chartLiveFilterFields(view: BrowseView): (keyof ChartLiveFilters)[] {
  return view === "tracks"
    ? ["track", "album", "artist", "year", "genre"]
    : ["album", "artist", "year", "genre"];
}

export function hasChartLiveFilters(filters: ChartLiveFilters, view: BrowseView) {
  return chartLiveFilterFields(view).some((field) => filters[field].trim() !== "");
}

/** Ignore case, accents and curly apostrophes, so "beyonce" finds "Beyoncé". */
function foldText(value: string) {
  return value
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .replace(/[‘’`´]/g, "'")
    .toLowerCase()
    .trim();
}

/** Accept the start of a year ("198"), a range ("1980-1989") or an open range ("1980-"). */
function matchesYear(year: number | null, input: string) {
  if (year == null) return false;
  const range = /^(\d{4})\s*[-–]\s*(\d*)$/.exec(input);
  if (!range) return String(year).startsWith(input);
  // An end year that is still being typed leaves the range open.
  const end = range[2].length === 4 ? Number(range[2]) : Infinity;
  return year >= Number(range[1]) && year <= end;
}

/**
 * Number every row by its place in the full chart, then keep the rows that match all filters.
 * `src-tauri/src/db/chart_filter.rs` applies the same rules to rows that are not loaded.
 */
export function filterRankedChartRows(
  rows: BrowseRow[],
  filters: ChartLiveFilters,
  view: BrowseView,
): RankedChartRow[] {
  const ranked = rows.map((row, index) => ({ row, rank: index + 1 }));
  const active = chartLiveFilterFields(view)
    .map((field) => ({ field, text: foldText(filters[field]) }))
    .filter(({ text }) => text !== "");
  if (active.length === 0) return ranked;

  return ranked.filter(({ row }) =>
    active.every(({ field, text }) => {
      if (field === "year") return matchesYear(row.year, text);
      const value = {
        track: row.title,
        album: row.album,
        artist: view === "tracks" ? row.displayArtist : row.albumArtistDisplay,
        genre: row.canonicalGenre,
      }[field];
      return foldText(value ?? "").includes(text);
    }),
  );
}
