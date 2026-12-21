import type { StatsDay } from "@pomodoru/shared";
import { useMemo, useRef } from "react";
import { Pressable, ScrollView, StyleSheet, View, type ScrollViewInstance } from "react-native";
import { heatmapGrid } from "@/lib/heatmap";
import { colors, heatmapRamp, space } from "@/theme";
import { Text } from "./ui";

const CELL = 13;
const GAP = 3;
const STEP = CELL + GAP;
const ROW_LABELS = ["", "Mon", "", "Wed", "", "Fri", ""];

export function Heatmap({
  year,
  days,
  selected,
  onSelect,
}: {
  year: number;
  days: readonly StatsDay[];
  selected: string | null;
  onSelect: (day: StatsDay) => void;
}) {
  const grid = useMemo(() => heatmapGrid(year, days), [year, days]);
  const scroll = useRef<ScrollViewInstance>(null);

  return (
    <View style={styles.wrap}>
      <View style={styles.rowLabels}>
        {ROW_LABELS.map((label, row) => (
          <Text key={row} variant="caption" color={colors.driftwood} style={styles.rowLabel}>
            {label}
          </Text>
        ))}
      </View>
      <ScrollView
        ref={scroll}
        horizontal
        showsHorizontalScrollIndicator={false}
        onContentSizeChange={() => scroll.current?.scrollToEnd({ animated: false })}
      >
        <View>
          <View style={[styles.months, { width: grid.weeks.length * STEP }]}>
            {grid.months.map(({ label, week }) => (
              <Text key={label} variant="caption" color={colors.driftwood} style={[styles.month, { left: week * STEP }]}>
                {label}
              </Text>
            ))}
          </View>
          <View style={styles.weeks}>
            {grid.weeks.map((week, column) => (
              <View key={column} style={styles.week}>
                {week.map((cell, row) => {
                  if (!cell) return <View key={row} style={styles.cell} />;
                  const { day } = cell;
                  return (
                    <Pressable
                      key={row}
                      disabled={!day}
                      onPress={() => day && onSelect(day)}
                      hitSlop={2}
                      accessibilityLabel={cell.date}
                      style={[
                        styles.cell,
                        { backgroundColor: day ? heatmapRamp[day.level] : colors.cream },
                        !day && styles.future,
                        selected === cell.date && styles.selected,
                      ]}
                    />
                  );
                })}
              </View>
            ))}
          </View>
        </View>
      </ScrollView>
    </View>
  );
}

export function HeatmapLegend() {
  return (
    <View style={styles.legend}>
      <Text variant="caption" color={colors.driftwood}>
        Less
      </Text>
      {heatmapRamp.map((color) => (
        <View key={color} style={[styles.cell, { backgroundColor: color }]} />
      ))}
      <Text variant="caption" color={colors.driftwood}>
        More
      </Text>
    </View>
  );
}

const styles = StyleSheet.create({
  wrap: { flexDirection: "row", gap: space.sm },
  rowLabels: { paddingTop: 20, gap: GAP },
  rowLabel: { height: CELL, fontSize: 10, lineHeight: CELL },
  months: { height: 20 },
  month: { position: "absolute", top: 0, fontSize: 11 },
  weeks: { flexDirection: "row", gap: GAP },
  week: { gap: GAP },
  cell: { width: CELL, height: CELL, borderRadius: 3 },
  future: { borderWidth: 1, borderColor: "#f3ebe2" },
  selected: { borderWidth: 2, borderColor: colors.ink },
  legend: { flexDirection: "row", alignItems: "center", gap: GAP + 1, alignSelf: "flex-end" },
});
