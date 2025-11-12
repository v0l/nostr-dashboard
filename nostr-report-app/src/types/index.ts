export interface ClientStats {
  sum: number;
  last_note: number;
  kinds: Record<string, number>;
}

export interface ClientData {
  [clientName: string]: ClientStats;
}

export interface DayActivity {
  zaps_value: string; // Format: "trusted/not_trusted"
  kinds: Record<string, string>; // Format: "trusted/not_trusted"
}

export interface ActivityData {
  [timestamp: string]: DayActivity;
}

export interface PageRankEntry {
  pubkey: string;
  score: number;
  follower_count: number;
}

export type PageRankData = PageRankEntry[];

export interface ParsedCounter {
  trusted: number;
  not_trusted: number;
}

export interface DateRange {
  start: number;
  end: number;
}

export type TimeRangeOption = number | null | "custom";

export interface DailyActiveUsersEntry {
  date: number;
  users: string; // Format: "trusted/not_trusted"
}

export interface WeeklyActiveUsersEntry {
  week_start: number;
  users: string; // Format: "trusted/not_trusted"
}

export type DailyActiveUsersData = DailyActiveUsersEntry[];
export type WeeklyActiveUsersData = WeeklyActiveUsersEntry[];
