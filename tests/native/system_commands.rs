use super::*;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static LOCK_CALLS: AtomicUsize = AtomicUsize::new(0);
static MISSION_CONTROL_CALLS: AtomicUsize = AtomicUsize::new(0);
static DARK_APPEARANCE: AtomicBool = AtomicBool::new(false);
static APPEARANCE_READS: AtomicUsize = AtomicUsize::new(0);
static APPEARANCE_WRITES: AtomicUsize = AtomicUsize::new(0);
static POSTED_MEDIA_KEYS: Mutex<Vec<i32>> = Mutex::new(Vec::new());

fn record_media_key(key: i32) {
    POSTED_MEDIA_KEYS.lock().unwrap().push(key);
}

unsafe extern "C" fn read_appearance() -> Bool {
    APPEARANCE_READS.fetch_add(1, Ordering::Relaxed);
    Bool::new(DARK_APPEARANCE.load(Ordering::Relaxed))
}

unsafe extern "C" fn set_appearance(dark: Bool) {
    APPEARANCE_WRITES.fetch_add(1, Ordering::Relaxed);
    DARK_APPEARANCE.store(dark.as_bool(), Ordering::Relaxed);
}

unsafe extern "C" fn record_mission_control(message: CFStringRef, flags: i32) -> i32 {
    if message.is_null() || flags != 0 {
        return 1001;
    }
    let message = unsafe { CFString::wrap_under_get_rule(message) };
    if message != "com.apple.expose.awake" {
        return 1001;
    }
    MISSION_CONTROL_CALLS.fetch_add(1, Ordering::Relaxed);
    0
}

unsafe extern "C" fn record_lock() {
    LOCK_CALLS.fetch_add(1, Ordering::Relaxed);
}

pub fn verify_prepared_commands(mtm: MainThreadMarker) {
    for (index, dark) in [false, true].into_iter().enumerate() {
        let mut appearance =
            PreparedCommand::prepare(CommandId::ToggleAppearance, None, mtm).unwrap();
        let Operation::Appearance { current, set, .. } = &mut appearance.operation else {
            panic!("appearance toggle must resolve system getter and setter");
        };
        // Keep the real functions uncalled; only dispatch to the isolated state below.
        *current = read_appearance;
        *set = set_appearance;
        assert_eq!(APPEARANCE_READS.load(Ordering::Relaxed), index);
        assert_eq!(APPEARANCE_WRITES.load(Ordering::Relaxed), index);
        DARK_APPEARANCE.store(dark, Ordering::Relaxed);
        appearance.execute().unwrap();
        assert_eq!(DARK_APPEARANCE.load(Ordering::Relaxed), !dark);
        assert_eq!(APPEARANCE_READS.load(Ordering::Relaxed), index + 1);
        assert_eq!(APPEARANCE_WRITES.load(Ordering::Relaxed), index + 1);
    }
    // Resolve actual system interfaces, but replace callable functions before exercising dispatch.
    let mut lock = PreparedCommand::prepare(CommandId::LockScreen, None, mtm).unwrap();
    let Operation::Lock { lock: function, .. } = &mut lock.operation else {
        panic!("lock-screen must resolve the lock operation");
    };
    *function = record_lock;
    assert_eq!(LOCK_CALLS.load(Ordering::Relaxed), 0);
    lock.execute().unwrap();
    assert_eq!(LOCK_CALLS.load(Ordering::Relaxed), 1);

    let sleep = PreparedCommand::prepare(CommandId::Sleep, None, mtm).unwrap();
    assert!(matches!(sleep.operation, Operation::Sleep(_)));
    drop(sleep); // Close the connection without requesting sleep.

    let mut mission_control =
        PreparedCommand::prepare(CommandId::MissionControl, None, mtm).unwrap();
    let Operation::MissionControl { send, .. } = &mut mission_control.operation else {
        panic!("mission-control must resolve the Mission Control operation");
    };
    *send = record_mission_control;
    assert_eq!(MISSION_CONTROL_CALLS.load(Ordering::Relaxed), 0);
    mission_control.execute().unwrap();
    assert_eq!(MISSION_CONTROL_CALLS.load(Ordering::Relaxed), 1);

    // Volume and play/pause commands post media keys; record the dispatch instead of changing the machine.
    for (command, expected_key) in [
        (CommandId::ToggleMusic, media_keys::PLAY_PAUSE),
        (CommandId::VolumeUp, media_keys::SOUND_UP),
        (CommandId::VolumeDown, media_keys::SOUND_DOWN),
        (CommandId::VolumeMute, media_keys::MUTE),
    ] {
        let mut prepared = PreparedCommand::prepare(command, None, mtm).unwrap();
        let Operation::MediaKey { key, post } = &mut prepared.operation else {
            panic!("{command:?} must prepare the media key operation");
        };
        assert_eq!(*key, expected_key);
        *post = record_media_key;
        prepared.execute().unwrap();
        assert_eq!(
            POSTED_MEDIA_KEYS.lock().unwrap().pop(),
            Some(expected_key),
            "{command:?}"
        );
    }

    let mut screenshot = PreparedCommand::prepare(CommandId::Screenshot, None, mtm).unwrap();
    let Operation::Screenshot(capture) = &mut screenshot.operation else {
        panic!("screenshot must prepare the native selection utility");
    };
    assert_eq!(capture.get_program(), "/usr/sbin/screencapture");
    assert_eq!(
        capture.get_args().collect::<Vec<_>>(),
        ["-i", "-s", "-c", "-d"]
    );
    // Exercise process launch without capturing the screen or changing the clipboard.
    *capture = Command::new("/usr/bin/true");
    screenshot.execute().unwrap();
    let mut screenshot = PreparedCommand::prepare(CommandId::Screenshot, None, mtm).unwrap();
    screenshot.operation = Operation::Screenshot(Command::new("/usr/bin/false"));
    assert!(
        screenshot.execute().is_ok(),
        "ending interactive selection without an image must not reopen search"
    );
    let mut screenshot = PreparedCommand::prepare(CommandId::Screenshot, None, mtm).unwrap();
    screenshot.operation =
        Operation::Screenshot(Command::new("/nonexistent/winlane-test-screencapture"));
    assert!(
        screenshot
            .execute()
            .unwrap_err()
            .contains(tr!("无法启动区域截图", "Could not start area capture"))
    );

    assert!(
        load_function(
            "/System/Library/PrivateFrameworks/login.framework",
            "WinlaneMissingSymbol"
        )
        .is_none()
    );
    assert!(
        load_function(
            "/System/Library/Frameworks/WinlaneMissing.framework",
            "Missing"
        )
        .is_none()
    );
    assert!(PreparedCommand::prepare(CommandId::ShowMenu, None, mtm).is_err());
    assert!(PreparedCommand::prepare(CommandId::Snippets, None, mtm).is_err());
    assert!(PreparedCommand::prepare(CommandId::Clipboard, None, mtm).is_err());
    assert!(PreparedCommand::prepare(CommandId::Quicklinks, None, mtm).is_err());
    assert!(PreparedCommand::prepare(CommandId::Projects, None, mtm).is_err());

    // The Fn row switch writes to a real keyboard, so only preparation is
    // exercised: it opens the device and reads its feature table. A machine
    // without a capable Logitech keyboard legitimately reports an error instead.
    match PreparedCommand::prepare(CommandId::FnLock, None, mtm) {
        Ok(mut prepared) => {
            let Operation::FnRow(target) = &mut prepared.operation else {
                panic!("fn-lock must prepare the keyboard row operation");
            };
            // Read only: the test never flips a real keyboard's mode.
            match target.row() {
                Ok(row) => println!("fn-lock reads the current row: {row:?}"),
                Err(error) => println!("fn-lock row read skipped: {error}"),
            }
        }
        Err(error) => println!("fn-lock preparation skipped: {error}"),
    }

    for command in [CommandId::Sleep, CommandId::MissionControl] {
        assert!(check_status(command, 0).is_ok());
        let error = check_status(command, -1).unwrap_err();
        assert!(error.contains(command.definition().title()));
        assert!(error.contains("ffffffff"));
    }
    let date = PreparedCommand::prepare(CommandId::Date, None, mtm).unwrap();
    let Operation::Copy(text) = &date.operation else {
        panic!("date must prepare a clipboard copy");
    };
    assert!(is_datetime(text), "unexpected date format: {text}");
    // Do not execute; the copy would write to the real clipboard.
    println!(
        "System command checks passed: native interfaces resolved, light/dark toggles dispatched to isolated state, media keys dispatched to an isolated recorder, error handling verified; no system appearance, screen lock, sleep, desktop or volume changed."
    );
}

// Matches a timestamp such as 2026-9-23 18:06:55.
fn is_datetime(text: &str) -> bool {
    let Some((date, time)) = text.split_once(' ') else {
        return false;
    };
    let date: Vec<&str> = date.split('-').collect();
    let time: Vec<&str> = time.split(':').collect();
    date.len() == 3
        && time.len() == 3
        && date[0].len() == 4
        && date
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
        && time
            .iter()
            .all(|part| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit()))
}
