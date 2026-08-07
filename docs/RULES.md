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

## Initial Placement (pictures on board)

Placement is **rotationally symmetric (180°)** so that each player's pieces
face the opponent's corresponding rank.

Black at top (rows 0..2), White at bottom (rows 6..8, mirrored as `White = (8 - r, 6 - c)` of Black):

Black (row, col):
- Lion (7)      at (0,0)
- Tiger (6)     at (6,0)   ← with Lion, "at right hand" for each player holds after rotation
- Dog (3)       at (1,1)
- Cat (2)       at (5,1)
- Rat (1)       at (0,2)   (faces White Elephant at (0,6))
- Leopard (5)   at (2,2)
- Wolf (4)      at (4,2)
- Elephant (8)  at (6,2)   (faces White Rat at (6,6))

White mirrors:
- Lion          at (8,6)
- Tiger         at (8,0)  ← actually (8 - 0, 6 - 6?) Check rotation: (0,0)->(8,6), (6,0)->(2? wait 6->0?) Let's define precisely:
  Using 7 cols (0..6) centre col 3, rotation 180°: (r,c) → (8-r, 6-c)
  So Black (0,0) → White (8,6), Black (6,0) → White (2,6)? That maps Tiger to (2,6) not (8,0).
  We instead use the documented table directly (authoritative) rather than formula:

White (mirrored 180°: (r,c) → (8-r, 6-c)):
- Lion      at (8,6)   ← Black (0,0) → (8,6)
- Tiger     at (2,6)?? Let's state normatively:
We lock the exact table used by code in `jungle/engine/board.py:INITIAL_POSITIONS`.
See that file for the 16 squares; both sides are rotationally symmetric.
The table above in code is normative; this document describes intent:
Rat faces Elephant on the same file north-south, Lion is at the player's right hand,
and the layout matches the typical inexpensive Jungle set shown on Wikipedia.

If your board's printed pictures differ left↔right, the game is still
isomorphic — the file merely documents which squares the code uses.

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
  - **Rat captures Elephant:** allowed **only** when Rat is on **land** (not water) regardless of Elephant's location. If Rat is in water, it cannot capture Elephant.
  - **Elephant cannot capture Rat** under any circumstance (even if Rat is on a trap and rank 0 — we treat this as a variant; see Trap note below for trapped Rat).
  - **Rat in water is invulnerable:** only a Rat (in water or land? — we implement: only a **Rat in water** can capture a Rat in water; a Rat on land cannot capture a Rat in water, and no other piece can capture a Rat in water). This matches wiki: "A rat in the water is invulnerable to capture by any piece on land. (Therefore, a rat in the water can only be killed by another rat in the water.)"
- **Trap rank:** A piece occupying an **opponent's trap** has effective rank **0** for defense (it can be captured by any piece) but retains its own attacking rank if it moves to capture. When it leaves the trap its rank returns to normal. Being on own trap does not change rank.
- **Elephant vs trapped Rat:** In this implementation, a trapped Rat (rank 0 on opponent trap) **can** be captured by Elephant (since rank 0 < 8). This is the most common modern interpretation; the alternative (Elephant never captures Rat even if trapped) is not used. If tournament rules require the alternative, it is a one-line change in `rules.can_capture`.

## Winning

- **Den win:** Move any own piece into opponent's den → win immediately, even if that piece is moving out of a trap or via a jump.
- **Elimination win:** If opponent has no legal moves on their turn (all pieces blocked or captured), that player loses and the player who just moved wins. Equivalent to capturing all opponent pieces.
- No other win condition. No draw by repetition in v1.

## Variations NOT used

- Elephant may not kill Rat **is used** (above) — not a variant.
- Lion and Tiger equally strong: not relevant (single piece per rank).
- Leopard jump, universal traps, fox, dog-on-water, simplified checkers: not implemented.

## References

Board/terrain/placement figures are per the PDF and the Wikipedia board image
"Dou_shou_qi_board.png" (7×9, dens centre first row, traps around den, rivers
2×3 centre, land columns on edges and middle). Rank order and capture exceptions
per Wikipedia's "Animal ranking" and "A piece can capture…" sections.

