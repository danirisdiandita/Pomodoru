import { requireNativeModule } from "expo";

export type TimerServiceStartOptions = {
  /** Epoch ms when the run ends; the notification counts down to it and alarms then. */
  endsAt: number;
  title: string;
  body: string;
  doneTitle: string;
  doneBody: string;
};

type TimerServiceModule = {
  start(options: TimerServiceStartOptions): void;
  stop(): void;
};

export default requireNativeModule<TimerServiceModule>("TimerService");
