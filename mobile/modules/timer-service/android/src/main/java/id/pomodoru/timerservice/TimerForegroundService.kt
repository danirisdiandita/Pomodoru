package id.pomodoru.timerservice

import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat

class TimerForegroundService : Service() {
  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    val run = TimerRun.readFrom(intent)
    if (run == null || run.endsAt <= System.currentTimeMillis()) {
      stopSelf()
      return START_NOT_STICKY
    }
    TimerNotifications.ensureChannels(this)
    val type = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
    } else {
      0
    }
    ServiceCompat.startForeground(this, TimerNotifications.ONGOING_ID, TimerNotifications.running(this, run), type)
    TimerNotifications.scheduleAlarm(this, run)
    return START_REDELIVER_INTENT
  }

  companion object {
    fun start(context: Context, run: TimerRun) {
      TimerNotifications.cancelDone(context)
      ContextCompat.startForegroundService(context, run.writeTo(Intent(context, TimerForegroundService::class.java)))
    }

    fun stop(context: Context) {
      TimerNotifications.cancelAlarm(context)
      context.stopService(Intent(context, TimerForegroundService::class.java))
    }
  }
}
