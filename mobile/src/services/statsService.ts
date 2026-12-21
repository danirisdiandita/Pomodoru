import { Stats } from "@pomodoru/shared";
import { apiFetch } from "./apiClient";

export const getStats = (year: number, projectId: string | null) =>
  apiFetch("/api/stats", Stats, { query: { year, projectId: projectId ?? undefined } });
