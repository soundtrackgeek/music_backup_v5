import { X } from "lucide-react";
import {
  chartLiveFilterFields,
  emptyChartLiveFilters,
  hasChartLiveFilters,
  type ChartLiveFilters,
} from "../../app/chartLiveFilters";
import type { BrowseView } from "../../types";

const fieldLabels: Record<keyof ChartLiveFilters, string> = {
  track: "Track",
  album: "Album",
  artist: "Artist",
  year: "Year",
  genre: "Genre",
};

export function ChartLiveFilterBar({
  view,
  filters,
  onChange,
}: {
  view: BrowseView;
  filters: ChartLiveFilters;
  onChange: (filters: ChartLiveFilters) => void;
}) {
  return (
    <div className="chart-live-filters" role="group" aria-label="Filter shown rows, keeping their rank">
      {chartLiveFilterFields(view).map((field) => (
        <input
          className={`chart-live-filter-${field}`}
          key={field}
          type="text"
          value={filters[field]}
          placeholder={fieldLabels[field]}
          aria-label={`Filter shown rows by ${field}`}
          title={field === "year" ? "A year or a range, for example 2026 or 1980-1989" : undefined}
          onChange={(event) => onChange({ ...filters, [field]: event.target.value })}
        />
      ))}
      <button
        className="icon-button"
        type="button"
        aria-label="Clear row filters"
        title="Clear row filters"
        disabled={!hasChartLiveFilters(filters, view)}
        onClick={() => onChange(emptyChartLiveFilters)}
      >
        <X size={16} />
      </button>
    </div>
  );
}
