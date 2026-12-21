import { router } from "expo-router";
import { useState } from "react";
import { Pressable, StyleSheet, View } from "react-native";
import { Button, Card, Chip, ErrorText, Screen, Text } from "@/components/ui";
import { useProjects } from "@/hooks/useProjects";
import { formatMinutes } from "@/lib/format";
import { WEEKDAY_LETTERS } from "@/lib/weekdays";
import { colors, radius, space } from "@/theme";

export default function ProjectsScreen() {
  const [showArchived, setShowArchived] = useState(false);
  const projects = useProjects({ includeArchived: showArchived });
  const list = projects.data ?? [];

  return (
    <Screen eyebrow="Projects" title="What you focus on">
      <View style={styles.row}>
        <Button label="New project" onPress={() => router.push("/project-form")} style={styles.grow} />
        <Chip label="Archived" selected={showArchived} onPress={() => setShowArchived((v) => !v)} />
      </View>

      {list.length === 0 ? (
        <Text color={colors.stone}>{projects.isFetching ? "Loading…" : "No projects yet."}</Text>
      ) : null}
      {list.length === 0 ? <ErrorText error={projects.error} /> : null}

      {list.map((project) => (
        <Pressable
          key={project.id}
          accessibilityRole="button"
          onPress={() => router.push({ pathname: "/project-form", params: { id: project.id } })}
        >
          <Card style={project.archivedAt !== null && styles.archived}>
            <View style={styles.head}>
              <Text variant="subheading" style={styles.grow} numberOfLines={1}>
                {project.name}
              </Text>
              <Text variant="label" color={colors.flame}>
                {formatMinutes(project.targetMinutes)} / day
              </Text>
            </View>
            {project.description ? (
              <Text color={colors.stone} numberOfLines={2}>
                {project.description}
              </Text>
            ) : null}
            <View style={styles.days}>
              {WEEKDAY_LETTERS.map((letter, day) => {
                const on = project.weekdays.includes(day);
                return (
                  <View key={day} style={[styles.day, on && styles.dayOn]}>
                    <Text variant="caption" color={on ? colors.paper : colors.driftwood}>
                      {letter}
                    </Text>
                  </View>
                );
              })}
              {project.archivedAt !== null ? (
                <Text variant="caption" color={colors.driftwood} style={styles.archivedLabel}>
                  Archived
                </Text>
              ) : null}
            </View>
          </Card>
        </Pressable>
      ))}
    </Screen>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: space.md },
  grow: { flex: 1 },
  head: { flexDirection: "row", alignItems: "center", gap: space.md },
  days: { flexDirection: "row", alignItems: "center", gap: space.xs },
  day: {
    width: 26,
    height: 26,
    borderRadius: radius.pill,
    alignItems: "center",
    justifyContent: "center",
    backgroundColor: "#f3ebe2",
  },
  dayOn: { backgroundColor: colors.flame },
  archived: { opacity: 0.6 },
  archivedLabel: { marginLeft: space.sm },
});
