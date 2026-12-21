import { User, type UserPatch } from "@pomodoru/shared";
import { apiFetch } from "./apiClient";

export const getMe = () => apiFetch("/api/me", User);

export const updateMe = (patch: UserPatch) => apiFetch("/api/me", User, { method: "PATCH", body: patch });
