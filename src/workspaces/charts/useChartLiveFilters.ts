import { useEffect, useMemo, useRef, useState } from "react";
import {
  emptyChartLiveFilters,
  filterRankedChartRows,
  hasChartLiveFilters,
  type ChartLiveFilters,
  type RankedChartRow,
} from "../../app/chartLiveFilters";
import { filterChart } from "../../backend";
import type { BrowseRequest, BrowseResponse } from "../../types";

type FullMatches = {
  response: BrowseResponse;
  filters: ChartLiveFilters;
  rows: RankedChartRow[];
  total: number;
};

/**
 * Filter the whole ranking, not only the rows loaded by the chart limit. Loaded rows are
 * filtered at once; when the chart is longer than that, the backend searches the rest.
 */
export function useChartLiveFilters(
  request: BrowseRequest,
  response: BrowseResponse | null,
  isChartLoading: boolean,
) {
  const [filters, setFilters] = useState(emptyChartLiveFilters);
  const [fullMatches, setFullMatches] = useState<FullMatches | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const queue = useRef<Promise<unknown>>(Promise.resolve());

  const active = response != null && hasChartLiveFilters(filters, response.view);
  const needsFullSearch = active && response.total > response.rows.length;

  useEffect(() => {
    setError(null);
    if (!needsFullSearch || isChartLoading) return;
    let cancelled = false;
    const timer = window.setTimeout(() => {
      // One search at a time: a running query cannot be cancelled, so fast typing
      // would otherwise occupy every catalog reader. Superseded searches never start.
      queue.current = queue.current.then(async () => {
        if (cancelled) return;
        try {
          const result = await filterChart(request, filters);
          if (!cancelled) setFullMatches({ response, filters, ...result });
        } catch (searchError) {
          if (!cancelled) {
            setError(searchError instanceof Error ? searchError.message : String(searchError));
          }
        }
      });
    }, 250);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [request, response, filters, needsFullSearch, isChartLoading, attempt]);

  const loadedMatches = useMemo(
    () => (response ? filterRankedChartRows(response.rows, filters, response.view) : []),
    [response, filters],
  );
  // While the next search runs, keep the previous full result instead of flashing empty.
  const full = needsFullSearch && fullMatches?.response === response ? fullMatches : null;

  return {
    filters,
    setFilters,
    active,
    rows: full?.rows ?? loadedMatches,
    matchTotal: full?.total ?? loadedMatches.length,
    isSearching: needsFullSearch && !error && full?.filters !== filters,
    error,
    retry: () => setAttempt((previous) => previous + 1),
  };
}
