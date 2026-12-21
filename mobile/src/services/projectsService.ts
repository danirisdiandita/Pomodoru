import { Project, type ProjectInput } from "@pomodoru/shared";
import { apiFetch } from "./apiClient";

export const listProjects = () => apiFetch("/api/projects", Project.array(), { query: { includeArchived: 1 } });

export const upsertProject = (id: string, input: ProjectInput) =>
  apiFetch(`/api/projects/${id}`, Project, { method: "PUT", body: input });

export const archiveProject = (id: string) => apiFetch(`/api/projects/${id}`, Project, { method: "DELETE" });
