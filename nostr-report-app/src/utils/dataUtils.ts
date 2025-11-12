import type { ParsedCounter } from "../types";

export function parseCounter(value: string): ParsedCounter {
  const [trusted, not_trusted] = value.split("/").map(Number);
  return { trusted, not_trusted };
}

export function formatDate(timestamp: number): string {
  return new Date(timestamp * 1000).toLocaleDateString();
}

export function formatNumber(num: number): string {
  return num.toLocaleString();
}

export function formatSats(sats: number): string {
  // 100M sats = 1 BTC
  if (sats >= 100_000_000) {
    return (sats / 100_000_000).toFixed(2) + " ₿";
  } else if (sats >= 1_000_000) {
    return (sats / 1_000_000).toFixed(2) + "M sats";
  } else if (sats >= 1_000) {
    return (sats / 1_000).toFixed(2) + "K sats";
  } else {
    return sats.toLocaleString() + " sats";
  }
}

export function timestampToDateInputValue(timestamp: number): string {
  const date = new Date(timestamp * 1000);
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

export function formatPubkey(pubkey: string, length = 8): string {
  if (pubkey.length <= length * 2) return pubkey;
  return `${pubkey.slice(0, length)}...${pubkey.slice(-length)}`;
}
