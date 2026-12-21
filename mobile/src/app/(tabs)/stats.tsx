import type { StatsDay } from "@pomodoru/shared";
import { useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { Heatmap, HeatmapLegend } from "@/components/Heatmap";
import { Button, Card, Chip, ErrorText, Screen, Text } from "@/components/ui";
import { useProjectName, useProjects } from "@/hooks/useProjects";
import { useSessions } from "@/hooks/useSessions";
import { useStats } from "@/hooks/useStats";
import { formatDate, formatMinutes } from "@/lib/format";
import { colors, space } from "@/theme";

export default function StatsScreen() {
  const year = new Date().getFullYear();
  const [projectId, setProjectId] = useState<string | null>(null);
  const [selected, setSelected] = useState<StatsDay | null>(null);
  const projects = useProjects();
  const stats = useStats(year, projectId);
  const sessions = useSessions(projectId);
  const projectName = useProjectName();
  const data = stats.data;

  return (
    <Screen eyebrow={String(year)} title="Your year">
      <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.chips}>
        <Chip label="All" selected={projectId === null} onPress={() => setProjectId(null)} />
        {(projects.data ?? []).map((p) => (
          <Chip key={p.id} label={p.name} selected={p.id === projectId} onPress={() => setProjectId(p.id)} />
        ))}
      </ScrollView>

      <Card>
        <Text variant="label" color={selected ? colors.ink : colors.driftwood}>
          {selected
            ? `${formatMinutes(selected.minutes)} on ${formatDate(selected.date)}${
                selected.target > 0 ? ` (target ${formatMinutes(selected.target)})` : ""
              }`
            : "Tap a day to see its focus time"}
        </Text>
        {data ? (
          <Heatmap year={year} days={data.days} selected={selected?.date ?? null} onSelect={setSelected} />
        ) : (
          <Text color={colors.stone}>{stats.isFetching ? "Loading…" : "No stats yet. They appear once you're online."}</Text>
        )}
        <HeatmapLegend />
        {!data ? <ErrorText error={stats.error} /> : null}
      </Card>

      {data ? (
        <View style={styles.tiles}>
          <Tile label="Focused this year" value={formatMinutes(data.totalMinutes)} />
          <Tile label="Current streak" value={`${data.currentStreak} ${data.currentStreak === 1 ? "day" : "days"}`} />
          <Tile label="Longest streak" value={`${data.longestStreak} ${data.longestStreak === 1 ? "day" : "days"}`} />
          <Tile label="Targets hit this month" value={`${data.month.hitDays} / ${data.month.scheduledDays}`} />
        </View>
      ) : null}

      <Text variant="subheading">Recent sessions</Text>
      {(sessions.data?.pages ?? []).flatMap((page) => page.items).map((session) => (
        <Card key={session.id} style={styles.session}>
          <View style={styles.sessionHead}>
            <Text variant="label">{projectName(session.projectId) ?? "Project"}</Text>
            <Text variant="label" color={colors.flame}>
              {formatMinutes(Math.floor(session.focusedSeconds / 60))}
            </Text>
          </View>
          <Text variant="caption" color={colors.driftwood}>
            {formatDate(session.localDate)}
            {session.status === "abandoned" ? ", stopped early" : ""}
          </Text>
          {session.description ? <Text color={colors.stone}>{session.description}</Text> : null}
        </Card>
      ))}
      {sessions.hasNextPage ? (
        <Button
          label="Load more"
          kind="secondary"
          busy={sessions.isFetchingNextPage}
          onPress={() => void sessions.fetchNextPage()}
        />
      ) : null}
    </Screen>
  );
}

function Tile({ label, value }: { label: string; value: string }) {
  return (
    <Card style={styles.tile}>
      <Text variant="caption" color={colors.driftwood}>
        {label}
      </Text>
      <Text variant="heading">{value}</Text>
    </Card>
  );
}

const styles = StyleSheet.create({
  chips: { gap: space.sm },
  tiles: { flexDirection: "row", flexWrap: "wrap", gap: space.md },
  tile: { flexBasis: "47%", flexGrow: 1, gap: space.xs, padding: space.lg },
  session: { gap: space.xs, padding: space.lg },
  sessionHead: { flexDirection: "row", justifyContent: "space-between" },
});
