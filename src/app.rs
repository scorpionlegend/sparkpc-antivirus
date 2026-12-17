//! Application state, behaviour and the shared window chrome.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, Vec2,
};

use crate::model::*;
use crate::theme::{self, Icon, Palette};

use crate::addons;
use crate::engine::{self, EngineEvent};
use crate::realtime;
use crate::startup;
use crate::update;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Overview,
    Scans,
    Protection,
    Computer,
    WebEmail,
    HackerAttacks,
    PersonalData,
    Firewall,
    Privacy,
    Performance,
    Quarantine,
    Notifications,
    Settings,
}

impl Page {
    /// The pages listed in the Menu (the four protection areas open from the
    /// home screen and are listed separately).
    pub const ALL: [Page; 9] = [
        Page::Overview,
        Page::Scans,
        Page::Protection,
        Page::Firewall,
        Page::Privacy,
        Page::Performance,
        Page::Quarantine,
        Page::Notifications,
        Page::Settings,
    ];

    pub fn for_category(cat: ShieldCategory) -> Page {
        match cat {
            ShieldCategory::Computer => Page::Computer,
            ShieldCategory::WebEmail => Page::WebEmail,
            ShieldCategory::HackerAttacks => Page::HackerAttacks,
            ShieldCategory::PersonalData => Page::PersonalData,
        }
    }

    /// Every page, including the four protection areas.
    pub fn every() -> impl Iterator<Item = Page> {
        Self::ALL
            .into_iter()
            .chain(ShieldCategory::ALL.iter().map(|c| Page::for_category(*c)))
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::Scans => "Scan Center",
            Page::Protection => "Protection",
            Page::Computer => "Computer",
            Page::WebEmail => "Web & Email",
            Page::HackerAttacks => "Hacker Attacks",
            Page::PersonalData => "Personal Data",
            Page::Firewall => "Firewall",
            Page::Privacy => "Privacy",
            Page::Performance => "Performance",
            Page::Quarantine => "Quarantine",
            Page::Notifications => "Notifications",
            Page::Settings => "Settings",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Overview => "Everything that keeps this PC safe, at a glance",
            Page::Scans => "Check this PC for viruses, junk and other issues",
            Page::Protection => "The shields that watch over you in real time",
            Page::Computer => ShieldCategory::Computer.subtitle(),
            Page::WebEmail => ShieldCategory::WebEmail.subtitle(),
            Page::HackerAttacks => ShieldCategory::HackerAttacks.subtitle(),
            Page::PersonalData => ShieldCategory::PersonalData.subtitle(),
            Page::Firewall => "Control what can reach this PC over the network",
            Page::Privacy => "Keep your camera, data and browsing to yourself",
            Page::Performance => "Clean up junk and keep your apps fresh",
            Page::Quarantine => "Suspicious files are kept here, harmless until you decide",
            Page::Notifications => "What SparkPC has done recently",
            Page::Settings => "How SparkPC behaves on this PC",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Page::Overview => Icon::Overview,
            Page::Scans => Icon::Scan,
            Page::Protection => Icon::Shield,
            Page::Computer => Icon::Monitor,
            Page::WebEmail => Icon::Globe,
            Page::HackerAttacks => Icon::Firewall,
            Page::PersonalData => Icon::Person,
            Page::Firewall => Icon::Firewall,
            Page::Privacy => Icon::Lock,
            Page::Performance => Icon::Speed,
            Page::Quarantine => Icon::Box,
            Page::Notifications => Icon::Bell,
            Page::Settings => Icon::Gear,
        }
    }
}

pub struct Shot {
    pub path: PathBuf,
    pub frames: u32,
    pub requested: bool,
    pub saved: Arc<AtomicBool>,
    pub close_frames: u32,
}

/// An add-on removal waiting for the user's confirmation.
#[derive(Clone)]
pub struct PendingAddons {
    pub finding_id: u32,
    pub files: Vec<PathBuf>,
    pub summary: String,
}

pub struct AegisApp {
    pub palette: Palette,
    pub page: Page,

    pub shields: Vec<Shield>,
    pub firewall_enabled: bool,
    pub firewall_profile: usize,
    pub firewall_ask: bool,
    pub firewall_internet_lock: bool,
    pub firewall_rules: Vec<FirewallRule>,

    pub vpn_connected: bool,
    pub vpn_location: usize,
    pub vpn_progress: Option<f32>,
    pub webcam_enabled: bool,
    pub sensitive_progress: Option<f32>,
    pub weak_passwords: u32,

    pub scan: Option<ScanRun>,
    pub scan_history: Vec<ScanHistoryEntry>,
    pub scan_counter: u32,
    pub custom_path: String,
    /// Events from the background file engine of the running scan.
    pub scan_hits: Option<Receiver<EngineEvent>>,

    pub quarantine: Vec<QuarantineItem>,
    pub next_quarantine_id: u32,

    /// A scan finding whose action waits for the user to confirm.
    pub pending_addons: Option<PendingAddons>,
    /// Threats caught by the real-time file shield.
    pub realtime: Option<realtime::Watcher>,
    /// Seconds since the configuration was last saved, and the saved text.
    config_timer: f32,
    saved_config: String,

    pub notifications: Vec<NotificationItem>,
    pub toasts: Vec<Toast>,

    pub junk: Vec<JunkCategory>,
    pub cleaning: Option<f32>,
    pub software: Vec<SoftwareItem>,
    pub drivers: Vec<DriverItem>,
    /// The user's real startup entries.
    pub startup: Vec<startup::StartupEntry>,

    pub defs_version: String,
    pub defs_updated: String,
    pub defs_check: Option<f32>,
    pub defs_up_to_date: bool,
    /// Result of the background definition download, when one is running.
    pub defs_update: Option<Receiver<Result<engine::SignatureBundle, String>>>,
    pub defs_error: Option<String>,
    /// Result of the background release check, when one is running.
    pub app_update: Option<Receiver<Result<String, String>>>,
    pub app_latest: Option<String>,
    /// Download of a new app package, when one is running.
    pub app_download: Option<Receiver<Result<update::UpdatePackage, String>>>,
    /// Download progress, 0..=100, shared with the download thread.
    pub app_download_progress: Option<Arc<AtomicU32>>,

    pub settings: Settings,
    pub days_since_smart_scan: u32,
    pub session_time: f64,

    /// Which shield's detail window is open, if any.
    pub shield_dialog: Option<usize>,

    pub shot: Option<Shot>,
}

impl AegisApp {
    pub fn new(shot: Option<Shot>) -> Self {
        let mut app = Self {
            palette: Palette::dark(),
            page: Page::Overview,
            shields: default_shields(),
            firewall_enabled: true,
            firewall_profile: 1,
            firewall_ask: true,
            firewall_internet_lock: false,
            firewall_rules: default_firewall_rules(),
            vpn_connected: false,
            vpn_location: 0,
            vpn_progress: None,
            webcam_enabled: true,
            sensitive_progress: None,
            weak_passwords: 3,
            scan: None,
            scan_history: vec![
                ScanHistoryEntry {
                    kind: ScanKind::Smart,
                    when: "Yesterday, 18:42".into(),
                    issues: 4,
                    duration: "1 min 12 s".into(),
                },
                ScanHistoryEntry {
                    kind: ScanKind::Full,
                    when: "2 December, 09:15".into(),
                    issues: 0,
                    duration: "18 min 40 s".into(),
                },
            ],
            scan_counter: 0,
            custom_path: default_scan_folder(),
            scan_hits: None,
            quarantine: vec![
                QuarantineItem {
                    id: 1,
                    threat: "Win32:Malware-gen".into(),
                    file: "setup_installer.exe".into(),
                    path: "C:\\Users\\Public\\Downloads\\setup_installer.exe".into(),
                    date: "Yesterday, 18:42".into(),
                    stored: None,
                },
                QuarantineItem {
                    id: 2,
                    threat: "PUP:Win32/Adware".into(),
                    file: "fc.exe".into(),
                    path: "C:\\Program Files (x86)\\FreeConverter\\fc.exe".into(),
                    date: "2 December, 09:15".into(),
                    stored: None,
                },
            ],
            next_quarantine_id: 3,
            pending_addons: None,
            realtime: None,
            config_timer: 0.0,
            saved_config: String::new(),
            notifications: vec![],
            toasts: vec![],
            junk: default_junk(),
            cleaning: None,
            software: default_software(),
            drivers: default_drivers(),
            startup: load_startup(),
            defs_version: "26121600".into(),
            defs_updated: "Today, 09:14".into(),
            defs_check: None,
            defs_up_to_date: true,
            defs_update: None,
            defs_error: None,
            app_update: None,
            app_latest: None,
            app_download: None,
            app_download_progress: None,
            settings: Settings {
                notifications: true,
                sounds: false,
                auto_update: true,
                do_not_disturb: false,
                launch_at_startup: true,
                light_theme: false,
                scan_reminder: true,
            },
            days_since_smart_scan: 31,
            session_time: 0.0,
            shield_dialog: None,
            shot,
        };
        // Settings, shields and the firewall come back from the last run.
        app.load_config();
        if app.settings.light_theme {
            app.palette = Palette::light();
        }
        app.saved_config = app.config_json().to_string();
        // Definitions downloaded by an earlier run are loaded and used.
        if let Some(bundle) = engine::load_cached() {
            engine::install_signatures(bundle.entries.clone());
            app.defs_version = bundle.version;
            app.defs_updated = bundle.updated;
        }
        app.notify(
            "Welcome back",
            "Your protection is up to date. Smart Scan is due - it has been 31 days.",
            Severity::Info,
            false,
        );
        app.notify(
            "Firewall blocked an app",
            "unknown_app.exe tried to open a port. It was blocked.",
            Severity::Warning,
            false,
        );
        app.notify(
            "Virus definitions updated",
            &format!("Version {} is installed and active.", app.defs_version),
            Severity::Info,
            false,
        );
        app
    }

    // ------------------------------------------------------------------ time & animation

    pub fn tick(&mut self, ctx: &egui::Context, dt: f32) {
        self.session_time += dt as f64;
        let mut want_repaint = false;

        // Scan engine.
        // First, feed in the events of the real file engine (it runs beside the
        // UI on its own thread while the scan advances).
        let engine_alive = self.scan_hits.is_some();
        let mut events: Vec<EngineEvent> = Vec::new();
        let mut disconnected = false;
        if let Some(rx) = &self.scan_hits {
            loop {
                match rx.try_recv() {
                    Ok(ev) => events.push(ev),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if disconnected {
            self.scan_hits = None;
        }

        let mut finished: Option<(ScanKind, u32, f64)> = None;
        if let Some(scan) = &mut self.scan {
            for ev in events {
                match ev {
                    EngineEvent::Started { total } => scan.total_files = total,
                    EngineEvent::File { path, threat } => {
                        scan.files_scanned += 1;
                        scan.current_file = path.display().to_string();
                        if let Some(threat) = threat {
                            let id = scan.findings.iter().map(|f| f.id).max().unwrap_or(0) + 1;
                            scan.findings.push(Finding {
                                id,
                                stage: scan.stage,
                                severity: Severity::Threat,
                                title: threat,
                                detail: path.display().to_string(),
                                resolved: false,
                                action: FindingAction::None,
                                files: Vec::new(),
                            });
                        }
                    }
                }
            }
            if scan.status == ScanStatus::Running {
                want_repaint = true;
                scan.elapsed += dt as f64;
                if engine_alive || disconnected {
                    // Real progress: the share of the walked files already read.
                    let total = scan.total_files.max(scan.files_scanned).max(1);
                    let fraction = (scan.files_scanned as f32 / total as f32).clamp(0.0, 1.0);
                    let stages = scan.kind.stages().len() as f32;
                    let pos = fraction * stages;
                    scan.stage = (pos.floor() as usize).min(scan.kind.stages().len() - 1);
                    scan.stage_progress = (pos - scan.stage as f32) * 100.0;
                    if scan.files_scanned > 0 && scan.files_scanned >= scan.total_files {
                        scan.stage_progress = 100.0;
                        scan.status = ScanStatus::Finished;
                        finished = Some((scan.kind, scan.unresolved() as u32, scan.elapsed));
                    } else if disconnected {
                        // The engine went away before it started: end cleanly.
                        scan.status = ScanStatus::Finished;
                        finished = Some((scan.kind, scan.unresolved() as u32, scan.elapsed));
                    }
                } else {
                    // No file engine at all (for example in tests): the staged
                    // animation of the original product.
                    scan.stage_elapsed += dt;
                    let stage_len = stage_seconds(scan.kind);
                    scan.stage_progress += dt / stage_len * 100.0;
                    if scan.stage_progress >= 100.0 {
                        scan.stage += 1;
                        scan.stage_progress = 0.0;
                        scan.stage_elapsed = 0.0;
                        if scan.stage >= scan.kind.stages().len() {
                            scan.stage = scan.kind.stages().len() - 1;
                            scan.stage_progress = 100.0;
                            scan.status = ScanStatus::Finished;
                            finished = Some((scan.kind, scan.unresolved() as u32, scan.elapsed));
                        }
                    }
                }
            }
        }
        if let Some((kind, issues, duration)) = finished {
            if kind == ScanKind::Smart {
                self.days_since_smart_scan = 0;
            }
            self.scan_history.insert(
                0,
                ScanHistoryEntry {
                    kind,
                    when: "Just now".into(),
                    issues,
                    duration: format_duration(duration),
                },
            );
            self.notify(
                &format!("{} finished", kind.title()),
                &if issues == 0 {
                    "No issues found. This PC looks clean.".to_string()
                } else {
                    format!("{issues} issue(s) found. Open Scan Center to resolve them.")
                },
                if issues == 0 { Severity::Info } else { Severity::Warning },
                true,
            );
        }

        // Real-time file shield: it follows the File Shield switch and holds
        // anything it catches.
        let file_shield_on = self
            .shields
            .iter()
            .any(|s| s.name == "File Shield" && s.enabled);
        #[cfg(not(test))]
        {
            if file_shield_on && self.realtime.is_none() {
                self.realtime = Some(realtime::Watcher::start(realtime::watch_dirs()));
            }
        }
        let mut caught = Vec::new();
        if let Some(watcher) = &self.realtime {
            while let Ok(item) = watcher.try_recv() {
                if file_shield_on {
                    caught.push(item);
                }
            }
        }
        for item in caught {
            match self.add_quarantine(&item.threat, &item.path.display().to_string()) {
                Ok(()) => self.notify(
                    "Threat blocked",
                    &format!(
                        "{} was found in {} and moved to Quarantine.",
                        item.threat,
                        item.path.display()
                    ),
                    Severity::Warning,
                    true,
                ),
                Err(error) => self.notify(
                    "Threat found",
                    &format!(
                        "{} in {} - it could not be quarantined: {error}",
                        item.threat,
                        item.path.display()
                    ),
                    Severity::Warning,
                    true,
                ),
            }
        }

        // VPN connection animation.
        if let Some(p) = &mut self.vpn_progress {
            want_repaint = true;
            *p += dt / 1.2;
            if *p >= 1.0 {
                self.vpn_connected = !self.vpn_connected;
                self.vpn_progress = None;
                let msg = if self.vpn_connected {
                    format!("Private connection established via {}.", VPN_LOCATIONS[self.vpn_location])
                } else {
                    "Private connection closed.".to_string()
                };
                self.notify("SecureLine VPN", &msg, Severity::Info, true);
            }
        }

        // Sensitive data scan animation.
        if let Some(p) = &mut self.sensitive_progress {
            want_repaint = true;
            *p += dt / 2.0;
            if *p >= 1.0 {
                self.sensitive_progress = None;
                self.notify(
                    "Sensitive Data Shield",
                    "Scan complete. 2 documents with personal data were found and protected.",
                    Severity::Info,
                    true,
                );
            }
        }

        // Definitions update: apply the downloaded file when it arrives.
        let mut update_result: Option<Result<engine::SignatureBundle, String>> = None;
        let mut update_done = false;
        if let Some(rx) = &self.defs_update {
            match rx.try_recv() {
                Ok(result) => {
                    update_result = Some(result);
                    update_done = true;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => update_done = true,
            }
        }
        if update_done {
            self.defs_update = None;
            self.defs_check = None;
        }
        match update_result {
            Some(Ok(bundle)) => {
                let count = bundle.entries.len();
                engine::install_signatures(bundle.entries.clone());
                self.defs_error = engine::save_cached(&bundle).err();
                self.defs_version = bundle.version.clone();
                self.defs_updated = "Just now".into();
                self.defs_up_to_date = true;
                self.notify(
                    "Virus definitions updated",
                    &format!("Version {} with {count} signature(s) is active.", bundle.version),
                    Severity::Info,
                    true,
                );
            }
            Some(Err(error)) => {
                self.defs_error = Some(error.clone());
                self.notify("Definition update failed", &error, Severity::Warning, true);
            }
            None => {}
        }

        // Definitions check animation: the bar fills while the download runs
        // in the background; the result above clears it.
        if let Some(p) = &mut self.defs_check {
            want_repaint = true;
            *p = (*p + dt / 1.1).min(1.0);
            if *p >= 1.0 && self.defs_update.is_none() {
                self.defs_check = None;
            }
        }

        // App release check: remember the newest tag, or say why it failed.
        let mut app_update_result: Option<Result<String, String>> = None;
        if let Some(rx) = &self.app_update {
            match rx.try_recv() {
                Ok(result) => app_update_result = Some(result),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    app_update_result = Some(Err("the check stopped unexpectedly".into()))
                }
            }
        }
        if let Some(result) = app_update_result {
            self.app_update = None;
            match result {
                Ok(tag) => self.app_latest = Some(tag),
                Err(error) => {
                    self.notify("Update check failed", &error, Severity::Warning, true)
                }
            }
        }

        // App update download: install it (Windows) or point at the saved file.
        let mut download_result: Option<Result<update::UpdatePackage, String>> = None;
        if let Some(rx) = &self.app_download {
            match rx.try_recv() {
                Ok(result) => download_result = Some(result),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    download_result = Some(Err("the download stopped unexpectedly".into()))
                }
            }
        }
        if let Some(result) = download_result {
            self.app_download = None;
            self.app_download_progress = None;
            match result {
                Ok(package) => match package {
                    update::UpdatePackage::Portable(path) => {
                        match update::install_and_restart(&path) {
                            Ok(()) => {
                                self.notify(
                                    "Update installed",
                                    "Restarting SparkPC with the new version…",
                                    Severity::Info,
                                    true,
                                );
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            Err(error) => self.notify(
                                "Could not install the update",
                                &error,
                                Severity::Warning,
                                true,
                            ),
                        }
                    }
                    update::UpdatePackage::Installer(path) => {
                        match update::launch_installer(&path) {
                            Ok(()) => {
                                self.notify(
                                    "Installing the update",
                                    "The installer is starting - SparkPC will close.",
                                    Severity::Info,
                                    true,
                                );
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            Err(error) => self.notify(
                                "Could not start the installer",
                                &error,
                                Severity::Warning,
                                true,
                            ),
                        }
                    }
                    update::UpdatePackage::Saved(path) => self.notify(
                        "Update downloaded",
                        &format!("Saved to {} - open it to install.", path.display()),
                        Severity::Info,
                        true,
                    ),
                },
                Err(error) => {
                    self.notify("Update download failed", &error, Severity::Warning, true)
                }
            }
        }

        // Junk cleaning animation.
        if let Some(p) = &mut self.cleaning {
            want_repaint = true;
            *p += dt / 1.6;
            if *p >= 1.0 {
                self.cleaning = None;
                self.clean_junk();
            }
        }

        // Keep the configuration file in step with the UI (at most every 0.5 s).
        self.config_timer += dt;
        if self.config_timer >= 0.5 {
            self.config_timer = 0.0;
            let json = self.config_json().to_string();
            if json != self.saved_config {
                self.saved_config = json.clone();
                self.save_config(&json);
            }
        }

        // Expire toasts.
        let now = self.session_time;
        self.toasts.retain(|t| now - t.born < 4.6);
        if !self.toasts.is_empty() {
            want_repaint = true;
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }
        if want_repaint {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }

    // ------------------------------------------------------------------ state changes

    pub fn score(&self) -> u32 {
        let mut score: i32 = 100;
        for s in &self.shields {
            if !s.enabled {
                score -= 10;
            }
        }
        if !self.firewall_enabled {
            score -= 12;
        }
        if !self.webcam_enabled {
            score -= 4;
        }
        if let Some(scan) = &self.scan {
            score -= scan.unresolved() as i32 * 4;
        }
        if self.days_since_smart_scan >= SMART_SCAN_REMINDER_DAYS {
            score -= 3;
        }
        score.clamp(0, 100) as u32
    }

    /// The original's three aggregate states (FUN_14034f9e0 @ 0x14034f9e0,
    /// FUN_1402ab230 @ 0x1402ab230): every shield on, some off, or all off.
    pub fn shields_state(&self) -> &'static str {
        let on = self.shields.iter().filter(|s| s.enabled).count()
            + usize::from(self.firewall_enabled);
        let total = self.total_shields();
        if on == total {
            SHIELD_STATES[0]
        } else if on == 0 {
            SHIELD_STATES[2]
        } else {
            SHIELD_STATES[1]
        }
    }

    pub fn protection_label(&self) -> (&'static str, Color32) {
        match self.shields_state() {
            "shields_on" => ("You're protected", self.palette.green),
            "some_shields_off" => ("Needs attention", self.palette.amber),
            _ => ("At risk", self.palette.red),
        }
    }

    pub fn active_shields(&self) -> usize {
        self.shields.iter().filter(|s| s.enabled).count() + usize::from(self.firewall_enabled)
    }

    pub fn total_shields(&self) -> usize {
        self.shields.len() + 1
    }

    /// Indexes of the shields that belong to one protection area.
    pub fn category_shields(&self, cat: ShieldCategory) -> Vec<usize> {
        self.shields
            .iter()
            .enumerate()
            .filter(|(_, s)| s.category == cat)
            .map(|(i, _)| i)
            .collect()
    }

    /// Whether every shield (and the firewall, for Web & Email) in an area is on.
    pub fn category_protected(&self, cat: ShieldCategory) -> bool {
        let shields_on = self
            .category_shields(cat)
            .iter()
            .all(|&i| self.shields[i].enabled);
        if cat == ShieldCategory::WebEmail {
            shields_on && self.firewall_enabled
        } else {
            shields_on
        }
    }

    pub fn last_scan_label(&self) -> String {
        match self.scan_history.first() {
            Some(h) => format!("{} · {}", h.kind.title(), h.when),
            None => "Never".to_string(),
        }
    }

    pub fn notify(&mut self, title: &str, body: &str, severity: Severity, toast: bool) {
        self.notifications.insert(
            0,
            NotificationItem {
                title: title.to_string(),
                body: body.to_string(),
                severity,
                time: self.session_time,
                read: false,
            },
        );
        if self.notifications.len() > 60 {
            self.notifications.pop();
        }
        if toast && self.settings.notifications {
            self.toasts.push(Toast {
                title: title.to_string(),
                body: body.to_string(),
                severity,
                born: self.session_time,
            });
            if self.toasts.len() > 3 {
                self.toasts.remove(0);
            }
        }
    }

    pub fn unread(&self) -> usize {
        self.notifications.iter().filter(|n| !n.read).count()
    }

    pub fn open(&mut self, page: Page) {
        self.page = page;
        if page == Page::Notifications {
            for n in &mut self.notifications {
                n.read = true;
            }
        }
    }

    /// Re-reads the startup entries after one was turned on or off.
    pub fn refresh_startup(&mut self) {
        self.startup = load_startup();
    }

    /// Creates or removes the sign-in entry the "Start with Windows" setting promises.
    pub fn apply_autostart(&mut self) {
        #[cfg(not(test))]
        {
            if let Err(error) = startup::set_self_autostart(self.settings.launch_at_startup) {
                self.notify("Could not change the sign-in item", &error, Severity::Warning, true);
            }
        }
    }

    /// The parts of the state that survive a restart.
    fn config_json(&self) -> serde_json::Value {
        let shields: serde_json::Map<String, serde_json::Value> = self
            .shields
            .iter()
            .map(|s| (s.name.to_string(), serde_json::Value::Bool(s.enabled)))
            .collect();
        serde_json::json!({
            "settings": {
                "notifications": self.settings.notifications,
                "sounds": self.settings.sounds,
                "auto_update": self.settings.auto_update,
                "do_not_disturb": self.settings.do_not_disturb,
                "launch_at_startup": self.settings.launch_at_startup,
                "light_theme": self.settings.light_theme,
                "scan_reminder": self.settings.scan_reminder,
            },
            "shields": shields,
            "firewall": self.firewall_enabled,
        })
    }

    fn apply_config(&mut self, value: &serde_json::Value) {
        if let Some(settings) = value["settings"].as_object() {
            let on = |key: &str, fallback: bool| {
                settings
                    .get(key)
                    .and_then(|v| v.as_bool())
                    .unwrap_or(fallback)
            };
            self.settings.notifications = on("notifications", self.settings.notifications);
            self.settings.sounds = on("sounds", self.settings.sounds);
            self.settings.auto_update = on("auto_update", self.settings.auto_update);
            self.settings.do_not_disturb = on("do_not_disturb", self.settings.do_not_disturb);
            self.settings.launch_at_startup =
                on("launch_at_startup", self.settings.launch_at_startup);
            self.settings.light_theme = on("light_theme", self.settings.light_theme);
            self.settings.scan_reminder = on("scan_reminder", self.settings.scan_reminder);
        }
        if let Some(switches) = value["shields"].as_object() {
            for shield in &mut self.shields {
                if let Some(enabled) = switches.get(shield.name).and_then(|v| v.as_bool()) {
                    shield.enabled = enabled;
                }
            }
        }
        if let Some(firewall) = value["firewall"].as_bool() {
            self.firewall_enabled = firewall;
        }
    }

    fn load_config(&mut self) {
        #[cfg(test)]
        return;
        #[cfg(not(test))]
        {
            let Some(dir) = engine::data_dir() else {
                return;
            };
            let Ok(text) = std::fs::read_to_string(dir.join("config.json")) else {
                return;
            };
            let Ok(value) = serde_json::from_str(&text) else {
                return;
            };
            self.apply_config(&value);
        }
    }

    fn save_config(&self, text: &str) {
        #[cfg(test)]
        let _ = text;
        #[cfg(not(test))]
        {
            let Some(dir) = engine::data_dir() else {
                return;
            };
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(dir.join("config.json"), text);
        }
    }

    /// Starts a real definition update: the signature file is fetched on a
    /// background thread and applied in `tick` when it arrives.
    pub fn check_definitions(&mut self) {
        if self.defs_update.is_some() || self.defs_check.is_some() {
            return;
        }
        self.defs_check = Some(0.0);
        self.defs_error = None;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(engine::SignatureBundle::fetch(engine::SIGNATURE_URL));
        });
        self.defs_update = Some(rx);
    }

    /// Asks GitHub for the newest release of the app, in the background.
    /// A new check replaces one that is still running.
    pub fn check_app_update(&mut self) {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(update::fetch_latest().map(|release| release.tag));
        });
        self.app_update = Some(rx);
    }

    /// Downloads the newest release package in the background; `tick` installs
    /// it when it arrives.
    pub fn start_app_download(&mut self) {
        if self.app_download.is_some() {
            return;
        }
        let progress = Arc::new(AtomicU32::new(0));
        self.app_download_progress = Some(progress.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(update::download_platform_update(&progress));
        });
        self.app_download = Some(rx);
    }

    pub fn start_scan(&mut self, kind: ScanKind) {
        self.scan_counter += 1;
        let findings = self.build_findings(kind, self.scan_counter);
        self.scan = Some(ScanRun {
            kind,
            stage: 0,
            stage_progress: 0.0,
            status: ScanStatus::Running,
            findings,
            files_scanned: 0,
            total_files: 0,
            elapsed: 0.0,
            current_file: "Preparing the scan…".into(),
            stage_elapsed: 0.0,
        });
        self.page = Page::Scans;
        // The real file engine runs on its own thread beside the UI.
        #[cfg(not(test))]
        self.spawn_engine(kind);
        self.notify(
            &format!("{} started", kind.title()),
            "You can keep using this PC while SparkPC checks it.",
            Severity::Info,
            false,
        );
    }

    /// Starts the background scan of real files for this scan kind.
    #[cfg(not(test))]
    fn spawn_engine(&mut self, kind: ScanKind) {
        let root = self.scan_root(kind);
        let limit = match kind {
            ScanKind::Smart => 20_000,
            ScanKind::Full => 200_000,
            ScanKind::Custom => 50_000,
        };
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || engine::scan_tree(root, limit, tx));
        self.scan_hits = Some(rx);
    }

    /// Where the real file engine looks: the chosen folder for a custom scan,
    /// the user's home folder otherwise.
    #[cfg(not(test))]
    fn scan_root(&self, kind: ScanKind) -> PathBuf {
        if kind == ScanKind::Custom {
            let path = PathBuf::from(self.custom_path.trim());
            if path.is_dir() {
                return path;
            }
        }
        home_dir().unwrap_or_else(|| PathBuf::from("."))
    }

    fn build_findings(&self, kind: ScanKind, _seed: u32) -> Vec<Finding> {
        let mut out = Vec::new();
        let mut id = 0;
        let mut push = |stage: usize,
                        severity: Severity,
                        action: FindingAction,
                        title: &str,
                        detail: &str,
                        out: &mut Vec<Finding>| {
            id += 1;
            out.push(Finding {
                id,
                stage,
                severity,
                title: title.to_string(),
                detail: detail.to_string(),
                resolved: false,
                action,
                files: Vec::new(),
            });
        };
        // The junk finding mirrors the real junk list of the Performance page.
        let junk_mb: u64 = self.junk.iter().filter(|j| j.selected).map(|j| j.size_mb).sum();
        let junk_label = if junk_mb >= 1024 {
            format!("{:.1} GB of junk files", junk_mb as f32 / 1024.0)
        } else {
            format!("{junk_mb} MB of junk files")
        };
        // Broken shortcuts are checked for real.
        let broken = load_broken_shortcuts();
        // ...and so are the browser add-ons.
        let addon_list = load_suspicious_addons();
        match kind {
            ScanKind::Smart => {
                if junk_mb > 0 {
                    push(1, Severity::Warning, FindingAction::CleanJunk, &junk_label, "Temporary files, browser cache and leftovers", &mut out);
                }
                if !broken.is_empty() {
                    push(2, Severity::Warning, FindingAction::RemoveShortcuts, &format!("{} broken shortcut(s)", broken.len()), "Pointing at files that no longer exist", &mut out);
                    if let Some(f) = out.last_mut() {
                        f.files = broken.clone();
                    }
                }
                push(3, Severity::Warning, FindingAction::None, "17 invalid registry entries", "Left behind by removed programs", &mut out);
                push(5, Severity::Warning, FindingAction::None, "9 tracking cookies", "Used to follow you between sites", &mut out);
            }
            ScanKind::Full => {
                let startup_on = self.startup.iter().filter(|e| e.enabled).count();
                if startup_on > 0 {
                    push(1, Severity::Warning, FindingAction::None, &format!("{startup_on} startup item(s) run at sign-in"), "Manage them on the Performance page", &mut out);
                }
                if !broken.is_empty() {
                    push(2, Severity::Warning, FindingAction::RemoveShortcuts, &format!("{} broken shortcut(s)", broken.len()), "Pointing at files that no longer exist", &mut out);
                    if let Some(f) = out.last_mut() {
                        f.files = broken.clone();
                    }
                }
                if junk_mb > 0 {
                    push(2, Severity::Warning, FindingAction::CleanJunk, &junk_label, "Old installers, logs and cache", &mut out);
                }
            }
            ScanKind::Custom => {
                if junk_mb > 0 {
                    push(0, Severity::Warning, FindingAction::CleanJunk, &junk_label, "In the selected folder", &mut out);
                }
            }
        }
        if !addon_list.is_empty() {
            let stage = match kind {
                ScanKind::Smart => 4,
                ScanKind::Full => 2,
                ScanKind::Custom => 1,
            };
            let mut summary = addon_list
                .iter()
                .take(3)
                .map(|a| format!("{} ({})", a.name, a.browser))
                .collect::<Vec<_>>()
                .join(", ");
            if addon_list.len() > 3 {
                summary.push_str(", …");
            }
            push(
                stage,
                Severity::Warning,
                FindingAction::RemoveAddons,
                &format!("{} browser add-on(s) ask for broad access", addon_list.len()),
                &summary,
                &mut out,
            );
            if let Some(f) = out.last_mut() {
                f.files = addon_list.iter().map(|a| a.path.clone()).collect();
            }
        }
        out
    }

    /// Runs the junk cleaner on the selected categories.
    fn clean_junk(&mut self) {
        let freed: u64 = self.junk.iter().filter(|j| j.selected).map(|j| j.size_mb).sum();
        for j in &mut self.junk {
            if j.selected {
                j.size_mb = 0;
            }
        }
        if freed > 0 {
            self.notify(
                "Junk cleaned",
                &format!("{:.2} GB of junk was removed.", freed as f32 / 1024.0),
                Severity::Info,
                true,
            );
        }
    }

    pub fn resolve(&mut self, finding_id: u32) {
        let Some(finding) = self
            .scan
            .as_ref()
            .and_then(|scan| scan.findings.iter().find(|f| f.id == finding_id))
            .cloned()
        else {
            return;
        };
        let done = if finding.severity == Severity::Threat {
            match self.add_quarantine(&finding.title, &finding.detail) {
                Ok(()) => {
                    self.notify(
                        "Threat quarantined",
                        &format!("{} was moved to Quarantine.", finding.title),
                        Severity::Info,
                        true,
                    );
                    true
                }
                Err(error) => {
                    self.notify("Could not quarantine the threat", &error, Severity::Warning, true);
                    false
                }
            }
        } else {
            match finding.action {
                FindingAction::CleanJunk => {
                    self.clean_junk();
                    true
                }
                FindingAction::RemoveShortcuts => self.remove_shortcuts(&finding.files),
                FindingAction::RemoveAddons => {
                    self.pending_addons = Some(PendingAddons {
                        finding_id: finding.id,
                        files: finding.files.clone(),
                        summary: finding.detail.clone(),
                    });
                    false
                }
                FindingAction::None => true,
            }
        };
        if done {
            if let Some(scan) = &mut self.scan {
                if let Some(f) = scan.findings.iter_mut().find(|f| f.id == finding_id) {
                    f.resolved = true;
                }
            }
        }
    }

    /// Moves broken shortcuts into quarantine. Returns whether all worked.
    fn remove_shortcuts(&mut self, files: &[PathBuf]) -> bool {
        let mut held = 0;
        let mut failed = 0;
        for path in files {
            let Some(dir) = engine::quarantine_dir() else {
                failed += 1;
                continue;
            };
            match engine::quarantine_file(path, &dir, self.next_quarantine_id) {
                Ok(stored) => {
                    self.quarantine.insert(
                        0,
                        QuarantineItem {
                            id: self.next_quarantine_id,
                            threat: "Broken shortcut".into(),
                            file: path
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| path.display().to_string()),
                            path: path.display().to_string(),
                            date: "Just now".into(),
                            stored: Some(stored),
                        },
                    );
                    self.next_quarantine_id += 1;
                    held += 1;
                }
                Err(_) => failed += 1,
            }
        }
        if held > 0 {
            self.notify(
                "Broken shortcuts removed",
                &format!("{held} shortcut(s) were moved to Quarantine."),
                Severity::Info,
                true,
            );
        }
        if failed > 0 {
            self.notify(
                "Some shortcuts could not be removed",
                &format!("{failed} shortcut(s) are still in place."),
                Severity::Warning,
                true,
            );
        }
        failed == 0
    }

    /// Moves add-on folders into quarantine after the user confirmed it.
    fn remove_addons(&mut self, finding_id: u32, files: &[PathBuf]) {
        let mut held = 0;
        let mut failed = 0;
        for path in files {
            let Some(dir) = engine::quarantine_dir() else {
                failed += 1;
                continue;
            };
            match addons::quarantine(path, &dir, self.next_quarantine_id) {
                Ok(stored) => {
                    self.quarantine.insert(
                        0,
                        QuarantineItem {
                            id: self.next_quarantine_id,
                            threat: "Browser add-on".into(),
                            file: path
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| path.display().to_string()),
                            path: path.display().to_string(),
                            date: "Just now".into(),
                            stored: Some(stored),
                        },
                    );
                    self.next_quarantine_id += 1;
                    held += 1;
                }
                Err(_) => failed += 1,
            }
        }
        if let Some(scan) = &mut self.scan {
            if let Some(f) = scan.findings.iter_mut().find(|f| f.id == finding_id) {
                f.resolved = failed == 0;
            }
        }
        if held > 0 {
            self.notify(
                "Add-ons removed",
                &format!("{held} add-on(s) were moved to Quarantine. Restore them there if they were legitimate."),
                Severity::Info,
                true,
            );
        }
        if failed > 0 {
            self.notify(
                "Some add-ons could not be removed",
                &format!("{failed} add-on(s) are still installed. Close the browser and try again."),
                Severity::Warning,
                true,
            );
        }
    }

    pub fn resolve_all(&mut self) {
        let items: Vec<(u32, String, String, bool, FindingAction, Vec<PathBuf>)> = self
            .scan
            .as_ref()
            .map(|s| {
                s.findings
                    .iter()
                    .filter(|f| !f.resolved)
                    .map(|f| {
                        (
                            f.id,
                            f.title.clone(),
                            f.detail.clone(),
                            f.severity == Severity::Threat,
                            f.action,
                            f.files.clone(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        if items.is_empty() {
            return;
        }
        let mut done: Vec<u32> = Vec::new();
        let mut threats = 0;
        let mut failed = 0;
        let mut junk = false;
        let mut shortcut_files: Vec<PathBuf> = Vec::new();
        for (id, title, path, threat, action, files) in &items {
            if *threat {
                match self.add_quarantine(title, path) {
                    Ok(()) => {
                        threats += 1;
                        done.push(*id);
                    }
                    Err(error) => {
                        failed += 1;
                        self.notify("Could not quarantine a threat", &error, Severity::Warning, true);
                    }
                }
            } else {
                match action {
                    FindingAction::CleanJunk => {
                        junk = true;
                        done.push(*id);
                    }
                    FindingAction::RemoveShortcuts => {
                        shortcut_files.extend(files.iter().cloned());
                        done.push(*id);
                    }
                    // Removing add-ons asks first, one finding at a time.
                    FindingAction::RemoveAddons => {}
                    FindingAction::None => done.push(*id),
                }
            }
        }
        if let Some(scan) = &mut self.scan {
            for f in &mut scan.findings {
                if done.contains(&f.id) {
                    f.resolved = true;
                }
            }
        }
        if junk {
            self.clean_junk();
        }
        if !shortcut_files.is_empty() {
            self.remove_shortcuts(&shortcut_files);
        }
        let total = done.len();
        self.notify(
            "Issues resolved",
            &format!(
                "{} issue(s) resolved{}{}{}.",
                total,
                if threats > 0 { ", " } else { "" },
                if threats > 0 {
                    format!("{threats} threat(s) moved to Quarantine")
                } else {
                    String::new()
                },
                if failed > 0 {
                    format!(", {failed} could not be quarantined")
                } else {
                    String::new()
                }
            ),
            Severity::Info,
            true,
        );
    }

    pub fn quarantine_threats(&mut self) {
        let threats: Vec<(u32, String, String)> = self
            .scan
            .as_ref()
            .map(|s| {
                s.findings
                    .iter()
                    .filter(|f| !f.resolved && f.severity == Severity::Threat)
                    .map(|f| (f.id, f.title.clone(), f.detail.clone()))
                    .collect()
            })
            .unwrap_or_default();
        if threats.is_empty() {
            return;
        }
        let mut done: Vec<u32> = Vec::new();
        for (id, title, path) in &threats {
            match self.add_quarantine(title, path) {
                Ok(()) => done.push(*id),
                Err(error) => {
                    self.notify("Could not quarantine a threat", &error, Severity::Warning, true);
                }
            }
        }
        if let Some(scan) = &mut self.scan {
            for f in &mut scan.findings {
                if done.contains(&f.id) {
                    f.resolved = true;
                }
            }
        }
        self.notify(
            "Threats quarantined",
            &format!("{} threat(s) were moved to Quarantine.", done.len()),
            Severity::Info,
            true,
        );
    }

    /// Records a threat in Quarantine, moving the file there when it exists.
    fn add_quarantine(&mut self, threat: &str, path: &str) -> Result<(), String> {
        let source = std::path::Path::new(path);
        let stored = if source.is_file() {
            let dir = engine::quarantine_dir().ok_or("no data folder for this user")?;
            Some(engine::quarantine_file(source, &dir, self.next_quarantine_id)?)
        } else {
            None
        };
        let name = source
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());
        self.quarantine.insert(
            0,
            QuarantineItem {
                id: self.next_quarantine_id,
                threat: threat.to_string(),
                file: name,
                path: path.to_string(),
                date: "Just now".to_string(),
                stored,
            },
        );
        self.next_quarantine_id += 1;
        Ok(())
    }

    pub fn restore_quarantine(&mut self, id: u32) {
        let Some(pos) = self.quarantine.iter().position(|q| q.id == id) else {
            return;
        };
        let stored = self.quarantine[pos].stored.clone();
        let original = PathBuf::from(&self.quarantine[pos].path);
        let file = self.quarantine[pos].file.clone();
        if let Some(stored) = &stored {
            if let Err(error) = engine::restore_file(stored, &original) {
                self.notify("Could not restore the file", &error, Severity::Warning, true);
                return;
            }
        }
        self.quarantine.remove(pos);
        self.notify(
            "File restored",
            &format!("{file} was restored to its original folder."),
            Severity::Info,
            true,
        );
    }

    pub fn delete_quarantine(&mut self, id: u32) {
        let Some(pos) = self.quarantine.iter().position(|q| q.id == id) else {
            return;
        };
        let stored = self.quarantine[pos].stored.clone();
        let file = self.quarantine[pos].file.clone();
        if let Some(stored) = &stored {
            if let Err(error) = engine::delete_held_file(stored) {
                self.notify("Could not delete the file", &error, Severity::Warning, true);
                return;
            }
        }
        self.quarantine.remove(pos);
        self.notify(
            "File deleted",
            &format!("{file} was deleted permanently."),
            Severity::Info,
            true,
        );
    }

    // ------------------------------------------------------------------ chrome

    pub fn debug_menu(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 1.0);
            ui.set_width(204.0);
            for page in Page::ALL {
                let _ = menu_row(ui, &p, page.icon(), page.title(), 0, self.page == page);
            }
            ui.add_space(3.0);
            theme::divider(ui, &p);
            ui.add_space(3.0);
            ui.label(
                RichText::new("PROTECTION AREAS")
                    .size(9.0)
                    .strong()
                    .color(p.faint),
            );
            for cat in ShieldCategory::ALL {
                let page = Page::for_category(cat);
                let _ = menu_row(ui, &p, cat.icon(), cat.title(), 0, self.page == page);
            }
        });
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let ctx = ui.ctx().clone();

        // The whole bar is the window's titlebar: drag it to move the window,
        // double-click it to maximize or restore. The buttons drawn on top
        // keep their own clicks.
        let bar_rect = ui.max_rect();
        let drag = ui.interact(
            bar_rect,
            egui::Id::unique("custom_titlebar_drag"),
            Sense::click_and_drag(),
        );
        if drag.dragged() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }

        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::hover());
            theme::brand_mark(ui, rect, &p);
            ui.add_space(2.0);
            ui.label(RichText::new("SparkPC").size(17.0).strong().color(p.text));
            ui.label(RichText::new("Antivirus").size(11.5).color(p.muted));

            ui.add_space(12.0);
            let (label, color) = self.protection_label();
            let soft = if color == p.green {
                p.green_soft
            } else if color == p.amber {
                p.amber_soft
            } else {
                p.red_soft
            };
            theme::pill(ui, &p, label, color, soft);

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Window controls, right to left: close, maximize/restore, minimize.
                let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                if window_button(ui, &p, WindowButton::Close).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if window_button(
                    ui,
                    &p,
                    if maximized {
                        WindowButton::Restore
                    } else {
                        WindowButton::Maximize
                    },
                )
                .clicked()
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                }
                if window_button(ui, &p, WindowButton::Minimize).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
                ui.add_space(6.0);

                let menu = bar_button(ui, &p, "Menu", Icon::Menu);
                egui::Popup::menu(&menu).show(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 1.0);
                    ui.set_width(204.0);
                    for page in Page::ALL {
                        let badge = match page {
                            Page::Notifications => self.unread(),
                            Page::Quarantine => self.quarantine.len(),
                            _ => 0,
                        };
                        if menu_row(ui, &p, page.icon(), page.title(), badge, self.page == page)
                            .clicked()
                        {
                            self.open(page);
                        }
                    }
                    ui.add_space(3.0);
                    theme::divider(ui, &p);
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new("PROTECTION AREAS")
                            .size(9.0)
                            .strong()
                            .color(p.faint),
                    );
                    for cat in ShieldCategory::ALL {
                        let page = Page::for_category(cat);
                        if menu_row(ui, &p, cat.icon(), cat.title(), 0, self.page == page)
                            .clicked()
                        {
                            self.open(page);
                        }
                    }
                });
                let (brect, bresp) =
                    ui.allocate_exact_size(Vec2::new(32.0, 28.0), Sense::click());
                if bresp.hovered() {
                    ui.painter()
                        .rect_filled(brect, CornerRadius::same(7), p.card_hover);
                }
                let irect = Rect::from_center_size(brect.center(), Vec2::splat(14.0));
                theme::icon(ui, irect, Icon::Bell, p.muted);
                let unread = self.unread();
                if unread > 0 {
                    ui.painter().circle_filled(
                        Pos2::new(brect.right() - 7.0, brect.top() + 6.0),
                        3.5,
                        p.red,
                    );
                }
                if bresp.clicked() {
                    self.open(Page::Notifications);
                }
            });
        });
        let rect = ui.max_rect();
        ui.painter()
            .hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, p.border));
    }

    /// The little window opened by an "OPEN" button on a shield card.
    fn shield_window(&mut self, ctx: &egui::Context) {
        let Some(i) = self.shield_dialog else { return };
        if i >= self.shields.len() {
            self.shield_dialog = None;
            return;
        }
        let p = self.palette;
        let name = self.shields[i].name;
        let desc = self.shields[i].desc;
        let key = self.shields[i].settings_key;
        let family = self.shields[i].family;
        let icon_kind = self.shields[i].icon;
        let was_on = self.shields[i].enabled;
        let mut enabled = was_on;
        let mut open = true;
        let mut close_clicked = false;
        egui::Window::new(name)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(
                egui::Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_width(380.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 19.0, p.track);
                    theme::icon(ui, rect.shrink(11.0), icon_kind, p.text);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(name).size(16.0).strong().color(p.text));
                        theme::pill(
                            ui,
                            &p,
                            if enabled { "Protected" } else { "Off" },
                            if enabled { p.green } else { p.amber },
                            if enabled { p.green_soft } else { p.amber_soft },
                        );
                    });
                });
                ui.add_space(8.0);
                ui.label(RichText::new(desc).size(12.0).color(p.muted));
                ui.add_space(10.0);
                theme::divider(ui, &p);
                ui.add_space(6.0);
                ui.label(RichText::new("SETTINGS KEY").size(9.5).strong().color(p.faint));
                ui.label(RichText::new(key).size(10.5).monospace().color(p.muted));
                ui.add_space(4.0);
                ui.label(RichText::new("SHIELD FAMILY").size(9.5).strong().color(p.faint));
                ui.label(RichText::new(family).size(10.5).monospace().color(p.muted));
                ui.add_space(10.0);
                theme::toggle_row(
                    ui,
                    &p,
                    "Shield enabled",
                    "Keep this shield watching in real time",
                    &mut enabled,
                );
                ui.add_space(6.0);
                if theme::ghost_button(ui, &p, "Close").clicked() {
                    close_clicked = true;
                }
            });
        self.shields[i].enabled = enabled;
        if enabled != was_on {
            let (title, body, severity) = if enabled {
                (name, "The shield is active again.", Severity::Info)
            } else {
                (name, "The shield was turned off. Your PC is less protected.", Severity::Warning)
            };
            self.notify(title, body, severity, true);
        }
        if !open || close_clicked {
            self.shield_dialog = None;
        }
    }

    /// The warning shown before browser add-ons are removed.
    fn addons_window(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.pending_addons.clone() else {
            return;
        };
        let p = self.palette;
        let count = pending.files.len();
        let mut open = true;
        let mut remove = false;
        let mut keep = false;
        egui::Window::new("Remove browser add-ons?")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(
                egui::Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_width(400.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 19.0, p.amber_soft);
                    theme::icon(ui, rect.shrink(11.0), Icon::Alert, p.amber);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!("{count} add-on(s) will be removed"))
                                .size(16.0)
                                .strong()
                                .color(p.text),
                        );
                        ui.label(
                            RichText::new("They are moved to Quarantine, not deleted.")
                                .size(11.0)
                                .color(p.muted),
                        );
                    });
                });
                ui.add_space(10.0);
                ui.label(RichText::new(&pending.summary).size(12.0).color(p.text));
                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        "Broad access is not the same as malicious - many good add-ons ask for it. \
                         Review the list, close your browser, and restore anything from Quarantine \
                         if it turns out you wanted it.",
                    )
                    .size(10.5)
                    .color(p.muted),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if theme::primary_button(ui, &p, "Move to Quarantine", Some(Icon::Check)).clicked() {
                        remove = true;
                    }
                    if theme::ghost_button(ui, &p, "Keep them").clicked() {
                        keep = true;
                    }
                });
            });
        if remove {
            self.pending_addons = None;
            self.remove_addons(pending.finding_id, &pending.files);
        } else if keep || !open {
            self.pending_addons = None;
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(self.page.title()).size(24.0).strong().color(p.text));
                ui.label(RichText::new(self.page.subtitle()).size(12.5).color(p.muted));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(112.0, 30.0), Sense::click());
                let bg = if resp.hovered() { p.card_hover } else { p.card };
                ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(8),
                    Stroke::new(1.0, p.border),
                    StrokeKind::Inside,
                );
                let irect = Rect::from_center_size(
                    Pos2::new(rect.left() + 18.0, rect.center().y),
                    Vec2::splat(13.0),
                );
                theme::icon(ui, irect, Icon::Update, p.green);
                ui.painter().text(
                    Pos2::new(rect.left() + 31.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    "Update",
                    FontId::proportional(12.0),
                    p.text,
                );
                if resp.clicked() {
                    self.check_definitions();
                }
            });
        });
    }

    fn toasts(&mut self, ctx: &egui::Context) {
        if self.toasts.is_empty() {
            return;
        }
        let p = self.palette;
        let now = self.session_time;
        egui::Area::new(egui::Id::unique("toasts"))
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -18.0))
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_width(330.0);
                for t in self.toasts.iter().rev() {
                    let age = (now - t.born) as f32;
                    let alpha = if age < 0.25 {
                        age / 0.25
                    } else if age > 4.0 {
                        ((4.6 - age) / 0.6).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let (accent, soft) = match t.severity {
                        Severity::Info => (p.green, p.green_soft),
                        Severity::Warning => (p.amber, p.amber_soft),
                        Severity::Threat => (p.red, p.red_soft),
                    };
                    let frame = egui::Frame::new()
                        .fill(p.card.gamma_multiply(alpha))
                        .stroke(Stroke::new(1.0, p.border.gamma_multiply(alpha)))
                        .corner_radius(CornerRadius::same(11))
                        .inner_margin(egui::Margin::same(11));
                    frame.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                            ui.painter().circle_filled(
                                rect.center(),
                                13.0,
                                soft.gamma_multiply(alpha),
                            );
                            theme::icon(
                                ui,
                                rect.shrink(7.0),
                                match t.severity {
                                    Severity::Info => Icon::Check,
                                    Severity::Warning => Icon::Alert,
                                    Severity::Threat => Icon::Virus,
                                },
                                accent.gamma_multiply(alpha),
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&t.title)
                                        .size(12.0)
                                        .strong()
                                        .color(p.text.gamma_multiply(alpha)),
                                );
                                ui.label(
                                    RichText::new(&t.body)
                                        .size(11.0)
                                        .color(p.muted.gamma_multiply(alpha)),
                                );
                            });
                        });
                    });
                    ui.add_space(6.0);
                }
            });
    }

    // ------------------------------------------------------------------ screenshot mode

    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else { return };
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
        shot.frames += 1;
        if shot.frames >= 120 && !shot.requested {
            shot.requested = true;
            let path = shot.path.clone();
            let saved = shot.saved.clone();
            ctx.request_screenshot(move |image| {
                save_png(&image, &path);
                saved.store(true, Ordering::SeqCst);
            });
        }
        if shot.requested && shot.saved.load(Ordering::SeqCst) {
            shot.close_frames += 1;
            if shot.close_frames == 1 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            // Safety net: if the event loop ignores the close request, leave anyway.
            if shot.close_frames > 60 {
                std::process::exit(0);
            }
        }
    }
}

impl eframe::App for AegisApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 0.1);
        self.tick(&ctx, dt);
        self.screenshot_tick(&ctx);

        let p = self.palette;
        egui::Panel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(p.sidebar)
                    .inner_margin(egui::Margin::symmetric(20, 9)),
            )
            .show(ui, |ui| self.top_bar(ui));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg)
                    .inner_margin(egui::Margin::symmetric(28, 20)),
            )
            .show(ui, |ui| {
                if self.page != Page::Overview {
                    self.header(ui);
                    ui.add_space(14.0);
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self.page {
                            Page::Overview => self.page_overview(ui),
                            Page::Scans => self.page_scans(ui),
                            Page::Protection => self.page_protection(ui),
                            Page::Computer => self.page_category(ui, ShieldCategory::Computer),
                            Page::WebEmail => self.page_category(ui, ShieldCategory::WebEmail),
                            Page::HackerAttacks => {
                                self.page_category(ui, ShieldCategory::HackerAttacks)
                            }
                            Page::PersonalData => self.page_category(ui, ShieldCategory::PersonalData),
                            Page::Firewall => self.page_firewall(ui),
                            Page::Privacy => self.page_privacy(ui),
                            Page::Performance => self.page_performance(ui),
                            Page::Quarantine => self.page_quarantine(ui),
                            Page::Notifications => self.page_notifications(ui),
                            Page::Settings => self.page_settings(ui),
                        }
                        ui.add_space(24.0);
                    });
            });

        self.shield_window(&ctx);
        self.addons_window(&ctx);
        self.toasts(&ctx);
    }
}

// ---------------------------------------------------------------------- small shared helpers

fn bar_button(ui: &mut egui::Ui, p: &Palette, text: &str, icon_kind: Icon) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(12.5), p.text);
    let w = galley.size().x + 46.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
    let fill = if resp.hovered() {
        p.card_hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(7), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(7),
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    let irect = Rect::from_center_size(
        Pos2::new(rect.left() + 16.0, rect.center().y),
        Vec2::splat(13.0),
    );
    theme::icon(ui, irect, icon_kind, p.muted);
    ui.painter().text(
        Pos2::new(rect.left() + 27.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(12.5),
        p.text,
    );
    resp
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WindowButton {
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// One of the little window buttons drawn in the custom titlebar.
fn window_button(ui: &mut egui::Ui, p: &Palette, kind: WindowButton) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(34.0, 26.0), Sense::click());
    let hovered = resp.hovered();
    let fill = match (kind, hovered) {
        (WindowButton::Close, true) => p.red,
        (_, true) => p.card_hover,
        (_, false) => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    let color = if kind == WindowButton::Close && hovered {
        p.white
    } else {
        p.muted
    };
    let stroke = Stroke::new(1.2, color);
    let c = rect.center();
    match kind {
        WindowButton::Minimize => {
            ui.painter().line_segment(
                [Pos2::new(c.x - 5.0, c.y), Pos2::new(c.x + 5.0, c.y)],
                stroke,
            );
        }
        WindowButton::Maximize => {
            ui.painter().rect_stroke(
                Rect::from_center_size(c, Vec2::splat(9.0)),
                CornerRadius::same(1),
                stroke,
                StrokeKind::Inside,
            );
        }
        WindowButton::Restore => {
            ui.painter().rect_stroke(
                Rect::from_min_size(Pos2::new(c.x - 1.5, c.y - 5.0), Vec2::splat(6.5)),
                CornerRadius::same(1),
                stroke,
                StrokeKind::Inside,
            );
            let front = Rect::from_min_size(Pos2::new(c.x - 5.0, c.y - 1.5), Vec2::splat(6.5));
            ui.painter().rect_filled(
                front,
                CornerRadius::same(1),
                if hovered { p.card_hover } else { p.sidebar },
            );
            ui.painter().rect_stroke(
                front,
                CornerRadius::same(1),
                stroke,
                StrokeKind::Inside,
            );
        }
        WindowButton::Close => {
            ui.painter().line_segment(
                [Pos2::new(c.x - 4.5, c.y - 4.5), Pos2::new(c.x + 4.5, c.y + 4.5)],
                stroke,
            );
            ui.painter().line_segment(
                [Pos2::new(c.x + 4.5, c.y - 4.5), Pos2::new(c.x - 4.5, c.y + 4.5)],
                stroke,
            );
        }
    }
    resp
}

fn menu_row(
    ui: &mut egui::Ui,
    p: &Palette,
    icon_kind: Icon,
    title: &str,
    badge: usize,
    selected: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 25.0), Sense::click());
    let bg = if selected {
        p.green.gamma_multiply(0.16)
    } else if resp.hovered() {
        p.card_hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(7), bg);
    let irect = Rect::from_center_size(
        Pos2::new(rect.left() + 13.0, rect.center().y),
        Vec2::splat(12.0),
    );
    theme::icon(
        ui,
        irect,
        icon_kind,
        if selected { p.green } else { p.muted },
    );
    ui.painter().text(
        Pos2::new(rect.left() + 25.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(11.5),
        if selected { p.text } else { p.muted },
    );
    if badge > 0 {
        let galley = ui.painter().layout_no_wrap(
            badge.to_string(),
            FontId::proportional(9.0),
            p.white,
        );
        let size = galley.size() + Vec2::new(8.0, 2.0);
        let brect = Rect::from_min_size(
            Pos2::new(rect.right() - size.x - 7.0, rect.center().y - size.y / 2.0),
            size,
        );
        ui.painter().rect_filled(brect, CornerRadius::same(6), p.red);
        ui.painter()
            .galley(brect.center() - galley.size() / 2.0, galley, p.white);
    }
    resp
}

pub fn format_duration(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    if s < 60 {
        format!("{s} s")
    } else {
        format!("{} min {} s", s / 60, s % 60)
    }
}

pub fn severity_colors(p: &Palette, s: Severity) -> (Color32, Color32) {
    match s {
        Severity::Info => (p.green, p.green_soft),
        Severity::Warning => (p.amber, p.amber_soft),
        Severity::Threat => (p.red, p.red_soft),
    }
}

pub fn relative_time(now: f64, then: f64) -> String {
    let d = (now - then).max(0.0) as u64;
    if d < 10 {
        "Just now".into()
    } else if d < 60 {
        format!("{d} s ago")
    } else if d < 3600 {
        format!("{} min ago", d / 60)
    } else {
        format!("{} h ago", d / 3600)
    }
}

fn save_png(image: &egui::ColorImage, path: &std::path::Path) {
    let [w, h] = image.resolution();
    let mut bytes = Vec::with_capacity(w * h * 4);
    for px in image.pixels() {
        bytes.extend_from_slice(&px.to_array());
    }
    if let Some(img) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = img.save(path);
    }
}

/// The user's home folder, the default place the file engine looks.
fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

fn default_scan_folder() -> String {
    home_dir().map(|p| p.display().to_string()).unwrap_or_default()
}

/// The user's startup entries (empty in tests so they never touch the machine).
fn load_startup() -> Vec<startup::StartupEntry> {
    #[cfg(test)]
    {
        Vec::new()
    }
    #[cfg(not(test))]
    {
        startup::entries()
    }
}

/// Broken shortcuts under the usual folders (empty in tests so they never
/// touch the machine).
fn load_broken_shortcuts() -> Vec<PathBuf> {
    #[cfg(test)]
    {
        Vec::new()
    }
    #[cfg(not(test))]
    {
        crate::shortcuts::broken()
    }
}

/// Installed browser add-ons that ask for broad access (empty in tests).
fn load_suspicious_addons() -> Vec<addons::Addon> {
    #[cfg(test)]
    {
        Vec::new()
    }
    #[cfg(not(test))]
    {
        addons::suspicious()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_runs_through_all_stages_and_finishes() {
        let mut app = AegisApp::new(None);
        let ctx = egui::Context::default();
        app.start_scan(ScanKind::Smart);
        assert!(app.scan.is_some());
        for _ in 0..1200 {
            app.tick(&ctx, 1.0 / 60.0);
        }
        let scan = app.scan.as_ref().unwrap();
        assert_eq!(scan.status, ScanStatus::Finished);
        assert_eq!(scan.overall(), 100);
        assert!(scan.findings.len() >= 3);
        assert!(app.scan_history.len() >= 3);
        app.resolve_all();
        assert_eq!(app.scan.as_ref().unwrap().unresolved(), 0);
    }

    #[test]
    fn overall_percent_follows_the_original_formula() {
        assert_eq!(overall_percent(1, 6, 0.0), 0);
        assert_eq!(overall_percent(1, 6, 50.0), 8);
        assert_eq!(overall_percent(3, 6, 50.0), 41);
        // The float math truncates the last stage to 99; the original sets 100 when finishing.
        assert_eq!(overall_percent(6, 6, 100.0), 99);
        assert_eq!(overall_percent(1, 0, 10.0), 100);
        // FUN_140224dc0 truncates the stage part before adding it:
        // 4*(100/6)=66.66 plus trunc(95/6)=15 gives 81, not 82.
        assert_eq!(overall_percent(5, 6, 95.0), 81);
    }

    #[test]
    fn stop_is_only_allowed_in_stages_0_and_4() {
        assert!(stop_allowed(0));
        assert!(stop_allowed(4));
        for stage in [1, 2, 3, 5] {
            assert!(!stop_allowed(stage));
        }
    }

    #[test]
    fn scheduler_follows_the_original_tick_math() {
        // FUN_14037c390: delay = 0x708 - uptime, configured delay wins when larger.
        assert_eq!(first_scan_ticks(1_000, 600, 0), 2_200 * TICKS_PER_SECOND as i64);
        assert_eq!(first_scan_ticks(1_000, 2_000, 0), 1_000 * TICKS_PER_SECOND as i64);
        assert_eq!(first_scan_ticks(1_000, 2_000, 900), 1_900 * TICKS_PER_SECOND as i64);
        // Repeat: last run + interval while the interval has not elapsed,
        // otherwise now + configured delay.
        let last = 900 * TICKS_PER_SECOND as i64;
        let hour = TICKS_PER_HOUR as i64;
        assert_eq!(next_scan_ticks(last + 100 * TICKS_PER_SECOND as i64, last, 1, 0), last + hour);
        assert_eq!(
            next_scan_ticks(last + hour, last, 1, 30),
            last + hour + 30 * TICKS_PER_SECOND as i64
        );
    }

    #[test]
    fn studied_original_tables_have_the_expected_shape() {
        assert_eq!(SCAN_AREAS.len(), 16);
        assert_eq!(SMART_SCAN_SCANNERS.len(), 23);
        assert_eq!(SETTINGS_SNAPSHOT_KEYS.len(), 48);
        assert_eq!(SETTINGS_SNAPSHOT_ENTRIES, 49);
        assert!(SETTINGS_SNAPSHOT_KEYS.iter().all(|k| k.starts_with("avcfg://")));
        assert_eq!(SHIELD_FAMILIES.len(), 15);
        assert_eq!(SHIELD_STATES.len(), 3);
        // FUN_1402ab230 handles these 15 reasons; both shield reasons turn shields on.
        assert_eq!(SHIELD_FIX_REASONS.len(), 15);
        for reason in ["some_shields_off", "shields_off"] {
            let (_, fix) = SHIELD_FIX_REASONS.iter().find(|(r, _)| *r == reason).unwrap();
            assert!(fix.contains("turn the shields back on"));
        }
        assert_eq!(SELF_DEFENSE_KEY, "avcfg://settings/SelfDefense/SelfDefense");
        let app = AegisApp::new(None);
        assert_eq!(app.shields_state(), "shields_on");
    }

    #[test]
    fn score_drops_when_a_shield_is_off() {
        let mut app = AegisApp::new(None);
        let before = app.score();
        app.shields[0].enabled = false;
        assert!(app.score() < before);
        app.firewall_enabled = false;
        assert!(app.score() <= before.saturating_sub(20));
    }

    #[test]
    fn resolving_the_junk_finding_cleans_the_junk_list() {
        let mut app = AegisApp::new(None);
        app.start_scan(ScanKind::Smart);
        let junk_finding = app
            .scan
            .as_ref()
            .unwrap()
            .findings
            .iter()
            .find(|f| f.action == FindingAction::CleanJunk)
            .map(|f| f.id)
            .unwrap();
        let before: u64 = app.junk.iter().map(|j| j.size_mb).sum();
        assert!(before > 0);
        app.resolve(junk_finding);
        let after: u64 = app.junk.iter().map(|j| j.size_mb).sum();
        assert!(after < before, "junk should have been cleaned");
        assert!(app
            .scan
            .as_ref()
            .unwrap()
            .findings
            .iter()
            .find(|f| f.id == junk_finding)
            .unwrap()
            .resolved);
    }

    #[test]
    fn resolving_a_threat_quarantines_it() {
        let mut app = AegisApp::new(None);
        let before = app.quarantine.len();
        app.start_scan(ScanKind::Full);
        app.scan.as_mut().unwrap().findings.push(Finding {
            id: 999,
            stage: 0,
            severity: Severity::Threat,
            title: "EICAR-Test-File".into(),
            detail: "C:\\Users\\Public\\eicar.com".into(),
            resolved: false,
            action: FindingAction::None,
            files: Vec::new(),
        });
        app.resolve(999);
        assert_eq!(app.quarantine.len(), before + 1);
    }

    #[test]
    fn resolving_a_real_threat_moves_the_file_to_quarantine() {
        let dir = std::env::temp_dir().join(format!("sparkpc-app-quarantine-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("sample.bin");
        std::fs::write(&file, b"pretend malware").unwrap();

        let mut app = AegisApp::new(None);
        app.start_scan(ScanKind::Smart);
        app.scan.as_mut().unwrap().findings.push(Finding {
            id: 500,
            stage: 0,
            severity: Severity::Threat,
            title: "Test-Threat".into(),
            detail: file.display().to_string(),
            resolved: false,
            action: FindingAction::None,
            files: Vec::new(),
        });
        app.resolve(500);
        assert!(!file.exists(), "the file should have been moved away");
        let item = app
            .quarantine
            .iter()
            .find(|q| q.threat == "Test-Threat")
            .unwrap();
        assert!(item.stored.as_ref().unwrap().exists());
        // The finding counts as resolved only because the file was held.
        assert!(app
            .scan
            .as_ref()
            .unwrap()
            .findings
            .iter()
            .find(|f| f.id == 500)
            .unwrap()
            .resolved);

        // Deleting it from Quarantine removes it for good.
        let id = item.id;
        app.delete_quarantine(id);
        assert!(!app.quarantine.iter().any(|q| q.id == id));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn resolving_broken_shortcuts_moves_them_to_quarantine() {
        let dir = std::env::temp_dir().join(format!("sparkpc-shortcut-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("broken.lnk");
        std::fs::write(&file, b"not really a shortcut").unwrap();

        let mut app = AegisApp::new(None);
        app.start_scan(ScanKind::Smart);
        app.scan.as_mut().unwrap().findings.push(Finding {
            id: 501,
            stage: 2,
            severity: Severity::Warning,
            title: "1 broken shortcut(s)".into(),
            detail: "Pointing at files that no longer exist".into(),
            resolved: false,
            action: FindingAction::RemoveShortcuts,
            files: vec![file.clone()],
        });
        app.resolve(501);
        assert!(!file.exists(), "the shortcut should have been moved away");
        let item = app
            .quarantine
            .iter()
            .find(|q| q.threat == "Broken shortcut")
            .unwrap();
        assert!(item.stored.as_ref().unwrap().exists());
        let id = item.id;
        app.delete_quarantine(id);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_configuration_round_trips() {
        let mut app = AegisApp::new(None);
        app.settings.light_theme = true;
        app.settings.notifications = false;
        app.shields[0].enabled = false;
        app.firewall_enabled = false;
        let value = app.config_json();
        let mut other = AegisApp::new(None);
        other.apply_config(&value);
        assert!(other.settings.light_theme);
        assert!(!other.settings.notifications);
        assert!(!other.shields[0].enabled);
        assert!(!other.firewall_enabled);
    }

    #[test]
    fn engine_events_drive_the_progress() {
        let mut app = AegisApp::new(None);
        let ctx = egui::Context::default();
        app.start_scan(ScanKind::Smart);
        let (tx, rx) = std::sync::mpsc::channel();
        app.scan_hits = Some(rx);
        tx.send(EngineEvent::Started { total: 3 }).unwrap();
        tx.send(EngineEvent::File {
            path: PathBuf::from("C:\\Users\\Public\\eicar.com"),
            threat: Some("EICAR-Test-File".into()),
        })
        .unwrap();
        tx.send(EngineEvent::File {
            path: PathBuf::from("C:\\Users\\Public\\notes.txt"),
            threat: None,
        })
        .unwrap();
        app.tick(&ctx, 1.0 / 60.0);
        let scan = app.scan.as_ref().unwrap();
        assert_eq!(scan.total_files, 3);
        assert_eq!(scan.files_scanned, 2);
        assert_eq!(scan.status, ScanStatus::Running);
        assert!(scan.overall() > 50 && scan.overall() < 80, "overall {}", scan.overall());
        assert!(scan
            .findings
            .iter()
            .any(|f| f.severity == Severity::Threat && f.title == "EICAR-Test-File"));
        assert!(scan.current_file.ends_with("notes.txt"));

        tx.send(EngineEvent::File {
            path: PathBuf::from("C:\\Users\\Public\\last.txt"),
            threat: None,
        })
        .unwrap();
        drop(tx);
        app.tick(&ctx, 1.0 / 60.0);
        let scan = app.scan.as_ref().unwrap();
        assert_eq!(scan.status, ScanStatus::Finished);
        assert_eq!(scan.overall(), 100);
    }

    #[test]
    #[ignore]
    fn the_update_flow_applies_new_definitions() {
        let mut app = AegisApp::new(None);
        let ctx = egui::Context::default();
        app.check_definitions();
        assert!(app.defs_update.is_some(), "the download should be running");
        for _ in 0..900 {
            app.tick(&ctx, 1.0 / 60.0);
            if app.defs_update.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
        assert!(app.defs_update.is_none(), "the download did not finish");
        println!("version {} updated {} error {:?}", app.defs_version, app.defs_updated, app.defs_error);
        assert!(app.defs_check.is_none());
        assert_eq!(app.defs_error, None);
    }
}
