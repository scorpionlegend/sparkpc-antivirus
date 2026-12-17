//! Every screen of the app.

use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

use crate::app::{format_duration, relative_time, severity_colors, AegisApp, Page};
use crate::model::*;
use crate::theme::{self, Icon, Palette};

impl AegisApp {
    // ------------------------------------------------------------------ Overview

    pub fn page_overview(&mut self, ui: &mut Ui) {
        let p = self.palette;
        ui.add_space(14.0);
        let mut start: Option<ScanKind> = None;
        let mut goto: Option<Page> = None;

        // Hero: the scan prompt with the call to action on the right, as in the
        // reference home screen.
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_max_width((ui.available_width() - 190.0).max(320.0));
                let title = if self.scan_history.is_empty() {
                    "Let's run your first scan"
                } else {
                    "Let's run a scan"
                };
                ui.label(RichText::new(title).size(27.0).strong().color(p.text));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "We'll help you find and remove any hidden viruses on your PC, plus see if we can improve your privacy and security.",
                    )
                    .size(12.5)
                    .color(p.muted),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::primary_button(ui, &p, "RUN SMART SCAN", Some(Icon::Sparkle)).clicked() {
                    start = Some(ScanKind::Smart);
                }
            });
        });

        if self.days_since_smart_scan >= SMART_SCAN_REMINDER_DAYS && self.settings.scan_reminder {
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Smart Scan is due - it has been {} days since the last one.",
                    self.days_since_smart_scan
                ))
                .size(11.0)
                .color(p.amber),
            );
        }

        ui.add_space(18.0);

        // Protection areas, laid out like the reference home screen: a row of
        // four area cards plus a store promo.
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("BASIC PROTECTION")
                    .size(10.0)
                    .strong()
                    .color(p.faint),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::link_button(ui, &p, "EXPLORE").clicked() {
                    goto = Some(Page::Protection);
                }
                ui.label(
                    RichText::new("FULL PROTECTION")
                        .size(10.0)
                        .strong()
                        .color(p.faint),
                );
            });
        });
        ui.add_space(6.0);
        ui.columns(5, |columns| {
            for (i, cat) in ShieldCategory::ALL.iter().enumerate() {
                let protected = self.category_protected(*cat);
                let (status, fg, bg) = if protected {
                    ("Protected", p.green, p.green_soft)
                } else {
                    ("Attention needed", p.amber, p.amber_soft)
                };
                if theme::category_tile(
                    &mut columns[i],
                    &p,
                    cat.icon(),
                    cat.title(),
                    status,
                    fg,
                    bg,
                    None,
                )
                .clicked()
                {
                    goto = Some(Page::for_category(*cat));
                }
            }
            if store_tile(&mut columns[4], &p).clicked() {
                goto = Some(Page::Privacy);
            }
        });

        ui.add_space(16.0);

        // Two status strips: definitions on the left, scans on the right.
        let last_scan = self.last_scan_label();
        let defs = self.defs_version.clone();
        let updated = self.defs_updated.clone();
        let up = self.defs_up_to_date;
        ui.columns(2, |columns| {
            theme::card(&mut columns[0], &p, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                    ui.painter().circle_filled(
                        rect.center(),
                        16.0,
                        if up { p.green_soft } else { p.amber_soft },
                    );
                    theme::icon(
                        ui,
                        rect.shrink(9.0),
                        if up { Icon::Check } else { Icon::Alert },
                        if up { p.green } else { p.amber },
                    );
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("YOU'RE UP TO DATE")
                                .size(9.5)
                                .strong()
                                .color(p.faint),
                        );
                        ui.label(
                            RichText::new(format!("Last updated: {updated}"))
                                .size(12.0)
                                .color(p.text),
                        );
                        ui.label(
                            RichText::new(format!("Virus definitions {defs}"))
                                .size(10.5)
                                .color(p.muted),
                        );
                    });
                });
                ui.add_space(8.0);
                if let Some(progress) = self.defs_check {
                    theme::progress(ui, &p, progress, p.green, 6.0);
                } else if theme::ghost_button(ui, &p, "Check for updates").clicked() {
                    self.check_definitions();
                }
            });
            theme::card(&mut columns[1], &p, |ui| {
                ui.label(
                    RichText::new("RUN OTHER SCANS")
                        .size(9.5)
                        .strong()
                        .color(p.faint),
                );
                ui.label(
                    RichText::new(format!("Last virus scan: {last_scan}"))
                        .size(12.0)
                        .color(p.text),
                );
                ui.label(
                    RichText::new("A quick check takes about a minute")
                        .size(10.5)
                        .color(p.muted),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if theme::primary_button(ui, &p, "RUN SMART SCAN", None).clicked() {
                        start = Some(ScanKind::Smart);
                    }
                    if theme::ghost_button(ui, &p, "FULL SCAN").clicked() {
                        start = Some(ScanKind::Full);
                    }
                });
            });
        });

        if let Some(kind) = start {
            self.start_scan(kind);
        }
        if let Some(page) = goto {
            self.open(page);
        }
    }

    // ------------------------------------------------------------------ Protection areas

    pub fn page_category(&mut self, ui: &mut Ui, cat: ShieldCategory) {
        let p = self.palette;
        let indices = self.category_shields(cat);
        let active = indices.iter().filter(|&&i| self.shields[i].enabled).count();
        let all_on = active == indices.len();
        let mut toggled: Option<(usize, bool)> = None;
        let mut dialog: Option<usize> = None;
        let mut turn_all_on = false;
        let mut open_firewall = false;

        ui.horizontal(|ui| {
            theme::pill(
                ui,
                &p,
                &format!("{active} of {} active", indices.len()),
                if all_on { p.green } else { p.amber },
                if all_on { p.green_soft } else { p.amber_soft },
            );
            ui.label(
                RichText::new(if all_on {
                    "Everything in this area is watching over you"
                } else {
                    "Some protection in this area is turned off"
                })
                .size(11.0)
                .color(p.muted),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !all_on && theme::ghost_button(ui, &p, "Turn all on").clicked() {
                    turn_all_on = true;
                }
            });
        });
        ui.add_space(12.0);

        // Shield list, one wide row per shield like the reference area pages.
        for &idx in &indices {
            let shield = &self.shields[idx];
            let enabled = shield.enabled;
            let name = shield.name;
            let desc = shield.desc;
            let icon_kind = shield.icon;
            theme::card(ui, &p, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 21.0, p.track);
                    theme::icon(ui, rect.shrink(12.0), icon_kind, p.text);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(name).size(15.0).strong().color(p.text));
                        ui.label(RichText::new(desc).size(11.5).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::ghost_button(ui, &p, "OPEN").clicked() {
                            dialog = Some(idx);
                        }
                        theme::pill(
                            ui,
                            &p,
                            if enabled { "Protected" } else { "Off" },
                            if enabled { p.green } else { p.amber },
                            if enabled { p.green_soft } else { p.amber_soft },
                        );
                        ui.add_space(6.0);
                        let mut on = enabled;
                        if theme::toggle(ui, &p, &mut on).changed() {
                            toggled = Some((idx, on));
                        }
                    });
                });
            });
            ui.add_space(8.0);
        }

        if cat == ShieldCategory::WebEmail {
            let enabled = self.firewall_enabled;
            theme::card(ui, &p, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 21.0, p.track);
                    theme::icon(ui, rect.shrink(12.0), Icon::Firewall, p.text);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Enhanced Firewall").size(15.0).strong().color(p.text),
                        );
                        ui.label(
                            RichText::new("Keeps hackers off your PC and controls which apps can talk to the internet")
                                .size(11.5)
                                .color(p.muted),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::ghost_button(ui, &p, "OPEN").clicked() {
                            open_firewall = true;
                        }
                        theme::pill(
                            ui,
                            &p,
                            if enabled { "Protected" } else { "Off" },
                            if enabled { p.green } else { p.amber },
                            if enabled { p.green_soft } else { p.amber_soft },
                        );
                    });
                });
            });
        }

        if turn_all_on {
            for i in indices.clone() {
                self.shields[i].enabled = true;
            }
            self.notify(
                cat.title(),
                "Every shield in this area is now on.",
                Severity::Info,
                true,
            );
        }
        if let Some((i, on)) = toggled {
            self.shields[i].enabled = on;
            let name = self.shields[i].name;
            self.notify(
                name,
                if on {
                    "The shield is active again."
                } else {
                    "The shield was turned off. Your PC is less protected."
                },
                if on { Severity::Info } else { Severity::Warning },
                true,
            );
        }
        if let Some(i) = dialog {
            self.shield_dialog = Some(i);
        }
        if open_firewall {
            self.open(Page::Firewall);
        }
    }

    // ------------------------------------------------------------------ Scans

    pub fn page_scans(&mut self, ui: &mut Ui) {
        let status = self.scan.as_ref().map(|s| s.status);
        match status {
            None => self.scan_idle(ui),
            Some(ScanStatus::Running) => self.scan_running(ui),
            Some(ScanStatus::Finished) => self.scan_results(ui),
        }
    }

    fn scan_idle(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let mut start: Option<ScanKind> = None;
        let cols = if ui.available_width() > 900.0 { 3 } else { 1 };
        ui.columns(cols, |columns| {
            for (i, kind) in [ScanKind::Smart, ScanKind::Full, ScanKind::Custom]
                .into_iter()
                .enumerate()
            {
                let ui = &mut columns[i];
                let frame = egui::Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(
                        1.0,
                        if kind == ScanKind::Smart { p.green.gamma_multiply(0.5) } else { p.border },
                    ))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(16));
                frame.show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.set_min_height(168.0);
                    ui.vertical(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                        ui.painter().circle_filled(
                            rect.center(),
                            17.0,
                            if kind == ScanKind::Smart { p.green_soft } else { p.track },
                        );
                        theme::icon(
                            ui,
                            rect.shrink(9.0),
                            kind.icon(),
                            if kind == ScanKind::Smart { p.green } else { p.muted },
                        );
                        ui.add_space(6.0);
                        ui.label(RichText::new(kind.title()).size(15.0).strong().color(p.text));
                        ui.label(RichText::new(kind.subtitle()).size(11.5).color(p.muted));
                        if kind == ScanKind::Custom {
                            ui.add_space(4.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.custom_path)
                                    .desired_width(f32::INFINITY)
                                    .text_color(p.text)
                                    .hint_text("C:\\Users\\Public\\Downloads"),
                            );
                        }
                        ui.add_space(10.0);
                        if theme::primary_button(
                            ui,
                            &p,
                            match kind {
                                ScanKind::Smart => "Run Smart Scan",
                                ScanKind::Full => "Run Full Scan",
                                ScanKind::Custom => "Scan this folder",
                            },
                            Some(Icon::Scan),
                        )
                        .clicked()
                        {
                            start = Some(kind);
                        }
                    });
                });
            }
        });
        if let Some(kind) = start {
            self.start_scan(kind);
        }

        ui.add_space(14.0);
        theme::section(ui, &p, "Scan history");
        let history: Vec<(String, String, u32, String)> = self
            .scan_history
            .iter()
            .map(|h| {
                (
                    h.kind.title().to_string(),
                    h.when.clone(),
                    h.issues,
                    h.duration.clone(),
                )
            })
            .collect();
        theme::card(ui, &p, |ui| {
            if history.is_empty() {
                theme::muted(ui, &p, "No scans yet. Run one above.");
            }
            for (i, (kind, when, issues, duration)) in history.iter().enumerate() {
                if i > 0 {
                    theme::divider(ui, &p);
                }
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 13.0, p.track);
                    theme::icon(ui, rect.shrink(8.0), Icon::Scan, p.muted);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(kind).size(12.5).color(p.text));
                        ui.label(RichText::new(format!("{when} · took {duration}")).size(10.5).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (fg, bg) = if *issues == 0 {
                            (p.green, p.green_soft)
                        } else {
                            (p.amber, p.amber_soft)
                        };
                        theme::pill(
                            ui,
                            &p,
                            &if *issues == 0 {
                                "No issues".to_string()
                            } else {
                                format!("{issues} issue(s)")
                            },
                            fg,
                            bg,
                        );
                    });
                });
                ui.add_space(2.0);
            }
        });
    }

    fn scan_running(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let Some(scan) = self.scan.as_ref() else { return };
        let kind = scan.kind;
        let stage = scan.stage;
        let stage_pct = scan.stage_progress;
        let overall = scan.overall();
        let files = scan.files_scanned;
        let elapsed = scan.elapsed;
        let current_file = scan.current_file.clone();
        let threats = scan.threats();
        let stages = kind.stages();

        let mut stop = false;
        theme::card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 19.0, p.green_soft);
                theme::icon(ui, rect.shrink(10.0), kind.icon(), p.green);
                ui.vertical(|ui| {
                    ui.label(RichText::new(kind.title()).size(18.0).strong().color(p.text));
                    ui.label(RichText::new("Scanning this PC - you can keep working").size(11.5).color(p.muted));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::ghost_button(ui, &p, "Stop scan").clicked() {
                        stop = true;
                    }
                    ui.label(
                        RichText::new(format!("{}%", overall))
                            .size(24.0)
                            .strong()
                            .color(p.green),
                    );
                });
            });
            ui.add_space(10.0);
            theme::progress(ui, &p, overall as f32 / 100.0, p.green, 10.0);
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Stage {} of {} · {}",
                        stage + 1,
                        stages.len(),
                        stages[stage]
                    ))
                    .size(11.0)
                    .color(p.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} files checked", format_count(files)))
                            .size(11.0)
                            .color(p.muted),
                    );
                });
            });
            ui.add_space(10.0);
            theme::divider(ui, &p);
            ui.add_space(8.0);
            for (i, name) in stages.iter().enumerate() {
                let (state, pct) = if i < stage {
                    ("Done", 100.0)
                } else if i == stage {
                    ("Scanning", stage_pct)
                } else {
                    ("Waiting", 0.0)
                };
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                    match state {
                        "Done" => {
                            ui.painter().circle_filled(rect.center(), 9.0, p.green_soft);
                            theme::icon(ui, rect.shrink(4.5), Icon::Check, p.green);
                        }
                        "Scanning" => {
                            ui.painter().circle_filled(rect.center(), 9.0, p.blue_soft);
                            theme::icon(ui, rect.shrink(5.5), Icon::Scan, p.blue);
                        }
                        _ => {
                            ui.painter().circle_stroke(rect.center(), 8.0, Stroke::new(1.0, p.border));
                        }
                    }
                    ui.label(
                        RichText::new(*name)
                            .size(12.0)
                            .color(if i == stage { p.text } else { p.muted }),
                    );
                    if i == stage {
                        ui.label(
                            RichText::new(format!("{:.0}%", pct))
                                .size(10.5)
                                .color(p.blue),
                        );
                    }
                    if state == "Done" {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new("No issues").size(10.5).color(p.faint));
                        });
                    }
                });
                ui.add_space(2.0);
            }
            ui.add_space(8.0);
            theme::divider(ui, &p);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Scanning:").size(11.5).color(p.faint));
                ui.label(
                    RichText::new(&current_file)
                        .monospace()
                        .size(11.0)
                        .color(p.muted),
                );
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                stat_chip(ui, &p, "Elapsed", &format_duration(elapsed), Icon::Speed);
                stat_chip(ui, &p, "Threats", &threats.to_string(), Icon::Virus);
                stat_chip(ui, &p, "Stage", &format!("{}/{}", stage + 1, stages.len()), Icon::Sparkle);
            });
        });
        if stop {
            let can_stop = self.scan.as_ref().map(|s| s.can_stop()).unwrap_or(false);
            if can_stop {
                self.scan = None;
                self.notify(
                    "Scan stopped",
                    "You stopped the scan. Nothing was changed.",
                    Severity::Info,
                    true,
                );
            } else {
                self.notify(
                    "Scan not stopped",
                    &format!(
                        "Stop called in wrong stage ({}). The original only accepts a stop in stages 0 and 4.",
                        stage
                    ),
                    Severity::Warning,
                    true,
                );
            }
        }
        ui.add_space(12.0);
        theme::card(ui, &p, |ui| {
            ui.label(RichText::new("Stages run one after another").size(12.5).color(p.text));
            ui.label(
                RichText::new(
                    "The overall percentage is the finished stages plus the part of the current stage, divided across all stages.",
                )
                .size(11.0)
                .color(p.muted),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "The original's Smart Scan pipeline has {} scanners.",
                    SMART_SCAN_SCANNERS.len()
                ))
                .size(11.0)
                .color(p.muted),
            )
            .on_hover_text(SMART_SCAN_SCANNERS.join(", "));
        });
    }

    fn scan_results(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let Some(scan) = self.scan.as_ref() else { return };
        let kind = scan.kind;
        let issues = scan.unresolved();
        let threats = scan.threats();
        let duration = scan.elapsed;
        let files = scan.files_scanned;
        let total = scan.findings.len();
        let rows: Vec<(u32, Severity, String, String, bool, String)> = scan
            .findings
            .iter()
            .map(|f| {
                (
                    f.id,
                    f.severity,
                    f.title.clone(),
                    f.detail.clone(),
                    f.resolved,
                    kind.stages().get(f.stage).copied().unwrap_or("").to_string(),
                )
            })
            .collect();

        let mut resolve: Option<u32> = None;
        let mut resolve_all = false;
        let mut quarantine = false;
        let mut rescan = false;
        let mut done = false;

        theme::card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
                let (color, soft) = if issues == 0 { (p.green, p.green_soft) } else { (p.amber, p.amber_soft) };
                ui.painter().circle_filled(rect.center(), 23.0, soft);
                theme::icon(
                    ui,
                    rect.shrink(12.0),
                    if issues == 0 { Icon::Check } else { Icon::Alert },
                    color,
                );
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(if issues == 0 {
                            "No issues found"
                        } else {
                            "Scan complete - issues found"
                        })
                        .size(19.0)
                        .strong()
                        .color(p.text),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} · checked {} files in {} · {} issue(s), {} threat(s)",
                            kind.title(),
                            format_count(files),
                            format_duration(duration),
                            issues,
                            threats
                        ))
                        .size(11.5)
                        .color(p.muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::ghost_button(ui, &p, "Done").clicked() {
                        done = true;
                    }
                    if theme::ghost_button(ui, &p, "Scan again").clicked() {
                        rescan = true;
                    }
                });
            });
            if issues > 0 {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if theme::primary_button(ui, &p, "Resolve all", Some(Icon::Check)).clicked() {
                        resolve_all = true;
                    }
                    if threats > 0 && theme::ghost_button(ui, &p, "Quarantine threats").clicked() {
                        quarantine = true;
                    }
                });
            }
        });

        ui.add_space(12.0);
        theme::section(ui, &p, &format!("Findings ({total})"));
        for (id, severity, title, detail, resolved, stage_name) in &rows {
            let (fg, bg) = severity_colors(&p, *severity);
            let frame = egui::Frame::new()
                .fill(p.card)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(13));
            frame.show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 15.0, bg);
                    theme::icon(
                        ui,
                        rect.shrink(9.0),
                        match severity {
                            Severity::Info => Icon::Check,
                            Severity::Warning => Icon::Alert,
                            Severity::Threat => Icon::Virus,
                        },
                        fg,
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).size(13.0).strong().color(p.text));
                        ui.label(RichText::new(detail).size(10.5).color(p.muted));
                        if !stage_name.is_empty() {
                            ui.label(RichText::new(stage_name).size(9.5).color(p.faint));
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if *resolved {
                            theme::pill(ui, &p, "Resolved", p.green, p.green_soft);
                        } else if theme::ghost_button(ui, &p, "Resolve").clicked() {
                            resolve = Some(*id);
                        }
                        theme::pill(
                            ui,
                            &p,
                            match severity {
                                Severity::Threat => "Threat",
                                Severity::Warning => "Issue",
                                Severity::Info => "Note",
                            },
                            fg,
                            bg,
                        );
                    });
                });
            });
            ui.add_space(5.0);
        }

        if let Some(id) = resolve {
            self.resolve(id);
        }
        if resolve_all {
            self.resolve_all();
        }
        if quarantine {
            self.quarantine_threats();
        }
        if rescan {
            self.start_scan(kind);
        }
        if done {
            self.scan = None;
        }
    }

    // ------------------------------------------------------------------ Protection

    pub fn page_protection(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let mut toggled: Option<(usize, bool)> = None;
        let mut firewall_toggle = false;

        theme::card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 20.0, p.green_soft);
                theme::icon(ui, rect.shrink(11.0), Icon::Shield, p.green);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Real-time protection").size(17.0).strong().color(p.text));
                    ui.label(
                        RichText::new(format!(
                            "{} of {} shields are watching over this PC",
                            self.active_shields(),
                            self.total_shields()
                        ))
                        .size(11.5)
                        .color(p.muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut all_on = self.shields.iter().all(|s| s.enabled) && self.firewall_enabled;
                    if theme::toggle(ui, &p, &mut all_on).changed() {
                        for s in &mut self.shields {
                            s.enabled = all_on;
                        }
                        firewall_toggle = all_on;
                    }
                    ui.label(RichText::new("All shields").size(11.0).color(p.muted));
                });
            });
        });
        if firewall_toggle {
            self.firewall_enabled = firewall_toggle;
            self.notify(
                "Shields changed",
                if firewall_toggle { "All shields were turned on." } else { "All shields were turned off." },
                if firewall_toggle { Severity::Info } else { Severity::Warning },
                true,
            );
        }

        for group in [ShieldGroup::Core, ShieldGroup::Network, ShieldGroup::Privacy] {
            ui.add_space(14.0);
            theme::section(ui, &p, group.title());
            theme::card(ui, &p, |ui| {
                let mut first = true;
                for i in 0..self.shields.len() {
                    if self.shields[i].group != group {
                        continue;
                    }
                    if !first {
                        theme::divider(ui, &p);
                    }
                    first = false;
                    ui.add_space(3.0);
                    let row = ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                        ui.painter().circle_filled(
                            rect.center(),
                            16.0,
                            if self.shields[i].enabled { p.green_soft } else { p.track },
                        );
                        theme::icon(
                            ui,
                            rect.shrink(9.0),
                            self.shields[i].icon,
                            if self.shields[i].enabled { p.green } else { p.muted },
                        );
                        ui.vertical(|ui| {
                            ui.label(RichText::new(self.shields[i].name).size(13.0).color(p.text));
                            ui.label(RichText::new(self.shields[i].desc).size(10.5).color(p.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let mut on = self.shields[i].enabled;
                            if theme::toggle(ui, &p, &mut on).changed() {
                                toggled = Some((i, on));
                            }
                            theme::pill(
                                ui,
                                &p,
                                if self.shields[i].enabled { "Active" } else { "Off" },
                                if self.shields[i].enabled { p.green } else { p.amber },
                                if self.shields[i].enabled { p.green_soft } else { p.amber_soft },
                            );
                        });
                    });
                    row.response.on_hover_text(self.shields[i].settings_key);
                    ui.add_space(3.0);
                }
                if group == ShieldGroup::Network {
                    theme::divider(ui, &p);
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                        ui.painter().circle_filled(
                            rect.center(),
                            16.0,
                            if self.firewall_enabled { p.green_soft } else { p.track },
                        );
                        theme::icon(
                            ui,
                            rect.shrink(9.0),
                            Icon::Firewall,
                            if self.firewall_enabled { p.green } else { p.muted },
                        );
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Firewall").size(13.0).color(p.text));
                            ui.label(
                                RichText::new("Controls which apps may talk to the internet")
                                    .size(10.5)
                                    .color(p.muted),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let mut on = self.firewall_enabled;
                            if theme::toggle(ui, &p, &mut on).changed() {
                                firewall_toggle = on;
                            }
                            theme::pill(
                                ui,
                                &p,
                                if self.firewall_enabled { "Active" } else { "Off" },
                                if self.firewall_enabled { p.green } else { p.amber },
                                if self.firewall_enabled { p.green_soft } else { p.amber_soft },
                            );
                        });
                    });
                    ui.add_space(3.0);
                }
            });
        }

        if firewall_toggle {
            self.firewall_enabled = firewall_toggle;
            self.notify(
                "Firewall",
                if firewall_toggle { "Smart Firewall is now on." } else { "Smart Firewall is now off." },
                if firewall_toggle { Severity::Info } else { Severity::Warning },
                true,
            );
        }
        if let Some((i, on)) = toggled {
            self.shields[i].enabled = on;
            let name = self.shields[i].name;
            self.notify(
                name,
                if on { "The shield is active again." } else { "The shield was turned off. Your PC is less protected." },
                if on { Severity::Info } else { Severity::Warning },
                true,
            );
        }
    }

    // ------------------------------------------------------------------ Firewall

    pub fn page_firewall(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let mut toggled: Option<bool> = None;
        let mut profile: Option<usize> = None;
        let mut rule_changed: Option<(usize, bool)> = None;
        let mut ask_changed: Option<bool> = None;
        let mut internet_lock_changed: Option<bool> = None;

        theme::card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                ui.painter().circle_filled(
                    rect.center(),
                    22.0,
                    if self.firewall_enabled { p.green_soft } else { p.amber_soft },
                );
                theme::icon(
                    ui,
                    rect.shrink(12.0),
                    Icon::Firewall,
                    if self.firewall_enabled { p.green } else { p.amber },
                );
                ui.vertical(|ui| {
                    ui.label(RichText::new("Smart Firewall").size(18.0).strong().color(p.text));
                    ui.label(
                        RichText::new(if self.firewall_enabled {
                            "On - watching incoming and outgoing connections"
                        } else {
                            "Off - your PC is open to the network"
                        })
                        .size(11.5)
                        .color(p.muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut on = self.firewall_enabled;
                    if theme::toggle(ui, &p, &mut on).changed() {
                        toggled = Some(on);
                    }
                    theme::pill(
                        ui,
                        &p,
                        if self.firewall_enabled { "On" } else { "Off" },
                        if self.firewall_enabled { p.green } else { p.amber },
                        if self.firewall_enabled { p.green_soft } else { p.amber_soft },
                    );
                });
            });
            ui.add_space(12.0);
            theme::divider(ui, &p);
            ui.add_space(10.0);
            ui.label(RichText::new("Network profile").size(12.0).color(p.text));
            ui.label(
                RichText::new(
                    "Choose how strict the firewall is on the network you are connected to.",
                )
                .size(10.5)
                .color(p.muted),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (i, label) in ["Public", "Private", "Domain"].iter().enumerate() {
                    let selected = self.firewall_profile == i;
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(96.0, 30.0), Sense::click());
                    if resp.clicked() {
                        profile = Some(i);
                    }
                    let bg = if selected {
                        p.green.gamma_multiply(0.18)
                    } else if resp.hovered() {
                        p.card_hover
                    } else {
                        p.track
                    };
                    ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
                    if selected {
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::same(8),
                            Stroke::new(1.0, p.green),
                            StrokeKind::Inside,
                        );
                    }
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        *label,
                        FontId::proportional(12.0),
                        if selected { p.green } else { p.muted },
                    );
                }
            });
            ui.add_space(8.0);
            let mut ask = self.firewall_ask;
            if theme::toggle_row(
                ui,
                &p,
                "Ask me about new apps",
                "When an app connects for the first time, ask before allowing it",
                &mut ask,
            ) {
                ask_changed = Some(ask);
            }
            ui.add_space(8.0);
            let mut lock = self.firewall_internet_lock;
            if theme::toggle_row(
                ui,
                &p,
                "Internet lock",
                "Block all traffic until you unlock it (avcfg://Firewall/Firewall/InternetLock)",
                &mut lock,
            ) {
                internet_lock_changed = Some(lock);
            }
        });

        ui.add_space(14.0);
        theme::section(ui, &p, "Application rules");
        theme::card(ui, &p, |ui| {
            for i in 0..self.firewall_rules.len() {
                if i > 0 {
                    theme::divider(ui, &p);
                }
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 14.0, p.track);
                    theme::icon(ui, rect.shrink(9.0), Icon::App, p.muted);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(self.firewall_rules[i].app).size(12.5).color(p.text));
                        ui.label(
                            RichText::new(format!("{} traffic", self.firewall_rules[i].direction))
                                .size(10.5)
                                .color(p.muted),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut allowed = self.firewall_rules[i].allowed;
                        if theme::toggle(ui, &p, &mut allowed).changed() {
                            rule_changed = Some((i, allowed));
                        }
                        theme::pill(
                            ui,
                            &p,
                            if self.firewall_rules[i].allowed { "Allowed" } else { "Blocked" },
                            if self.firewall_rules[i].allowed { p.green } else { p.red },
                            if self.firewall_rules[i].allowed { p.green_soft } else { p.red_soft },
                        );
                    });
                });
                ui.add_space(3.0);
            }
        });

        ui.add_space(14.0);
        ui.columns(3, |cols| {
            for (ui, (label, value)) in cols.iter_mut().zip([
                ("Blocked today", "14 connections"),
                ("Allowed apps", "5 apps"),
                ("Network", "Home network"),
            ]) {
                let frame = egui::Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(13));
                frame.show(ui, |ui| {
                    ui.label(RichText::new(label).size(10.5).color(p.faint));
                    ui.label(RichText::new(value).size(14.0).strong().color(p.text));
                });
            }
        });

        if let Some(on) = toggled {
            self.firewall_enabled = on;
            self.notify(
                "Firewall",
                if on { "Smart Firewall is on." } else { "Smart Firewall was turned off." },
                if on { Severity::Info } else { Severity::Warning },
                true,
            );
        }
        if let Some(i) = profile {
            self.firewall_profile = i;
            let name = ["Public", "Private", "Domain"][i];
            self.notify("Network profile", &format!("Firewall profile set to {name}."), Severity::Info, true);
        }
        if let Some((i, allowed)) = rule_changed {
            self.firewall_rules[i].allowed = allowed;
            let app = self.firewall_rules[i].app;
            self.notify(
                "Firewall rule",
                &format!("{app} is now {}.", if allowed { "allowed" } else { "blocked" }),
                Severity::Info,
                true,
            );
        }
        if let Some(ask) = ask_changed {
            self.firewall_ask = ask;
        }
        if let Some(lock) = internet_lock_changed {
            self.firewall_internet_lock = lock;
            self.notify(
                "Internet lock",
                if lock {
                    "All network traffic is blocked until you unlock it."
                } else {
                    "Network traffic is allowed again."
                },
                Severity::Info,
                true,
            );
        }
    }

    // ------------------------------------------------------------------ Privacy

    pub fn page_privacy(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let mut vpn_click = false;
        let mut location: Option<usize> = None;
        let mut sensitive_click = false;
        let mut webcam: Option<bool> = None;
        let mut review_passwords = false;

        theme::card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                ui.painter().circle_filled(
                    rect.center(),
                    22.0,
                    if self.vpn_connected { p.green_soft } else { p.blue_soft },
                );
                theme::icon(
                    ui,
                    rect.shrink(12.0),
                    Icon::Globe,
                    if self.vpn_connected { p.green } else { p.blue },
                );
                ui.vertical(|ui| {
                    ui.label(RichText::new("SecureLine VPN").size(17.0).strong().color(p.text));
                    ui.label(
                        RichText::new(if self.vpn_connected {
                            format!("Connected - {}", VPN_LOCATIONS[self.vpn_location])
                        } else {
                            "Hide your location and encrypt your traffic".to_string()
                        })
                        .size(11.5)
                        .color(p.muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::primary_button(
                        ui,
                        &p,
                        if self.vpn_progress.is_some() {
                            "Connecting..."
                        } else if self.vpn_connected {
                            "Disconnect"
                        } else {
                            "Connect"
                        },
                        Some(Icon::Wifi),
                    )
                    .clicked()
                    {
                        vpn_click = true;
                    }
                });
            });
            if let Some(progress) = self.vpn_progress {
                ui.add_space(8.0);
                theme::progress(ui, &p, progress, p.blue, 6.0);
            }
            ui.add_space(10.0);
            theme::divider(ui, &p);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Location").size(11.5).color(p.muted));
                egui::ComboBox::from_id_salt("vpn_location")
                    .selected_text(VPN_LOCATIONS[self.vpn_location])
                    .width(230.0)
                    .show_ui(ui, |ui| {
                        for (i, loc) in VPN_LOCATIONS.iter().enumerate() {
                            if ui
                                .selectable_label(self.vpn_location == i, *loc)
                                .clicked()
                            {
                                location = Some(i);
                            }
                        }
                    });
            });
        });

        ui.add_space(14.0);
        ui.columns(2, |cols| {
            // Webcam
            let p2 = p;
            theme::card(&mut cols[0], &p2, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 17.0, p2.green_soft);
                    theme::icon(ui, rect.shrink(9.0), Icon::Camera, p2.green);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Webcam Shield").size(13.5).strong().color(p2.text));
                        ui.label(
                            RichText::new(if self.webcam_enabled {
                                "Apps must ask before using the camera"
                            } else {
                                "Any app can use the camera"
                            })
                            .size(10.5)
                            .color(p2.muted),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut on = self.webcam_enabled;
                        if theme::toggle(ui, &p2, &mut on).changed() {
                            webcam = Some(on);
                        }
                    });
                });
                ui.add_space(8.0);
                theme::divider(ui, &p2);
                ui.add_space(6.0);
                for (app, when) in [("Microsoft Teams", "2 h ago"), ("Camera app", "Yesterday")] {
                    ui.horizontal(|ui| {
                        theme::icon(
                            ui,
                            Rect::from_center_size(
                                Pos2::new(ui.cursor().left() + 8.0, ui.cursor().center().y),
                                Vec2::splat(13.0),
                            ),
                            Icon::App,
                            p2.faint,
                        );
                        ui.add_space(18.0);
                        ui.label(RichText::new(app).size(11.5).color(p2.text));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(when).size(10.5).color(p2.faint));
                        });
                    });
                }
            });

            // Sensitive data
            theme::card(&mut cols[1], &p2, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 17.0, p2.blue_soft);
                    theme::icon(ui, rect.shrink(9.0), Icon::Folder, p2.blue);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Sensitive Data Shield").size(13.5).strong().color(p2.text));
                        ui.label(
                            RichText::new("Finds and protects personal documents")
                                .size(10.5)
                                .color(p2.muted),
                        );
                    });
                });
                ui.add_space(8.0);
                theme::divider(ui, &p2);
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for label in ["Passwords", "Bank details", "ID documents", "Photos"] {
                        theme::pill(ui, &p2, label, p2.muted, p2.track);
                    }
                });
                ui.add_space(6.0);
                if let Some(progress) = self.sensitive_progress {
                    theme::progress(ui, &p2, progress, p2.blue, 6.0);
                } else if theme::ghost_button(ui, &p2, "Scan for sensitive files").clicked() {
                    sensitive_click = true;
                }
            });
        });

        ui.add_space(14.0);
        ui.columns(2, |cols| {
            // Passwords
            theme::card(&mut cols[0], &p, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 17.0, p.amber_soft);
                    theme::icon(ui, rect.shrink(9.0), Icon::Key, p.amber);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Password Protection").size(13.5).strong().color(p.text));
                        ui.label(
                            RichText::new(format!(
                                "{} saved password(s) look weak or reused",
                                self.weak_passwords
                            ))
                            .size(10.5)
                            .color(p.muted),
                        );
                    });
                });
                ui.add_space(8.0);
                if theme::ghost_button(ui, &p, "Review passwords").clicked() {
                    review_passwords = true;
                }
            });
            // AntiTrack
            theme::card(&mut cols[1], &p, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 17.0, p.green_soft);
                    theme::icon(ui, rect.shrink(9.0), Icon::Eye, p.green);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("AntiTrack").size(13.5).strong().color(p.text));
                        ui.label(
                            RichText::new("1,284 trackers blocked this week")
                                .size(10.5)
                                .color(p.muted),
                        );
                    });
                });
                ui.add_space(8.0);
                theme::progress(ui, &p, 0.78, p.green, 6.0);
                ui.add_space(4.0);
                ui.label(RichText::new("78% of tracking attempts stopped").size(10.0).color(p.faint));
            });
        });

        if vpn_click && self.vpn_progress.is_none() {
            self.vpn_progress = Some(0.0);
        }
        if let Some(i) = location {
            self.vpn_location = i;
            self.notify("VPN location", &format!("Location set to {}.", VPN_LOCATIONS[i]), Severity::Info, true);
        }
        if sensitive_click {
            self.sensitive_progress = Some(0.0);
        }
        if let Some(on) = webcam {
            self.webcam_enabled = on;
            self.notify(
                "Webcam Shield",
                if on { "The camera is guarded again." } else { "The camera is now open to every app." },
                if on { Severity::Info } else { Severity::Warning },
                true,
            );
        }
        if review_passwords {
            let n = self.weak_passwords;
            self.weak_passwords = 0;
            self.notify(
                "Passwords",
                &format!("{n} weak password(s) were marked for change. Nothing was sent anywhere."),
                Severity::Info,
                true,
            );
        }
    }

    // ------------------------------------------------------------------ Performance

    pub fn page_performance(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let total_mb: u64 = self.junk.iter().map(|j| j.size_mb).sum();
        let selected_mb: u64 = self.junk.iter().filter(|j| j.selected).map(|j| j.size_mb).sum();
        let mut clean = false;
        let mut update_all = false;
        let mut update_drivers = false;

        theme::card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 21.0, p.green_soft);
                theme::icon(ui, rect.shrink(11.0), Icon::Broom, p.green);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Junk Cleanup").size(17.0).strong().color(p.text));
                    ui.label(
                        RichText::new(format!(
                            "{:.1} GB of junk found - {:.1} GB selected",
                            total_mb as f32 / 1024.0,
                            selected_mb as f32 / 1024.0
                        ))
                        .size(11.5)
                        .color(p.muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.cleaning.is_none()
                        && theme::primary_button(ui, &p, "Clean now", Some(Icon::Broom)).clicked()
                    {
                        clean = true;
                    }
                });
            });
            if let Some(progress) = self.cleaning {
                ui.add_space(8.0);
                theme::progress(ui, &p, progress, p.green, 6.0);
            }
            ui.add_space(10.0);
            theme::divider(ui, &p);
            ui.add_space(6.0);
            let mut rows: Vec<(String, u64, bool)> = self
                .junk
                .iter()
                .map(|j| (j.name.to_string(), j.size_mb, j.selected))
                .collect();
            for (i, (name, size, selected)) in rows.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    if ui.checkbox(selected, "").changed() {
                        self.junk[i].selected = *selected;
                    }
                    ui.label(RichText::new(name.as_str()).size(12.0).color(p.text));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:.0} MB", *size))
                                .size(11.0)
                                .color(if *size == 0 { p.faint } else { p.muted }),
                        );
                    });
                });
            }
        });
        if clean {
            self.cleaning = Some(0.0);
        }

        ui.add_space(14.0);
        theme::section(ui, &p, "Startup apps");
        theme::card(ui, &p, |ui| {
            ui.label(
                RichText::new(
                    "Programs that open when you sign in. Turning one off is reversible.",
                )
                .size(11.0)
                .color(p.muted),
            );
            if self.startup.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Nothing starts with this PC.")
                        .size(11.5)
                        .color(p.faint),
                );
            }
            let mut changes: Vec<(usize, bool)> = Vec::new();
            for (i, entry) in self.startup.iter().enumerate() {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&entry.name)
                                .size(12.5)
                                .strong()
                                .color(if entry.enabled { p.text } else { p.muted }),
                        )
                        .on_hover_text(&entry.location);
                        let mut command = entry.command.replace('\n', " ").replace('\r', " ");
                        if command.chars().count() > 90 {
                            command = command.chars().take(87).collect::<String>() + "...";
                        }
                        ui.label(RichText::new(command).size(10.0).color(p.faint));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut on = entry.enabled;
                        if ui.add(egui::Checkbox::without_text(&mut on)).changed() {
                            changes.push((i, on));
                        }
                    });
                });
                if i + 1 < self.startup.len() {
                    theme::divider(ui, &p);
                }
            }
            for (i, on) in changes {
                let is_self = self.startup[i].name == crate::startup::SELF_NAME;
                let result = self.startup[i].set_enabled(on);
                match result {
                    Ok(()) => {
                        if is_self {
                            self.settings.launch_at_startup = on;
                        }
                        self.refresh_startup();
                    }
                    Err(error) => self.notify(
                        "Could not change the startup item",
                        &error,
                        Severity::Warning,
                        true,
                    ),
                }
            }
        });

        ui.add_space(14.0);
        ui.columns(2, |cols| {
            theme::card(&mut cols[0], &p, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 16.0, p.blue_soft);
                    theme::icon(ui, rect.shrink(9.0), Icon::App, p.blue);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Software Updater").size(14.0).strong().color(p.text));
                        ui.label(
                            RichText::new(format!(
                                "{} app(s) have a newer version",
                                self.software.iter().filter(|s| !s.updated).count()
                            ))
                            .size(10.5)
                            .color(p.muted),
                        );
                    });
                });
                ui.add_space(6.0);
                for item in &self.software {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(item.name).size(11.5).color(p.text));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if item.updated {
                                theme::pill(ui, &p, "Updated", p.green, p.green_soft);
                            } else {
                                ui.label(
                                    RichText::new(format!("{} → {}", item.current, item.latest))
                                        .size(10.5)
                                        .color(p.muted),
                                );
                            }
                        });
                    });
                }
                ui.add_space(6.0);
                if theme::ghost_button(ui, &p, "Update all apps").clicked() {
                    update_all = true;
                }
            });
            theme::card(&mut cols[1], &p, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 16.0, p.amber_soft);
                    theme::icon(ui, rect.shrink(9.0), Icon::Driver, p.amber);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Driver Updater").size(14.0).strong().color(p.text));
                        ui.label(
                            RichText::new(format!(
                                "{} driver(s) can be updated",
                                self.drivers.iter().filter(|d| !d.updated).count()
                            ))
                            .size(10.5)
                            .color(p.muted),
                        );
                    });
                });
                ui.add_space(6.0);
                for item in &self.drivers {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(item.name).size(11.5).color(p.text));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if item.updated {
                                theme::pill(ui, &p, "Updated", p.green, p.green_soft);
                            } else {
                                ui.label(
                                    RichText::new(format!("{} → {}", item.current, item.latest))
                                        .size(10.5)
                                        .color(p.muted),
                                );
                            }
                        });
                    });
                }
                ui.add_space(6.0);
                if theme::ghost_button(ui, &p, "Update all drivers").clicked() {
                    update_drivers = true;
                }
            });
        });

        if update_all {
            for s in &mut self.software {
                s.updated = true;
            }
            self.notify("Software Updater", "All applications are up to date.", Severity::Info, true);
        }
        if update_drivers {
            for d in &mut self.drivers {
                d.updated = true;
            }
            self.notify("Driver Updater", "All drivers are up to date.", Severity::Info, true);
        }
    }

    // ------------------------------------------------------------------ Quarantine

    pub fn page_quarantine(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let mut restore: Option<u32> = None;
        let mut delete: Option<u32> = None;
        let mut delete_all = false;

        if self.quarantine.is_empty() {
            theme::card(ui, &p, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(26.0);
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 26.0, p.track);
                    theme::icon(ui, rect.shrink(13.0), Icon::Box, p.muted);
                    ui.add_space(10.0);
                    ui.label(RichText::new("Quarantine is empty").size(16.0).strong().color(p.text));
                    ui.label(
                        RichText::new("Suspicious files that SparkPC finds are kept here, harmless until you decide what to do with them.")
                            .size(11.5)
                            .color(p.muted),
                    );
                    ui.add_space(20.0);
                });
            });
            return;
        }

        let rows: Vec<(u32, String, String, String, String)> = self
            .quarantine
            .iter()
            .map(|q| (q.id, q.threat.clone(), q.file.clone(), q.path.clone(), q.date.clone()))
            .collect();

        theme::card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} file(s) in quarantine", rows.len()))
                        .size(14.0)
                        .strong()
                        .color(p.text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::danger_button(ui, &p, "Delete all").clicked() {
                        delete_all = true;
                    }
                });
            });
            ui.add_space(6.0);
            for (i, (id, threat, file, path, date)) in rows.iter().enumerate() {
                if i > 0 {
                    theme::divider(ui, &p);
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 15.0, p.red_soft);
                    theme::icon(ui, rect.shrink(9.0), Icon::Virus, p.red);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(file).size(12.5).strong().color(p.text));
                        ui.label(RichText::new(threat).size(10.5).color(p.red));
                        ui.label(RichText::new(path).monospace().size(9.5).color(p.faint));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::danger_button(ui, &p, "Delete").clicked() {
                            delete = Some(*id);
                        }
                        if theme::ghost_button(ui, &p, "Restore").clicked() {
                            restore = Some(*id);
                        }
                        ui.label(RichText::new(date.as_str()).size(10.0).color(p.faint));
                    });
                });
                ui.add_space(4.0);
            }
        });

        ui.add_space(8.0);
        ui.label(
            RichText::new(format!(
                "Original Virus Chest handlers: {} (FUN_140255d30 @ 0x140255d30)",
                VIRUS_CHEST_API.join(", ")
            ))
            .size(9.5)
            .color(p.faint),
        );

        if let Some(id) = restore {
            self.restore_quarantine(id);
        }
        if let Some(id) = delete {
            self.delete_quarantine(id);
        }
        if delete_all {
            let n = self.quarantine.len();
            self.quarantine.clear();
            self.notify("Quarantine emptied", &format!("{n} file(s) deleted permanently."), Severity::Info, true);
        }
    }

    // ------------------------------------------------------------------ Notifications

    pub fn page_notifications(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let now = self.session_time;
        let items: Vec<(String, String, Severity, String)> = self
            .notifications
            .iter()
            .map(|n| {
                (
                    n.title.clone(),
                    n.body.clone(),
                    n.severity,
                    relative_time(now, n.time),
                )
            })
            .collect();
        let mut clear = false;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{} notification(s)", items.len()))
                    .size(12.0)
                    .color(p.muted),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::ghost_button(ui, &p, "Clear all").clicked() {
                    clear = true;
                }
            });
        });
        ui.add_space(6.0);
        theme::card(ui, &p, |ui| {
            if items.is_empty() {
                theme::muted(ui, &p, "No notifications yet.");
            }
            for (i, (title, body, severity, when)) in items.iter().enumerate() {
                if i > 0 {
                    theme::divider(ui, &p);
                }
                let (fg, bg) = severity_colors(&p, *severity);
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 15.0, bg);
                    theme::icon(
                        ui,
                        rect.shrink(9.0),
                        match severity {
                            Severity::Info => Icon::Check,
                            Severity::Warning => Icon::Alert,
                            Severity::Threat => Icon::Virus,
                        },
                        fg,
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).size(12.5).color(p.text));
                        ui.label(RichText::new(body).size(11.0).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(when).size(10.0).color(p.faint));
                    });
                });
                ui.add_space(3.0);
            }
        });
        if clear {
            self.notifications.clear();
        } else {
            for n in &mut self.notifications {
                n.read = true;
            }
        }
    }

    // ------------------------------------------------------------------ Settings

    pub fn page_settings(&mut self, ui: &mut Ui) {
        let p = self.palette;
        let mut theme_changed = false;
        let mut check_now = false;
        let mut check_app = false;
        let mut start_download = false;
        let mut autostart_changed = false;

        theme::section(ui, &p, "General");
        theme::card(ui, &p, |ui| {
            theme::toggle_row(ui, &p, "Notifications", "Show a small message when something happens", &mut self.settings.notifications);
            theme::divider(ui, &p);
            theme::toggle_row(ui, &p, "Sounds", "Play a sound for important alerts", &mut self.settings.sounds);
            theme::divider(ui, &p);
            theme::toggle_row(ui, &p, "Do Not Disturb", "Hide all messages while it is on", &mut self.settings.do_not_disturb);
            theme::divider(ui, &p);
            if theme::toggle_row(ui, &p, "Start with Windows", "Open SparkPC when this PC starts", &mut self.settings.launch_at_startup) {
                autostart_changed = true;
            }
            theme::divider(ui, &p);
            theme::toggle_row(
                ui,
                &p,
                "Smart Scan reminder",
                "Nudge me when a Smart Scan has not run for 30 days",
                &mut self.settings.scan_reminder,
            );
        });

        ui.add_space(14.0);
        theme::section(ui, &p, "Appearance");
        theme::card(ui, &p, |ui| {
            if theme::toggle_row(ui, &p, "Light theme", "Switch between the dark and light look", &mut self.settings.light_theme) {
                theme_changed = true;
            }
        });
        if theme_changed {
            self.palette = if self.settings.light_theme {
                Palette::light()
            } else {
                Palette::dark()
            };
            theme::setup_style(ui.ctx(), &self.palette, self.settings.light_theme);
        }
        if autostart_changed {
            self.apply_autostart();
        }

        ui.add_space(14.0);
        theme::section(ui, &p, "Updates");
        theme::card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Virus definitions").size(13.0).color(p.text));
                    ui.label(
                        RichText::new(format!(
                            "{} · {} signature(s) · updated {}",
                            self.defs_version,
                            crate::engine::signature_count(),
                            self.defs_updated
                        ))
                        .size(11.0)
                        .color(p.muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.defs_check.is_some() {
                        ui.label(RichText::new("Checking…").size(11.0).color(p.blue));
                    } else if theme::ghost_button(ui, &p, "Check now").clicked() {
                        check_now = true;
                    }
                    theme::pill(
                        ui,
                        &p,
                        if self.defs_up_to_date { "Up to date" } else { "Outdated" },
                        if self.defs_up_to_date { p.green } else { p.amber },
                        if self.defs_up_to_date { p.green_soft } else { p.amber_soft },
                    );
                });
            });
            if let Some(progress) = self.defs_check {
                ui.add_space(8.0);
                theme::progress(ui, &p, progress, p.green, 5.0);
            }
            if let Some(error) = &self.defs_error {
                ui.add_space(6.0);
                ui.label(RichText::new(error).size(10.5).color(p.amber));
            }
            ui.add_space(6.0);
            theme::divider(ui, &p);
            theme::toggle_row(ui, &p, "Update automatically", "Keep definitions current without asking", &mut self.settings.auto_update);
            ui.add_space(6.0);
            theme::divider(ui, &p);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Application").size(13.0).color(p.text));
                    ui.label(
                        RichText::new(format!(
                            "SparkPC Antivirus {}",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .size(11.0)
                        .color(p.muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.app_update.is_some() {
                        ui.label(RichText::new("Checking…").size(11.0).color(p.blue));
                    } else if theme::ghost_button(ui, &p, "Check now").clicked() {
                        check_app = true;
                    }
                    if let Some(tag) = &self.app_latest {
                        if crate::update::is_newer(tag, env!("CARGO_PKG_VERSION")) {
                            if self.app_download.is_some() {
                                ui.label(RichText::new("Downloading…").size(11.0).color(p.blue));
                            } else if theme::ghost_button(ui, &p, "Get the update").clicked() {
                                start_download = true;
                            }
                            theme::pill(ui, &p, &format!("v{tag} available"), p.amber, p.amber_soft);
                        } else {
                            theme::pill(ui, &p, "Up to date", p.green, p.green_soft);
                        }
                    }
                });
            });
            if let Some(progress) = &self.app_download_progress {
                ui.add_space(8.0);
                theme::progress(
                    ui,
                    &p,
                    progress.load(std::sync::atomic::Ordering::Relaxed) as f32 / 100.0,
                    p.green,
                    5.0,
                );
            }
        });
        if check_now {
            self.check_definitions();
        }
        if check_app {
            self.check_app_update();
        }
        if start_download {
            self.start_app_download();
        }

        ui.add_space(14.0);
        theme::section(ui, &p, "Studied from the original");
        theme::card(ui, &p, |ui| {
            ui.label(
                RichText::new(format!("Scan areas: {}", SCAN_AREAS.len()))
                    .size(12.5)
                    .color(p.text),
            );
            ui.horizontal_wrapped(|ui| {
                for (name, id) in SCAN_AREAS {
                    ui.label(RichText::new(name).size(10.0).monospace().color(p.muted))
                        .on_hover_text(format!(
                            "localized label id 0x{id:x} (FUN_1400d2820 @ 0x1400d2820)"
                        ));
                }
            });
            ui.add_space(6.0);
            theme::divider(ui, &p);
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Settings snapshot: {} entries, {} distinct keys",
                    SETTINGS_SNAPSHOT_ENTRIES,
                    SETTINGS_SNAPSHOT_KEYS.len()
                ))
                .size(12.0)
                .color(p.text),
            );
            ui.collapsing("Show the keys", |ui| {
                for key in SETTINGS_SNAPSHOT_KEYS {
                    ui.label(RichText::new(key).size(9.5).monospace().color(p.muted));
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Smart Scan scanners: {} · Stop accepted in stages 0 and 4",
                    SMART_SCAN_SCANNERS.len()
                ))
                .size(11.0)
                .color(p.muted),
            );
            ui.label(
                RichText::new(format!(
                    "First scheduled scan waits at least {} s ({} ticks/s, {} ticks/h)",
                    FIRST_SCAN_DELAY_FLOOR_SECS, TICKS_PER_SECOND, TICKS_PER_HOUR
                ))
                .size(11.0)
                .color(p.muted),
            );
            // Worked example of the exact tick math in FUN_14037c390.
            let now_secs = 1_700_000_000i64;
            let now_ticks = now_secs * TICKS_PER_SECOND as i64;
            let first_wait =
                (first_scan_ticks(now_secs, 600, 0) - now_ticks) / TICKS_PER_SECOND as i64;
            let last_run = now_ticks - 40 * 60 * TICKS_PER_SECOND as i64;
            let repeat_wait =
                (next_scan_ticks(now_ticks, last_run, 1, 0) - now_ticks) / TICKS_PER_SECOND as i64;
            ui.label(
                RichText::new(format!(
                    "Preview: first run after 10 min uptime waits {} s · repeat next run in {} min (last run 40 min ago, 1 h interval)",
                    first_wait,
                    repeat_wait / 60
                ))
                .size(11.0)
                .color(p.muted),
            );
            ui.label(
                RichText::new(format!(
                    "Shield families with ignore keys: {}",
                    SHIELD_FAMILIES.len()
                ))
                .size(11.0)
                .color(p.muted),
            )
            .on_hover_text(SHIELD_FAMILIES.join(", "));
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "Shield-off reasons handled: {} (FUN_1402ab230)",
                    SHIELD_FIX_REASONS.len()
                ))
                .size(11.0)
                .color(p.muted),
            )
            .on_hover_text(
                SHIELD_FIX_REASONS
                    .iter()
                    .map(|(reason, fix)| format!("{reason} -> {fix}"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            ui.collapsing("Show the reasons and their repairs", |ui| {
                for (reason, fix) in SHIELD_FIX_REASONS {
                    ui.label(
                        RichText::new(format!("{reason} -> {fix}"))
                            .size(9.5)
                            .monospace()
                            .color(p.muted),
                    );
                }
                ui.label(
                    RichText::new(format!("self-defense key: {SELF_DEFENSE_KEY}"))
                        .size(9.5)
                        .monospace()
                        .color(p.muted),
                );
            });
        });

        ui.add_space(14.0);
        theme::section(ui, &p, "About");
        theme::card(ui, &p, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                theme::brand_mark(ui, rect, &p);
                ui.vertical(|ui| {
                    ui.label(RichText::new("SparkPC - Antivirus").size(14.0).strong().color(p.text));
                    ui.label(
                        RichText::new(format!(
                            "Version {} · Rust + egui",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .size(11.0)
                        .color(p.muted),
                    );
                });
            });
            ui.add_space(8.0);
            theme::divider(ui, &p);
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "A desktop antivirus utility rebuilt as a native Rust application. Layout and feature set were recreated from a study of AVG Internet Security; this app is not affiliated with AVG or Gen Digital.",
                )
                .size(11.0)
                .color(p.muted),
            );
        });
    }
}

// ---------------------------------------------------------------------- shared rows

fn glance_row(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, value: &str, color: Color32) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 26.0), Sense::hover());
        theme::icon(ui, Rect::from_center_size(rect.center(), Vec2::splat(14.0)), icon, p.faint);
        ui.vertical(|ui| {
            ui.label(RichText::new(label).size(10.5).color(p.muted));
            ui.label(RichText::new(value).size(11.5).color(color));
        });
    });
    ui.add_space(3.0);
}

fn stat_chip(ui: &mut Ui, p: &Palette, label: &str, value: &str, icon: Icon) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(128.0, 44.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(9), p.track.gamma_multiply(0.55));
    let irect = Rect::from_center_size(Pos2::new(rect.left() + 20.0, rect.center().y), Vec2::splat(15.0));
    theme::icon(ui, irect, icon, p.green);
    ui.painter().text(
        Pos2::new(rect.left() + 36.0, rect.center().y - 7.0),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(9.5),
        p.faint,
    );
    ui.painter().text(
        Pos2::new(rect.left() + 36.0, rect.center().y + 7.0),
        Align2::LEFT_CENTER,
        value,
        FontId::proportional(12.0),
        p.text,
    );
}

fn format_count(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

/// Tall promo tile that sits next to the protection areas, like the store card
/// in the reference home screen.
fn store_tile(ui: &mut Ui, p: &Palette) -> egui::Response {
    let width = ui.available_width();
    let height = 142.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let fill = if resp.hovered() { p.card_hover.gamma_multiply(1.08) } else { p.card_hover };
    ui.painter().rect_filled(rect, CornerRadius::same(12), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    let circle = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + 44.0),
        Vec2::splat(60.0),
    );
    ui.painter().circle_filled(circle.center(), 30.0, p.green_soft);
    theme::icon(ui, circle.shrink(17.0), Icon::Sparkle, p.green);
    ui.painter().text(
        Pos2::new(rect.center().x, rect.top() + 84.0),
        Align2::CENTER_CENTER,
        "WHAT'S NEW",
        FontId::proportional(9.0),
        p.faint,
    );
    ui.painter().text(
        Pos2::new(rect.center().x, rect.top() + 99.0),
        Align2::CENTER_CENTER,
        "Store",
        FontId::proportional(17.0),
        p.text,
    );
    let galley = ui.painter().layout_no_wrap(
        "SHOP NOW".to_owned(),
        FontId::proportional(10.0),
        Color32::from_rgb(6, 24, 15),
    );
    let size = galley.size() + Vec2::new(22.0, 8.0);
    let pill = Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 124.0), size);
    ui.painter().rect_filled(pill, CornerRadius::same(8), p.green);
    ui.painter()
        .galley(pill.center() - galley.size() / 2.0, galley, Color32::from_rgb(6, 24, 15));
    resp
}
