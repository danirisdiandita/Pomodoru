import { remainingSeconds, type Phase } from "@pomodoru/shared";
import { router } from "expo-router";
import { useEffect, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { UnsyncedBanner } from "@/components/UnsyncedBanner";
import { Button, Card, Chip, Field, Screen, Text } from "@/components/ui";
import { useTimerSettings } from "@/hooks/useMe";
import { useNow } from "@/hooks/useNow";
import { useSelectedProjectId } from "@/hooks/usePreferences";
import { useProjectName, useProjects } from "@/hooks/useProjects";
import { useTimer } from "@/hooks/useTimer";
import { formatCountdown } from "@/lib/format";
import { phaseLabel } from "@/lib/phase";
import { colors, radius, space } from "@/theme";

const PHASES: Phase[] = ["focus", "short_break", "long_break"];

const statusLabel = { idle: "Ready", running: "Running", paused: "Paused", finished: "Done" } as const;

export default function TimerScreen() {
  const timer = useTimer();
  const { state } = timer;
  const { durations } = useTimerSettings();
  const projects = useProjects();
  const projectName = useProjectName();
  const [selectedProjectId, selectProject] = useSelectedProjectId();
  const [chosenPhase, choosePhase] = useState<Phase | null>(null);
  const now = useNow(state.status === "running");

  const activeProjects = projects.data ?? [];
  const projectId = activeProjects.some((p) => p.id === selectedProjectId)
    ? selectedProjectId
    : (activeProjects[0]?.id ?? null);

  const idlePhase = chosenPhase ?? timer.suggestedPhase;
  const phase = state.status === "idle" ? idlePhase : state.run.phase;
  const plannedMinutes =
    phase === "focus"
      ? durations.focusMinutes
      : phase === "short_break"
        ? durations.shortBreakMinutes
        : durations.longBreakMinutes;
  const remaining = state.status === "idle" ? plannedMinutes * 60 : remainingSeconds(state, now);
  const total = state.status === "idle" ? plannedMinutes * 60 : state.run.plannedSeconds;
  const progress = total > 0 ? 1 - remaining / total : 0;

  const { tick } = timer;
  useEffect(() => {
    if (state.status === "running" && remaining <= 0) tick();
  }, [state.status, remaining, tick]);

  const runProject = state.status === "idle" ? projectName(projectId) : projectName(state.run.projectId);
  const needsProject = phase === "focus" && projectId === null;
  const startPhase = (next: Phase) => {
    timer.start(next, next === "focus" ? projectId : null);
    choosePhase(null);
  };

  return (
    <Screen eyebrow={statusLabel[state.status]} title={phaseLabel[phase]}>
      <UnsyncedBanner />

      <Card style={styles.clockCard}>
        <Text variant="countdown" style={styles.countdown}>
          {formatCountdown(remaining)}
        </Text>
        <View style={styles.track}>
          <View style={[styles.fill, { width: `${Math.min(100, Math.max(0, progress * 100))}%` }]} />
        </View>
        <Text color={colors.stone}>{phase === "focus" ? (runProject ?? "No project") : "Step away from the screen"}</Text>
      </Card>

      {state.status === "idle" ? (
        <>
          <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.chips}>
            {PHASES.map((p) => (
              <Chip key={p} label={phaseLabel[p]} selected={p === idlePhase} onPress={() => choosePhase(p)} />
            ))}
          </ScrollView>
          {idlePhase === "focus" ? (
            <View style={styles.section}>
              <Text variant="label" color={colors.ironwood}>
                Project
              </Text>
              {activeProjects.length === 0 ? (
                <Card>
                  <Text color={colors.stone}>Create a project to start a focus run.</Text>
                  <Button label="New project" kind="secondary" onPress={() => router.push("/project-form")} />
                </Card>
              ) : (
                <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.chips}>
                  {activeProjects.map((p) => (
                    <Chip key={p.id} label={p.name} selected={p.id === projectId} onPress={() => selectProject(p.id)} />
                  ))}
                </ScrollView>
              )}
            </View>
          ) : null}
          <Button label={`Start ${phaseLabel[idlePhase].toLowerCase()}`} disabled={needsProject} onPress={() => startPhase(idlePhase)} />
        </>
      ) : null}

      {state.status === "running" ? (
        <View style={styles.row}>
          <Button label="Pause" onPress={timer.pause} style={styles.grow} />
          <Button label="Stop" kind="secondary" onPress={timer.stop} style={styles.grow} />
        </View>
      ) : null}

      {state.status === "paused" ? (
        <View style={styles.row}>
          <Button label="Resume" onPress={timer.resume} style={styles.grow} />
          <Button label="Stop" kind="secondary" onPress={timer.stop} style={styles.grow} />
        </View>
      ) : null}

      {state.status === "finished" ? (
        <Card style={styles.done}>
          <Text variant="subheading">{state.run.phase === "focus" ? "Focus done. Nice work." : "Break over."}</Text>
          <Button
            label={`Start ${phaseLabel[timer.suggestedPhase].toLowerCase()}`}
            disabled={timer.suggestedPhase === "focus" && projectId === null}
            onPress={() => startPhase(timer.suggestedPhase)}
          />
          <Button label="Not now" kind="ghost" onPress={timer.acknowledge} />
        </Card>
      ) : null}

      {state.status !== "idle" && state.run.phase === "focus" ? (
        <DescriptionField key={state.run.id} initial={state.run.description ?? ""} onSave={timer.describe} />
      ) : null}
    </Screen>
  );
}

function DescriptionField({ initial, onSave }: { initial: string; onSave: (text: string) => void }) {
  const [text, setText] = useState(initial);
  return (
    <Field
      label="Note"
      placeholder="What are you working on?"
      value={text}
      maxLength={500}
      onChangeText={setText}
      onEndEditing={() => {
        if (text !== initial) onSave(text);
      }}
      returnKeyType="done"
    />
  );
}

const styles = StyleSheet.create({
  clockCard: { alignItems: "center", paddingVertical: space.xxxl },
  countdown: { fontVariant: ["tabular-nums"] },
  track: { alignSelf: "stretch", height: 6, borderRadius: radius.pill, backgroundColor: "#f3ebe2", overflow: "hidden" },
  fill: { height: "100%", backgroundColor: colors.flame, borderRadius: radius.pill },
  chips: { gap: space.sm },
  section: { gap: space.sm },
  row: { flexDirection: "row", gap: space.md },
  grow: { flex: 1 },
  done: { gap: space.sm },
});
