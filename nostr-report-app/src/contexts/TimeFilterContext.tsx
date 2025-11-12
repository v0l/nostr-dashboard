import {
  createContext,
  useContext,
  useState,
  useMemo,
  useEffect,
  type ReactNode,
} from "react";
import type { ActivityData, DateRange, TimeRangeOption } from "../types";

interface TimeFilterContextType {
  currentTimeRange: TimeRangeOption;
  customDateRange: DateRange | null;
  filteredActivityData: ActivityData;
  setTimeRange: (range: TimeRangeOption) => void;
  applyCustomRange: (start: number, end: number) => void;
  loading: boolean;
}

const TimeFilterContext = createContext<TimeFilterContextType | undefined>(
  undefined,
);

interface TimeFilterProviderProps {
  children: ReactNode;
}

export function TimeFilterProvider({ children }: TimeFilterProviderProps) {
  const [currentTimeRange, setCurrentTimeRange] =
    useState<TimeRangeOption>(180);
  const [customDateRange, setCustomDateRange] = useState<DateRange | null>(
    null,
  );
  const [activityData, setActivityData] = useState<ActivityData | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    async function loadData() {
      try {
        const response = await fetch("/api/activity");
        if (response.ok) {
          const data = await response.json();
          setActivityData(data);
        }
      } catch (err) {
        console.error("Failed to load activity data:", err);
      } finally {
        setLoading(false);
      }
    }
    loadData();
  }, []);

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

  const value = {
    currentTimeRange,
    customDateRange,
    filteredActivityData,
    setTimeRange,
    applyCustomRange,
    loading,
  };

  return (
    <TimeFilterContext.Provider value={value}>
      {children}
    </TimeFilterContext.Provider>
  );
}

export function useTimeFilter() {
  const context = useContext(TimeFilterContext);
  if (context === undefined) {
    throw new Error("useTimeFilter must be used within a TimeFilterProvider");
  }
  return context;
}
