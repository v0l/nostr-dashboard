import { useState } from "react";
import { useTimeFilter } from "../contexts/TimeFilterContext";

const TIME_RANGES: { label: string; value: number }[] = [
  { label: "14 Days", value: 14 },
  { label: "30 Days", value: 30 },
  { label: "60 Days", value: 60 },
  { label: "90 Days", value: 90 },
  { label: "6 Months", value: 180 },
  { label: "1 Year", value: 365 },
];

export function TimeRangeFilter() {
  const { currentTimeRange, setTimeRange, applyCustomRange } = useTimeFilter();
  const [startDate, setStartDate] = useState("");
  const [endDate, setEndDate] = useState("");

  const handleApplyCustomRange = () => {
    if (!startDate || !endDate) {
      alert("Please select both start and end dates");
      return;
    }

    const start = new Date(startDate).getTime() / 1000;
    const end = new Date(endDate).getTime() / 1000 + 86400;

    if (start > end) {
      alert("Start date must be before end date");
      return;
    }

    applyCustomRange(start, end);
  };

  const isActive = (range: number | null) => currentTimeRange === range;

  return (
    <div className="bg-neutral-800 rounded-lg shadow-lg p-4 mb-4 border border-neutral-700">
      <div className="flex flex-wrap items-center gap-2">
        <span className="text-sm font-semibold text-neutral-300">
          Time Range:
        </span>

        {TIME_RANGES.map(({ label, value }) => (
          <button
            key={value}
            onClick={() => setTimeRange(value)}
            className={`px-4 py-2 rounded text-sm transition ${
              isActive(value)
                ? "bg-indigo-600 hover:bg-indigo-500 text-white"
                : "bg-neutral-700 hover:bg-neutral-600 text-neutral-200"
            }`}
          >
            {label}
          </button>
        ))}

        <button
          onClick={() => setTimeRange(null)}
          className={`px-4 py-2 rounded text-sm transition ${
            isActive(null)
              ? "bg-indigo-600 hover:bg-indigo-500 text-white"
              : "bg-neutral-700 hover:bg-neutral-600 text-neutral-200"
          }`}
        >
          All Time
        </button>

        <div className="ml-auto flex items-center gap-2">
          <input
            type="date"
            value={startDate}
            onChange={(e) => setStartDate(e.target.value)}
            className="px-3 py-2 rounded bg-neutral-700 text-neutral-200 text-sm border border-neutral-600 focus:border-indigo-500 focus:outline-none"
          />
          <span className="text-neutral-400">to</span>
          <input
            type="date"
            value={endDate}
            onChange={(e) => setEndDate(e.target.value)}
            className="px-3 py-2 rounded bg-neutral-700 text-neutral-200 text-sm border border-neutral-600 focus:border-indigo-500 focus:outline-none"
          />
          <button
            onClick={handleApplyCustomRange}
            className="px-4 py-2 rounded bg-indigo-600 hover:bg-indigo-500 text-white text-sm transition"
          >
            Apply
          </button>
        </div>
      </div>
    </div>
  );
}
