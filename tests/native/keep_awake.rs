use super::*;
use core_foundation::{
    base::{CFRelease, CFTypeRef},
    dictionary::CFDictionaryRef,
};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCopyProperties(id: u32) -> CFDictionaryRef;
}
fn exists(id: u32) -> bool {
    let properties = unsafe { IOPMAssertionCopyProperties(id) };
    if properties.is_null() {
        return false;
    }
    unsafe {
        CFRelease(properties as CFTypeRef);
    }
    true
}

pub fn verify() {
    let mut runtime = KeepAwake::default();
    assert!(runtime.indicator_status(SystemTime::now()).is_none());
    runtime
        .apply(Choice::Start {
            minutes: Some(30),
            display: false,
        })
        .unwrap();
    assert_eq!(
        runtime
            .indicator_status(SystemTime::now())
            .unwrap()
            .remaining_minutes,
        Some(30)
    );
    assert!(!runtime.indicator_status(SystemTime::now()).unwrap().display);
    let first = runtime.active.as_ref().unwrap()._assertions[0].0;
    assert!(exists(first));
    assert!(!runtime.expire(SystemTime::now()));
    runtime
        .apply(Choice::Start {
            minutes: None,
            display: true,
        })
        .unwrap();
    assert!(!exists(first));
    let status = runtime.indicator_status(SystemTime::now()).unwrap();
    assert!(status.display);
    assert!(status.remaining_minutes.is_none());
    let ids: Vec<_> = runtime
        .active
        .as_ref()
        .unwrap()
        ._assertions
        .iter()
        .map(|a| a.0)
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(ids.iter().all(|id| exists(*id)));
    assert!(!runtime.expire(SystemTime::now() + std::time::Duration::from_secs(86400)));
    runtime.apply(Choice::Stop).unwrap();
    assert!(runtime.indicator_status(SystemTime::now()).is_none());
    assert!(ids.iter().all(|id| !exists(*id)));
    runtime.apply(Choice::Stop).unwrap();
    runtime
        .apply(Choice::Start {
            minutes: Some(30),
            display: false,
        })
        .unwrap();
    let id = runtime.active.as_ref().unwrap()._assertions[0].0;
    let deadline = runtime.active.as_ref().unwrap().session.deadline().unwrap();
    assert_eq!(
        runtime.current_choice(SystemTime::now()),
        Choice::Start {
            minutes: Some(30),
            display: false
        }
    );
    assert_eq!(runtime.current_choice(deadline), Choice::Stop);
    assert!(
        runtime.active.is_some(),
        "selection must recognize expiry even before the timer clears it"
    );
    assert!(runtime.indicator_status(deadline).is_none());
    assert!(runtime.expire(deadline));
    assert!(!exists(id));
    // The system must also release a timed assertion without polling Winlane.
    let assertion = Assertion::new("PreventUserIdleSystemSleep", 0.05).unwrap();
    let start = std::time::Instant::now();
    while exists(assertion.0) && start.elapsed() < std::time::Duration::from_secs(3) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(!exists(assertion.0));
    let assertion = Assertion::new("PreventUserIdleSystemSleep", 0.0).unwrap();
    let id = assertion.0;
    drop(assertion);
    assert!(!exists(id));
}

#[test]
fn keep_awake_resumes_after_relaunch_until_explicitly_stopped() {
    let domain = test_domain("relaunch");
    let launch = || {
        let mut runtime = KeepAwake::default();
        runtime.restore(test_store(&domain)).unwrap();
        runtime
    };
    let choice = Choice::Start {
        minutes: Some(30),
        display: false,
    };
    let mut original = launch();
    original.apply(choice).unwrap();
    let id = original.active.as_ref().unwrap()._assertions[0].0;
    let deadline = original.active.as_ref().unwrap().session.deadline();
    assert!(test_store(&domain).stringForKey(session_key()).is_some());
    drop(original);
    assert!(!exists(id));

    let mut restarted = launch();
    assert_eq!(restarted.current_choice(SystemTime::now()), choice);
    assert_eq!(
        restarted.active.as_ref().unwrap().session.deadline(),
        deadline
    );
    assert!(exists(restarted.active.as_ref().unwrap()._assertions[0].0));
    restarted.apply(Choice::Stop).unwrap();
    drop(restarted);
    assert_eq!(launch().current_choice(SystemTime::now()), Choice::Stop);
    assert!(test_store(&domain).objectForKey(session_key()).is_none());
    test_store(&domain).removePersistentDomainForName(&domain);
}

fn test_domain(name: &str) -> Retained<NSString> {
    let domain = NSString::from_str(&format!(
        "com.example.winlane-awake-{name}-{}",
        std::process::id()
    ));
    test_store(&domain).removePersistentDomainForName(&domain);
    domain
}

fn test_store(domain: &NSString) -> Retained<NSUserDefaults> {
    use objc2::AnyThread;
    NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(domain)).unwrap()
}

#[test]
fn keep_awake_restores_replacement_display_mode_and_clears_expired_state() {
    let domain = test_domain("display");
    let store = test_store(&domain);
    let mut runtime = KeepAwake::default();
    runtime.restore(store.clone()).unwrap();
    let timed = Choice::Start {
        minutes: Some(60),
        display: false,
    };
    runtime.apply(timed).unwrap();
    let indefinite = Choice::Start {
        minutes: None,
        display: true,
    };
    runtime.apply(indefinite).unwrap();
    drop(runtime);

    let mut restored = KeepAwake::default();
    restored.restore(store.clone()).unwrap();
    assert_eq!(restored.current_choice(SystemTime::now()), indefinite);
    let active = restored.active.as_ref().unwrap();
    assert_eq!(active._assertions.len(), 2);
    assert!(
        active
            ._assertions
            .iter()
            .all(|assertion| exists(assertion.0))
    );
    assert_eq!(
        restored.indicator_status(SystemTime::now()).unwrap(),
        IndicatorStatus {
            display: true,
            remaining_minutes: None
        }
    );
    restored.apply(timed).unwrap();
    assert!(restored.expire(SystemTime::now() + std::time::Duration::from_secs(3601)));
    assert!(store.objectForKey(session_key()).is_none());
    store.removePersistentDomainForName(&domain);
}

#[test]
fn keep_awake_ignores_invalid_and_expired_records_on_launch() {
    let domain = test_domain("stale");
    let store = test_store(&domain);
    let expired = Session::new(
        Choice::Start {
            minutes: Some(30),
            display: true,
        },
        SystemTime::UNIX_EPOCH,
    )
    .unwrap();
    for value in [serde_json::to_string(&expired).unwrap(), "malformed".into()] {
        // SAFETY: This string is written only to the test suite's preferences.
        unsafe { store.setObject_forKey(Some(&NSString::from_str(&value)), session_key()) };
        let mut runtime = KeepAwake::default();
        runtime.restore(store.clone()).unwrap();
        assert!(runtime.active.is_none());
        assert!(store.objectForKey(session_key()).is_none());
    }
    store.removePersistentDomainForName(&domain);
}

#[test]
fn keep_awake_restored_assertion_expires_without_polling() {
    use std::time::{Duration, Instant};

    let domain = test_domain("timeout");
    let store = test_store(&domain);
    let deadline = SystemTime::now() + Duration::from_secs(1);
    let session = Session::Timed {
        minutes: 30,
        display: false,
        deadline,
    };
    let json = NSString::from_str(&serde_json::to_string(&session).unwrap());
    // SAFETY: Seed only this test's suite with the final second of a timed session.
    unsafe { store.setObject_forKey(Some(&json), session_key()) };
    let mut runtime = KeepAwake::default();
    runtime.restore(store.clone()).unwrap();
    let id = runtime.active.as_ref().unwrap()._assertions[0].0;
    assert!(exists(id));
    let start = Instant::now();
    while exists(id) && start.elapsed() < Duration::from_secs(4) {
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(
        !exists(id),
        "restoring must not restart a full 30-minute timer"
    );
    assert!(runtime.expire(deadline));
    assert!(store.objectForKey(session_key()).is_none());
    store.removePersistentDomainForName(&domain);
}
