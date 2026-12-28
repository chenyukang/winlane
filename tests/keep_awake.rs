use std::time::{Duration, SystemTime};
use winlane::{
    core::commands::{CommandId, matching_commands},
    core::config::Config,
    features::input_indicator::{DisplayTarget, Position},
    features::keep_awake::{CHOICES, Choice, IndicatorSettings, matching},
};

#[test]
fn awake_command_and_duration_choices_are_searchable() {
    for query in ["keep-awake", "caffeine", "防休眠"] {
        assert_eq!(matching_commands(query), [CommandId::KeepAwake]);
    }
    assert_eq!(matching("").len(), 7);
    assert_eq!(matching("30").len(), 2);
    assert!(matching("invalid duration").is_empty());
}

#[test]
fn timed_and_indefinite_sessions_have_distinct_deadlines() {
    let now = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
    for choice in CHOICES {
        match choice {
            Choice::Start {
                minutes: Some(m), ..
            } => assert_eq!(
                choice.deadline(now),
                Some(now + Duration::from_secs(u64::from(m) * 60))
            ),
            _ => assert_eq!(choice.deadline(now), None),
        }
    }
}

#[test]
fn indicator_counts_down_and_disappears_at_deadline() {
    use std::time::{Duration, SystemTime};
    use winlane::features::keep_awake::IndicatorStatus;
    let start = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);
    let choice = Choice::Start {
        minutes: Some(30),
        display: false,
    };
    let deadline = choice.deadline(start);
    let status = |elapsed| IndicatorStatus::new(choice, deadline, start + elapsed);
    assert_eq!(status(Duration::ZERO).unwrap().remaining_minutes, Some(30));
    assert_eq!(
        status(Duration::from_secs(59)).unwrap().remaining_minutes,
        Some(30)
    );
    assert_eq!(
        status(Duration::from_secs(60)).unwrap().remaining_minutes,
        Some(29)
    );
    assert_eq!(
        status(Duration::from_millis(1799999))
            .unwrap()
            .remaining_minutes,
        Some(1)
    );
    assert!(status(Duration::from_secs(1800)).is_none());
    assert!(status(Duration::from_secs(1801)).is_none());
    assert!(IndicatorStatus::new(Choice::Stop, None, start).is_none());
    let forever = IndicatorStatus::new(
        Choice::Start {
            minutes: None,
            display: true,
        },
        None,
        start,
    )
    .unwrap();
    assert!(forever.display);
    assert!(forever.remaining_minutes.is_none());
    assert!(forever.label().contains('☕'));
    assert_ne!(forever.label(), status(Duration::ZERO).unwrap().label());
}

#[test]
fn indicator_placement_avoids_input_indicator_and_respects_safe_area() {
    use winlane::core::displays::Rect;
    let settings = IndicatorSettings::default();
    for safe in [
        Rect {
            x: 0.0,
            y: 40.0,
            width: 1440.0,
            height: 830.0,
        },
        Rect {
            x: -1920.0,
            y: -160.0,
            width: 1920.0,
            height: 1010.0,
        },
        Rect {
            x: 0.0,
            y: 0.0,
            width: 50.0,
            height: 16.0,
        },
    ] {
        let frame = settings.frame(safe, safe, 1000.0, &[]);
        assert!(frame.x >= safe.x && frame.y >= safe.y);
        assert!(frame.x + frame.width <= safe.x + safe.width);
        assert!(frame.y + frame.height <= safe.y + safe.height);
    }
    let safe = Rect {
        x: 0.0,
        y: 40.0,
        width: 1440.0,
        height: 830.0,
    };
    let original = settings.frame(safe, safe, 120.0, &[]);
    let moved = settings.frame(safe, safe, 120.0, &[original]);
    assert!(moved.y + moved.height < original.y);
    assert_eq!(moved.x, original.x);
    assert_eq!(settings.frame(safe, safe, 120.0, &[]), original);
    let tall = Rect {
        y: safe.y,
        height: safe.height,
        ..original
    };
    let left = settings.frame(safe, safe, 120.0, &[tall]);
    assert!(left.x + left.width < tall.x);
}

#[test]
fn keep_awake_placement_is_independent_and_persists_in_old_settings() {
    let mut config =
        Config::from_json(r#"{"time_indicator":{"enabled":true,"position":"BottomRight"}}"#)
            .unwrap();
    let awake = config.keep_awake_indicator;
    assert_eq!(awake.position, Position::TopRight);
    assert_eq!(awake.display_target, DisplayTarget::AllDisplays);
    assert_eq!((awake.offset_x, awake.offset_y), (0, 0));
    config.keep_awake_indicator = IndicatorSettings {
        position: Position::Left,
        display_target: DisplayTarget::NonMainDisplay,
        offset_x: 72,
        offset_y: -23,
    };
    let loaded = Config::from_json(&config.to_json().unwrap()).unwrap();
    assert_eq!(loaded.keep_awake_indicator, config.keep_awake_indicator);
    assert_eq!(loaded.time_indicator.position, Position::BottomRight);
    config.keep_awake_indicator.offset_x = -10001;
    assert!(config.to_json().is_err());
    config.keep_awake_indicator.offset_x = 0;
    config.keep_awake_indicator.offset_y = 10001;
    assert!(config.to_json().is_err());
}

#[test]
fn keep_awake_anchors_and_offsets_are_local_to_each_display() {
    use winlane::core::displays::Rect;
    let screen = Rect {
        x: -1440.0,
        y: -200.0,
        width: 1440.0,
        height: 900.0,
    };
    let safe = Rect {
        y: -160.0,
        height: 830.0,
        ..screen
    };
    let mut settings = IndicatorSettings::default();
    for (position, x, y) in [
        (Position::Top, -790.0, 638.0),
        (Position::Bottom, -790.0, -152.0),
        (Position::Left, -1432.0, 243.0),
        (Position::Right, -148.0, 243.0),
        (Position::TopLeft, -1432.0, 638.0),
        (Position::TopRight, -148.0, 638.0),
        (Position::BottomRight, -148.0, -152.0),
        (Position::BottomLeft, -1432.0, -152.0),
    ] {
        settings.position = position;
        let frame = settings.frame(screen, safe, 120.0, &[]);
        assert_eq!((frame.x, frame.y), (x, y));
    }
    let bottom = settings.frame(screen, safe, 120.0, &[]);
    let above = settings.frame(screen, safe, 120.0, &[bottom]);
    assert!(above.y > bottom.y + bottom.height);
    let next = settings.frame(screen, safe, 120.0, &[bottom, above]);
    assert!(next.y > above.y + above.height);
    settings.offset_x = 48;
    settings.offset_y = -20;
    let shifted = settings.frame(screen, safe, 120.0, &[]);
    assert_eq!((shifted.x, shifted.y), (bottom.x + 48.0, bottom.y + 20.0));
    settings.offset_x = 10000;
    settings.offset_y = 10000;
    let clamped = settings.frame(screen, safe, 120.0, &[]);
    assert_eq!(clamped.x + clamped.width, screen.x + screen.width);
    assert_eq!(clamped.y, screen.y);
}

#[test]
fn relaunch_preserves_the_mode_and_only_uses_the_remaining_time() {
    use winlane::features::keep_awake::Session;
    let start = SystemTime::UNIX_EPOCH + Duration::from_secs(100_000);
    for choice in CHOICES {
        let Some(session) = Session::new(choice, start) else {
            assert_eq!(choice, Choice::Stop);
            continue;
        };
        let saved = serde_json::to_string(&session).unwrap();
        let restored: Session = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored.choice(), choice);
        assert_eq!(restored.deadline(), choice.deadline(start));
        if let Some(end) = restored.deadline() {
            assert_eq!(
                restored.timeout_seconds(end - Duration::from_secs(75)),
                Some(75.0)
            );
            assert_eq!(
                restored.timeout_seconds(end - Duration::from_millis(250)),
                Some(1.0)
            );
            assert_eq!(restored.timeout_seconds(end), None);
            assert_eq!(restored.timeout_seconds(end + Duration::from_secs(1)), None);
            assert_eq!(
                restored.timeout_seconds(start - Duration::from_secs(1)),
                None
            );
        } else {
            assert_eq!(
                restored.timeout_seconds(start + Duration::from_secs(86400)),
                Some(0.0)
            );
        }
    }
}

#[test]
fn invalid_timers_cannot_become_indefinite_sessions() {
    use winlane::features::keep_awake::Session;
    let now = SystemTime::UNIX_EPOCH;
    for minutes in [0, 31, 90] {
        let session = Session::new(
            Choice::Start {
                minutes: Some(minutes),
                display: false,
            },
            now,
        )
        .unwrap();
        assert_eq!(session.timeout_seconds(now), None);
    }
    assert!(serde_json::from_str::<Session>(r#"{"Timed":{"minutes":30,"display":true}}"#).is_err());
}
