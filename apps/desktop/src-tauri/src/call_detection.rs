//! Explicit, process-local opt-in. The helper can observe controls but cannot start audio.
//! The recording gate serializes admission, disabling and binding a new session.
use super::{blocking, AppResult, Service, StartRequest};
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};
use tauri::{State, WebviewWindow};

pub(super) fn available() -> bool {
    cfg!(target_os = "macos") && !std::env::args_os().skip(1).eq(["--agent", "serve"])
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
enum Mode {
    Ask,
    Automatic,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Config {
    mode: Mode,
    zoom: bool,
    teams: bool,
    chime: bool,
    confirmed: bool,
    model_id: String,
    system_device_id: String,
    microphone_device_id: Option<String>,
}

impl Config {
    fn validate(&self) -> AppResult<()> {
        if !(self.zoom || self.teams)
            || (self.mode == Mode::Automatic && !self.confirmed)
            || [&self.model_id, &self.system_device_id]
                .into_iter()
                .chain(self.microphone_device_id.iter())
                .any(|id| id.trim().is_empty() || id.len() > 4096)
        {
            return Err("Apps, Aufnahmequellen und Freigabe prüfen. / Check apps, audio sources and consent.".into());
        }
        Ok(())
    }
    fn probe(&self) -> Observation {
        let mode = match (self.zoom, self.teams) {
            (true, true) => "--call-both",
            (true, false) => "--call-zoom",
            (false, true) => "--call-teams",
            _ => return Observation::Unknown,
        };
        self.parse(&query(mode))
    }
    fn parse(&self, raw: &str) -> Observation {
        match raw.trim() {
            "idle" => Observation::Idle,
            "permission" => Observation::Permission,
            value => match value.split_once(':') {
                Some((app, pid))
                    if ((self.zoom && app == "zoom") || (self.teams && app == "teams"))
                        && pid.parse::<i32>().is_ok_and(|n| n > 0) =>
                {
                    Observation::Call(value.into())
                }
                _ => Observation::Unknown,
            },
        }
    }
}

#[cfg(target_os = "macos")]
fn query(mode: &str) -> String {
    meeting_core::mac_call_query(mode).unwrap_or_default()
}
#[cfg(not(target_os = "macos"))]
fn query(_: &str) -> String {
    String::new()
}

#[derive(PartialEq, Eq)]
enum Observation {
    Idle,
    Permission,
    Unknown,
    Call(String),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct View {
    config: Option<Config>,
    status: &'static str,
    prompt: Option<u64>,
    app: Option<String>,
    automatic_recording: bool,
}

#[derive(Default)]
pub(super) struct Controller {
    config: Option<Config>,
    generation: u64,
    ready: bool,
    idle: u8,
    candidate: Option<String>,
    seen: Option<String>,
    prompt: Option<u64>,
    accepted: Option<u64>,
    session: Option<String>,
    stopping: bool,
    status: &'static str,
}
static SEQUENCE: AtomicU64 = AtomicU64::new(1);
fn next_id() -> u64 {
    SEQUENCE.fetch_add(1, Ordering::Relaxed)
}

pub(super) struct Ticket {
    id: u64,
    key: String,
    config: Config,
}
impl Ticket {
    pub(super) fn recheck(&self) -> AppResult<()> {
        if self.config.probe() != Observation::Call(self.key.clone()) {
            return Err("Anruf nicht mehr eindeutig erkannt. / Call no longer confirmed.".into());
        }
        Ok(())
    }
}

enum Action {
    None,
    Notify,
    Start(Ticket),
    Stop(String),
}

impl Controller {
    pub(super) fn view(&self) -> View {
        View {
            config: self.config.clone(),
            status: self.status,
            prompt: self.prompt,
            app: self
                .seen
                .as_ref()
                .and_then(|s| s.split_once(':'))
                .map(|(app, _)| app.to_owned()),
            automatic_recording: self.session.is_some(),
        }
    }
    fn arm(config: Config) -> Self {
        Self {
            ready: config.mode == Mode::Ask,
            config: Some(config),
            generation: next_id(),
            status: "checking",
            ..Self::default()
        }
    }
    fn answer(&mut self, id: u64, start: bool) -> AppResult<()> {
        if self.prompt != Some(id) {
            return Err("Anfrage abgelaufen. / Prompt expired.".into());
        }
        self.prompt = None;
        self.accepted = start.then_some(id);
        self.status = if start { "starting" } else { "dismissed" };
        Ok(())
    }
    pub(super) fn admit(&mut self, ticket: Option<&Ticket>) -> AppResult<()> {
        if let Some(t) = ticket {
            if self.accepted != Some(t.id) || self.seen.as_ref() != Some(&t.key) {
                return Err("Anfrage abgelaufen. / Prompt expired.".into());
            }
        }
        self.prompt = None;
        self.accepted = None;
        Ok(())
    }
    pub(super) fn started(&mut self, ticket: &Ticket, id: &str) {
        if ticket.config.mode == Mode::Automatic {
            self.session = Some(id.to_owned());
        }
        self.status = "recording";
    }
    pub(super) fn stopped(&mut self) {
        self.session = None;
        self.stopping = false;
        if matches!(self.status, "recording" | "stopping") {
            self.status = "dismissed";
        }
    }
    pub(super) fn owns(&self, id: &str) -> bool {
        self.session.as_deref() == Some(id)
    }

    // One edge per observed call. Unknown samples never count as idle or re-arm.
    fn observe(&mut self, observation: Observation, busy: bool) -> Action {
        let Some(config) = self.config.as_ref() else {
            return Action::None;
        };
        if let Some(id) = &self.session {
            if self.stopping
                || !matches!(&observation,Observation::Call(key) if Some(key)==self.seen.as_ref())
            {
                self.stopping = true;
                self.status = "stopping";
                return Action::Stop(id.clone());
            }
            return Action::None;
        }
        if busy {
            self.prompt = None;
            self.accepted = None;
        }
        let key = match observation {
            Observation::Call(key) => key,
            other => {
                self.prompt = None;
                self.accepted = None;
                self.candidate = None;
                if other == Observation::Idle {
                    self.idle = self.idle.saturating_add(1);
                    if self.seen.is_some() {
                        self.status = "dismissed";
                    }
                    if self.idle >= 3 {
                        self.seen = None;
                        self.ready = true;
                        self.status = "ready";
                    }
                } else {
                    self.idle = 0;
                    self.ready = config.mode == Mode::Ask;
                    self.status = if other == Observation::Permission {
                        "permission"
                    } else {
                        "unknown"
                    };
                }
                return Action::None;
            }
        };
        self.idle = 0;
        if let Some(seen) = &self.seen {
            if *seen != key || busy {
                self.prompt = None;
                self.accepted = None;
                if self.status != "recording" {
                    self.status = "dismissed";
                }
            } else if let Some(id) = self.accepted {
                return Action::Start(Ticket {
                    id,
                    key,
                    config: config.clone(),
                });
            }
            return Action::None;
        }
        if busy || !self.ready {
            self.seen = Some(key);
            self.status = "dismissed";
            return Action::None;
        }
        if self.candidate.as_ref() != Some(&key) {
            self.candidate = Some(key);
            return Action::None;
        }
        self.seen = Some(key.clone());
        self.candidate = None;
        let id = next_id();
        if config.mode == Mode::Ask {
            self.prompt = Some(id);
            self.status = "prompt";
            Action::Notify
        } else {
            self.accepted = Some(id);
            self.status = "starting";
            Action::Start(Ticket {
                id,
                key,
                config: config.clone(),
            })
        }
    }
}

fn present(window: &WebviewWindow, chime: bool) -> bool {
    if window.show().is_err() || window.unminimize().is_err() {
        return false;
    }
    let _ = window.set_focus();
    if chime {
        let _ = query("--call-chime");
    }
    true
}

fn monitor(
    service: Arc<Service>,
    window: WebviewWindow,
    generation: u64,
    config: Config,
) -> AppResult<()> {
    loop {
        if service.lock()?.calls.generation != generation {
            return Ok(());
        }
        let observation = config.probe();
        let action = {
            let mut inner = service.lock()?;
            if inner.calls.generation != generation {
                return Ok(());
            }
            let busy = inner.transitioning || inner.active.is_some() || inner.maintenance_reserved;
            inner.calls.observe(observation, busy)
        };
        let failed = match action {
            Action::None => false,
            Action::Notify => !present(&window, config.chime),
            Action::Stop(id) => {
                // Retry a busy transition. The session guard prevents touching a later manual capture.
                let _ = service.stop_for(None, Some(&id));
                false
            }
            Action::Start(ticket) => {
                let app = if ticket.key.starts_with("zoom:") {
                    "Zoom"
                } else {
                    "Teams"
                };
                let request = StartRequest {
                    title: format!(
                        "{} · {}",
                        app,
                        chrono::Local::now().format("%Y-%m-%d %H:%M")
                    ),
                    model_id: config.model_id.clone(),
                    system_device_id: config.system_device_id.clone(),
                    microphone_device_id: config.microphone_device_id.clone(),
                };
                (config.mode == Mode::Automatic && !present(&window, config.chime))
                    || service.start_checked(request, None, Some(&ticket)).is_err()
            }
        };
        if failed {
            let mut inner = service.lock()?;
            if inner.calls.generation != generation {
                return Ok(());
            }
            inner.calls.prompt = None;
            inner.calls.accepted = None;
            inner.calls.status = "failed";
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}

#[tauri::command]
pub(crate) async fn configure_calls(
    service: State<'_, Arc<Service>>,
    window: WebviewWindow,
    config: Option<Config>,
) -> AppResult<()> {
    if !available() || window.label() != "main" {
        return Err("Unavailable".into());
    }
    let service = Arc::clone(&service);
    blocking(move || {
        let _gate = service.try_transition()?;
        if service.lock()?.calls.session.is_some() {
            return Err("Zuerst Aufnahme beenden. / Stop recording first.".into());
        }
        let Some(config) = config else {
            service.lock()?.calls = Controller::default();
            return Ok(());
        };
        config.validate()?;
        if service.lock()?.calls.config.is_some() {
            return Err("Zuerst deaktivieren. / Disable first.".into());
        }
        if query("--call-permission").trim() != "ready" {
            return Err("macOS-Bedienungshilfen für Meeting for Handy bzw. HandyMeetingCapture erlauben und erneut aktivieren. / Allow Accessibility for Meeting for Handy or HandyMeetingCapture in macOS and enable again.".into());
        }
        let mut inner = service.lock()?;
        if inner.active.is_some() || inner.transitioning || inner.maintenance_reserved {
            return Err("Bitte warten. / Try again when idle.".into());
        }
        let controller = Controller::arm(config.clone());
        let generation = controller.generation;
        let worker = Arc::clone(&service);
        std::thread::Builder::new().name("call-monitor".into()).spawn(move || {
            let _ = monitor(worker, window, generation, config);
        }).map_err(|_| "Anruferkennung nicht verfügbar. / Call detection unavailable.")?;
        inner.calls = controller;
        Ok(())
    }).await
}

#[tauri::command]
pub(crate) fn answer_call(
    service: State<'_, Arc<Service>>,
    window: WebviewWindow,
    id: u64,
    start: bool,
) -> AppResult<()> {
    if !available() || window.label() != "main" {
        return Err("Unavailable".into());
    }
    service.lock()?.calls.answer(id, start)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn config(mode: Mode) -> Config {
        Config {
            mode,
            zoom: true,
            teams: false,
            chime: false,
            confirmed: mode == Mode::Automatic,
            model_id: "test".into(),
            system_device_id: "default".into(),
            microphone_device_id: None,
        }
    }
    fn call() -> Observation {
        Observation::Call("zoom:42".into())
    }
    fn idle(c: &mut Controller) {
        for _ in 0..3 {
            assert!(matches!(c.observe(Observation::Idle, false), Action::None));
        }
    }
    fn enter(c: &mut Controller) -> Action {
        assert!(matches!(c.observe(call(), false), Action::None));
        c.observe(call(), false)
    }
    #[test]
    fn manual_is_silent_and_automatic_requires_positive_consent_and_an_app() {
        let mut c = Controller::default();
        assert!(matches!(enter(&mut c), Action::None));
        let mut cfg = config(Mode::Automatic);
        assert!(cfg.validate().is_ok());
        cfg.confirmed = false;
        assert!(cfg.validate().is_err());
        cfg.confirmed = true;
        cfg.zoom = false;
        assert!(cfg.validate().is_err());
        cfg.teams = true;
        assert!(cfg.validate().is_ok());
        for bad in [
            "zoom:42",
            "teams:0",
            "teams:1:2",
            "teams:17\nidle",
            "",
            "ready",
        ] {
            assert!(cfg.parse(bad) == Observation::Unknown);
        }
        assert!(cfg.parse("teams:17\n") == Observation::Call("teams:17".into()));
    }
    #[test]
    fn one_prompt_even_after_dismissal_unknown_or_two_idle_samples() {
        let mut c = Controller::arm(config(Mode::Ask));
        assert!(matches!(enter(&mut c), Action::Notify));
        let id = c.view().prompt.unwrap();
        for _ in 0..100 {
            assert!(matches!(c.observe(call(), false), Action::None));
        }
        c.answer(id, false).unwrap();
        assert!(c.answer(id, true).is_err());
        for sample in [
            Observation::Unknown,
            Observation::Idle,
            Observation::Idle,
            call(),
            call(),
        ] {
            assert!(matches!(c.observe(sample, false), Action::None));
        }
        idle(&mut c);
        assert!(matches!(enter(&mut c), Action::Notify));
        assert!(c.answer(id, true).is_err());
        let fresh = c.view().prompt.unwrap();
        c.observe(Observation::Permission, false);
        assert!(c.answer(fresh, true).is_err());
    }
    #[test]
    fn pending_click_cannot_start_after_disarm_manual_start_or_changed_call() {
        let mut c = Controller::arm(config(Mode::Ask));
        enter(&mut c);
        c.answer(c.prompt.unwrap(), true).unwrap();
        let Action::Start(ticket) = c.observe(call(), false) else {
            panic!()
        };
        assert!(Controller::arm(config(Mode::Ask))
            .admit(Some(&ticket))
            .is_err());
        c.admit(None).unwrap();
        assert!(c.admit(Some(&ticket)).is_err());
        idle(&mut c);
        enter(&mut c);
        c.answer(c.prompt.unwrap(), true).unwrap();
        assert!(matches!(
            c.observe(Observation::Call("zoom:43".into()), false),
            Action::None
        ));
        assert!(matches!(c.observe(call(), false), Action::None));
    }
    #[test]
    fn no_late_auto_start_when_armed_in_call_busy_or_recovering_permission() {
        let mut c = Controller::arm(config(Mode::Automatic));
        assert!(matches!(enter(&mut c), Action::None));
        idle(&mut c);
        c.observe(call(), true);
        assert!(matches!(enter(&mut c), Action::None));
        idle(&mut c);
        c.observe(Observation::Permission, false);
        assert!(matches!(enter(&mut c), Action::None));
    }
    #[test]
    fn only_automatic_recording_stops_on_lost_detection_and_retries_same_session() {
        for mode in [Mode::Automatic, Mode::Ask] {
            let mut c = Controller::arm(config(mode));
            idle(&mut c);
            let mut action = enter(&mut c);
            if mode == Mode::Ask {
                assert!(matches!(action, Action::Notify));
                c.answer(c.prompt.unwrap(), true).unwrap();
                action = c.observe(call(), false);
            }
            let Action::Start(ticket) = action else {
                panic!()
            };
            c.admit(Some(&ticket)).unwrap();
            c.started(&ticket, "first");
            assert!(matches!(c.observe(call(), true), Action::None));
            let stop = c.observe(Observation::Unknown, true);
            if mode == Mode::Automatic {
                assert!(matches!(stop,Action::Stop(id) if id=="first"));
                assert!(matches!(c.observe(call(),true),Action::Stop(id) if id=="first"));
            } else {
                assert!(matches!(stop, Action::None));
            }
            c.stopped();
            assert!(matches!(enter(&mut c), Action::None));
        }
    }
}
