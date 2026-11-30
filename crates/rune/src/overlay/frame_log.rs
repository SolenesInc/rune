//! `RUNE_OVERLAY_FRAME_LOG=FILE`: one JSON line per frame an overlay presents, with its name,
//! when the frame ended since the first logged one and how long `draw_frame` took, in ms.
//! Overlays have no `on_frame_encoded`, so this is how an app reads their frame times.

use std::{io::Write, sync::{Mutex, OnceLock}};

use crate::time::Instant;

pub(in crate::overlay) fn drew(name: &str, started: Instant) {
    static LOG: OnceLock<Option<Mutex<(std::fs::File, Instant)>>> = OnceLock::new();
    let log = LOG.get_or_init(|| {
        let path = std::env::var_os("RUNE_OVERLAY_FRAME_LOG")?;
        let file = std::fs::File::create(&path).unwrap_or_else(|e| panic!("RUNE_OVERLAY_FRAME_LOG {}: {e}", path.to_string_lossy()));
        Some(Mutex::new((file, crate::time::now())))
    });
    let Some(log) = log else { return };
    let (file, first) = &mut *log.lock().unwrap();
    let now = crate::time::now();
    let _ = writeln!(file, "{}", serde_json::json!({
        "name": name,
        "t_ms": now.duration_since(*first).as_secs_f64() * 1000.0,
        "ms": now.duration_since(started).as_secs_f64() * 1000.0,
    }));
}
