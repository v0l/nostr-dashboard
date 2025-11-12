import { useMemo, useState, useEffect } from "react";
import {
  BarChart,
  Bar,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
} from "recharts";
import type { ClientData } from "../types";
import { formatNumber, formatDate } from "../utils/dataUtils";

export function ClientStats() {
  const [clientData, setClientData] = useState<ClientData | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    async function loadData() {
      try {
        const response = await fetch("/api/client_tags");
        if (response.ok) {
          const data = await response.json();
          setClientData(data);
        }
      } catch (err) {
        console.error("Failed to load client data:", err);
      } finally {
        setLoading(false);
      }
    }
    loadData();
  }, []);

  const sortedClients = useMemo(() => {
    return Object.entries(clientData ?? {})
      .sort((a, b) => b[1].sum - a[1].sum)
      .slice(0, 20);
  }, [clientData]);

  const chartData = useMemo(() => {
    return sortedClients.map(([name, stats]) => ({
      name,
      events: stats.sum,
    }));
  }, [sortedClients]);

  if (loading || !clientData) {
    return (
      <div className="bg-neutral-800 rounded-lg shadow-lg p-4 mb-4 border border-neutral-700">
        <div className="text-center text-neutral-300">
          Loading client data...
        </div>
      </div>
    );
  }

  return (
    <div className="bg-neutral-800 rounded-lg shadow-lg p-4 mb-4 border border-neutral-700">
      <div className="flex justify-between items-center border-b-2 border-neutral-600 pb-2 mb-3">
        <h2 className="text-xl font-bold text-neutral-100">
          Client Statistics
        </h2>
        <a
          href="/api/client_tags"
          target="_blank"
          rel="noopener noreferrer"
          className="text-xs text-purple-400 hover:text-purple-300"
        >
          client_tags.json
        </a>
      </div>

      <div className="mb-4">
        <h3 className="text-sm font-semibold text-neutral-300 mb-2">
          Top Clients by Event Count
        </h3>
        <div style={{ height: "500px" }}>
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={chartData} layout="vertical">
              <CartesianGrid
                strokeDasharray="3 3"
                stroke="rgba(163, 163, 163, 0.1)"
              />
              <XAxis type="number" stroke="rgb(163, 163, 163)" />
              <YAxis
                dataKey="name"
                type="category"
                stroke="rgb(163, 163, 163)"
                width={100}
              />
              <Tooltip
                contentStyle={{
                  backgroundColor: "rgb(38, 38, 38)",
                  border: "1px solid rgb(82, 82, 82)",
                }}
                labelStyle={{ color: "rgb(212, 212, 212)" }}
              />
              <Bar dataKey="events" fill="rgba(99, 102, 241, 0.8)" />
            </BarChart>
          </ResponsiveContainer>
        </div>
      </div>

      <h3 className="text-sm font-semibold text-neutral-300 mb-2">
        Detailed Client Information
      </h3>
      <div className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="bg-neutral-700 text-neutral-100 border-b border-neutral-600">
            <tr>
              <th className="p-2 text-left">Client</th>
              <th className="p-2 text-left">Events</th>
              <th className="p-2 text-left">Last Activity</th>
              <th className="p-2 text-left">Kinds</th>
            </tr>
          </thead>
          <tbody>
            {sortedClients.map(([name, stats]) => {
              const kindsEntries = Object.entries(stats.kinds).sort(
                (a, b) => b[1] - a[1],
              );
              let kindsStr;
              if (kindsEntries.length === 0) {
                kindsStr = "N/A";
              } else if (kindsEntries.length <= 3) {
                kindsStr = kindsEntries.map(([kind]) => kind).join(", ");
              } else {
                const topThree = kindsEntries
                  .slice(0, 3)
                  .map(([kind]) => kind)
                  .join(", ");
                const remaining = kindsEntries.length - 3;
                kindsStr = `${topThree} + ${remaining} more`;
              }

              return (
                <tr
                  key={name}
                  className="border-b border-neutral-700 hover:bg-neutral-700/50"
                >
                  <td className="p-2 font-semibold text-neutral-200">{name}</td>
                  <td className="p-2 text-neutral-300">
                    {formatNumber(stats.sum)}
                  </td>
                  <td className="p-2 text-neutral-400 text-xs">
                    {formatDate(stats.last_note)}
                  </td>
                  <td className="p-2 text-xs text-neutral-400">{kindsStr}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}
