"""Static evaluation from side_to_move perspective — enhanced for stronger play."""

from __future__ import annotations
from jungle.engine.board import ROWS, COLS, is_trap, is_river, trap_owner, TERRAIN, Terrain
from jungle.engine.pieces import Side, PieceType
from jungle.engine import rules

# Piece values (centipawns) — tuned: rat slightly higher due to river/elephant utility
PIECE_VALUES = {
    PieceType.RAT: 170,      # was 100, increased for river control + elephant kill
    PieceType.CAT: 200,
    PieceType.DOG: 310,
    PieceType.WOLF: 410,
    PieceType.LEOPARD: 520,
    PieceType.TIGER: 650,    # tiger slightly less than lion due to limited jump
    PieceType.LION: 720,
    PieceType.ELEPHANT: 810,
}

DEN_TOP = (0,3)
DEN_BOTTOM = (8,3)

# Opponent trap squares
OPP_TRAPS = {
    Side.TOP: [(8,2),(8,4),(7,3)],      # TOP's opponent is BOTTOM traps
    Side.BOTTOM: [(0,2),(0,4),(1,3)],  # BOTTOM's opponent is TOP traps
}
OWN_TRAPS = {
    Side.TOP: [(0,2),(0,4),(1,3)],
    Side.BOTTOM: [(8,2),(8,4),(7,3)],
}
OWN_DEN = {Side.TOP: (0,3), Side.BOTTOM: (8,3)}
OPP_DEN = {Side.TOP: (8,3), Side.BOTTOM: (0,3)}

# Central squares for control (middle column and near-river center)
CENTER_SQUARES = [(3,3),(4,3),(5,3),(4,2),(4,4)]

def _manhattan(r1,c1, r2,c2): return abs(r1-r2)+abs(c1-c2)

def evaluate(board, side_to_move: Side) -> int:
    winner = rules.get_winner(board)
    if winner is not None:
        return 100000 if winner == side_to_move else -100000

    score = 0
    # Track per-side aggregates for later
    material = {Side.TOP:0, Side.BOTTOM:0}
    # Count for river control
    river_rats = {Side.TOP:0, Side.BOTTOM:0}
    trap_occupancy = {Side.TOP:0, Side.BOTTOM:0}  # pieces on opponent traps
    den_defense = {Side.TOP:0, Side.BOTTOM:0}

    for r in range(ROWS):
        for c in range(COLS):
            piece = board[r][c]
            if piece is None:
                continue
            side, pt = piece
            base_val = PIECE_VALUES[pt]
            eff_val = base_val
            # Trapped penalty — 12% value, stronger penalty than before
            if is_trap(r,c):
                owner = trap_owner(r,c)
                if owner is not None and owner != side:
                    eff_val = base_val // 8  # 12.5%
            material[side] += eff_val

            # ---- Piece-square / positional ----
            opp_den = OPP_DEN[side]
            dist = _manhattan(r,c, opp_den[0], opp_den[1])
            # advancement bonus: closer to opponent den = better, up to ~70
            # Use non-linear: closer squares get higher marginal bonus (urgency near win)
            adv_bonus = (14 - dist) * 4
            if dist <= 2:
                adv_bonus += 25
            elif dist <= 4:
                adv_bonus += 10
            # Central file bonus
            if c == 3:
                adv_bonus += 8
                if 3 <= r <= 5:
                    adv_bonus += 4  # central river gap is key
            elif c in (2,4):
                adv_bonus += 3
            # River control for rat
            if pt == PieceType.RAT:
                if is_river(r,c):
                    river_rats[side]+=1
                    # rat in river is powerful — bonus, especially if advanced
                    if side == Side.TOP:
                        adv_r = r  # deeper = better (more south)
                        adv_bonus += 12 + max(0, (r-2)*3)
                    else:
                        adv_r = 8 - r
                        adv_bonus += 12 + max(0, ((8-r)-2)*3)
                    # rat controlling river near jump paths is extra
                    if c in (1,2,4,5):
                        adv_bonus += 6
                else:
                    # rat near river edge
                    if (r,c) in [(2,0),(2,1),(2,5),(2,6),(6,0),(6,1),(6,5),(6,6)]:
                        adv_bonus += 6
            # Lion/Tiger jump potential
            if pt in (PieceType.LION, PieceType.TIGER):
                # near river edge for east-west jump
                if r in (3,4,5) and c in (0,3,6):
                    # check if jump not blocked by own rat? We just give positional bonus
                    adv_bonus += 12
                # Lion north-south
                if pt == PieceType.LION and c in (1,2,4,5) and r in (2,6):
                    adv_bonus += 14
            # Elephant: bonus for staying near center, penalty for being too far from own den (needs protection)
            if pt == PieceType.ELEPHANT:
                if dist <= 4:
                    adv_bonus += 6
                # elephants far from own side are vulnerable

            # Trap occupancy bonus
            if (r,c) in OPP_TRAPS[side]:
                # occupying opponent trap is strong — piece is there to enable kills
                adv_bonus += 35
                trap_occupancy[side]+=1
            # Den defense: pieces adjacent to own den (defensive)
            own_den = OWN_DEN[side]
            if _manhattan(r,c, own_den[0], own_den[1]) == 1:
                # defenders near own den — especially if not trapped
                if not is_trap(r,c) or trap_owner(r,c)==side:
                    adv_bonus += 18
                    den_defense[side]+=1
                else:
                    # shouldn't be on own trap adjacent? Actually own trap is at that distance, but ok
                    adv_bonus += 8

            total = eff_val + adv_bonus
            if side == side_to_move:
                score += total
            else:
                score -= total

    # ---- Material difference already via loop, but add global tweaks ----
    # River rats control — extra global bonus for side that has more rats in river
    rr_diff = river_rats[side_to_move] - river_rats[side_to_move.opposite()]
    score += rr_diff * 35  # significant

    # Trap occupancy global — if you occupy opponent trap, big bonus
    trap_diff = trap_occupancy[side_to_move] - trap_occupancy[side_to_move.opposite()]
    score += trap_diff * 22

    # Den defense global
    def_diff = den_defense[side_to_move] - den_defense[side_to_move.opposite()]
    score += def_diff * 12

    # ---- Mobility ----
    # Use actual move counts, but weight more when ahead
    mob_self = len(rules.generate_moves(board, side_to_move))
    mob_opp = len(rules.generate_moves(board, side_to_move.opposite()))
    # In Jungle, mobility is crucial due to den threat — weight higher
    score += (mob_self - mob_opp) * 5

    # ---- Threats: immediate win threat ----
    # If any piece is adjacent to opponent den and can move in (den empty), huge bonus
    opp_den = OPP_DEN[side_to_move]
    if board[opp_den[0]][opp_den[1]] is None:
        for r in range(ROWS):
            for c in range(COLS):
                p = board[r][c]
                if p and p[0]==side_to_move:
                    if abs(r-opp_den[0])+abs(c-opp_den[1])==1:
                        # can win next move if path not blocked? This is already legal move check
                        # Check if that move is actually legal (e.g., not own den block etc)
                        # For adjacent to opp den, moving into den is always legal if den empty (except own den block not relevant)
                        # But for lion/tiger, need to consider jump? Adjacent is not jump.
                        score += 240  # strong win threat
                    elif abs(r-opp_den[0])+abs(c-opp_den[1])==2:
                        # two away — smaller bonus
                        score += 40
    # Opponent win threat — penalty if opponent is threatening our den
    own_den = OWN_DEN[side_to_move]
    if board[own_den[0]][own_den[1]] is None:
        for r in range(ROWS):
            for c in range(COLS):
                p = board[r][c]
                if p and p[0]==side_to_move.opposite():
                    if abs(r-own_den[0])+abs(c-own_den[1])==1:
                        score -= 260  # must defend
                    elif abs(r-own_den[0])+abs(c-own_den[1])==2:
                        score -= 45

    # ---- Center control minor ----
    center_self = 0
    center_opp = 0
    for (cr,cc) in CENTER_SQUARES:
        pe = board[cr][cc]
        if pe:
            if pe[0]==side_to_move:
                center_self+=1
            else:
                center_opp+=1
    score += (center_self - center_opp) * 7

    # ---- Capture opportunity: if opponent has trapped piece, bonus for having attacker nearby ----
    for side in (Side.TOP, Side.BOTTOM):
        for (tr,tc) in OPP_TRAPS[side.opposite()]:  # side is attacker, trap belongs to defender
            # Actually OPP_TRAPS[side] is opponent traps for side. If piece of side opposite is on its own? Let's simplify:
            pass
    # More directly: for each piece on opponent trap (trapped), give bonus to attacker if attacker has pieces nearby
    for r in range(ROWS):
        for c in range(COLS):
            if is_trap(r,c):
                owner = trap_owner(r,c)
                if owner is None:
                    continue
                occupant = board[r][c]
                if occupant and occupant[0] != owner:
                    # occupant is trapped (since owner != side)
                    # trapped piece — attacker (owner) gets bonus if they have attackers adjacent
                    attacker = owner
                    # Find if attacker has any piece adjacent to trapped piece
                    for dr,dc in [( -1,0),(1,0),(0,-1),(0,1)]:
                        nr,nc = r+dr, c+dc
                        if 0<=nr<ROWS and 0<=nc<COLS:
                            ap = board[nr][nc]
                            if ap and ap[0]==attacker:
                                add = 18
                                if side_to_move == attacker:
                                    score += add
                                else:
                                    score -= add
                                break
    return score
