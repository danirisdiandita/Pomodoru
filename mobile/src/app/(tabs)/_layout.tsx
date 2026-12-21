import Ionicons from "@expo/vector-icons/Ionicons";
import { Tabs } from "expo-router/js-tabs";
import type { ComponentProps } from "react";
import { useTimerLifecycle } from "@/hooks/useTimer";
import { colors, fonts } from "@/theme";

type IconName = ComponentProps<typeof Ionicons>["name"];

const tabIcon =
  (name: IconName) =>
  ({ focused, size }: { focused: boolean; size: number }) => <Ionicons name={name} color={focused ? colors.flame : colors.driftwood} size={size} />;

export default function TabsLayout() {
  useTimerLifecycle();
  return (
    <Tabs
      screenOptions={{
        headerShown: false,
        sceneStyle: { backgroundColor: colors.cream },
        tabBarActiveTintColor: colors.flame,
        tabBarInactiveTintColor: colors.driftwood,
        tabBarLabelStyle: { fontFamily: fonts.medium, fontSize: 12 },
        tabBarStyle: { backgroundColor: colors.paper, borderTopColor: colors.mist },
      }}
    >
      <Tabs.Screen name="index" options={{ title: "Timer", tabBarIcon: tabIcon("timer-outline") }} />
      <Tabs.Screen name="stats" options={{ title: "Stats", tabBarIcon: tabIcon("grid-outline") }} />
      <Tabs.Screen name="projects" options={{ title: "Projects", tabBarIcon: tabIcon("folder-open-outline") }} />
      <Tabs.Screen name="settings" options={{ title: "Settings", tabBarIcon: tabIcon("settings-outline") }} />
    </Tabs>
  );
}
