import type { Color } from "../rules/index.ts";
import { readStored, writeStored } from "../storage.ts";
import type { ThinkLimit } from "../uci/limit.ts";
import type { UciOption } from "../uci/protocol.ts";

export interface EngineConfig {
  path: string;
  /** Name and options learned by "Load options", kept so values can be edited without a running engine. */
  name: string;
  options: UciOption[];
  /** Option values the user set, by option name. */
  values: Record<string, string>;
  limit: ThinkLimit;
}

export type Mode = "hvh" | "hve" | "eve";

export interface Setup {
  mode: Mode;
  /** Which colour the human plays against the engine. */
  humanSide: Color;
  /** Human vs engine uses the first. Engine vs engine: the first plays White, the second Black. */
  engines: [EngineConfig, EngineConfig];
  /** Engine vs engine: how long to hold each move back so the game can be followed by eye. */
  delayMs: number;
}

const emptyEngine = (): EngineConfig => ({
  path: "", name: "", options: [], values: {}, limit: { kind: "movetime", ms: 1000 },
});

export const defaultSetup = (): Setup => ({
  mode: "hvh", humanSide: "w", engines: [emptyEngine(), emptyEngine()], delayMs: 500,
});

const KEY = "setup";

export function loadSetup(): Setup {
  const saved = readStored(KEY) as Partial<Setup> | null;
  return saved?.mode && saved.engines?.length === 2 ? { ...defaultSetup(), ...saved } : defaultSetup(); // fills fields added later
}

export const saveSetup = (setup: Setup) => writeStored(KEY, setup);
