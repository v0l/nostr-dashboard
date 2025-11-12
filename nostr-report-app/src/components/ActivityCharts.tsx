import { useMemo, useState } from "react";
import {
  LineChart,
  Line,
  BarChart,
  Bar,
  PieChart,
  Pie,
  Cell,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
} from "recharts";
import { formatDate, parseCounter } from "../utils/dataUtils";
import { useTimeFilter } from "../contexts/TimeFilterContext";

export function ActivityCharts() {
  const { filteredActivityData } = useTimeFilter();
  const [hiddenLines, setHiddenLines] = useState<Record<string, boolean>>({
    untrusted: true,
  });
  const sortedDates = useMemo(() => {
    return Object.entries(filteredActivityData).sort(
      (a, b) => parseInt(a[0]) - parseInt(b[0]),
    );
  }, [filteredActivityData]);

  const activityChartData = useMemo(() => {
    return sortedDates.map(([date, data]) => {
      const trustedCount = Object.values(data.kinds).reduce((sum, kind) => {
        const counts = parseCounter(kind);
        return sum + counts.trusted;
      }, 0);

      const notTrustedCount = Object.values(data.kinds).reduce((sum, kind) => {
        const counts = parseCounter(kind);
        return sum + counts.not_trusted;
      }, 0);

      return {
        date: formatDate(parseInt(date)),
        trusted: trustedCount,
        untrusted: notTrustedCount,
      };
    });
  }, [sortedDates]);

  const zapsChartData = useMemo(() => {
    return sortedDates.map(([date, data]) => {
      const zaps = parseCounter(data.zaps_value);
      return {
        date: formatDate(parseInt(date)),
        trusted: zaps.trusted,
        untrusted: zaps.not_trusted,
      };
    });
  }, [sortedDates]);

  const kindsChartData = useMemo(() => {
    const counts: Record<string, { trusted: number; untrusted: number }> = {};

    sortedDates.forEach(([, data]) => {
      Object.entries(data.kinds).forEach(([kind, countsStr]) => {
        if (!counts[kind]) {
          counts[kind] = { trusted: 0, untrusted: 0 };
        }
        const parsed = parseCounter(countsStr);
        counts[kind].trusted += parsed.trusted;
        counts[kind].untrusted += parsed.not_trusted;
      });
    });

    return Object.entries(counts)
      .sort(
        (a, b) =>
          b[1].trusted + b[1].untrusted - (a[1].trusted + a[1].untrusted),
      )
      .slice(0, 15)
      .map(([kind, counts]) => ({
        kind: `Kind ${kind}`,
        trusted: counts.trusted,
        untrusted: counts.untrusted,
      }));
  }, [sortedDates]);

  const trustChartData = useMemo(() => {
    const totalTrusted = activityChartData.reduce(
      (sum, d) => sum + d.trusted,
      0,
    );
    const totalUntrusted = activityChartData.reduce(
      (sum, d) => sum + d.untrusted,
      0,
    );

    return [
      { name: "Trusted", value: totalTrusted },
      { name: "Untrusted", value: totalUntrusted },
    ];
  }, [activityChartData]);

  const COLORS = ["rgba(99, 102, 241, 0.8)", "rgba(236, 72, 153, 0.8)"];

  const handleLegendClick = (e: any) => {
    if (e.dataKey) {
      setHiddenLines((prev) => ({
        ...prev,
        [e.dataKey]: !prev[e.dataKey],
      }));
    }
  };

  return (
    <div className="bg-neutral-800 rounded-lg shadow-lg p-4 mb-4 border border-neutral-700">
      <div className="flex items-center justify-between border-b-2 border-neutral-600 pb-2 mb-3">
        <h2 className="text-xl font-bold text-neutral-100">
          Activity Over Time
        </h2>
        <a
          href="/activity.json"
          target="_blank"
          rel="noopener noreferrer"
          className="text-xs text-purple-400 hover:text-purple-300"
        >
          activity.json
        </a>
      </div>

      <div className="mb-4">
        <h3 className="text-sm font-semibold text-neutral-300 mb-2">
          Daily Event Count
        </h3>
        <div style={{ height: "350px" }}>
          <ResponsiveContainer width="100%" height="100%">
            <LineChart data={activityChartData}>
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
                stroke="rgba(99, 102, 241, 1)"
                strokeWidth={2}
                name="Trusted Events"
                dot={false}
                hide={hiddenLines["trusted"]}
              />
              <Line
                type="monotone"
                dataKey="untrusted"
                stroke="rgba(236, 72, 153, 1)"
                strokeWidth={2}
                name="Untrusted Events"
                dot={false}
                hide={hiddenLines["untrusted"]}
              />
            </LineChart>
          </ResponsiveContainer>
        </div>
      </div>

      <div className="mb-4">
        <h3 className="text-sm font-semibold text-neutral-300 mb-2">
          Daily Zaps Value (Sats)
        </h3>
        <div style={{ height: "350px" }}>
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={zapsChartData}>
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
              <Bar
                dataKey="trusted"
                stackId="a"
                fill="rgba(99, 102, 241, 0.8)"
                name="Trusted Zaps"
                hide={hiddenLines["trusted"]}
              />
              <Bar
                dataKey="untrusted"
                stackId="a"
                fill="rgba(236, 72, 153, 0.8)"
                name="Untrusted Zaps"
                hide={hiddenLines["untrusted"]}
              />
            </BarChart>
          </ResponsiveContainer>
        </div>
      </div>

      <div className="grid md:grid-cols-2 gap-4">
        <div>
          <h3 className="text-sm font-semibold text-neutral-300 mb-2">
            Event Kinds Distribution
          </h3>
          <div style={{ height: "350px" }}>
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={kindsChartData}>
                <CartesianGrid
                  strokeDasharray="3 3"
                  stroke="rgba(163, 163, 163, 0.1)"
                />
                <XAxis
                  dataKey="kind"
                  stroke="rgb(163, 163, 163)"
                  angle={-45}
                  textAnchor="end"
                  height={100}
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
                <Bar
                  dataKey="trusted"
                  fill="rgba(99, 102, 241, 0.8)"
                  name="Trusted"
                  hide={hiddenLines["trusted"]}
                />
                <Bar
                  dataKey="untrusted"
                  fill="rgba(236, 72, 153, 0.8)"
                  name="Untrusted"
                  hide={hiddenLines["untrusted"]}
                />
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>
        <div>
          <h3 className="text-sm font-semibold text-neutral-300 mb-2">
            Trust Distribution
          </h3>
          <div style={{ height: "350px" }}>
            <ResponsiveContainer width="100%" height="100%">
              <PieChart>
                <Pie
                  data={trustChartData}
                  cx="50%"
                  cy="50%"
                  labelLine={false}
                  label={({ name, percent }) =>
                    `${name}: ${((percent || 0) * 100).toFixed(0)}%`
                  }
                  outerRadius={100}
                  fill="#8884d8"
                  dataKey="value"
                >
                  {trustChartData.map((_, index) => (
                    <Cell
                      key={`cell-${index}`}
                      fill={COLORS[index % COLORS.length]}
                    />
                  ))}
                </Pie>
                <Tooltip
                  contentStyle={{
                    backgroundColor: "rgb(38, 38, 38)",
                    border: "1px solid rgb(82, 82, 82)",
                  }}
                  labelStyle={{ color: "rgb(212, 212, 212)" }}
                />
                <Legend wrapperStyle={{ color: "rgb(212, 212, 212)" }} />
              </PieChart>
            </ResponsiveContainer>
          </div>
        </div>
      </div>
    </div>
  );
}
