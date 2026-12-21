import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import type { ProjectInput } from "@pomodoru/shared";
import { archiveProject, listProjects, upsertProject } from "@/services/projectsService";
import { useAuth } from "./useAuth";
import { queryKeys } from "./queryKeys";

/** One request serves every screen: archived projects are filtered out locally unless asked for. */
export function useProjects({ includeArchived = false }: { includeArchived?: boolean } = {}) {
  const { signedIn } = useAuth();
  return useQuery({
    queryKey: queryKeys.projects,
    enabled: signedIn,
    queryFn: listProjects,
    select: (projects) => (includeArchived ? projects : projects.filter((project) => project.archivedAt === null)),
  });
}

export function useProjectName() {
  const { data } = useProjects({ includeArchived: true });
  return (projectId: string | null) => data?.find((project) => project.id === projectId)?.name ?? null;
}

function useInvalidateProjectData() {
  const queryClient = useQueryClient();
  return () =>
    Promise.all([
      queryClient.invalidateQueries({ queryKey: queryKeys.projects }),
      queryClient.invalidateQueries({ queryKey: queryKeys.allStats }),
    ]);
}

/** Projects are edited online only (docs/architecture.md), so these fail fast instead of queueing. */
export function useUpsertProject() {
  const invalidate = useInvalidateProjectData();
  return useMutation({
    networkMode: "always",
    mutationFn: ({ id, input }: { id: string; input: ProjectInput }) => upsertProject(id, input),
    onSuccess: invalidate,
  });
}

export function useArchiveProject() {
  const invalidate = useInvalidateProjectData();
  return useMutation({ networkMode: "always", mutationFn: archiveProject, onSuccess: invalidate });
}
