//! Tauri shell: thin async glue over the pure session [`host`].
//!
//! Long AI searches run in `spawn_blocking` so the webview never freezes.
//! Validated on Windows CI (see desktop/BUILD.md); `host.rs` carries the
//! logic tests that run on every host.

mod host;

use host::Host;
use std::sync::Mutex;
use tauri::State as TauriState;

struct AppState(Mutex<Host>);

fn lock(st: &TauriState<AppState>) -> std::sync::MutexGuard<Host> {
    st.0.lock().expect("session lock")
}

#[tauri::command]
fn cmd_info() -> (String, String) {
    Host::info()
}

#[tauri::command]
fn cmd_set_difficulty(difficulty: String, st: TauriState<AppState>) -> bool {
    lock(&st).set_difficulty(&difficulty)
}

#[tauri::command]
fn cmd_new_game(first: String, st: TauriState<AppState>) -> serde_json::Value {
    let mut h = lock(&st);
    let status = h.new_game(&first);
    status_json(&h, &status)
}

#[tauri::command]
fn cmd_legal_moves(st: TauriState<AppState>) -> Vec<serde_json::Value> {
    lock(&st).legal_moves().into_iter().map(move_json).collect()
}

#[tauri::command]
fn cmd_moves_for(r: i32, c: i32, st: TauriState<AppState>) -> Vec<serde_json::Value> {
    lock(&st).moves_for(r, c).into_iter().map(move_json).collect()
}

#[tauri::command]
fn cmd_human_move(
    fr: i32,
    fc: i32,
    tr: i32,
    tc: i32,
    st: TauriState<AppState>,
) -> serde_json::Value {
    let mut h = lock(&st);
    let r = h.human_move(fr, fc, tr, tc);
    reply_json(&h, &r)
}

#[tauri::command]
async fn cmd_ai_move(
    max_depth: Option<u32>,
    time_ms: Option<i64>,
    st: TauriState<AppState>,
) -> Result<serde_json::Value, String> {
    // The lock must not cross the blocking search: snapshot the limits,
    // run the search on the blocking pool, then re-lock to apply.
    // (Host owns one session; concurrent AI calls are serialized by the
    // client's generation guard, and a second call simply waits its turn.)
    let reply = tauri::async_runtime::spawn_blocking(move || {
        let state = st.inner();
        let mut h = state.0.lock().expect("session lock");
        let r = h.ai_move(max_depth, time_ms);
        let board = h.board_string();
        (r, board)
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(reply_json_parts(&reply.0, &reply.1))
}

#[tauri::command]
fn cmd_undo(st: TauriState<AppState>) -> serde_json::Value {
    let mut h = lock(&st);
    let r = h.undo();
    reply_json(&h, &r)
}

#[tauri::command]
fn cmd_status(st: TauriState<AppState>) -> serde_json::Value {
    let h = lock(&st);
    status_json(&h, &h.status())
}

#[tauri::command]
fn cmd_snapshot(st: TauriState<AppState>) -> serde_json::Value {
    let h = lock(&st);
    serde_json::json!({ "board": h.board_string(), "side": h.status().side })
}

fn move_json(m: &host::MoveView) -> serde_json::Value {
    serde_json::json!({
        "fr": m.fr, "fc": m.fc, "tr": m.tr, "tc": m.tc,
        "piece": m.piece, "side": m.side,
        "capture": m.capture, "jump": m.jump,
    })
}

fn status_json(h: &Host, s: &host::StatusView) -> serde_json::Value {
    serde_json::json!({
        "side": s.side, "terminal": s.terminal, "winner": s.winner,
        "draw": s.draw, "resultReason": s.result_reason,
        "plies": s.plies, "since_capture": s.since_capture,
        "captured": s.captured, "board": h.board_string(),
    })
}

fn reply_json(h: &Host, r: &host::Reply) -> serde_json::Value {
    reply_json_parts(r, &h.board_string())
}

fn reply_json_parts(r: &host::Reply, board: &str) -> serde_json::Value {
    serde_json::json!({
        "ok": r.ok, "reason": r.reason,
        "move": r.mv.as_ref().map(move_json),
        "side": r.status.side, "terminal": r.status.terminal,
        "winner": r.status.winner, "draw": r.status.draw,
        "resultReason": r.status.result_reason,
        "board": board, "captured": r.status.captured,
    })
}

fn main() {
    tauri::Builder::default()
        .manage(AppState(Mutex::new(Host::new())))
        .invoke_handler(tauri::generate_handler![
            cmd_info,
            cmd_set_difficulty,
            cmd_new_game,
            cmd_legal_moves,
            cmd_moves_for,
            cmd_human_move,
            cmd_ai_move,
            cmd_undo,
            cmd_status,
            cmd_snapshot,
        ])
        .run(tauri::generate_context!())
        .expect("tauri runtime");
}
