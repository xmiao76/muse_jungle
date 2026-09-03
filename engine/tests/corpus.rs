//! Byte-exact golden-corpus regeneration in Rust.
//!
//! Reproduces `tests/golden/corpus.txt` (written by `tools/golden.py`) byte
//! for byte: same walk (CPython-compatible MT19937 stream + `choice`
//! semantics), same move sets in the same sorted order, same JSON encoding.
//! Any divergence — rules, ordering, RNG, serialization — fails loudly.
//!
//! Run with CORPUS_PATH set (tools/build_rust.sh does this).

use jungle_engine::movegen::{gen_moves, winner, Board, Piece, Side, State, COLS, ROWS};

// ---- CPython-compatible MT19937 (verified against random.Random) ----

struct Mt {
    mt: [u32; 624],
    idx: usize,
}

impl Mt {
    fn seeded(key: &[u32]) -> Mt {
        let mut m = Mt { mt: [0; 624], idx: 624 };
        m.mt[0] = 19650218;
        for i in 1..624 {
            m.mt[i] = 1812433253u32
                .wrapping_mul(m.mt[i - 1] ^ (m.mt[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        let (mut i, mut j) = (1usize, 0usize);
        let mut k = 624.max(key.len());
        while k > 0 {
            m.mt[i] = (m.mt[i]
                ^ ((m.mt[i - 1] ^ (m.mt[i - 1] >> 30)).wrapping_mul(1664525)))
            .wrapping_add(key[j])
            .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= 624 {
                m.mt[0] = m.mt[623];
                i = 1;
            }
            if j >= key.len() {
                j = 0;
            }
            k -= 1;
        }
        k = 623;
        while k > 0 {
            m.mt[i] = (m.mt[i]
                ^ ((m.mt[i - 1] ^ (m.mt[i - 1] >> 30)).wrapping_mul(1566083941)))
            .wrapping_sub(i as u32);
            i += 1;
            if i >= 624 {
                m.mt[0] = m.mt[623];
                i = 1;
            }
            k -= 1;
        }
        m.mt[0] = 0x80000000;
        m
    }

    fn gen_u32(&mut self) -> u32 {
        if self.idx >= 624 {
            for i in 0..624 {
                let y = (self.mt[i] & 0x80000000) | (self.mt[(i + 1) % 624] & 0x7fffffff);
                self.mt[i] = self.mt[(i + 397) % 624] ^ (y >> 1);
                if y % 2 != 0 {
                    self.mt[i] ^= 0x9908b0df;
                }
            }
            self.idx = 0;
        }
        let mut y = self.mt[self.idx];
        self.idx += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c5680;
        y ^= (y << 15) & 0xefc60000;
        y ^= y >> 18;
        y
    }

    /// CPython `getrandbits(k)`: big-endian word accumulate, truncate to k.
    fn getrandbits(&mut self, k: u32) -> u64 {
        let words = ((k - 1) / 32 + 1) as usize;
        let mut r: u64 = 0;
        for _ in 0..words {
            r = (r << 32) | self.gen_u32() as u64;
        }
        r >> (words as u32 * 32 - k)
    }

    /// CPython `_randbelow(n)`: k = bit_length(n), rejection-sample words.
    /// Note `choice` draws even for a 1-element list — replicate exactly.
    fn randbelow(&mut self, n: usize) -> usize {
        let k = if n <= 1 {
            1
        } else {
            (usize::BITS - (n as u64).leading_zeros()) as u32
        };
        loop {
            let r = self.getrandbits(k) as usize;
            if r < n {
                return r;
            }
        }
    }
}

// ---- record encoding (must match tools/golden.py exactly) ----

const SEED: u32 = 20260902;
const COUNT: usize = 10000;
const HEADER: &str =
    "# jungle golden corpus v1 | seed=20260902 | count=10000 | rules=docs/RULES.md";

fn letter(pt: Piece) -> char {
    match pt {
        Piece::Rat => 'R',
        Piece::Cat => 'C',
        Piece::Dog => 'D',
        Piece::Wolf => 'W',
        Piece::Leopard => 'L',
        Piece::Tiger => 'T',
        Piece::Lion => 'N',
        Piece::Elephant => 'E',
    }
}

fn encode_board(board: &Board) -> String {
    let mut out = String::with_capacity(63);
    for r in 0..ROWS {
        for c in 0..COLS {
            match board.get(r, c) {
                None => out.push('.'),
                Some((s, p)) => {
                    let ch = letter(p);
                    out.push(if s == Side::Top {
                        ch
                    } else {
                        ch.to_ascii_lowercase()
                    });
                }
            }
        }
    }
    out
}

fn is_terminal(state: &State) -> bool {
    winner(&state.board).is_some() || gen_moves(state).is_empty()
}

fn record(state: &State) -> String {
    let term = is_terminal(state);
    let w = winner(&state.board);
    let winner_name = match w {
        Some(s) => format!(
            "\"{}\"",
            match s {
                Side::Top => "TOP",
                Side::Bottom => "BOTTOM",
            }
        ),
        None if term => format!(
            "\"{}\"",
            match state.side.opposite() {
                Side::Top => "TOP",
                Side::Bottom => "BOTTOM",
            }
        ),
        None => "null".to_string(),
    };
    let mut moves: Vec<String> = gen_moves(state).iter().map(|m| m.encode()).collect();
    moves.sort();
    let moves_json = format!("\"{}\"", moves.join("\",\""))
        .replace("\"\"", "");
    let moves_json = if moves.is_empty() {
        "[]".to_string()
    } else {
        format!("[{moves_json}]")
    };
    let side = match state.side {
        Side::Top => "TOP",
        Side::Bottom => "BOTTOM",
    };
    format!(
        "{{\"board\":\"{}\",\"moves\":{},\"side\":\"{}\",\"terminal\":{},\"winner\":{}}}",
        encode_board(&state.board),
        moves_json,
        side,
        term as u8,
        winner_name
    )
}

fn walk(seed: u32, count: usize) -> String {
    use jungle_engine::movegen::{apply, State as S};
    let mut rng = Mt::seeded(&[seed]);
    let mut state = S::new();
    let mut out = String::with_capacity(count * 600);
    out.push_str(HEADER);
    out.push('\n');
    for _ in 0..count {
        out.push_str(&record(&state));
        out.push('\n');
        if is_terminal(&state) {
            state = S::new();
        } else {
            let moves = gen_moves(&state);
            let i = rng.randbelow(moves.len());
            apply(&mut state, moves[i]);
        }
    }
    out
}

#[test]
fn mt_stream_matches_cpython() {
    // Ground truth: random.Random(20260902).getrandbits(32) x3.
    let mut rng = Mt::seeded(&[SEED]);
    assert_eq!(
        (rng.gen_u32(), rng.gen_u32(), rng.gen_u32()),
        (3508120656, 1186231117, 2618212270)
    );
    // _randbelow(24) x5 from a fresh stream.
    let mut rng = Mt::seeded(&[SEED]);
    let draws: Vec<usize> = (0..5).map(|_| rng.randbelow(24)).collect();
    assert_eq!(draws, vec![8, 19, 23, 11, 0]);
}

#[test]
fn corpus_regenerates_byte_for_byte() {
    let path =
        std::env::var("CORPUS_PATH").expect("set CORPUS_PATH to tests/golden/corpus.txt");
    let committed = std::fs::read(&path).expect("read corpus");
    assert_eq!(committed, walk(SEED, COUNT).as_bytes());
}


