import { useState, useEffect } from "react";
import type { ClientData, ActivityData, PageRankData } from "../types";
import { formatNumber, formatSats, parseCounter } from "../utils/dataUtils";

export function OverviewStats() {
  const [clientData, setClientData] = useState<ClientData | null>(null);
  const [activityData, setActivityData] = useState<ActivityData | null>(null);
  const [pagerankData, setPagerankData] = useState<PageRankData | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    async function loadData() {
      try {
        const [clientResponse, activityResponse, pagerankResponse] =
          await Promise.all([
            fetch("/api/client_tags"),
            fetch("/api/activity"),
            fetch("/api/pagerank"),
          ]);

        if (clientResponse.ok && activityResponse.ok && pagerankResponse.ok) {
          const [client, activity, pagerank] = await Promise.all([
            clientResponse.json(),
            activityResponse.json(),
            pagerankResponse.json(),
          ]);
          setClientData(client);
          setActivityData(activity);
          setPagerankData(pagerank);
        }
      } catch (err) {
        console.error("Failed to load data:", err);
      } finally {
        setLoading(false);
      }
    }
    loadData();
  }, []);

  if (loading || !clientData || !activityData || !pagerankData) {
    return null;
  }
  const totalClients = Object.keys(clientData).length;
  const totalEvents = Object.values(clientData).reduce(
    (sum, client) => sum + client.sum,
    0,
  );
  const totalDays = Object.keys(activityData).length;

  let totalZaps = 0;
  let totalTrusted = 0;
  let totalNotTrusted = 0;

  Object.values(activityData).forEach((day) => {
    const zaps = parseCounter(day.zaps_value);
    totalZaps += zaps.trusted + zaps.not_trusted;
    Object.values(day.kinds).forEach((kind) => {
      const counts = parseCounter(kind);
      totalTrusted += counts.trusted;
      totalNotTrusted += counts.not_trusted;
    });
  });

  // Get top client by events
  const topClient = Object.entries(clientData).sort(
    (a, b) => b[1].sum - a[1].sum,
  )[0];

  // Calculate average events per day
  const avgEventsPerDay =
    totalDays > 0 ? Math.round(totalTrusted / totalDays) : 0;

  // Calculate trust ratio
  const trustRatio =
    totalTrusted + totalNotTrusted > 0
      ? ((totalTrusted / (totalTrusted + totalNotTrusted)) * 100).toFixed(1)
      : "0";

  // Total ranked users
  const totalRankedUsers = pagerankData.length;

  const stats = [
    {
      label: "Total Clients",
      value: formatNumber(totalClients),
      highlight: false,
    },
    {
      label: "Total Events",
      value: formatNumber(totalEvents),
      highlight: false,
    },
    { label: "Days Tracked", value: formatNumber(totalDays), highlight: false },
    { label: "Total Zaps", value: formatSats(totalZaps), highlight: false },
    {
      label: "Trusted Events",
      value: formatNumber(totalTrusted),
      highlight: false,
    },
    {
      label: "Untrusted Events",
      value: formatNumber(totalNotTrusted),
      highlight: false,
    },
    {
      label: "Ranked Users",
      value: formatNumber(totalRankedUsers),
      highlight: false,
    },
    {
      label: "Top Client",
      value: topClient ? topClient[0] : "N/A",
      highlight: false,
    },
    {
      label: "Avg Events/Day",
      value: formatNumber(avgEventsPerDay),
      highlight: false,
    },
    { label: "Trusted Ratio", value: `${trustRatio}%`, highlight: true },
  ];

  return (
    <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6 gap-3 mb-4">
      {stats.map((stat) => (
        <div
          key={stat.label}
          className={`border text-neutral-100 p-3 rounded-lg text-center ${
            stat.highlight
              ? "bg-purple-900/20 border-purple-700"
              : "bg-neutral-700 border-neutral-600"
          }`}
        >
          <div className="text-2xl font-bold">{stat.value}</div>
          <div className="text-xs text-neutral-400">{stat.label}</div>
        </div>
      ))}
    </div>
  );
}
