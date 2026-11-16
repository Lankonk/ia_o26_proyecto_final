import { useSyncExternalStore } from "react";

/** One line of the raw UCI conversation: sent (tx), received (rx), engine stderr (err) or our own notes (sys). */
export interface LogEntry { engine: string; dir: "tx" | "rx" | "err" | "sys"; text: string; time: number }

const MAX_ENTRIES = 2000;
let entries: LogEntry[] = []; // appended in place: an engine can print thousands of lines a second
let snapshot: LogEntry[] = []; // what the viewer sees, refreshed at most 20 times a second
const listeners = new Set<() => void>();
let notifyScheduled = false;

function notify() {
  if (notifyScheduled) return;
  notifyScheduled = true;
  setTimeout(() => {
    notifyScheduled = false;
    if (entries.length > MAX_ENTRIES) entries = entries.slice(-MAX_ENTRIES);
    snapshot = entries.slice();
    listeners.forEach((l) => l());
  }, 50);
}

export const engineLog = {
  push(engine: string, dir: LogEntry["dir"], text: string) {
    entries.push({ engine, dir, text, time: Date.now() });
    notify();
  },
  clear() {
    entries = [];
    notify();
  },
};

export const useEngineLog = () =>
  useSyncExternalStore((l) => (listeners.add(l), () => void listeners.delete(l)), () => snapshot);
