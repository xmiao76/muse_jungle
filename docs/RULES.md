# Jungle (Dou Shou Qi) — Rule Interpretations

Source specification:
- Primary: https://en.wikipedia.org/wiki/Jungle_(board_game)
- Secondary (board/terrain/placement): https://veryspecial.us/free-downloads/AncientChess.com-DouShouQi.pdf

This document locks one consistent interpretation for every ambiguity/variant.
The engine, AI, and GUI all follow this file. If a rule here differs from a
variant you expected, the code is correct per this document.

## Board

- Size: **7 columns × 9 rows** (63 squares). Columns 0..6 left→right, Rows 0..8 top→bottom.
- Coordinates in code: `(r,c)` with `r` row 0..8, `c` column 0..6.
- Den: Black (top) at `(0,3)`, White (bottom) at `(8,3)`.
- Traps: around each den.
  - Black traps: `(0,2)`, `(0,4)`, `(1,3)`
  - White traps: `(8,2)`, `(8,4)`, `(7,3)`
- Rivers: two 2×3 blocks in the centre.
  - West river: cols 1–2, rows 3–5 → squares `(3,1),(3,2),(4,1),(4,2),(5,1),(5,2)`
  - East river: cols 4–5, rows 3–5 → squares `(3,4),(3,5),(4,4),(4,5),(5,4),(5,5)`
  - Land columns: 0 and 6 are always land; column 3 is the single land column between rivers.
  - Rivers are labeled "river" / 小河.

## Initial Placement (normative: `jungle/engine/board.py:INITIAL_POSITIONS`)

Placement is **rotationally symmetric (180°)**: `(r,c) → (8-r, 6-c)` maps every
TOP piece to its BOTTOM mirror. Rat faces Elephant on the same file
north-south, and the layout matches the typical inexpensive Jungle set shown on
Wikipedia. The table below is copied from the code; the code wins on any
discrepancy.

TOP (rows 0..2):
- Lion (7)      at (0,0)
- Tiger (6)     at (0,6)
- Dog (3)       at (1,1)
- Cat (2)       at (1,5)
- Rat (1)       at (2,0)   (faces BOTTOM Elephant at (6,0))
- Leopard (5)   at (2,2)
- Wolf (4)      at (2,4)
- Elephant (8)  at (2,6)   (faces BOTTOM Rat at (6,6))

BOTTOM (rows 6..8, mirror of TOP):
- Elephant (8)  at (6,0)
- Wolf (4)      at (6,2)
- Leopard (5)   at (6,4)
- Rat (1)       at (6,6)
- Cat (2)       at (7,1)
- Dog (3)       at (7,5)
- Tiger (6)     at (8,0)
- Lion (7)      at (8,6)

If your board's printed pictures differ left↔right, the game is still
isomorphic — this file merely documents which squares the code uses.

## Movement

- All pieces move 1 square orthogonally (N/S/E/W), not diagonally, unless jumping.
- A piece may never move into its **own den**. Moving into opponent's den wins immediately.
- **River:** Only **Rat** may enter river squares (from land). Rat moves in water like on land (orthogonal). Other pieces cannot enter river.
- **Traps:** Any piece may enter any trap. Occupying **opponent's trap** reduces rank to 0 (see Capture). Own trap has no effect.
- A player must move on their turn; no passing.

## River Jumps (prompt-clarified, authoritative)

Applies only to Lion and Tiger when jumping from a land square on one side of
the river to the land square on the other side.

- **Lion:** can jump **both**
  - Horizontally (north-south) **4 rows** across the river: from row 2 to row 6 (or reverse) at columns 1,2,4,5, jumping over rows 3,4,5 in the same column. Distance `abs(dr)=4, dc=0`.
  - Vertically (east-west) **3 cols** across the river: from col 0 to col 3, or col 3 to col 6 (or reverse) at rows 3,4,5, jumping over the two river squares in the same row. Distance `abs(dc)=3, dr=0`.
- **Tiger:** can jump **only vertically (east-west) 3 cols** as above. Tiger has **no** horizontal (north-south) 4-row jump. Horizontal tiger jump is not implemented by default; it may be added later only as a documented optional variant behind a flag, default off.
- **Rat block:** If **any** intervening river square on the jump path is occupied by a **rat of either colour**, the jump is illegal (blocked). For east-west jumps check the 2 river squares between; for north-south check the 3 river squares between.
- Jump may be a non-capturing move or a capture if the destination holds an opponent piece capturable per rank rules.

## Captures

- Attacker replaces defender on its square; defender removed.
- May capture if `rank_attacker >= rank_defender` on land/trap, with exceptions:
  - **Rat captures Elephant:** allowed **only** when Rat is on **land** (not water) and **untrapped** (`desktop-jungle-v2`), regardless of Elephant's location. If Rat is in water, or trapped while the Elephant is not, it cannot capture Elephant.
  - **Elephant cannot capture an untrapped Rat**. A trapped Rat (rank 0) can be captured by Elephant (see Trap note below).
  - **Rat in water is invulnerable:** only a **Rat in water** can capture a Rat in water; a Rat on land cannot capture a Rat in water, and no other piece can capture a Rat in water. This matches wiki: "A rat in the water is invulnerable to capture by any piece on land. (Therefore, a rat in the water can only be killed by another rat in the water.)"
  - **Swimming rat cannot capture ashore (fixed defect, knownIssue.txt):** a Rat in water can only capture the enemy swimming Rat; it cannot capture any piece on land and must come ashore first. Both engines previously allowed water→land rat captures via the rank fallback (`att_rank_eff >= def_rank`); fixed in `can_capture_full` on both sides with unit tests each way plus the water-vs-water positive control.
- **Trap rank (`desktop-jungle-v2`):** A piece occupying an **opponent's trap** has effective rank **0** — compared from its pre-move square both as defender (any attacker can capture it) and as attacker (a trapped attacker cannot capture an untrapped defender while leaving its trap; it may still capture a trapped defender or move to an empty square). When it leaves the trap its rank returns to normal. Being on own trap does not change rank.
- **Elephant vs trapped Rat:** In this implementation, a trapped Rat (rank 0 on opponent trap) **can** be captured by Elephant (since rank 0 < 8). This is the most common modern interpretation; the alternative (Elephant never captures Rat even if trapped) is not used. If tournament rules require the alternative, it is a one-line change in `rules.can_capture`.

## Winning

- **Den win:** Move any own piece into opponent's den → win immediately, even if that piece is moving out of a trap or via a jump.
- **Elimination win:** If opponent has no legal moves on their turn (all pieces blocked or captured), that player loses and the player who just moved wins. Equivalent to capturing all opponent pieces.
- **No-capture draw:** 100 plies (50 full moves) without any capture is a draw. It lives in the game layer (`since_capture` clock), not in move generation — perft and the golden corpus are unaffected by it.
- **Repetition draw (`desktop-jungle-v2`, replaces v1 which had none):** a position is all 63 squares plus the side to move. Every position of the game counts — the starting position and the position after each committed move, repeats need not be consecutive. As soon as a committed move produces a position for the **third time**, the game is drawn (`repetition`). It is checked after den/elimination/immobilization and before the no-capture limit. A capture can never repeat a position, because it leaves fewer pieces on the board.

## Variations NOT used

- Elephant may not kill Rat **is used** (above) — not a variant.
- Lion and Tiger equally strong: not relevant (single piece per rank).
- Leopard jump, universal traps, fox, dog-on-water, simplified checkers: not implemented.

## References

Board/terrain/placement figures are per the PDF and the Wikipedia board image
"Dou_shou_qi_board.png" (7×9, dens centre first row, traps around den, rivers
2×3 centre, land columns on edges and middle). Rank order and capture exceptions
per Wikipedia's "Animal ranking" and "A piece can capture…" sections.

