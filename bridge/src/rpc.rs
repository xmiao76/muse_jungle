//! String-protocol RPC for the browser worker (and any other string-bound
//! consumer). Pure [`dispatch`] (unit-tested natively) plus thin C wrappers
//! for the wasm module. Shapes mirror the desktop transport exactly, so
//! `ui/js/main.js` consumes both unchanged.
//!
//! Never panics on input: malformed requests yield `{ok:false}` responses.
//! (On wasm a panic would trap the worker.)

use crate::{board_string, MoveDto, Session, Status};
use jungle_engine::search::Difficulty;
use std::sync::Mutex;

pub const BACKEND: &str = "web-worker";

// ---------------- tiny JSON value model ----------------

#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Num(i64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn get(&self, key: &str) -> Option<&J> {
        match self {
            J::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            J::Str(s) => Some(s),
            _ => None,
        }
    }
    fn as_i64(&self) -> Option<i64> {
        match self {
            J::Num(n) => Some(*n),
            _ => None,
        }
    }
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r')
}

impl<'a> Parser<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && is_ws(self.b[self.i]) {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn value(&mut self) -> Option<J> {
        self.ws();
        match self.peek()? {
            b'n' => self.lit("null", J::Null),
            b't' => self.lit("true", J::Bool(true)),
            b'f' => self.lit("false", J::Bool(false)),
            b'"' => Some(J::Str(self.string()?)),
            b'[' => self.array(),
            b'{' => self.object(),
            c if c == b'-' || c.is_ascii_digit() => self.number(),
            _ => None,
        }
    }
    fn lit(&mut self, s: &str, v: J) -> Option<J> {
        if self.b[self.i..].starts_with(s.as_bytes()) {
            self.i += s.len();
            Some(v)
        } else {
            None
        }
    }
    fn string(&mut self) -> Option<String> {
        if !self.eat(b'"') {
            return None;
        }
        let mut out = String::new();
        loop {
            let c = *self.b.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return Some(out),
                b'\\' => {
                    let e = *self.b.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'u' => {
                            if self.i + 4 > self.b.len() {
                                return None;
                            }
                            let hex = std::str::from_utf8(&self.b[self.i..self.i + 4]).ok()?;
                            let cp = u32::from_str_radix(hex, 16).ok()?;
                            self.i += 4;
                            out.push(char::from_u32(cp)?);
                        }
                        _ => return None,
                    }
                }
                _ => {
                    if c < 0x20 {
                        return None;
                    }
                    out.push(c as char);
                }
            }
        }
    }
    fn number(&mut self) -> Option<J> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        let mut digits = 0;
        while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
            self.i += 1;
            digits += 1;
        }
        if digits == 0 {
            return None;
        }
        // Fractions/exponents are out of contract; reject them.
        if matches!(self.peek(), Some(b'.') | Some(b'e') | Some(b'E')) {
            return None;
        }
        std::str::from_utf8(&self.b[start..self.i])
            .ok()?
            .parse::<i64>()
            .ok()
            .map(J::Num)
    }
    fn array(&mut self) -> Option<J> {
        self.i += 1; // [
        let mut items = Vec::new();
        self.ws();
        if self.eat(b']') {
            return Some(J::Arr(items));
        }
        loop {
            items.push(self.value()?);
            self.ws();
            if self.eat(b']') {
                return Some(J::Arr(items));
            }
            if !self.eat(b',') {
                return None;
            }
        }
    }
    fn object(&mut self) -> Option<J> {
        self.i += 1; // {
        let mut pairs = Vec::new();
        self.ws();
        if self.eat(b'}') {
            return Some(J::Obj(pairs));
        }
        loop {
            self.ws();
            let k = self.string()?;
            self.ws();
            if !self.eat(b':') {
                return None;
            }
            pairs.push((k, self.value()?));
            self.ws();
            if self.eat(b'}') {
                return Some(J::Obj(pairs));
            }
            if !self.eat(b',') {
                return None;
            }
        }
    }
}

pub fn parse_json(s: &str) -> Option<J> {
    let mut p = Parser {
        b: s.as_bytes(),
        i: 0,
    };
    let v = p.value()?;
    p.ws();
    if p.i != p.b.len() {
        return None;
    }
    Some(v)
}

fn esc(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn render(v: &J) -> String {
    let mut out = String::new();
    write(v, &mut out);
    out
}

fn write(v: &J, out: &mut String) {
    match v {
        J::Null => out.push_str("null"),
        J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        J::Num(n) => out.push_str(&n.to_string()),
        J::Str(s) => esc(s, out),
        J::Arr(items) => {
            out.push('[');
            for (i, it) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(it, out);
            }
            out.push(']');
        }
        J::Obj(pairs) => {
            out.push('{');
            for (i, (k, val)) in pairs.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                esc(k, out);
                out.push(':');
                write(val, out);
            }
            out.push('}');
        }
    }
}

// ---------------- views (same shapes as the desktop transport) ----------------

fn side_str(s: jungle_engine::movegen::Side) -> J {
    J::Str(match s {
        jungle_engine::movegen::Side::Top => "TOP".to_string(),
        jungle_engine::movegen::Side::Bottom => "BOTTOM".to_string(),
    })
}

fn move_json(m: &MoveDto) -> J {
    J::Obj(vec![
        ("fr".to_string(), J::Num(m.fr as i64)),
        ("fc".to_string(), J::Num(m.fc as i64)),
        ("tr".to_string(), J::Num(m.tr as i64)),
        ("tc".to_string(), J::Num(m.tc as i64)),
        ("piece".to_string(), J::Str(m.piece.name().to_string())),
        ("side".to_string(), J::Str(match m.side {
            jungle_engine::movegen::Side::Top => "TOP".to_string(),
            jungle_engine::movegen::Side::Bottom => "BOTTOM".to_string(),
        })),
        ("capture".to_string(), J::Bool(m.capture)),
        ("jump".to_string(), J::Bool(m.jump)),
    ])
}

fn status_pairs(session: &Session, st: &Status) -> Vec<(String, J)> {
    vec![
        ("side".to_string(), side_str(st.side)),
        ("terminal".to_string(), J::Bool(st.terminal)),
        (
            "winner".to_string(),
            st.winner.map(side_str).unwrap_or(J::Null),
        ),
        ("draw".to_string(), J::Bool(st.draw)),
        ("resultReason".to_string(), J::Str(st.result_reason.to_string())),
        ("plies".to_string(), J::Num(st.plies as i64)),
        ("since_capture".to_string(), J::Num(st.since_capture as i64)),
        (
            "captured".to_string(),
            J::Arr(
                st.captured
                    .iter()
                    .map(|(s, p)| {
                        J::Arr(vec![
                            side_str(*s),
                            J::Str(p.name().to_string()),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("board".to_string(), J::Str(board_string(session))),
    ]
}

fn reply(session: &Session, ok: bool, reason: &str, mv: Option<MoveDto>) -> J {
    let st = session.status();
    let mut pairs = vec![
        ("ok".to_string(), J::Bool(ok)),
        ("reason".to_string(), J::Str(reason.to_string())),
        (
            "move".to_string(),
            mv.as_ref().map(move_json).unwrap_or(J::Null),
        ),
    ];
    pairs.extend(status_pairs(session, &st));
    J::Obj(pairs)
}

// ---------------- sessions ----------------

pub struct Sessions {
    inner: Vec<Session>,
}

impl Sessions {
    pub fn new() -> Sessions {
        Sessions { inner: Vec::new() }
    }

    fn get(&mut self, h: i64) -> Option<&mut Session> {
        if h < 0 {
            return None;
        }
        self.inner.get_mut(h as usize)
    }
}

impl Default for Sessions {
    fn default() -> Self {
        Sessions::new()
    }
}

fn parse_side(s: &str) -> Option<jungle_engine::movegen::Side> {
    match s {
        "TOP" => Some(jungle_engine::movegen::Side::Top),
        "BOTTOM" => Some(jungle_engine::movegen::Side::Bottom),
        _ => None,
    }
}

fn parse_diff(s: &str) -> Option<Difficulty> {
    match s {
        "easy" => Some(Difficulty::Easy),
        "medium" => Some(Difficulty::Medium),
        "hard" => Some(Difficulty::Hard),
        _ => None,
    }
}

fn bad(reason: &str) -> J {
    J::Obj(vec![
        ("ok".to_string(), J::Bool(false)),
        ("reason".to_string(), J::Str(reason.to_string())),
    ])
}

/// Pure request dispatcher. Request: {"h":n,"m":"method","p":{...}}.
/// Methods: info, setDifficulty{difficulty}, newGame{first},
/// legalMoves{}, movesFor{r,c}, humanMove{fr,fc,tr,tc},
/// aiMove{maxDepth?,timeMs?,deadlineEpochMs?}, undo{}, status{}, snapshot{}.
pub fn dispatch(sessions: &mut Sessions, req: &str) -> String {
    let v = match parse_json(req) {
        Some(v) => v,
        None => return render(&bad("bad-request")),
    };
    let method = v.get("m").and_then(|m| m.as_str()).unwrap_or("");
    let params = v.get("p").cloned().unwrap_or(J::Obj(vec![]));
    let h = v.get("h").and_then(|x| x.as_i64()).unwrap_or(0);

    if method == "info" {
        return render(&J::Obj(vec![
            // The same engine crate version the Arena component reports.
            ("engineVersion".to_string(), J::Str(jungle_engine::VERSION.to_string())),
            ("backend".to_string(), J::Str(BACKEND.to_string())),
        ]));
    }
    if method == "create" {
        sessions.inner.push(Session::new());
        let h = (sessions.inner.len() - 1) as i64;
        return render(&J::Obj(vec![("h".to_string(), J::Num(h))]));
    }
    let s = match sessions.get(h) {
        Some(s) => s,
        None => return render(&bad("bad-handle")),
    };
    let out = match method {
        "setDifficulty" => {
            let d = params.get("difficulty").and_then(|x| x.as_str()).unwrap_or("");
            match parse_diff(d) {
                Some(diff) => {
                    s.set_difficulty(diff);
                    J::Obj(vec![("ok".to_string(), J::Bool(true))])
                }
                None => bad("bad-difficulty"),
            }
        }
        "newGame" => {
            let first = params.get("first").and_then(|x| x.as_str()).unwrap_or("TOP");
            s.new_game(parse_side(first).unwrap_or(jungle_engine::movegen::Side::Top));
            let st = s.status();
            let mut pairs = vec![("ok".to_string(), J::Bool(true))];
            pairs.extend(status_pairs(s, &st));
            J::Obj(pairs)
        }
        "legalMoves" => J::Obj(vec![(
            "moves".to_string(),
            J::Arr(s.legal_moves().iter().map(move_json).collect()),
        )]),
        "movesFor" => {
            let r = params.get("r").and_then(|x| x.as_i64()).unwrap_or(-1);
            let c = params.get("c").and_then(|x| x.as_i64()).unwrap_or(-1);
            J::Obj(vec![(
                "moves".to_string(),
                J::Arr(
                    s.moves_for(r as i32, c as i32)
                        .iter()
                        .map(move_json)
                        .collect(),
                ),
            )])
        }
        "humanMove" => {
            let g = |k: &str| params.get(k).and_then(|x| x.as_i64()).unwrap_or(-99) as i32;
            match s.human_move(g("fr"), g("fc"), g("tr"), g("tc")) {
                Ok(a) => reply(s, true, "", Some(a.mv)),
                Err(e) => {
                    let reason = match e {
                        crate::Reject::EmptySquare => "empty",
                        crate::Reject::WrongSide => "wrong-side",
                        crate::Reject::IllegalMove => "illegal",
                        crate::Reject::GameOver => "game-over",
                    };
                    reply(s, false, reason, None)
                }
            }
        }
        "aiMove" => {
            let depth = params.get("maxDepth").and_then(|x| x.as_i64()).map(|d| d as u32);
            let ms = params.get("timeMs").and_then(|x| x.as_i64());
            // Absolute shell-request deadline (epoch ms). Explicit
            // maxDepth remains the deterministic test override and wins.
            let deadline = params
                .get("deadlineEpochMs")
                .and_then(|x| x.as_i64())
                .filter(|&d| d > 0)
                .map(|d| d as u64);
            let mv = match (depth, deadline) {
                (Some(d), _) => s.ai_move_capped(d, ms.unwrap_or(-1)),
                (None, Some(d)) => s.ai_move_before_deadline(d),
                (None, None) => s.ai_move(),
            };
            reply(s, true, "", mv)
        }
        "undo" => {
            let mv = s.undo();
            reply(s, true, "", mv)
        }
        "status" => {
            let st = s.status();
            J::Obj(status_pairs(s, &st))
        }
        "snapshot" => {
            let st = s.status();
            J::Obj(vec![
                ("board".to_string(), J::Str(board_string(s))),
                ("side".to_string(), side_str(st.side)),
            ])
        }
        _ => bad("bad-method"),
    };
    render(&out)
}

static SESSIONS: Mutex<Sessions> = Mutex::new(Sessions { inner: Vec::new() });

// ---------------- C ABI for the wasm module ----------------

/// Allocate exactly `len` bytes; JS copies the request in, then calls
/// jungle_rpc. Exact-size Layout tracking keeps free() correct.
#[no_mangle]
pub extern "C" fn jungle_alloc(len: usize) -> *mut u8 {
    use std::alloc::{alloc, Layout};
    if len == 0 || len > (1 << 30) {
        return std::ptr::null_mut();
    }
    // SAFETY: layout is valid (checked size, align 1); null on OOM is
    // reported back and handled as a bad request upstream.
    unsafe { alloc(Layout::from_size_align_unchecked(len, 1)) }
}

/// Release a buffer from jungle_alloc (responses must be freed by JS after
/// copying out). Sizes must match the allocation call.
#[no_mangle]
pub extern "C" fn jungle_free(ptr: *mut u8, len: usize) {
    use std::alloc::{dealloc, Layout};
    if ptr.is_null() || len == 0 || len > (1 << 30) {
        return;
    }
    // SAFETY: inverse of jungle_alloc with the same layout.
    unsafe { dealloc(ptr, Layout::from_size_align_unchecked(len, 1)) }
}

/// Call with a UTF-8 JSON request; returns packed (resp_ptr << 32 | resp_len).
/// The response buffer must be released with jungle_free. Never traps on
/// input: malformed requests yield error JSON (lock poisoning included).
#[no_mangle]
pub extern "C" fn jungle_rpc(req_ptr: *const u8, req_len: usize) -> u64 {
    let req = if req_ptr.is_null() {
        String::new()
    } else {
        // SAFETY: JS passes valid UTF-8 of req_len bytes by contract; invalid
        // bytes become an error response instead of a trap.
        let bytes = unsafe { std::slice::from_raw_parts(req_ptr, req_len) };
        match std::str::from_utf8(bytes) {
            Ok(s) => s.to_string(),
            Err(_) => String::new(),
        }
    };
    let resp = {
        let mut sessions = SESSIONS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        dispatch(&mut sessions, &req)
    };
    let mut bytes = resp.into_bytes();
    bytes.shrink_to_fit();
    let len = bytes.len() as u64;
    let ptr = bytes.as_mut_ptr() as u64;
    std::mem::forget(bytes);
    (ptr << 32) | len
}
