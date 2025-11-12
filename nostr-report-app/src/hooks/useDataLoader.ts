import { useState, useEffect } from "react";
import type {
  ClientData,
  ActivityData,
  PageRankData,
  DailyActiveUsersData,
  WeeklyActiveUsersData,
} from "../types";

interface DataState {
  clientData: ClientData | null;
  activityData: ActivityData | null;
  pagerankData: PageRankData | null;
  dailyActiveUsersData: DailyActiveUsersData | null;
  weeklyActiveUsersData: WeeklyActiveUsersData | null;
  loading: boolean;
  error: string | null;
}

export function useDataLoader() {
  const [state, setState] = useState<DataState>({
    clientData: null,
    activityData: null,
    pagerankData: null,
    dailyActiveUsersData: null,
    weeklyActiveUsersData: null,
    loading: true,
    error: null,
  });

  useEffect(() => {
    async function loadData() {
      try {
        const [
          clientResponse,
          activityResponse,
          pagerankResponse,
          dailyActiveUsersResponse,
          weeklyActiveUsersResponse,
        ] = await Promise.all([
          fetch("/api/client_tags"),
          fetch("/api/activity"),
          fetch("/api/pagerank"),
          fetch("/api/daily_active_users"),
          fetch("/api/weekly_active_users"),
        ]);

        if (
          !clientResponse.ok ||
          !activityResponse.ok ||
          !pagerankResponse.ok ||
          !dailyActiveUsersResponse.ok ||
          !weeklyActiveUsersResponse.ok
        ) {
          throw new Error("Failed to load data files");
        }

        const [
          clientData,
          activityData,
          pagerankData,
          dailyActiveUsersData,
          weeklyActiveUsersData,
        ] = await Promise.all([
          clientResponse.json(),
          activityResponse.json(),
          pagerankResponse.json(),
          dailyActiveUsersResponse.json(),
          weeklyActiveUsersResponse.json(),
        ]);

        setState({
          clientData,
          activityData,
          pagerankData,
          dailyActiveUsersData,
          weeklyActiveUsersData,
          loading: false,
          error: null,
        });
      } catch (error) {
        setState({
          clientData: null,
          activityData: null,
          pagerankData: null,
          dailyActiveUsersData: null,
          weeklyActiveUsersData: null,
          loading: false,
          error:
            error instanceof Error ? error.message : "Unknown error occurred",
        });
      }
    }

    loadData();
  }, []);

  return state;
}
