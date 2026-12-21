export const queryKeys = {
  me: ["me"] as const,
  projects: (includeArchived: boolean) => ["projects", { includeArchived }] as const,
  allProjects: ["projects"] as const,
  stats: (year: number, projectId: string | null) => ["stats", year, projectId ?? "all"] as const,
  allStats: ["stats"] as const,
  sessions: (projectId: string | null) => ["sessions", projectId ?? "all"] as const,
  allSessions: ["sessions"] as const,
  timer: ["timer"] as const,
};
