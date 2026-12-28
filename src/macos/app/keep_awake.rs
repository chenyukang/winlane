use super::*;

impl Delegate {
    pub(super) fn restore_keep_awake(&self) {
        use crate::macos::platform::logging::{self, Level};
        let mut runtime = self.ivars().keep_awake.borrow_mut();
        if let Err(error) = runtime.restore(NSUserDefaults::standardUserDefaults()) {
            logging::record(Level::Warn, "keep-awake", "restore-failed", || {
                error.clone()
            });
            self.ivars().keep_awake_error.replace(Some(error));
        } else if let Some(status) = runtime.indicator_status(std::time::SystemTime::now()) {
            logging::record(Level::Info, "keep-awake", "restored", || {
                use objc2_service_management::{SMAppService, SMAppServiceStatus};
                // SAFETY: Read the app's login status on the main thread without changing it.
                let login = unsafe { SMAppService::mainAppService().status() };
                format!(
                    "display={} remaining_minutes={:?} launch_at_login={}",
                    status.display,
                    status.remaining_minutes,
                    login == SMAppServiceStatus::Enabled
                )
            });
        }
    }

    pub(super) fn update_keep_awake_indicator(&self, force: bool) -> bool {
        let status = self
            .ivars()
            .keep_awake
            .borrow()
            .indicator_status(std::time::SystemTime::now());
        let mut indicator = self.ivars().keep_awake_indicator.borrow_mut();
        let previous = indicator.as_ref().and_then(|indicator| indicator.status);
        let changed = previous != status;
        let Some(status) = status else {
            indicator.take();
            return changed;
        };
        // The existing heartbeat checks time; redraw only when the minute or display changes.
        if !force && !changed {
            return false;
        }
        let occupied = self
            .ivars()
            .input_indicator
            .borrow()
            .as_ref()
            .map_or_else(Vec::new, |input| input.frames())
            .into_iter()
            .chain(
                self.ivars()
                    .time_indicator
                    .borrow()
                    .as_ref()
                    .map_or_else(Vec::new, |time| time.frames()),
            )
            .collect::<Vec<_>>();
        let screens = crate::macos::ui::input_indicator::screens(self.mtm());
        let indicator = indicator.get_or_insert_with(Default::default);
        let settings = self.ivars().config.borrow().keep_awake_indicator;
        indicator.configure(status, &settings, &screens, &occupied, self.mtm());
        indicator.show();
        changed
    }

    pub(super) fn filter_keep_awake(&self, selected: Option<SelectedResult>) {
        let state = self.ivars();
        let choices = winlane::features::keep_awake::matching(&state.query.borrow());
        let index = if let Some(SelectedResult::KeepAwake(choice)) = selected {
            choices.iter().position(|item| *item == choice)
        } else {
            None
        }
        .or_else(|| {
            let current = state
                .keep_awake
                .borrow()
                .current_choice(std::time::SystemTime::now());
            choices.iter().position(|choice| *choice == current)
        });
        self.clear_result_matches();
        state.keep_awake_matches.replace(choices);
        state.selected.set(index.unwrap_or(0));
        self.render();
    }

    pub(super) fn apply_keep_awake(&self) {
        let Some(SelectedResult::KeepAwake(choice)) = self.selected_result() else {
            return;
        };
        let result = self.ivars().keep_awake.borrow_mut().apply(choice);
        self.ivars().keep_awake_error.replace(result.err());
        self.update_keep_awake_indicator(true);
        self.render();
    }
}
