import { useQuery } from "@tanstack/react-query";
import { getStats } from "@/services/statsService";
import { useAuth } from "./useAuth";
import { queryKeys } from "./queryKeys";

export function useStats(year: number, projectId: string | null) {
  const { signedIn } = useAuth();
  return useQuery({
    queryKey: queryKeys.stats(year, projectId),
    enabled: signedIn,
    queryFn: () => getStats(year, projectId),
  });
}
