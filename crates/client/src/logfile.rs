//! On-disk log: the last messages stay readable after a native crash (graphics
//! driver) that leaves no panic message.

use std::fs::File;
use std::io::Write;
use std::sync::Mutex;

use bevy::log::BoxedLayer;
use bevy::log::tracing::field::{Field, Visit};
use bevy::log::tracing::{Event, Level, Subscriber};
use bevy::log::tracing_subscriber::layer::{Context, Layer};
use bevy::prelude::*;

use crate::storage::data_dir;

const MAX_LINES: usize = 4000;
static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

struct FileLayer {
    file: Mutex<(File, usize)>,
}

struct MsgVisitor(String);

impl Visit for MsgVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        } else if !field.name().starts_with("log.") {
            self.0.push_str(&format!(" {}={value:?}", field.name()));
        }
    }
}

impl<S: Subscriber> Layer<S> for FileLayer {
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        let meta = event.metadata();
        if *meta.level() > Level::INFO {
            return;
        }
        let mut v = MsgVisitor(String::new());
        event.record(&mut v);
        let Ok(mut f) = self.file.lock() else { return };
        if f.1 >= MAX_LINES {
            return;
        }
        f.1 += 1;
        let t = START.get_or_init(std::time::Instant::now).elapsed().as_secs_f32();
        let _ = writeln!(f.0, "{t:8.2} {} {}: {}", meta.level(), meta.target(), v.0);
        let _ = f.0.flush();
    }
}

/// For `LogPlugin::custom_layer`.
pub fn layer(_app: &mut App) -> Option<BoxedLayer> {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let file = File::create(dir.join("log.txt")).ok()?;
    Some(Box::new(FileLayer { file: Mutex::new((file, 0)) }))
}

/// Call before `layer`: keeps the previous session's log as `log-prev.txt`.
pub fn rotate() {
    let dir = data_dir();
    let _ = std::fs::rename(dir.join("log.txt"), dir.join("log-prev.txt"));
}

/// Last notable lines of the previous log (warnings, errors, last line).
pub fn previous_tail(n: usize) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(data_dir().join("log-prev.txt")) else {
        return vec![];
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<String> = lines
        .iter()
        .filter(|l| l.contains(" WARN ") || l.contains(" ERROR "))
        .filter(|l| !l.contains("XSETTINGS") && !l.contains("software rendering"))
        .map(|l| l.to_string())
        .collect();
    if let Some(last) = lines.last() {
        out.push(format!("… {last}"));
    }
    let start = out.len().saturating_sub(n);
    out.drain(..start);
    out.into_iter().map(|l| l.chars().take(160).collect()).collect()
}
