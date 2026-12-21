package id.pomodoru.timerservice

import expo.modules.kotlin.exception.Exceptions
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import expo.modules.kotlin.records.Field
import expo.modules.kotlin.records.Record

class StartOptions : Record {
  @Field val endsAt: Double = 0.0
  @Field val title: String = ""
  @Field val body: String = ""
  @Field val doneTitle: String = ""
  @Field val doneBody: String = ""
}

class TimerServiceModule : Module() {
  private val context
    get() = appContext.reactContext ?: throw Exceptions.ReactContextLost()

  override fun definition() = ModuleDefinition {
    Name("TimerService")

    Function("start") { options: StartOptions ->
      TimerForegroundService.start(
        context,
        TimerRun(options.endsAt.toLong(), options.title, options.body, options.doneTitle, options.doneBody),
      )
    }

    // Also clears a "done" alert still in the shade, so acknowledging in the app dismisses it.
    Function("stop") {
      TimerForegroundService.stop(context)
      TimerNotifications.cancelDone(context)
    }
  }
}
