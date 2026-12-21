import { TimerResponse, type TimerState } from "@pomodoru/shared";
import { apiFetch } from "./apiClient";

export const getTimer = () => apiFetch("/api/timer", TimerResponse);

export const putTimer = (state: TimerState) =>
  apiFetch("/api/timer", TimerResponse, { method: "PUT", body: { state } });
