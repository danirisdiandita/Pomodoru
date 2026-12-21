package id.pomodoru.timerservice

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

class TimerAlarmReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    val run = TimerRun.readFrom(intent) ?: return
    TimerNotifications.ensureChannels(context)
    TimerNotifications.postDone(context, run.doneTitle, run.doneBody)
    TimerForegroundService.stop(context)
  }
}
