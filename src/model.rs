//! Data model and the constants taken from the evidence (see MECHANICS.md).

use crate::theme::Icon;

/// Smart Scan is expected at least every 30 days.
/// Evidence: the account-health check identifier "SMART_SCAN_RUN_30DAYS"
/// (0x141173600) is used by FUN_14049be00 (0x14049be00). The 30 is part of the
/// identifier's name; the timer that evaluates it is not inside AVGUI.exe.
pub const SMART_SCAN_REMINDER_DAYS: u32 = 30;

/// Stages where the original accepts a stop: only 0 and 4
/// (FUN_140221dd0 @ 0x140221dd0; the stage number lives at +0x8 of the scan state).
pub const STOP_ALLOWED_STAGES: [usize; 2] = [0, 4];

/// Aggregate protection states from FUN_14034f9e0 (0x14034f9e0) and
/// FUN_1402ab230 (0x1402ab230).
pub const SHIELD_STATES: [&str; 3] = ["shields_on", "some_shields_off", "shields_off"];

/// The reason identifiers FUN_1402ab230 (0x1402ab230) resolves when the
/// off-list is not empty, and the repair the original runs for each one.
/// The lengths in the comments are the ones the code compares with memcmp.
pub const SHIELD_FIX_REASONS: [(&str, &str); 15] = [
    ("junk_cleaner_not_run", "run the junk cleaner (0x14)"),
    ("disk_defrag_not_run", "start disk defragmentation (0x13)"),
    ("silent_mode_on", "turn silent mode off (0xE)"),
    ("self_defense_off", "set avcfg://settings/SelfDefense/SelfDefense to 1 (0x10)"),
    ("service_off", "restart the AVG service (0xB)"),
    ("autoupdate_off", "set avcfg://settings/Common/VPSUpdate to Auto (0xE)"),
    ("reboot_required", "ask for a reboot (0xF)"),
    ("net_lock_on", "ask to unlock the internet (0xB)"),
    ("wrong_time", "fix the system clock (0xA)"),
    ("passive_mode", "leave passive mode (0xC)"),
    ("passive_mode_manual", "leave manually set passive mode (0x13)"),
    ("some_shields_off", "turn the shields back on (0x10)"),
    ("shields_off", "turn the shields back on (0xB)"),
    ("version_outdated", "offer a program update (0x10)"),
    ("defs_out_of_date", "update the virus definitions (0x10)"),
];

/// Written by the `self_defense_off` repair in FUN_1402ab230 (0x1402ab230).
pub const SELF_DEFENSE_KEY: &str = "avcfg://settings/SelfDefense/SelfDefense";

/// The 16 scan areas and the localized label ids FUN_1400d2820 (0x1400d2820)
/// maps them to, in the order the function checks them.
pub const SCAN_AREAS: [(&str, u32); 16] = [
    ("AllHarddisks", 0x17b),
    ("DisketteA", 0x183),
    ("DiskC", 0x17c),
    ("SystemDisk", 0x1af),
    ("Interactive", 0x17a),
    ("AllMedia", 0x17d),
    ("MediaFloppy", 0x17e),
    ("MediaCDDVD", 0x17f),
    ("*RTK-QUICK", 0x18a),
    ("*RTK-FULL", 0x189),
    ("*RTK-SUPERQUICK", 0x1ae),
    ("Memory", 0x180),
    ("QuickMemory", 0x1ac),
    ("Startup", 0x1ab),
    ("QuickStartup", 0x184),
    ("QuickStartupMem", 0x1ad),
];

/// Scanner names a Smart Scan can run, from FUN_140220af0 (0x140220af0).
pub const SMART_SCAN_SCANNERS: [&str; 23] = [
    "scanViruses",
    "scanTuneup",
    "scanSensitiveData",
    "scanFinancial",
    "scanPrivacyIssues",
    "scanAdvancedThreats",
    "scanTracking",
    "scanJunk",
    "scanLeaks",
    "scanDrivers",
    "scanOneAdvanced",
    "scanAntitrack",
    "scanSystemHealth",
    "scanPrivacySettings",
    "scanIdentity",
    "scanTuneupDrivers",
    "scanNortonAdvanced",
    "scanBasicCleaner",
    "scanForUpdates",
    "scanNetwork",
    "scanNetworkAndPrivacy",
    "scanPrivacyControl",
    "scanBreachGuard",
];

/// The settings snapshot FUN_1402e8090 (0x1402e8090) reads: 49 entries made of
/// 48 distinct keys (WindowsFileAndPrintersSharingServer is read twice).
pub const SETTINGS_SNAPSHOT_ENTRIES: usize = 49;
pub const SETTINGS_SNAPSHOT_KEYS: [&str; 48] = [
    "avcfg://settings/Common/VPSUpdate",
    "avcfg://settings/Common/ProgramUpdate",
    "avcfg://settings/Common/StreamingUpdates",
    "avcfg://ExchangeShield/Exchange/ScanMessagesOnAccess",
    "avcfg://FileSystemShield/FileSystem/ScanOnExecute",
    "avcfg://FileSystemShield/FileSystem/ScanDLLOnLoad",
    "avcfg://FileSystemShield/FileSystem/ScanScriptsOnExecute",
    "avcfg://FileSystemShield/FileSystem/ScanOnOpenDocuments",
    "avcfg://FileSystemShield/FileSystem/ScanAutorun",
    "avcfg://FileSystemShield/FileSystem/ShutdownScanning",
    "avcfg://BehaviorShield/BehaviorShield/MonitorLowLevelRootkits",
    "avcfg://WebShield/WebScanner/WebScanning",
    "avcfg://WebShield/WebScanner/HttpsScanning",
    "avcfg://WebShield/WebScanner/NetworkShield",
    "avcfg://WebShield/Quic/Enabled",
    "avcfg://WebShield/ChromePolicy/Enabled",
    "avcfg://EmailShield/EmailScanner/ScanInbound",
    "avcfg://EmailShield/EmailScanner/ScanOutbound",
    "avcfg://EmailShield/EmailScanner/ScanNews",
    "avcfg://settings/Common/PropertySilent",
    "avcfg://settings/Common/PasswordEnabled",
    "avcfg://settings/SafeZone/Enabled",
    "avcfg://settings/DataShredder/Enabled",
    "avcfg://settings/SandBox/Enabled",
    "avcfg://settings/BrowserCleanup/Enabled",
    "avcfg://settings/Tuneup/ComponentEnabled",
    "avcfg://settings/AccessAnywhere/Enabled",
    "avcfg://settings/RemoteAssistance/Enabled",
    "avcfg://settings/RescueDisk/Enabled",
    "avcfg://settings/Hns/Enabled",
    "avcfg://settings/Hns/EnabledNetworkChanged",
    "avcfg://settings/Passwords/Enabled",
    "avcfg://settings/DataScan/Enabled",
    "avcfg://settings/Webcam/Enabled",
    "avcfg://settings/DataScan/TemporaryDisabled",
    "avcfg://settings/Webcam/TemporaryDisabled",
    "avcfg://settings/AntiExploit/TemporaryDisabled",
    "avcfg://settings/AntiRootkit/TemporaryDisabled",
    "avcfg://IDP/Setting/enabled",
    "avcfg://settings/IDP/DetectedAction",
    "avcfg://IDP/Setting/passwordprotection.enabled",
    "avcfg://Firewall/Firewall/AutomaticFwModeChange",
    "avcfg://Firewall/SystemRules/WindowsFileAndPrintersSharingServer",
    "avcfg://Firewall/Firewall/ShowPopupFwModeChange",
    "avcfg://Firewall/SystemRules/WindowsFileAndPrintersSharingClient",
    "avcfg://Firewall/SystemRules/AllowRemoteDesktopServer",
    "avcfg://RemoteAccessShield/Detection/RdpEnabled",
    "avcfg://RemoteAccessShield/Detection/SmbEnabled",
];

/// The first scheduled scan waits at least 1800 s of uptime: `0x708` in
/// FUN_14037c390 (0x14037c390). Times are 100 ns ticks, and one hour is
/// 36 000 000 000 ticks.
pub const FIRST_SCAN_DELAY_FLOOR_SECS: u64 = 0x708;
pub const TICKS_PER_SECOND: u64 = 10_000_000;
pub const TICKS_PER_HOUR: u64 = 36_000_000_000;

/// First scan time in 100 ns ticks, as FUN_14037c390 (0x14037c390) computes it:
/// `delay = 0x708 - uptime_secs`, the configured initial delay wins when it is
/// larger, and the result is `(now_unix_secs + delay) * 10 000 000`.
pub fn first_scan_ticks(now_unix_secs: i64, uptime_secs: u64, configured_delay_secs: i64) -> i64 {
    let mut delay = FIRST_SCAN_DELAY_FLOOR_SECS as i64 - uptime_secs as i64;
    if delay < configured_delay_secs {
        delay = configured_delay_secs;
    }
    (now_unix_secs + delay) * TICKS_PER_SECOND as i64
}

/// Next run of a repeating scan in 100 ns ticks, as FUN_14037c390 computes it:
/// while less than `interval_hours` has passed since the last run the next run
/// is `interval_hours * 36 000 000 000 + last_run_ticks`; once the interval has
/// elapsed it is `now_ticks + configured_delay_secs * 10 000 000`.
pub fn next_scan_ticks(
    now_ticks: i64,
    last_run_ticks: i64,
    interval_hours: i64,
    configured_delay_secs: i64,
) -> i64 {
    let interval_ticks = interval_hours * TICKS_PER_HOUR as i64;
    if now_ticks - last_run_ticks < interval_ticks {
        interval_ticks + last_run_ticks
    } else {
        now_ticks + configured_delay_secs * TICKS_PER_SECOND as i64
    }
}

/// Virus Chest request handlers registered by FUN_140255d30 (0x140255d30).
pub const VIRUS_CHEST_API: [&str; 7] = [
    "Add",
    "Delete",
    "Extract",
    "GetStatus",
    "Restore",
    "Scan",
    "Submit",
];

/// Short shield names used by the ignore_*_off settings in FUN_1402e7bf0
/// (0x1402e7bf0).
pub const SHIELD_FAMILIES: [&str; 15] = [
    "fsshield",
    "mailshield",
    "webshield",
    "securedns",
    "remote_access_shield",
    "behavshield",
    "antiransomwareshield",
    "browserprotection_shield",
    "cryptoprotection",
    "sharpointshield",
    "exchangeshield",
    "antiexploit",
    "arpot",
    "datascan",
    "webcamshield",
];

/// Locations offered by the VPN card (sample copy, not from the original).
pub const VPN_LOCATIONS: [&str; 3] = [
    "Amsterdam, Netherlands",
    "Frankfurt, Germany",
    "New York, United States",
];

/// Overall Smart Scan percentage, the same way the original combines a
/// stage index, the stage count and the percentage inside the stage.
/// Evidence: FUN_140224dc0 (0x140224dc0):
/// `(int)((stage - 1) * (100 / stages) + (int)(stagePercent / stages))`.
/// The stage part is truncated before the addition, and the sum is truncated
/// again. With invalid stage data, status 5 or a zero stage count the original
/// stores 100 instead.
pub fn overall_percent(stage_index_1based: usize, stage_count: usize, stage_percent: f32) -> u32 {
    if stage_count == 0 {
        return 100;
    }
    let stage = (stage_index_1based.saturating_sub(1)) as f32;
    let stages = stage_count as f32;
    let v = stage * (100.0 / stages) + (stage_percent / stages) as i32 as f32;
    v as u32
}

/// Whether the original would accept a stop in this 0-based stage.
pub fn stop_allowed(stage: usize) -> bool {
    STOP_ALLOWED_STAGES.contains(&stage)
}

pub fn stage_seconds(kind: ScanKind) -> f32 {
    match kind {
        ScanKind::Smart => 1.9,
        ScanKind::Full => 2.4,
        ScanKind::Custom => 1.6,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    Info,
    Warning,
    Threat,
}

pub struct Shield {
    pub name: &'static str,
    pub desc: &'static str,
    pub group: ShieldGroup,
    pub category: ShieldCategory,
    pub enabled: bool,
    pub icon: Icon,
    pub settings_key: &'static str,
    /// Short shield name used by the original's settings, e.g. "fsshield".
    pub family: &'static str,
}

/// The four protection areas shown on the home screen (see the reference
/// photos): Computer, Web & Email, Hacker Attacks and Personal Data.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShieldCategory {
    Computer,
    WebEmail,
    HackerAttacks,
    PersonalData,
}

impl ShieldCategory {
    pub const ALL: [ShieldCategory; 4] = [
        ShieldCategory::Computer,
        ShieldCategory::WebEmail,
        ShieldCategory::HackerAttacks,
        ShieldCategory::PersonalData,
    ];

    pub fn title(self) -> &'static str {
        match self {
            ShieldCategory::Computer => "Computer",
            ShieldCategory::WebEmail => "Web & Email",
            ShieldCategory::HackerAttacks => "Hacker Attacks",
            ShieldCategory::PersonalData => "Personal Data",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            ShieldCategory::Computer => {
                "These are your core defenses for automatically blocking threats in real-time"
            }
            ShieldCategory::WebEmail => "These are your core defenses against web and email threats",
            ShieldCategory::HackerAttacks => {
                "These are your core defenses against hackers and ransomware"
            }
            ShieldCategory::PersonalData => {
                "These are your core defenses against snoops on the web or in your home"
            }
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            ShieldCategory::Computer => Icon::Monitor,
            ShieldCategory::WebEmail => Icon::Globe,
            ShieldCategory::HackerAttacks => Icon::Firewall,
            ShieldCategory::PersonalData => Icon::Person,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShieldGroup {
    Core,
    Network,
    Privacy,
}

impl ShieldGroup {
    pub fn title(self) -> &'static str {
        match self {
            ShieldGroup::Core => "Core shields",
            ShieldGroup::Network => "Network & firewall",
            ShieldGroup::Privacy => "Privacy shields",
        }
    }
}

pub fn default_shields() -> Vec<Shield> {
    vec![
        Shield {
            name: "File Shield",
            desc: "Scans files the moment you open, save or download them",
            group: ShieldGroup::Core,
            category: ShieldCategory::Computer,
            enabled: true,
            icon: Icon::File,
            settings_key: "avcfg://FileSystemShield/FileSystem/ScanAutorun",
            family: "fsshield",
        },
        Shield {
            name: "Web Shield",
            desc: "Blocks dangerous sites, downloads and phishing pages",
            group: ShieldGroup::Core,
            category: ShieldCategory::WebEmail,
            enabled: true,
            icon: Icon::Globe,
            settings_key: "avcfg://WebShield/WebScanner/WebScanning",
            family: "webshield",
        },
        Shield {
            name: "Email Shield",
            desc: "Checks mail you receive and send for malicious attachments",
            group: ShieldGroup::Core,
            category: ShieldCategory::WebEmail,
            enabled: true,
            icon: Icon::Mail,
            settings_key: "avcfg://EmailShield/EmailScanner/ScanInbound",
            family: "mailshield",
        },
        Shield {
            name: "Behavior Shield",
            desc: "Watches programs for actions a virus would take",
            group: ShieldGroup::Core,
            category: ShieldCategory::Computer,
            enabled: true,
            icon: Icon::Eye,
            settings_key: "avcfg://BehaviorShield/BehaviorShield/MonitorLowLevelRootkits",
            family: "behavshield",
        },
        Shield {
            name: "Ransomware Shield",
            desc: "Stops apps from encrypting your documents and photos",
            group: ShieldGroup::Core,
            category: ShieldCategory::Computer,
            enabled: true,
            icon: Icon::Lock,
            settings_key: "avcfg://settings/Common/ignore_antiransomwareshield_off",
            family: "antiransomwareshield",
        },
        Shield {
            name: "Webcam Shield",
            desc: "Asks before any app can look through your camera",
            group: ShieldGroup::Core,
            category: ShieldCategory::PersonalData,
            enabled: true,
            icon: Icon::Camera,
            settings_key: "avcfg://settings/Webcam/Enabled",
            family: "webcamshield",
        },
        Shield {
            name: "Remote Access Shield",
            desc: "Blocks remote desktop connections you did not ask for",
            group: ShieldGroup::Network,
            category: ShieldCategory::HackerAttacks,
            enabled: true,
            icon: Icon::Wifi,
            settings_key: "avcfg://RemoteAccessShield/Detection/RdpEnabled",
            family: "remote_access_shield",
        },
        Shield {
            name: "Secure DNS",
            desc: "Stops you reaching known malicious internet addresses",
            group: ShieldGroup::Network,
            category: ShieldCategory::WebEmail,
            enabled: true,
            icon: Icon::Globe,
            settings_key: "avcfg://settings/Common/ignore_securedns_off",
            family: "securedns",
        },
        Shield {
            name: "Sensitive Data Shield",
            desc: "Protects documents that hold personal information",
            group: ShieldGroup::Privacy,
            category: ShieldCategory::PersonalData,
            enabled: true,
            icon: Icon::Folder,
            settings_key: "avcfg://settings/DataScan/Enabled",
            family: "datascan",
        },
        Shield {
            name: "Password Protection",
            desc: "Warns when a saved password shows up in a breach",
            group: ShieldGroup::Privacy,
            category: ShieldCategory::PersonalData,
            enabled: true,
            icon: Icon::Key,
            settings_key: "avcfg://settings/Passwords/Enabled",
            family: "passwordprotection",
        },
        Shield {
            name: "Crypto Protection",
            desc: "Guards the wallets and keys stored on this PC",
            group: ShieldGroup::Privacy,
            category: ShieldCategory::PersonalData,
            enabled: true,
            icon: Icon::Lock,
            settings_key: "avcfg://settings/CryptoProtection/Action",
            family: "cryptoprotection",
        },
        Shield {
            name: "Agentic Protection",
            desc: "Checks what AI agents and automations do on your behalf",
            group: ShieldGroup::Privacy,
            category: ShieldCategory::PersonalData,
            enabled: true,
            icon: Icon::Sparkle,
            settings_key: "avcfg://settings/AgenticProtection/Action",
            family: "agenticprotection",
        },
    ]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScanKind {
    Smart,
    Full,
    Custom,
}

impl ScanKind {
    pub fn title(self) -> &'static str {
        match self {
            ScanKind::Smart => "Smart Scan",
            ScanKind::Full => "Full Scan",
            ScanKind::Custom => "Custom Scan",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            ScanKind::Smart => {
                "The all-in-one check: viruses, junk, shortcuts, registry, browser add-ons and trackers"
            }
            ScanKind::Full => "Every file, folder and running process on this PC - the thorough check",
            ScanKind::Custom => "Point SparkPC at one folder, drive or USB stick",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            ScanKind::Smart => Icon::Sparkle,
            ScanKind::Full => Icon::Scan,
            ScanKind::Custom => Icon::Folder,
        }
    }

    /// Smart Scan families come from the result counters in the binary:
    /// SmartScanResolved/UnresolvedVirus, Junk, Shortcuts, Registry, BrowserAddon, Trackers.
    /// Full and Custom stage names are an estimate (the original UI text is not in the exe).
    pub fn stages(self) -> &'static [&'static str] {
        match self {
            ScanKind::Smart => &[
                "Viruses & malware",
                "Junk files",
                "Broken shortcuts",
                "Registry issues",
                "Browser add-ons",
                "Trackers",
            ],
            ScanKind::Full => &[
                "Memory & running processes",
                "Startup items",
                "System drive",
                "All hard disks",
                "Removable media",
                "Rootkits",
            ],
            ScanKind::Custom => &["Selected folder", "Archives", "Hidden files"],
        }
    }

    pub fn sample_file(self, n: u64) -> String {
        const SMART: [&str; 6] = [
            "C:\\Windows\\System32\\ntdll.dll",
            "C:\\Users\\Public\\Downloads\\invoice_2026.exe",
            "C:\\Users\\Public\\AppData\\Local\\Temp\\chrome_cache\\f_0042",
            "C:\\Program Files\\Common Files\\ssl\\certs.pem",
            "C:\\Users\\Public\\Documents\\budget.xlsx",
            "C:\\Windows\\Temp\\~df8A21.tmp",
        ];
        const FULL: [&str; 6] = [
            "C:\\Windows\\System32\\drivers\\etc\\hosts",
            "C:\\Users\\Public\\Pictures\\holiday.jpg",
            "C:\\Program Files\\SparkPC\\sparkpc.exe",
            "C:\\Windows\\Temp\\svc_update.exe",
            "C:\\Users\\Public\\Music\\track.mp3",
            "D:\\Backup\\old\\installer.msi",
        ];
        const CUSTOM: [&str; 4] = [
            "C:\\Users\\Public\\Downloads\\free_converter_setup.exe",
            "C:\\Users\\Public\\Downloads\\report.pdf",
            "C:\\Users\\Public\\Downloads\\archive.zip",
            "C:\\Users\\Public\\Downloads\\photo.png",
        ];
        let files: &[&str] = match self {
            ScanKind::Smart => &SMART,
            ScanKind::Full => &FULL,
            ScanKind::Custom => &CUSTOM,
        };
        files[(n as usize / 37) % files.len()].to_string()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScanStatus {
    Running,
    Finished,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FindingAction {
    /// Nothing to do beyond marking the finding resolved.
    None,
    /// Run the junk cleaner.
    CleanJunk,
}

pub struct Finding {
    pub id: u32,
    pub stage: usize,
    pub severity: Severity,
    pub title: String,
    pub detail: String,
    pub resolved: bool,
    pub action: FindingAction,
}

pub struct ScanRun {
    pub kind: ScanKind,
    pub stage: usize,
    pub stage_progress: f32,
    pub status: ScanStatus,
    pub findings: Vec<Finding>,
    pub files_scanned: u64,
    pub elapsed: f64,
    pub current_file: String,
    pub stage_elapsed: f32,
}

impl ScanRun {
    pub fn overall(&self) -> u32 {
        if self.status != ScanStatus::Running {
            return 100;
        }
        overall_percent(
            self.stage + 1,
            self.kind.stages().len(),
            self.stage_progress,
        )
    }

    /// The original only accepts a stop in stages 0 and 4
    /// (FUN_140221dd0 @ 0x140221dd0).
    pub fn can_stop(&self) -> bool {
        stop_allowed(self.stage)
    }

    pub fn unresolved(&self) -> usize {
        self.findings.iter().filter(|f| !f.resolved).count()
    }

    pub fn threats(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| !f.resolved && f.severity == Severity::Threat)
            .count()
    }
}

pub struct ScanHistoryEntry {
    pub kind: ScanKind,
    pub when: String,
    pub issues: u32,
    pub duration: String,
}

pub struct QuarantineItem {
    pub id: u32,
    pub threat: String,
    pub file: String,
    pub path: String,
    pub date: String,
    /// Where the file is actually held, when it was moved into quarantine.
    pub stored: Option<std::path::PathBuf>,
}

pub struct NotificationItem {
    pub title: String,
    pub body: String,
    pub severity: Severity,
    pub time: f64,
    pub read: bool,
}

pub struct Toast {
    pub title: String,
    pub body: String,
    pub severity: Severity,
    pub born: f64,
}

pub struct JunkCategory {
    pub name: &'static str,
    pub size_mb: u64,
    pub selected: bool,
}

pub fn default_junk() -> Vec<JunkCategory> {
    vec![
        JunkCategory { name: "Temporary files", size_mb: 486, selected: true },
        JunkCategory { name: "Browser cache", size_mb: 312, selected: true },
        JunkCategory { name: "Thumbnail cache", size_mb: 74, selected: true },
        JunkCategory { name: "Log files", size_mb: 128, selected: true },
        JunkCategory { name: "Recycle bin", size_mb: 902, selected: true },
        JunkCategory { name: "Leftover installers", size_mb: 356, selected: false },
    ]
}

pub struct SoftwareItem {
    pub name: &'static str,
    pub current: &'static str,
    pub latest: &'static str,
    pub updated: bool,
}

pub fn default_software() -> Vec<SoftwareItem> {
    vec![
        SoftwareItem { name: "7-Zip", current: "22.01", latest: "24.09", updated: false },
        SoftwareItem { name: "VLC media player", current: "3.0.18", latest: "3.0.21", updated: false },
        SoftwareItem { name: "Zoom Workplace", current: "5.16.2", latest: "6.2.1", updated: false },
    ]
}

pub struct DriverItem {
    pub name: &'static str,
    pub current: &'static str,
    pub latest: &'static str,
    pub updated: bool,
}

pub fn default_drivers() -> Vec<DriverItem> {
    vec![
        DriverItem { name: "NVIDIA Graphics Driver", current: "552.12", latest: "560.94", updated: false },
        DriverItem { name: "Intel Wi-Fi Driver", current: "22.180", latest: "23.60", updated: false },
    ]
}

pub struct FirewallRule {
    pub app: &'static str,
    pub direction: &'static str,
    pub allowed: bool,
}

pub fn default_firewall_rules() -> Vec<FirewallRule> {
    vec![
        FirewallRule { app: "Google Chrome", direction: "In / Out", allowed: true },
        FirewallRule { app: "Microsoft Edge", direction: "In / Out", allowed: true },
        FirewallRule { app: "Steam", direction: "In / Out", allowed: true },
        FirewallRule { app: "OneDrive", direction: "Out", allowed: true },
        FirewallRule { app: "Discord", direction: "In / Out", allowed: true },
        FirewallRule { app: "unknown_app.exe", direction: "In", allowed: false },
    ]
}

pub struct Settings {
    pub notifications: bool,
    pub sounds: bool,
    pub auto_update: bool,
    pub do_not_disturb: bool,
    pub launch_at_startup: bool,
    pub light_theme: bool,
    pub scan_reminder: bool,
}
