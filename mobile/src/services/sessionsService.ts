import {
  FocusSession,
  SessionsListResponse,
  SessionsSyncResponse,
  type FocusSessionInput,
} from "@pomodoru/shared";
import { apiFetch } from "./apiClient";

export const listSessions = (query: { projectId?: string; before?: number; limit?: number }) =>
  apiFetch("/api/sessions", SessionsListResponse, { query });

export const syncSessions = (sessions: FocusSessionInput[]) =>
  apiFetch("/api/sessions/sync", SessionsSyncResponse, { method: "POST", body: { sessions } });

export const updateSessionDescription = (id: string, description: string | null) =>
  apiFetch(`/api/sessions/${id}`, FocusSession, { method: "PATCH", body: { description } });
