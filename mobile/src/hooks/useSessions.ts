import { useInfiniteQuery } from "@tanstack/react-query";
import { listSessions } from "@/services/sessionsService";
import { useAuth } from "./useAuth";
import { queryKeys } from "./queryKeys";

export function useSessions(projectId: string | null) {
  const { signedIn } = useAuth();
  return useInfiniteQuery({
    queryKey: queryKeys.sessions(projectId),
    enabled: signedIn,
    initialPageParam: undefined as number | undefined,
    queryFn: ({ pageParam }) => listSessions({ projectId: projectId ?? undefined, before: pageParam, limit: 20 }),
    getNextPageParam: (page) => page.nextBefore ?? undefined,
  });
}
