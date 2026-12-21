//! The Install tab: pick the game folder, install, update or uninstall truekeys.

use std::path::PathBuf;
use std::sync::mpsc;

use eframe::egui::{self, RichText};

use super::{theme, Shared};
use crate::core::{self, Loader, Status};
use crate::pengvin;

/// A status in words, and whether it is good news.
pub fn describe(s: &Status) -> (String, bool) {
    let Some(game) = &s.game else {
        return ("此文件夹中没有受支持的游戏可执行文件。请选择包含游戏 .exe 的文件夹。".into(), false);
    };
    let game = core::file_name(game);
    let pengvin = match (s.pengvin(), s.vodka) {
        (true, true) => " 也已为 PengVIn 和 VODKA 配置。",
        (true, false) => " 也已为 PengVIn 配置。",
        (false, true) => " 也已为 VODKA 配置。",
        (false, false) => "",
    };
    match s.loader {
        Loader::Truekeys { current: true } => (format!("truekeys 已安装且为最新版本（{game}）。{pengvin}"), true),
        Loader::Truekeys { current: false } => (format!("已安装旧版 truekeys（{game}）。请更新到此版本。{pengvin}"), true),
        Loader::Original => (format!("找到受支持的游戏（{game}）。可以安装。"), true),
        Loader::Missing if s.original_kept => (format!("找到受支持的游戏（{game}）。可以安装。"), true),
        Loader::Missing => (format!("缺少游戏自带的 {}：请先恢复游戏文件。", core::LOADER), false),
        Loader::Unknown => (format!("此处的 {} 不是游戏自带的文件（可能是其他模组？）。请先放回游戏原文件。", core::LOADER), false),
    }
}

enum Job {
    Inspect,
    Install,
    Uninstall,
}

/// A finished job: the folder's status after it, and its log.
struct Done {
    status: Result<Status, String>,
    log: Vec<String>,
    error: Option<String>,
}

pub struct InstallTab {
    folder: String,
    /// Set up for PengVIn too, once the user has picked (shown on Linux). Until then: as the folder
    /// has it.
    pengvin: Option<bool>,
    /// The same for VODKA (shown everywhere).
    vodka: Option<bool>,
    status: Option<Result<Status, String>>,
    log: Vec<String>,
    busy: Option<mpsc::Receiver<Done>>,
    started: bool,
}

impl InstallTab {
    pub fn new() -> Self {
        InstallTab { folder: String::new(), pengvin: None, vodka: None, status: None, log: Vec::new(), busy: None, started: false }
    }

    fn run(&mut self, job: Job, ctx: &egui::Context) {
        let dir = PathBuf::from(self.folder.trim());
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let on_pengvin = self.pengvin;
        let on_vodka = self.vodka;
        std::thread::spawn(move || {
            let mut log = Vec::new();
            let config = pengvin::config();
            let config = config.as_deref();
            let error = match job {
                Job::Inspect => None,
                Job::Install => core::install(&dir, on_pengvin, on_vodka, config, &mut log).err(),
                Job::Uninstall => core::uninstall(&dir, config, &mut log).err(),
            };
            let status = core::inspect(&dir).map_err(|e| format!("无法读取 {}：{e}", dir.display()));
            let _ = tx.send(Done { status, log, error });
            ctx.request_repaint();
        });
        self.busy = Some(rx);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        let ctx = ui.ctx().clone();
        if !self.started {
            self.started = true;
            self.folder = shared.settings.game_folder.clone();
            if !self.folder.trim().is_empty() {
                self.run(Job::Inspect, &ctx);
            }
        }
        if let Some(rx) = &self.busy {
            if let Ok(done) = rx.try_recv() {
                self.busy = None;
                // A folder with the game in it becomes the app's game folder (the Bindings tab's too).
                if done.status.as_ref().is_ok_and(|s| s.game.is_some()) && shared.settings.game_folder != self.folder.trim() {
                    shared.settings.game_folder = self.folder.trim().to_string();
                    shared.save_settings();
                }
                self.status = Some(done.status);
                if !done.log.is_empty() || done.error.is_some() {
                    self.log = done.log;
                    if let Some(e) = done.error {
                        shared.toast(format!("已停止：{e}"), false);
                        self.log.push(format!("已停止：{e}"));
                    }
                }
            }
        }
        let busy = self.busy.is_some();

        super::page(ui, 720.0, |ui| {
            super::logo::show(ui, super::logo::Kind::Install);
            ui.label(RichText::new("安装 truekeys").size(22.0).strong());
            ui.label(theme::muted("原生键盘和鼠标操控。选择游戏文件夹（包含游戏 .exe 的文件夹），然后安装。像平常一样启动游戏即可。"));
            ui.add_space(12.0);

            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::title(ui, "游戏文件夹", None);
                ui.horizontal(|ui| {
                    let w = ui.available_width() - 100.0;
                    let edit = ui.add_enabled(!busy, egui::TextEdit::singleline(&mut self.folder).hint_text("包含游戏 .exe 的文件夹").desired_width(w).margin(egui::vec2(8.0, 6.0)));
                    if edit.lost_focus() && !self.folder.trim().is_empty() {
                        self.run(Job::Inspect, &ctx);
                    }
                    if ui.add_enabled(!busy, egui::Button::new("浏览…").min_size(egui::vec2(92.0, 30.0))).clicked() {
                        if let Some(p) = rfd::FileDialog::new().set_title("游戏文件夹").pick_folder() {
                            self.folder = p.display().to_string();
                            self.log.clear();
                            self.run(Job::Inspect, &ctx);
                        }
                    }
                });
                ui.add_space(6.0);
                let status = self.status.as_ref();
                if busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(theme::muted("正在处理…"));
                    });
                } else if let Some(s) = status {
                    match s {
                        Ok(s) => {
                            let (text, good) = describe(s);
                            status_line(ui, &text, if good { theme::GOOD } else { theme::WARN });
                            if !s.patched_copies.is_empty() {
                                status_line(ui, "此处有旧版 truekeys（打过补丁的游戏副本）；现在已不需要，卸载时会将其移除。", theme::WARN);
                            }
                        }
                        Err(e) => status_line(ui, e, theme::BAD),
                    }
                }
            });
            ui.add_space(12.0);

            let st = self.status.as_ref().and_then(|s| s.as_ref().ok());
            let can_install = st.is_some_and(|s| s.game.is_some() && describe(s).1);
            let installed = st.is_some_and(Status::anything);
            let label = match st {
                Some(s) if s.up_to_date() => "重新安装",
                Some(s) if s.installed() => "更新",
                _ => "安装",
            };

            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::title(ui, "你的宿主", Some("仅在选择适用时开启：其他宿主无需任何设置。"));
                #[cfg(not(windows))]
                {
                    let mut on = self.pengvin.unwrap_or(st.is_some_and(|s| s.pengvin()));
                    theme::row(ui, "我使用 PengVIn（Linux 原生）", Some("会额外添加一个文件，并在其 config.toml 中关闭 PengVIn 自带的键鼠模式。"), |ui| {
                        ui.add_enabled_ui(!busy, |ui| {
                            if theme::toggle(ui, &mut on).changed() {
                                self.pengvin = Some(on);
                            }
                        });
                    });
                    theme::divider(ui);
                }
                let mut on = self.vodka.unwrap_or(st.is_some_and(|s| s.vodka));
                theme::row(ui, "我使用 VODKA", Some("关闭 VODKA 自带的键鼠模式，确保只由 truekeys 的按键生效。"), |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        if theme::toggle(ui, &mut on).changed() {
                            self.vodka = Some(on);
                        }
                    });
                });
            });
            ui.add_space(16.0);

            ui.horizontal(|ui| {
                if ui.add_enabled(!busy && can_install, theme::primary(label).min_size(egui::vec2(140.0, 36.0))).clicked() {
                    self.run(Job::Install, &ctx);
                }
                if ui.add_enabled(!busy && installed, egui::Button::new("卸载").min_size(egui::vec2(110.0, 36.0))).clicked() {
                    self.run(Job::Uninstall, &ctx);
                }
            });

            if !self.log.is_empty() {
                ui.add_space(16.0);
                egui::CollapsingHeader::new(theme::muted("操作记录")).default_open(true).show(ui, |ui| {
                    egui::Frame::new().fill(theme::CAP_OFF).corner_radius(8).inner_margin(12).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        egui::ScrollArea::vertical().max_height(200.0).stick_to_bottom(true).show(ui, |ui| {
                            for line in &self.log {
                                ui.label(RichText::new(line).monospace().color(theme::MUTED));
                            }
                        });
                    });
                });
            }
        });
    }
}

/// A coloured dot and a line of text.
fn status_line(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    ui.horizontal_top(|ui| {
        let (r, p) = ui.allocate_painter(egui::vec2(10.0, 18.0), egui::Sense::hover());
        p.circle_filled(egui::pos2(r.rect.center().x, r.rect.top() + 9.0), 4.0, color);
        ui.add(egui::Label::new(RichText::new(text).color(theme::TEXT)).wrap());
    });
}
