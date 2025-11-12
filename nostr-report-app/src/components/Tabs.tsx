import type { ReactNode } from "react";

interface TabsProps {
  tabs: {
    id: string;
    label: string;
    content: ReactNode;
  }[];
  activeTab: string;
  onTabChange: (tabId: string) => void;
}

export function Tabs({ tabs, activeTab, onTabChange }: TabsProps) {
  const activeTabContent = tabs.find((tab) => tab.id === activeTab)?.content;

  return (
    <div>
      {/* Tab Headers */}
      <div className="bg-neutral-800 rounded-lg shadow-lg mb-4 border border-neutral-700 overflow-x-auto">
        <div className="flex">
          {tabs.map((tab) => (
            <button
              key={tab.id}
              onClick={() => onTabChange(tab.id)}
              className={`
                flex-1 min-w-fit px-6 py-3 text-sm font-medium transition-colors
                ${
                  activeTab === tab.id
                    ? "bg-neutral-700 text-neutral-100 border-b-2 border-purple-500"
                    : "text-neutral-400 hover:text-neutral-200 hover:bg-neutral-750"
                }
              `}
            >
              {tab.label}
            </button>
          ))}
        </div>
      </div>

      {/* Tab Content */}
      <div>{activeTabContent}</div>
    </div>
  );
}
