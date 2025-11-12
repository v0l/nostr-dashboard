import { useState, useMemo } from "react";
import type { ActivityData, DateRange, TimeRangeOption } from "../types";

export function useTimeRange(activityData: ActivityData | null) {
  const [currentTimeRange, setCurrentTimeRange] = useState<TimeRangeOption>(30);
  const [customDateRange, setCustomDateRange] = useState<DateRange | null>(
    null,
  );

  const filteredActivityData = useMemo(() => {
    if (!activityData) return {};

    const now = Math.floor(Date.now() / 1000);
    const filtered: ActivityData = {};

    // Handle "All Time" case
    if (currentTimeRange === null) {
      Object.entries(activityData).forEach(([timestamp, data]) => {
        const ts = parseInt(timestamp);
        if (ts <= now) {
          filtered[timestamp] = data;
        }
      });
      return filtered;
    }

    // Handle custom date range
    if (currentTimeRange === "custom" && customDateRange) {
      Object.entries(activityData).forEach(([timestamp, data]) => {
        const ts = parseInt(timestamp);
        if (
          ts >= customDateRange.start &&
          ts <= Math.min(customDateRange.end, now)
        ) {
          filtered[timestamp] = data;
        }
      });
      return filtered;
    }

    // Handle preset time ranges
    if (typeof currentTimeRange === "number") {
      const cutoffTimestamp = now - currentTimeRange * 24 * 60 * 60;
      Object.entries(activityData).forEach(([timestamp, data]) => {
        const ts = parseInt(timestamp);
        if (ts >= cutoffTimestamp && ts <= now) {
          filtered[timestamp] = data;
        }
      });
    }

    return filtered;
  }, [activityData, currentTimeRange, customDateRange]);

  const setTimeRange = (range: TimeRangeOption) => {
    setCurrentTimeRange(range);
    if (range !== "custom") {
      setCustomDateRange(null);
    }
  };

  const applyCustomRange = (start: number, end: number) => {
    setCustomDateRange({ start, end });
    setCurrentTimeRange("custom");
  };

  return {
    currentTimeRange,
    customDateRange,
    filteredActivityData,
    setTimeRange,
    setCustomDateRange,
    applyCustomRange,
  };
}
