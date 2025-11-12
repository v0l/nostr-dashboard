import { useMemo, useState, useEffect } from "react";
import type { PageRankData } from "../types";
import { ProfileImage } from "./ProfileImage.tsx";
import { useNIP7Login } from "../hooks/useNIP7Login";

export function PageRankStats() {
  const [pagerankData, setPagerankData] = useState<PageRankData>([]);
  const [loading, setLoading] = useState(true);
  const {
    pubkey,
    loading: loginLoading,
    error: loginError,
    login,
    logout,
    isLoggedIn,
  } = useNIP7Login();

  useEffect(() => {
    async function loadData() {
      try {
        const response = await fetch("/api/pagerank");
        if (response.ok) {
          const data = await response.json();
          setPagerankData(data);
        }
      } catch (err) {
        console.error("Failed to load pagerank data:", err);
      } finally {
        setLoading(false);
      }
    }
    loadData();
  }, []);

  const top100Users = useMemo(() => {
    return pagerankData.slice(0, 100);
  }, [pagerankData]);

  const userPosition = useMemo(() => {
    if (!pubkey || !pagerankData.length) return null;
    const index = pagerankData.findIndex((entry) => entry.pubkey === pubkey);
    if (index === -1) return null;
    return {
      rank: index + 1,
      entry: pagerankData[index],
    };
  }, [pubkey, pagerankData]);

  if (loading) {
    return (
      <div className="bg-neutral-800 rounded-lg shadow-lg p-4 mb-4 border border-neutral-700">
        <div className="text-center text-neutral-300">
          Loading pagerank data...
        </div>
      </div>
    );
  }

  return (
    <div className="bg-neutral-800 rounded-lg shadow-lg p-4 mb-4 border border-neutral-700">
      <div className="flex justify-between items-start mb-3 border-b-2 border-neutral-600 pb-2">
        <div className="flex-1">
          <h2 className="text-xl font-bold text-neutral-100">
            PageRank Analysis
          </h2>
        </div>
        <div className="flex items-center gap-4">
          <a
            href="/api/pagerank"
            target="_blank"
            rel="noopener noreferrer"
            className="text-xs text-purple-400 hover:text-purple-300 whitespace-nowrap"
          >
            pagerank.json
          </a>
          {!isLoggedIn ? (
            <button
              onClick={login}
              disabled={loginLoading}
              className="bg-purple-600 hover:bg-purple-700 disabled:bg-purple-800 text-white px-4 py-2 rounded-lg text-sm font-medium transition-colors"
            >
              {loginLoading ? "Connecting..." : "Login with NIP-07"}
            </button>
          ) : (
            <button
              onClick={logout}
              className="bg-neutral-600 hover:bg-neutral-700 text-white px-4 py-2 rounded-lg text-sm font-medium transition-colors"
            >
              Logout
            </button>
          )}
        </div>
      </div>
      {loginError && (
        <div className="bg-red-900/20 border border-red-700 text-red-300 px-3 py-2 rounded-lg mb-3 text-sm">
          {loginError}
        </div>
      )}
      {userPosition && (
        <div className="bg-purple-900/20 border border-purple-700 rounded-lg p-4 mb-4">
          <h3 className="text-sm font-semibold text-purple-300 mb-2">
            Your PageRank Position
          </h3>
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div className="text-3xl font-bold text-purple-400">
                #{userPosition.rank}
              </div>
              <div>
                <ProfileImage
                  pubkey={userPosition.entry.pubkey}
                  size={40}
                  showName={true}
                />
                <div className="text-xs text-neutral-400 mt-1">
                  Score: {(userPosition.entry.score * 1000).toFixed(6)} |
                  Followers:{" "}
                  {userPosition.entry.follower_count.toLocaleString()}
                </div>
              </div>
            </div>
          </div>
        </div>
      )}
      {isLoggedIn && !userPosition && (
        <div className="bg-yellow-900/20 border border-yellow-700 text-yellow-300 px-3 py-2 rounded-lg mb-3 text-sm">
          Your account was not found in the PageRank data.
        </div>
      )}
      <p className="text-xs text-neutral-400 mb-4">
        Top influential accounts based on network connectivity
      </p>

      <h3 className="text-sm font-semibold text-neutral-300 mb-2">
        Top 100 Users
      </h3>
      <div className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="bg-neutral-700 text-neutral-100 border-b border-neutral-600">
            <tr>
              <th className="p-2 text-left">Rank</th>
              <th className="p-2 text-left">Pubkey</th>
              <th className="p-2 text-left">Score</th>
              <th className="p-2 text-left">Followers</th>
            </tr>
          </thead>
          <tbody>
            {top100Users.map((entry, index) => (
              <tr
                key={entry.pubkey}
                className="border-b border-neutral-700 hover:bg-neutral-700/50"
              >
                <td className="p-2 text-neutral-300">#{index + 1}</td>
                <td className="p-2 font-mono text-xs text-neutral-200">
                  <ProfileImage pubkey={entry.pubkey} />
                </td>
                <td className="p-2 text-neutral-300">
                  {(entry.score * 1000).toFixed(6)}
                </td>
                <td className="p-2 text-neutral-300">
                  {entry.follower_count.toLocaleString()}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
