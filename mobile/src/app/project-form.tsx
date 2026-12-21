import { ProjectInput } from "@pomodoru/shared";
import { uuid } from "expo";
import { router, useLocalSearchParams } from "expo-router";
import { useState } from "react";
import { Pressable, StyleSheet, View } from "react-native";
import { Button, ErrorText, Field, Screen, Text } from "@/components/ui";
import { useOnline } from "@/hooks/usePreferences";
import { useArchiveProject, useProjects, useUpsertProject } from "@/hooks/useProjects";
import { WEEKDAY_LETTERS } from "@/lib/weekdays";
import { colors, radius, space } from "@/theme";

export default function ProjectFormScreen() {
  const { id } = useLocalSearchParams<{ id?: string }>();
  const existing = useProjects({ includeArchived: true }).data?.find((p) => p.id === id);
  const [name, setName] = useState(existing?.name ?? "");
  const [description, setDescription] = useState(existing?.description ?? "");
  const [target, setTarget] = useState(String(existing?.targetMinutes ?? 120));
  const [weekdays, setWeekdays] = useState<number[]>(existing?.weekdays ?? [1, 2, 3, 4, 5]);
  const upsert = useUpsertProject();
  const archive = useArchiveProject();
  const online = useOnline();

  const parsed = ProjectInput.safeParse({
    name,
    description,
    targetMinutes: Number.parseInt(target, 10),
    weekdays: [...weekdays].sort(),
  });
  const problem = parsed.success ? null : parsed.error.issues[0]?.message;

  const toggle = (day: number) =>
    setWeekdays((days) => (days.includes(day) ? days.filter((d) => d !== day) : [...days, day]));

  const save = () => {
    if (!parsed.success) return;
    upsert.mutate({ id: existing?.id ?? uuid.v4(), input: parsed.data }, { onSuccess: () => router.back() });
  };

  return (
    <Screen eyebrow={existing ? "Edit project" : "New project"} title={existing?.name || "Project"}>
      <Field label="Name" value={name} onChangeText={setName} maxLength={80} placeholder="Thesis" />
      <Field
        label="Description"
        value={description}
        onChangeText={setDescription}
        multiline
        placeholder="Optional"
        style={styles.multiline}
      />
      <Field
        label="Daily target (minutes)"
        value={target}
        onChangeText={setTarget}
        keyboardType="number-pad"
        hint="Counted on the days below. The heatmap fills as you get closer."
      />
      <View style={styles.section}>
        <Text variant="label" color={colors.ironwood}>
          Scheduled days
        </Text>
        <View style={styles.days}>
          {WEEKDAY_LETTERS.map((letter, day) => {
            const on = weekdays.includes(day);
            return (
              <Pressable
                key={day}
                accessibilityRole="checkbox"
                accessibilityState={{ checked: on }}
                onPress={() => toggle(day)}
                style={[styles.day, on && styles.dayOn]}
              >
                <Text variant="label" color={on ? colors.paper : colors.ironwood}>
                  {letter}
                </Text>
              </Pressable>
            );
          })}
        </View>
      </View>

      {!online ? <Text color={colors.stone}>Projects can be changed when you're online.</Text> : null}
      {problem && name.length > 0 ? <Text variant="caption" color={colors.flamePressed}>{problem}</Text> : null}
      <ErrorText error={upsert.error ?? archive.error} />

      <Button label="Save" busy={upsert.isPending} disabled={!parsed.success || !online} onPress={save} />
      {existing && existing.archivedAt === null ? (
        <Button
          label="Archive project"
          kind="secondary"
          busy={archive.isPending}
          disabled={!online}
          onPress={() => archive.mutate(existing.id, { onSuccess: () => router.back() })}
        />
      ) : null}
      <Button label="Cancel" kind="ghost" onPress={() => router.back()} />
    </Screen>
  );
}

const styles = StyleSheet.create({
  multiline: { minHeight: 88, textAlignVertical: "top" },
  section: { gap: space.sm },
  days: { flexDirection: "row", justifyContent: "space-between" },
  day: {
    width: 42,
    height: 42,
    borderRadius: radius.pill,
    alignItems: "center",
    justifyContent: "center",
    backgroundColor: colors.paper,
    borderWidth: 1,
    borderColor: colors.bone,
  },
  dayOn: { backgroundColor: colors.flame, borderColor: colors.flame },
});
