import { useMemo, useState, useEffect } from "react";
import {
  LineChart,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
} from "recharts";
import type { DailyActiveUsersData, WeeklyActiveUsersData } from "../types";
import { parseCounter, formatDate } from "../utils/dataUtils";
import { useTimeFilter } from "../contexts/TimeFilterContext";

export function ActiveUsersStats() {
  const { currentTimeRange, customDateRange } = useTimeFilter();
  const [dailyActiveUsersData, setDailyActiveUsersData] =
    useState<DailyActiveUsersData>([]);
  const [weeklyActiveUsersData, setWeeklyActiveUsersData] =
    useState<WeeklyActiveUsersData>([]);
  const [loading, setLoading] = useState(true);
  const [hiddenLines, setHiddenLines] = useState<Record<string, boolean>>({
    untrusted: true,
  });

  useEffect(() => {
    async function loadData() {
      try {
        const [dailyResponse, weeklyResponse] = await Promise.all([
          fetch("/api/daily_active_users"),
          fetch("/api/weekly_active_users"),
        ]);

        if (dailyResponse.ok && weeklyResponse.ok) {
          const [daily, weekly] = await Promise.all([
            dailyResponse.json(),
            weeklyResponse.json(),
          ]);
          setDailyActiveUsersData(daily);
          setWeeklyActiveUsersData(weekly);
        }
      } catch (err) {
        console.error("Failed to load active users data:", err);
      } finally {
        setLoading(false);
      }
    }
    loadData();
  }, []);

  const filteredDailyData = useMemo(() => {
    const now = Math.floor(Date.now() / 1000);

    // Handle "All Time" case
    if (currentTimeRange === null) {
      return dailyActiveUsersData.filter((entry) => entry.date <= now);
    }

    // Handle custom date range
    if (currentTimeRange === "custom" && customDateRange) {
      return dailyActiveUsersData.filter(
        (entry) =>
          entry.date >= customDateRange.start &&
          entry.date <= Math.min(customDateRange.end, now),
      );
    }

    // Handle preset time ranges
    if (typeof currentTimeRange === "number") {
      const cutoffTimestamp = now - currentTimeRange * 24 * 60 * 60;
      return dailyActiveUsersData.filter(
        (entry) => entry.date >= cutoffTimestamp && entry.date <= now,
      );
    }

    return dailyActiveUsersData;
  }, [dailyActiveUsersData, currentTimeRange, customDateRange]);

  const filteredWeeklyData = useMemo(() => {
    const now = Math.floor(Date.now() / 1000);

    // Handle "All Time" case
    if (currentTimeRange === null) {
      return weeklyActiveUsersData.filter((entry) => entry.week_start <= now);
    }

    // Handle custom date range
    if (currentTimeRange === "custom" && customDateRange) {
      return weeklyActiveUsersData.filter(
        (entry) =>
          entry.week_start >= customDateRange.start &&
          entry.week_start <= Math.min(customDateRange.end, now),
      );
    }

    // Handle preset time ranges
    if (typeof currentTimeRange === "number") {
      const cutoffTimestamp = now - currentTimeRange * 24 * 60 * 60;
      return weeklyActiveUsersData.filter(
        (entry) =>
          entry.week_start >= cutoffTimestamp && entry.week_start <= now,
      );
    }

    return weeklyActiveUsersData;
  }, [weeklyActiveUsersData, currentTimeRange, customDateRange]);

  const currentStats = useMemo(() => {
    // Get the most recent data point
    const latestDaily = filteredDailyData[filteredDailyData.length - 1];
    const latestWeekly = filteredWeeklyData[filteredWeeklyData.length - 1];

    if (!latestDaily || !latestWeekly) {
      return {
        dailyTrusted: 0,
        dailyUntrusted: 0,
        weeklyTrusted: 0,
        weeklyUntrusted: 0,
      };
    }

    const dailyParsed = parseCounter(latestDaily.users);
    const weeklyParsed = parseCounter(latestWeekly.users);

    return {
      dailyTrusted: dailyParsed.trusted,
      dailyUntrusted: dailyParsed.not_trusted,
      weeklyTrusted: weeklyParsed.trusted,
      weeklyUntrusted: weeklyParsed.not_trusted,
    };
  }, [filteredDailyData, filteredWeeklyData]);

  const dailyChartData = useMemo(() => {
    return filteredDailyData.map((entry) => {
      const parsed = parseCounter(entry.users);
      return {
        date: formatDate(entry.date),
        trusted: parsed.trusted,
        untrusted: parsed.not_trusted,
      };
    });
  }, [filteredDailyData]);

  const weeklyChartData = useMemo(() => {
    return filteredWeeklyData.map((entry) => {
      const parsed = parseCounter(entry.users);
      return {
        date: formatDate(entry.week_start),
        trusted: parsed.trusted,
        untrusted: parsed.not_trusted,
      };
    });
  }, [filteredWeeklyData]);

  const handleLegendClick = (e: any) => {
    if (e.dataKey) {
      setHiddenLines((prev) => ({
        ...prev,
        [e.dataKey]: !prev[e.dataKey],
      }));
    }
  };

  if (loading) {
    return (
      <div className="bg-neutral-800 rounded-lg shadow-lg p-4 mb-4 border border-neutral-700">
        <div className="text-center text-neutral-300">
          Loading active users data...
        </div>
      </div>
    );
  }

  return (
    <div className="bg-neutral-800 rounded-lg shadow-lg p-4 mb-4 border border-neutral-700">
      <div className="flex justify-between items-start border-b-2 border-neutral-600 pb-2 mb-3">
        <div>
          <h2 className="text-xl font-bold text-neutral-100">
            Active Users Overview
          </h2>
          <p className="text-xs text-neutral-400 mt-1">
            Tracking trusted daily and weekly active user counts across the
            Nostr network
          </p>
        </div>
        <div className="flex gap-2 text-xs">
          <a
            href="/api/daily_active_users"
            target="_blank"
            rel="noopener noreferrer"
            className="text-purple-400 hover:text-purple-300"
          >
            daily.json
          </a>
          <span className="text-neutral-600">|</span>
          <a
            href="/api/weekly_active_users"
            target="_blank"
            rel="noopener noreferrer"
            className="text-purple-400 hover:text-purple-300"
          >
            weekly.json
          </a>
        </div>
      </div>

      {/* Current Stats Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4 mb-6">
        <div className="bg-neutral-700 rounded-lg p-4 border border-neutral-600">
          <div className="text-sm text-neutral-400 mb-1">
            Daily Active Users
          </div>
          <div className="flex items-baseline gap-3">
            <div className="text-3xl font-bold text-green-400">
              {currentStats.dailyTrusted.toLocaleString()}
            </div>
            <div className="text-xl text-pink-400">
              {currentStats.dailyUntrusted.toLocaleString()}
            </div>
          </div>
          <div className="text-xs text-neutral-500 mt-1">
            <span className="text-green-400">Trusted</span> /{" "}
            <span className="text-pink-400">Untrusted</span> · Most recent day
          </div>
        </div>
        <div className="bg-neutral-700 rounded-lg p-4 border border-neutral-600">
          <div className="text-sm text-neutral-400 mb-1">
            Weekly Active Users
          </div>
          <div className="flex items-baseline gap-3">
            <div className="text-3xl font-bold text-green-400">
              {currentStats.weeklyTrusted.toLocaleString()}
            </div>
            <div className="text-xl text-pink-400">
              {currentStats.weeklyUntrusted.toLocaleString()}
            </div>
          </div>
          <div className="text-xs text-neutral-500 mt-1">
            <span className="text-green-400">Trusted</span> /{" "}
            <span className="text-pink-400">Untrusted</span> · Most recent week
          </div>
        </div>
      </div>

      {/* Daily Active Users Chart */}
      <div className="mb-6">
        <h3 className="text-sm font-semibold text-neutral-300 mb-3">
          Daily Active Users Over Time
        </h3>
        <div
          className="bg-neutral-900 rounded-lg p-3 border border-neutral-600"
          style={{ height: "300px" }}
        >
          <ResponsiveContainer width="100%" height="100%">
            <LineChart data={dailyChartData}>
              <CartesianGrid
                strokeDasharray="3 3"
                stroke="rgba(163, 163, 163, 0.1)"
              />
              <XAxis
                dataKey="date"
                stroke="rgb(163, 163, 163)"
                angle={-45}
                textAnchor="end"
                height={80}
              />
              <YAxis stroke="rgb(163, 163, 163)" />
              <Tooltip
                contentStyle={{
                  backgroundColor: "rgb(38, 38, 38)",
                  border: "1px solid rgb(82, 82, 82)",
                }}
                labelStyle={{ color: "rgb(212, 212, 212)" }}
              />
              <Legend
                wrapperStyle={{
                  color: "rgb(212, 212, 212)",
                  cursor: "pointer",
                }}
                onClick={handleLegendClick}
              />
              <Line
                type="monotone"
                dataKey="trusted"
                name="Trusted Users"
                dot={false}
                stroke="rgb(34, 197, 94)"
                fill="rgba(34, 197, 94, 0.1)"
                strokeWidth={2}
                hide={hiddenLines["trusted"]}
              />
              <Line
                type="monotone"
                dataKey="untrusted"
                name="Untrusted Users"
                dot={false}
                stroke="rgba(236, 72, 153, 1)"
                fill="rgba(236, 72, 153, 0.1)"
                strokeWidth={2}
                hide={hiddenLines["untrusted"]}
              />
            </LineChart>
          </ResponsiveContainer>
        </div>
      </div>

      {/* Weekly Active Users Chart */}
      <div>
        <h3 className="text-sm font-semibold text-neutral-300 mb-3">
          Weekly Active Users Over Time
        </h3>
        <div
          className="bg-neutral-900 rounded-lg p-3 border border-neutral-600"
          style={{ height: "300px" }}
        >
          <ResponsiveContainer width="100%" height="100%">
            <LineChart data={weeklyChartData}>
              <CartesianGrid
                strokeDasharray="3 3"
                stroke="rgba(163, 163, 163, 0.1)"
              />
              <XAxis
                dataKey="date"
                stroke="rgb(163, 163, 163)"
                angle={-45}
                textAnchor="end"
                height={80}
              />
              <YAxis stroke="rgb(163, 163, 163)" />
              <Tooltip
                contentStyle={{
                  backgroundColor: "rgb(38, 38, 38)",
                  border: "1px solid rgb(82, 82, 82)",
                }}
                labelStyle={{ color: "rgb(212, 212, 212)" }}
              />
              <Legend
                wrapperStyle={{
                  color: "rgb(212, 212, 212)",
                  cursor: "pointer",
                }}
                onClick={handleLegendClick}
              />
              <Line
                type="monotone"
                dataKey="trusted"
                stroke="rgb(34, 197, 94)"
                fill="rgba(34, 197, 94, 0.1)"
                strokeWidth={2}
                name="Trusted Users"
                dot={false}
                hide={hiddenLines["trusted"]}
              />
              <Line
                type="monotone"
                dataKey="untrusted"
                stroke="rgba(236, 72, 153, 1)"
                fill="rgba(236, 72, 153, 0.1)"
                strokeWidth={2}
                name="Untrusted Users"
                dot={false}
                hide={hiddenLines["untrusted"]}
              />
            </LineChart>
          </ResponsiveContainer>
        </div>
      </div>
    </div>
  );
}
