use core_foundation::{
    base::TCFType,
    string::{CFString, CFStringRef},
};
use objc2::rc::Retained;
use objc2_foundation::{NSString, NSUserDefaults, ns_string};
use std::time::SystemTime;
use winlane::{
    features::keep_awake::{Choice, IndicatorStatus, Session},
    tr, trf,
};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCreateWithDescription(
        kind: CFStringRef,
        name: CFStringRef,
        details: CFStringRef,
        reason: CFStringRef,
        path: CFStringRef,
        timeout: f64,
        action: CFStringRef,
        id: *mut u32,
    ) -> i32;
    fn IOPMAssertionRelease(id: u32) -> i32;
}

struct Assertion(u32);
impl Assertion {
    fn new(kind: &str, seconds: f64) -> Result<Self, String> {
        let kind = CFString::new(kind);
        let name = CFString::new("Winlane Keep Awake");
        let release = CFString::new("TimeoutActionRelease");
        let mut id = 0;
        // IOKit owns the assertion; the timeout also expires if the UI thread stalls.
        let result = unsafe {
            IOPMAssertionCreateWithDescription(
                kind.as_concrete_TypeRef(),
                name.as_concrete_TypeRef(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                seconds,
                release.as_concrete_TypeRef(),
                &mut id,
            )
        };
        if result != 0 {
            return Err(trf!(
                "无法开启防休眠（{}）。",
                "Could not enable Keep Awake ({}).",
                result
            ));
        }
        Ok(Self(id))
    }
}
impl Drop for Assertion {
    fn drop(&mut self) {
        // An already expired assertion may have been released by IOKit.
        unsafe {
            IOPMAssertionRelease(self.0);
        }
    }
}

fn session_key() -> &'static NSString {
    ns_string!("WinlaneKeepAwakeSessionV1")
}

struct Active {
    session: Session,
    _assertions: Vec<Assertion>,
}

#[derive(Default)]
pub struct KeepAwake {
    active: Option<Active>,
    store: Option<Retained<NSUserDefaults>>,
}

impl KeepAwake {
    pub fn restore(&mut self, store: Retained<NSUserDefaults>) -> Result<(), String> {
        self.store = Some(store.clone());
        let Some(saved) = store.objectForKey(session_key()) else {
            return Ok(());
        };
        let session = saved
            .downcast::<NSString>()
            .ok()
            .and_then(|value| serde_json::from_str::<Session>(&value.to_string()).ok());
        if let Some(session) = session
            && let Some(seconds) = session.timeout_seconds(SystemTime::now())
        {
            return self.activate(session, seconds);
        }
        store.removeObjectForKey(session_key());
        Ok(())
    }

    pub fn apply(&mut self, choice: Choice) -> Result<(), String> {
        if choice == Choice::Stop {
            self.stop();
            return Ok(());
        }
        let now = SystemTime::now();
        let invalid = || tr!("防休眠时长无效。", "Invalid Keep Awake duration.").to_string();
        let session = Session::new(choice, now).ok_or_else(invalid)?;
        let seconds = session.timeout_seconds(now).ok_or_else(invalid)?;
        let json = serde_json::to_string(&session).map_err(|_| invalid())?;
        self.activate(session, seconds)?;
        if let Some(store) = &self.store {
            // SAFETY: Only the session description is stored, never a process-local assertion ID.
            unsafe { store.setObject_forKey(Some(&NSString::from_str(&json)), session_key()) };
        }
        Ok(())
    }

    fn activate(&mut self, session: Session, seconds: f64) -> Result<(), String> {
        let mut assertions = vec![Assertion::new("PreventUserIdleSystemSleep", seconds)?];
        if matches!(session.choice(), Choice::Start { display: true, .. }) {
            assertions.push(Assertion::new("PreventUserIdleDisplaySleep", seconds)?);
        }
        // Acquire every new assertion before replacing the current session.
        self.active = Some(Active {
            session,
            _assertions: assertions,
        });
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(store) = &self.store {
            store.removeObjectForKey(session_key());
        }
        self.active.take();
    }

    pub fn expire(&mut self, now: SystemTime) -> bool {
        if self
            .active
            .as_ref()
            .and_then(|a| a.session.deadline())
            .is_some_and(|end| now >= end)
        {
            self.stop();
            return true;
        }
        false
    }

    pub fn current_choice(&self, now: SystemTime) -> Choice {
        self.active
            .as_ref()
            .filter(|active| active.session.deadline().is_none_or(|end| now < end))
            .map_or(Choice::Stop, |active| active.session.choice())
    }

    pub fn status(&self) -> String {
        match &self.active {
            None => tr!("防休眠已关闭", "Keep Awake is off").into(),
            Some(active) => {
                let duration = active.session.deadline().map_or_else(
                    || tr!("直到手动关闭", "until turned off").into(),
                    |end| {
                        let remaining = end.duration_since(SystemTime::now()).unwrap_or_default();
                        let minutes = (remaining.as_secs()
                            + u64::from(remaining.subsec_nanos() > 0))
                        .div_ceil(60);
                        trf!("剩余 {} 分钟", "{} minutes remaining", minutes)
                    },
                );
                format!("{} · {}", active.session.choice().detail(), duration)
            }
        }
    }

    pub fn indicator_status(&self, now: SystemTime) -> Option<IndicatorStatus> {
        let active = self.active.as_ref()?;
        IndicatorStatus::new(active.session.choice(), active.session.deadline(), now)
    }
}

#[cfg(test)]
#[path = "../../../tests/native/keep_awake.rs"]
pub(crate) mod tests;
