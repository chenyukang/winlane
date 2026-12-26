use super::*;
use winlane::features::input_indicator::{DisplayTarget, Position};

pub(crate) fn verify(mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    let focused = app.keyWindow();
    let frontmost = NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .map(|app| app.processIdentifier());
    let mut indicator = Indicator::default();
    let mut settings = IndicatorSettings::default();
    assert!(indicator.surfaces.is_empty());
    let mut displays = vec![
        Screen {
            id: 1,
            frame: Rect {
                x: 0.0,
                y: 0.0,
                width: 1440.0,
                height: 900.0,
            },
            safe_area: Rect {
                x: 0.0,
                y: 40.0,
                width: 1440.0,
                height: 830.0,
            },
        },
        Screen {
            id: 2,
            frame: Rect {
                x: -1920.0,
                y: -200.0,
                width: 1920.0,
                height: 1080.0,
            },
            safe_area: Rect {
                x: -1920.0,
                y: -160.0,
                width: 1920.0,
                height: 1010.0,
            },
        },
    ];
    let status = IndicatorStatus {
        display: false,
        remaining_minutes: Some(30),
    };
    indicator.configure(status, &settings, &displays, &[], mtm);
    assert_eq!(indicator.surfaces.len(), 2);
    let panel = indicator.surfaces[0].panel.clone();
    for surface in &indicator.surfaces {
        assert!(!surface.panel.canBecomeKeyWindow());
        assert!(!surface.panel.canBecomeMainWindow());
        assert!(surface.panel.ignoresMouseEvents());
        assert!(!surface.panel.hidesOnDeactivate());
        assert!(surface.panel.collectionBehavior().contains(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
        ));
        assert!(!surface.panel.isVisible());
        assert_eq!(surface.text.stringValue().to_string(), status.label());
        let text = surface.text.frame();
        let bounds = surface.panel.contentView().unwrap().bounds();
        assert!(text.origin.y >= 0.0 && text.origin.y + text.size.height <= bounds.size.height);
        assert!(text.origin.x >= 0.0 && text.origin.x + text.size.width <= bounds.size.width);
    }
    let original = panel.frame();
    let occupied = [Rect {
        x: original.origin.x,
        y: original.origin.y,
        width: original.size.width,
        height: original.size.height,
    }];
    let next = IndicatorStatus {
        display: true,
        remaining_minutes: None,
    };
    indicator.configure(next, &settings, &displays, &occupied, mtm);
    assert_eq!(indicator.status, Some(next));
    assert!(
        std::ptr::eq(&*indicator.surfaces[0].panel, &*panel),
        "reuse panels across mode/countdown changes"
    );
    assert_eq!(
        indicator.surfaces[0].text.stringValue().to_string(),
        next.label()
    );
    assert!(panel.frame().origin.y + panel.frame().size.height < original.origin.y);
    indicator.configure(next, &settings, &displays, &[], mtm);
    assert_eq!(
        panel.frame().origin.y,
        original.origin.y,
        "restore the corner when input indicator moves away"
    );
    settings.position = Position::BottomLeft;
    settings.offset_x = 32;
    settings.offset_y = -20;
    settings.display_target = DisplayTarget::MainDisplay;
    indicator.configure(next, &settings, &displays, &[], mtm);
    assert_eq!(indicator.surfaces.len(), 1);
    let main_id = indicator.surfaces[0].id;
    settings.display_target = DisplayTarget::NonMainDisplay;
    indicator.configure(next, &settings, &displays, &[], mtm);
    assert_eq!(indicator.surfaces.len(), 1);
    let other = &indicator.surfaces[0];
    assert_ne!(other.id, main_id);
    let safe = displays
        .iter()
        .find(|s| s.id == other.id)
        .unwrap()
        .safe_area;
    let origin = other.panel.frame().origin;
    assert_eq!((origin.x, origin.y), (safe.x + 40.0, safe.y + 28.0));
    indicator.configure(next, &settings, &displays[..1], &[], mtm);
    assert!(indicator.surfaces.is_empty());
    assert_eq!(indicator.status, Some(next));
    settings.display_target = DisplayTarget::AllDisplays;
    displays[1].frame = displays[0].frame;
    displays[1].safe_area = displays[0].safe_area;
    indicator.configure(next, &settings, &displays, &[], mtm);
    assert_eq!(
        indicator.surfaces.len(),
        1,
        "mirrored displays need only one badge"
    );
    indicator.configure(next, &settings, &[], &[], mtm);
    assert!(indicator.surfaces.is_empty());
    drop(indicator);
    assert!(!panel.isVisible());
    assert_eq!(app.keyWindow(), focused);
    assert_eq!(
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .map(|app| app.processIdentifier()),
        frontmost
    );
    println!(
        "Keep Awake indicator: countdown and mode labels, click-through panels, safe placement, input indicator avoidance, display changes and cleanup; no overlays shown."
    );
}
