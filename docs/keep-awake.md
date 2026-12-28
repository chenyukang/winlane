# Keep Awake

Run **keep-awake** (or **caffeine**, **防休眠**) from search. Choose **30 minutes**, **60 minutes**, or **Until turned off**, with either **Keep Mac awake; allow display sleep** or **Keep Mac and display awake**. Press Enter to apply; the picker stays open and its status shows the active session. Choosing another option replaces the previous session. Select **Turn off Keep Awake** to return to normal sleep behavior.

While Keep Awake is active, an amber coffee badge appears in the top-right corner of each display by default, including in full-screen Spaces. It shows **Awake** or **Display on**, with the remaining minutes or **Until off**. It does not take keyboard focus or intercept clicks, and shifts to avoid the clock and input source indicator when space allows. Closing the command picker leaves the badge visible; turning Keep Awake off, reaching its deadline, or quitting Winlane removes it.

In **Settings → Indicator → Keep Awake indicator**, choose all displays, the main display, or non-main displays. Pick a corner or the center of an edge and fine-tune the position in points. Positive X moves right and positive Y moves down. Press Return or leave the field to apply an offset. Changes take effect immediately without restarting the timer. You can also set the position before starting Keep Awake.

The command supports a direct shortcut in **Settings → Shortcuts → Command shortcuts**. Reopening the picker selects the currently active duration and display mode, or **Turn off Keep Awake** if the session is off or expired. Reopening does not restart the timer. Type to filter options; Esc closes the picker without stopping an active session. Backspace on an empty input stays in the command. The back button returns to search.

## Resuming after login

Enable **Settings → General → Launch at login** to resume Keep Awake automatically after restarting your Mac. If you launch Winlane manually, it resumes the session when you open it. The display setting is preserved.

- **Until turned off** resumes every time Winlane starts. Select **Turn off Keep Awake** to clear the saved session.
- **30 minutes** and **60 minutes** keep the original end time. If you start a 30-minute session at 10:00 and log back in at 10:20, you have 10 minutes left. At 10:30 or later, the session stays off.

Winlane releases its macOS power assertions while it is closed. Timed assertions expire even if the interface is busy. Keep Awake prevents automatic idle sleep. You can still put your Mac to sleep manually, and closing the lid or running low on battery can still put it to sleep. Other apps manage their own power assertions.

## Which apps keep the Mac awake

Winlane can hold a power assertion back only for itself. Any other application
can hold one of its own, and then the display never turns off and the Mac never
idles to sleep, no matter what Keep Awake is set to.

While the Keep Awake panel or the Settings window is open, Winlane reads the
machine's power assertions on a background thread every five seconds. The
Keep Awake footer, and the Auto AppClose page, name the applications that hold
sleep back, for example `微信 正在阻止休眠`. System processes are left out: the
power manager's own "prevent sleep while the display is on" assertion is a
consequence of another app's display assertion, not a cause.

When a blocking app appears while Settings is open, Winlane asks once whether to
add an Auto AppClose rule that closes that app's windows after 60 idle minutes.

- **Add idle closing** adds the rule for each named app that does not have one
  yet, and turns Auto AppClose on, because a rule does nothing while the switch
  is off. The rules appear in **Settings → Auto AppClose**, where the idle time
  can be changed.
- **Leave it as is** changes nothing. The note stays in Settings, so the app can
  also be handled by hand, for example by closing the video window that holds
  the wake lock.

The assertions are read with `pmset -g assertions`, which reports state and
changes nothing. Winlane never releases another application's assertion.
