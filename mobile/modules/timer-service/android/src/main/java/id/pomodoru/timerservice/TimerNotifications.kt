package id.pomodoru.timerservice

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.media.AudioAttributes
import android.media.RingtoneManager
import android.os.Build
import androidx.core.app.NotificationCompat

data class TimerRun(
  val endsAt: Long,
  val title: String,
  val body: String,
  val doneTitle: String,
  val doneBody: String,
) {
  fun writeTo(intent: Intent): Intent = intent
    .putExtra(EXTRA_ENDS_AT, endsAt)
    .putExtra(EXTRA_TITLE, title)
    .putExtra(EXTRA_BODY, body)
    .putExtra(EXTRA_DONE_TITLE, doneTitle)
    .putExtra(EXTRA_DONE_BODY, doneBody)

  companion object {
    private const val EXTRA_ENDS_AT = "endsAt"
    private const val EXTRA_TITLE = "title"
    private const val EXTRA_BODY = "body"
    private const val EXTRA_DONE_TITLE = "doneTitle"
    private const val EXTRA_DONE_BODY = "doneBody"

    fun readFrom(intent: Intent?): TimerRun? {
      val endsAt = intent?.getLongExtra(EXTRA_ENDS_AT, 0L) ?: 0L
      if (endsAt <= 0L) return null
      return TimerRun(
        endsAt = endsAt,
        title = intent?.getStringExtra(EXTRA_TITLE) ?: "",
        body = intent?.getStringExtra(EXTRA_BODY) ?: "",
        doneTitle = intent?.getStringExtra(EXTRA_DONE_TITLE) ?: "",
        doneBody = intent?.getStringExtra(EXTRA_DONE_BODY) ?: "",
      )
    }
  }
}

object TimerNotifications {
  // Channel settings are immutable once created, so a behaviour change needs a new id.
  private const val ONGOING_CHANNEL = "pomodoru_timer_running_v1"
  private const val DONE_CHANNEL = "pomodoru_timer_done_v1"
  const val ONGOING_ID = 1001
  private const val DONE_ID = 1002
  private const val ALARM_REQUEST = 2001
  private val VIBRATION = longArrayOf(0, 400, 200, 400, 200, 600)

  private fun manager(context: Context) =
    context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager

  fun ensureChannels(context: Context) {
    val running = NotificationChannel(ONGOING_CHANNEL, "Running timer", NotificationManager.IMPORTANCE_LOW).apply {
      description = "Countdown while a focus or break is running"
      setShowBadge(false)
    }
    val done = NotificationChannel(DONE_CHANNEL, "Timer finished", NotificationManager.IMPORTANCE_HIGH).apply {
      description = "Alerts when a focus or break ends"
      enableVibration(true)
      vibrationPattern = VIBRATION
      setSound(
        RingtoneManager.getDefaultUri(RingtoneManager.TYPE_NOTIFICATION),
        AudioAttributes.Builder()
          .setUsage(AudioAttributes.USAGE_NOTIFICATION_EVENT)
          .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
          .build(),
      )
    }
    manager(context).createNotificationChannels(listOf(running, done))
  }

  private fun openAppIntent(context: Context): PendingIntent? {
    val launch = context.packageManager.getLaunchIntentForPackage(context.packageName) ?: return null
    launch.flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP
    return PendingIntent.getActivity(
      context, 0, launch, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
    )
  }

  fun running(context: Context, run: TimerRun): Notification =
    NotificationCompat.Builder(context, ONGOING_CHANNEL)
      .setSmallIcon(R.drawable.pomodoru_timer_notification)
      .setContentTitle(run.title)
      .setContentText(run.body)
      .setCategory(NotificationCompat.CATEGORY_STOPWATCH)
      .setOngoing(true)
      .setOnlyAlertOnce(true)
      .setShowWhen(true)
      .setWhen(run.endsAt)
      .setUsesChronometer(true)
      .setChronometerCountDown(true)
      .setContentIntent(openAppIntent(context))
      .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
      .build()

  fun postDone(context: Context, title: String, body: String) {
    val notification = NotificationCompat.Builder(context, DONE_CHANNEL)
      .setSmallIcon(R.drawable.pomodoru_timer_notification)
      .setContentTitle(title)
      .setContentText(body)
      .setCategory(NotificationCompat.CATEGORY_ALARM)
      .setPriority(NotificationCompat.PRIORITY_HIGH)
      .setVibrate(VIBRATION)
      .setDefaults(NotificationCompat.DEFAULT_SOUND)
      .setAutoCancel(true)
      .setContentIntent(openAppIntent(context))
      .build()
    manager(context).notify(DONE_ID, notification)
  }

  fun cancelDone(context: Context) = manager(context).cancel(DONE_ID)

  private fun alarmIntent(context: Context, run: TimerRun?, flags: Int): PendingIntent? {
    val intent = Intent(context, TimerAlarmReceiver::class.java)
    run?.writeTo(intent)
    return PendingIntent.getBroadcast(context, ALARM_REQUEST, intent, flags or PendingIntent.FLAG_IMMUTABLE)
  }

  // AlarmManager rather than a Handler: Handler delays run on uptime, which stops while the
  // CPU sleeps in Doze, and the alarm also survives the app process being killed.
  fun scheduleAlarm(context: Context, run: TimerRun) {
    val alarms = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
    val pending = alarmIntent(context, run, PendingIntent.FLAG_UPDATE_CURRENT) ?: return
    val exact = Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarms.canScheduleExactAlarms()
    if (exact) {
      alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, run.endsAt, pending)
    } else {
      alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, run.endsAt, pending)
    }
  }

  fun cancelAlarm(context: Context) {
    val pending = alarmIntent(context, null, PendingIntent.FLAG_NO_CREATE) ?: return
    (context.getSystemService(Context.ALARM_SERVICE) as AlarmManager).cancel(pending)
    pending.cancel()
  }
}
