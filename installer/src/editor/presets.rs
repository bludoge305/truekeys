//! Presets: sequences of the same edits a person makes by hand, so they work on any file. A step
//! whose starting line isn't there is skipped with a note, never guessed.
//!
//! Ported from ClearW0lf's truekeys editor (GPL-3.0-or-later, used here under GPL-3.0). One change:
//! the motorbike lean moves the file's own lean lines to the new keys instead of writing `pad:`
//! targets itself (truekeys' rule: no new controller input).

use super::doc::Doc;
use super::keys::key_eq;
use super::model::{warnings, Model, WarnKind};
use super::ops::{move_native_words, remove_bind, set_bind, set_option, unbind};

pub struct Preset {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// Shown before it is applied.
    pub caution: Option<&'static str>,
}

pub static PRESETS: &[Preset] = &[
    Preset { id: "default", label: "上游默认", description: "truekeys 自带的按键绑定。", caution: None },
    Preset {
        id: "gta",
        label: "GTA V / FPS 风格",
        description: "L Alt 切换角色，鼠标 4 为压力表，鼠标中键标记，摩托车倾斜改为 L Shift / L Ctrl；飞机用 W S（俯仰）、A D（横滚）、Q E（偏航）、L Shift / L Ctrl（油门）、J（垂直飞行模式）和 K（电台菜单）操控。",
        caution: Some("根据文件自带说明构建，并已校验写入结果，但尚未在游戏中实测：请先试用再按需调整。"),
    },
];

/// What applying a preset did.
pub struct Applied {
    pub doc: Doc,
    /// The steps that were made.
    pub steps: Vec<String>,
    /// Skipped steps, notes and things the result still flags.
    pub notes: Vec<String>,
}

/// A step's outcome: the new document and its notes, or why it was skipped.
type Step = Result<(Doc, Vec<String>), Skip>;

enum Skip {
    /// The file doesn't have what the step starts from.
    Missing(String),
    /// The edit failed.
    Failed(String),
}

impl From<String> for Skip {
    fn from(e: String) -> Self {
        Skip::Failed(e)
    }
}

struct Runner {
    doc: Doc,
    steps: Vec<String>,
    notes: Vec<String>,
}

impl Runner {
    fn step(&mut self, label: &str, f: impl FnOnce(&Doc) -> Step) {
        match f(&self.doc) {
            Ok((d, notes)) => {
                self.doc = d;
                self.notes.extend(notes.into_iter().map(|n| format!("{label}: {n}")));
                self.steps.push(label.to_string());
            }
            Err(Skip::Missing(why) | Skip::Failed(why)) => self.notes.push(format!("{label}：已跳过（{why}）")),
        }
    }

    /// Moves [native] actions from one key to another.
    fn move_words(&mut self, label: &str, from: &str, to: &str, words: &[&str]) {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        self.step(label, |d| {
            let m = Model::build(d);
            if !m.native.iter().any(|n| key_eq(&n.key, from) && n.words.iter().any(|w| words.iter().any(|x| x.eq_ignore_ascii_case(w)))) {
                return Err(Skip::Missing(format!("此文件中 {from} 没有 {} 绑定行", words.join(" / "))));
            }
            let (d, notes, _) = move_native_words(d, from, to, &words)?;
            Ok((d, notes))
        });
    }
}

/// Whether a section exists, as a step's precondition.
fn need_section(d: &Doc, name: &str) -> Result<(), Skip> {
    if Model::build(d).section(name).is_some() { Ok(()) } else { Err(Skip::Missing(format!("没有 [{name}] 分区"))) }
}

/// What `key` does in `section` (or the first of its parents that binds it).
fn effective_words(d: &Doc, section: &str, key: &str) -> Option<Vec<String>> {
    let m = Model::build(d);
    m.chain_of(section).iter().find_map(|s| m.section(s)?.binds.iter().rev().find(|b| b.key == key).map(|b| b.words.clone()))
}

fn apply_gta(doc: &Doc) -> Applied {
    let mut r = Runner { doc: doc.clone(), steps: Vec::new(), notes: Vec::new() };
    r.step("压力表设为鼠标 4", |d| Ok(set_option(d, "options", "pressure_key", "Mouse4")?));
    r.move_words("切换角色设为 L Alt", "Q", "LAlt", &["SWITCH_CHARACTER"]);
    r.move_words("标记设为鼠标中键", "B", "Mouse3", &["PING"]);
    r.step("视角回望仅保留在 C 上（鼠标中键不再等同于 C）", |d| {
        let m = Model::build(d);
        let has = m.section("foot").is_some_and(|s| s.binds.iter().any(|b| b.key == "Mouse3" && b.words.join(" ").eq_ignore_ascii_case("key:C")));
        if !has {
            return Err(Skip::Missing("[foot] 中没有“Mouse3 = key:C”绑定行".into()));
        }
        Ok(remove_bind(d, "foot", "Mouse3")?)
    });
    r.step("摩托车前倾设为 L Shift、后倾设为 L Ctrl", |d| {
        need_section(d, "motorbike")?;
        let (Some(fwd), Some(back)) = (effective_words(d, "motorbike", "Num8"), effective_words(d, "motorbike", "Num5")) else {
            return Err(Skip::Missing("摩托车没有 Num8 / Num5 倾斜绑定行".into()));
        };
        if fwd.is_empty() || back.is_empty() {
            return Err(Skip::Missing("Num8 / Num5 在摩托车上没有倾斜功能".into()));
        }
        let (x, _) = set_bind(d, "motorbike", "LShift", &fwd.join(" "))?;
        let (x, _) = set_bind(&x, "motorbike", "LCtrl", &back.join(" "))?;
        // the numpad lean is replaced, only for the motorbike
        let (x, _) = unbind(&x, "motorbike", "Num8")?;
        let (x, _) = unbind(&x, "motorbike", "Num5")?;
        Ok((x, Vec::new()))
    });
    r.move_words("飞机油门增大设为 L Shift", "W", "LShift", &["VEH_FLY_THROTTLE_UP", "VEH_PLANE_THROTTLE_UP"]);
    r.move_words("飞机油门减小设为 L Ctrl", "S", "LCtrl", &["VEH_FLY_THROTTLE_DOWN", "VEH_PLANE_THROTTLE_DOWN"]);
    r.move_words("飞机偏航向左设为 Q", "A", "Q", &["VEH_FLY_YAW_LEFT", "VEH_PLANE_YAW_LEFT"]);
    r.move_words("飞机偏航向右设为 E", "D", "E", &["VEH_FLY_YAW_RIGHT", "VEH_PLANE_YAW_RIGHT"]);
    r.move_words("垂直飞行模式设为 J", "E", "J", &["VEH_FLY_VERTICAL_FLIGHT_MODE"]);
    for sec in ["heli", "plane"] {
        r.step(&format!("[{sec}] 俯仰设为 W / S"), |d| {
            need_section(d, sec)?;
            let (x, _) = set_bind(d, sec, "W", "@PITCH_DOWN")?;
            Ok(set_bind(&x, sec, "S", "@PITCH_UP")?)
        });
        r.step(&format!("[{sec}] 横滚设为 A / D"), |d| {
            need_section(d, sec)?;
            let (x, _) = set_bind(d, sec, "A", "@ROLL_LEFT")?;
            Ok(set_bind(&x, sec, "D", "@ROLL_RIGHT")?)
        });
        r.step(&format!("[{sec}] 移除小键盘俯仰与横滚"), |d| {
            let mut x = d.clone();
            for k in ["Num8", "Num5", "Num4", "Num6"] {
                x = unbind(&x, sec, k)?.0;
            }
            Ok((x, Vec::new()))
        });
        r.step(&format!("[{sec}] 电台菜单设为 K（此处 Q 用于偏航）"), |d| {
            need_section(d, sec)?;
            let (x, _) = set_bind(d, sec, "K", "toggle:key:F15 toggle:layer:radio")?;
            Ok(set_bind(&x, sec, "Q", "")?)
        });
    }
    // what the result still flags (the preset doesn't hide it; the person decides)
    for w in warnings(&Model::build(&r.doc)) {
        if w.kind == WarnKind::Conflict {
            r.notes.push(format!("注意：{}", w.text));
        }
    }
    Applied { doc: r.doc, steps: r.steps, notes: r.notes }
}

/// Applies preset `id` to `doc` (`default`: the shipped file, for the "Upstream default" preset).
pub fn apply(id: &str, doc: &Doc, default: &Doc) -> Result<Applied, String> {
    match id {
        "default" => Ok(Applied { doc: default.clone(), steps: vec!["已加载上游默认预设".into()], notes: Vec::new() }),
        "gta" => Ok(apply_gta(doc)),
        _ => Err(format!("没有预设 {id}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::ops::key_function;

    #[test]
    fn gta_preset_on_the_default() {
        let d = Doc::parse(crate::editor::default_ini());
        let a = apply("gta", &d, &d).unwrap();
        let skipped: Vec<&String> = a.notes.iter().filter(|n| n.contains("已跳过")).collect();
        assert!(skipped.is_empty(), "{skipped:?}");
        assert_eq!(a.steps.len(), 18, "{:?}", a.steps);
        let m = Model::build(&a.doc);
        assert_eq!(m.option("pressure_key"), Some("Mouse4"));
        assert_eq!(key_function(&a.doc, "foot", "Mouse3").as_deref(), Some("标记"));
        assert_eq!(key_function(&a.doc, "heli", "W").as_deref(), Some("飞机俯冲"));
        assert_eq!(key_function(&a.doc, "heli", "J").as_deref(), Some("垂直飞行模式"));
        assert_eq!(key_function(&a.doc, "motorbike", "LShift").as_deref(), Some("前倾（摇杆向上）"));
        // no syntax problems, and no new pad: lines beyond the file's own lean
        assert!(warnings(&m).iter().all(|w| w.kind != WarnKind::Syntax));
        let pads = |t: &str| t.matches("pad:").count();
        assert_eq!(pads(&a.doc.text()) - pads(crate::editor::default_ini()), 2);
        // the default preset is the default
        assert_eq!(apply("default", &a.doc, &d).unwrap().doc.text(), d.text());
    }
}
