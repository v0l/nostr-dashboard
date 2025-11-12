import { useState } from "react";
import { TimeFilterProvider } from "./contexts/TimeFilterContext";
import { TimeRangeFilter } from "./components/TimeRangeFilter";
import { ActiveUsersStats } from "./components/ActiveUsersStats";
import { OverviewStats } from "./components/OverviewStats";
import { ActivityCharts } from "./components/ActivityCharts";
import { ClientStats } from "./components/ClientStats";
import { PageRankStats } from "./components/PageRankStats";
import { Tabs } from "./components/Tabs";

function App() {
  const [activeTab, setActiveTab] = useState("overview");

  const tabs = [
    {
      id: "overview",
      label: "Overview",
      content: (
        <>
          <OverviewStats />
          <TimeRangeFilter />
          <ActiveUsersStats />
        </>
      ),
    },
    {
      id: "activity",
      label: "Activity Charts",
      content: (
        <>
          <TimeRangeFilter />
          <ActivityCharts />
        </>
      ),
    },
    {
      id: "clients",
      label: "Client Stats",
      content: <ClientStats />,
    },
    {
      id: "pagerank",
      label: "PageRank",
      content: <PageRankStats />,
    },
  ];

  return (
    <TimeFilterProvider>
      <div className="bg-neutral-900 min-h-screen p-4">
        <div className="max-w-7xl mx-auto">
          {/* Header */}
          <header className="bg-neutral-800 rounded-lg shadow-lg p-4 mb-4 text-center border border-neutral-700">
            <h1 className="text-3xl font-bold text-neutral-100">
              Nostr Network Report
            </h1>
            <p className="text-neutral-400 text-sm">
              Network Analytics and Insights
            </p>
          </header>

          {/* Tabs */}
          <Tabs tabs={tabs} activeTab={activeTab} onTabChange={setActiveTab} />
        </div>
      </div>
    </TimeFilterProvider>
  );
}

export default App;
