"""Game rules: move generation, legality, capture, win detection."""

from __future__ import annotations
from typing import Optional
from .board import ROWS, COLS, TERRAIN, Terrain, is_river, is_trap, is_den, den_owner, trap_owner
from .pieces import Side, PieceType
from .move import Move

# Directions orthogonal
DIRS = [(-1,0),(1,0),(0,-1),(0,1)]

def in_bounds(r:int,c:int)->bool:
    return 0<=r<ROWS and 0<=c<COLS

def piece_at(board, r,c):
    return board[r][c]

def effective_rank(board, r,c, side, pt) -> int:
    """Rank considering trap: if defender on opponent trap, rank 0."""
    # side, pt are defender's
    if is_trap(r,c):
        owner = trap_owner(r,c)
        if owner is not None and owner != side:
            return 0
    return int(pt)

def can_capture(board, attacker_side, attacker_pt, def_r, def_c, defender_side, defender_pt) -> bool:
    # same side cannot capture
    if attacker_side == defender_side:
        return False
    # defender effective rank
    def_rank = effective_rank(board, def_r, def_c, defender_side, defender_pt)
    # Elephant cannot capture Rat at all (even if Rat trapped? we allow capture of trapped Rat)
    # But per our interpretation, trapped Rat rank 0, Elephant CAN capture it.
    # To implement "Elephant never captures Rat even if trapped" would be different.
    # Our rule: if defender is RAT and attacker is ELEPHANT, then attacker cannot capture unless defender is trapped (rank 0).
    if attacker_pt == PieceType.ELEPHANT and defender_pt == PieceType.RAT:
        if def_rank == 0:
            return True  # trapped rat can be captured
        return False
    # Rat captures Elephant: only from land
    if attacker_pt == PieceType.RAT and defender_pt == PieceType.ELEPHANT:
        # attacker must be on land (not river)
        # find attacker position - need board lookup? Caller knows attacker pos. We'll need from_r,from_c.
        # This function is called with defender pos only; attacker land check handled in caller.
        # For now, allow if not overridden elsewhere, but caller should check land.
        # We'll return True here and let caller verify land, or we check if needed.
        # To keep signature, we check generically: if attacker in river, false. But we don't know attacker pos.
        # So we rely on caller to pass correct and we handle generic rank check.
        # Rat rank 1 vs Elephant 8 would normally be false, but special case true.
        # We'll return True for this pair, and caller must handle water restriction.
        return True
    # Rat in water invulnerability: if defender is Rat in river, only Rat in water can capture
    # The caller will handle attacker type check? Actually need attacker position too.
    # For defender Rat in river: if attacker is not Rat, cannot capture regardless of rank.
    # If defender is Rat in river and attacker is Rat but attacker is on land, then? Should still be not allowed? Only Rat in water can capture Rat in water. So attacker must also be in river.
    # This info needs attacker position; we'll handle in higher level.
    # For now, generic rank check:
    att_rank = int(attacker_pt)
    # attacker effective rank not affected by trap? Attacker rank is normal even if attacker is on opponent trap? No, attacker on opponent trap would have rank 0 but that's defender's trap? Actually attacker side's trap vs opponent trap distinction: attacker rank is its own rank (if attacker is on opponent trap, its rank is 0, but it is the attacker? That would be weird: a piece on opponent trap attacking? It could still attack but would be weak. But per rules, being on opponent trap reduces rank to 0 for defense, but does it affect attacking? The attacker that is on opponent trap is still on opponent trap, so its rank for capturing would be? The rule says piece that enters opponent trap is reduced to 0. That would affect its ability to capture? Usually trapped piece is defender, but if it's your turn and your piece is trapped, its rank is 0, so it cannot capture? However many interpretations say trapped piece cannot capture strongly. We implement attacker rank also as effective rank at its current square (if on opponent trap, rank 0). Safer to compute.
    # But we don't have attacker pos here. So caller must compute.
    # For simplicity, we do rank comparison without trap for attacker (assume attacker not on opponent trap when capturing? Might happen).
    # We'll leave rank check to caller logic too.
    return att_rank >= def_rank

def can_capture_full(board, from_r, from_c, to_r, to_c) -> bool:
    attacker = board[from_r][from_c]
    defender = board[to_r][to_c]
    if attacker is None or defender is None:
        return False
    att_side, att_pt = attacker
    def_side, def_pt = defender
    if att_side == def_side:
        return False
    # defender effective rank
    def_rank = effective_rank(board, to_r, to_c, def_side, def_pt)
    att_rank_eff = effective_rank(board, from_r, from_c, att_side, att_pt)  # attacker rank if on opponent trap
    # Elephant vs Rat
    if att_pt == PieceType.ELEPHANT and def_pt == PieceType.RAT:
        if def_rank == 0:
            return True
        return False
    # Rat vs Elephant: attacker must be on land, and (canonical v1) only an
    # *untrapped* rat takes an elephant; a trapped elephant (rank 0) is
    # capturable by any attacker.
    if att_pt == PieceType.RAT and def_pt == PieceType.ELEPHANT:
        if is_river(from_r, from_c):
            return False
        return def_rank == 0 or att_rank_eff > 0
    # Rat in water invulnerability
    if def_pt == PieceType.RAT and is_river(to_r, to_c):
        # defender rat in water: only attacker rat in water can capture
        if att_pt != PieceType.RAT:
            return False
        if not is_river(from_r, from_c):
            return False
        # rat vs rat in water: rank equal -> allowed
        return True
    # A swimming rat can only take the enemy swimming rat (handled above);
    # it cannot capture anything ashore and must come out of the water first.
    if att_pt == PieceType.RAT and is_river(from_r, from_c):
        return False
    # If defender rat on land, or other defender, normal check with effective ranks
    # Note: att_rank_eff vs def_rank
    # For Rat vs Elephant already handled; for other, use effective ranks
    # But need to handle Rat vs other: rank 1 vs others -> only equal or lower (none)
    # So use att_rank_eff >= def_rank
    return att_rank_eff >= def_rank

def is_jump_blocked(board, from_r, from_c, to_r, to_c) -> bool:
    """Check if any river square on path has a rat."""
    if from_r == to_r:
        # east-west jump: same row, cols differ 3, over cols between
        row = from_r
        c1, c2 = sorted((from_c, to_c))
        for c in range(c1+1, c2):
            if is_river(row, c):
                piece = board[row][c]
                if piece is not None and piece[1] == PieceType.RAT:
                    return True
    elif from_c == to_c:
        col = from_c
        r1, r2 = sorted((from_r, to_r))
        for r in range(r1+1, r2):
            if is_river(r, col):
                piece = board[r][col]
                if piece is not None and piece[1] == PieceType.RAT:
                    return True
    return False

def generate_moves(board, side_to_move: Side) -> list[Move]:
    moves: list[Move] = []
    for r in range(ROWS):
        for c in range(COLS):
            piece = board[r][c]
            if piece is None:
                continue
            side, pt = piece
            if side != side_to_move:
                continue
            # one-step orthogonal
            for dr, dc in DIRS:
                nr, nc = r+dr, c+dc
                if not in_bounds(nr, nc):
                    continue
                # own den block
                if is_den(nr, nc) and den_owner(nr, nc) == side:
                    continue
                # river handling: only rat can enter river
                if is_river(nr, nc) and pt != PieceType.RAT:
                    continue
                # Also if piece is not rat and currently not in river (it never is), but moving from land to river blocked above.
                # If piece is rat, can move land <-> river, river <-> river, etc.
                dest = board[nr][nc]
                if dest is None:
                    # empty - legal (except own den handled)
                    # But need to check that rat in river staying? It's allowed.
                    moves.append(Move(r,c,nr,nc,pt,side, is_capture=False, is_jump=False))
                else:
                    d_side, d_pt = dest
                    if d_side == side:
                        continue  # own piece block
                    if can_capture_full(board, r,c, nr,nc):
                        moves.append(Move(r,c,nr,nc,pt,side, is_capture=True, is_jump=False))
            # jumps for lion/tiger
            if pt == PieceType.LION or pt == PieceType.TIGER:
                # east-west 3 cols (vertical per prompt)
                # check if on edge of river and can jump to other side
                # possible destinations: c-3 or c+3 same row if that row is river row (3,4,5) and destination is land, and path over river
                for dr, dc in [(0,3),(0,-3)]:
                    nr, nc = r+dr, c+dc
                    if not in_bounds(nr, nc):
                        continue
                    # both from and to must be land (not river)
                    if is_river(r,c) or is_river(nr, nc):
                        continue
                    # check that intermediate squares are river (exactly 2 river squares) and jump path is over river
                    # For east-west, row must be 3,4,5 and cols between must be river
                    if r not in (3,4,5):
                        continue
                    # From must be at col 0 or 3 and to at col 3 or 6 etc. But generically check that squares between are river
                    # Need to verify that all squares between are river? For east-west, that would be 2 squares river.
                    # We already check rat block which checks river squares with rats.
                    # But also need to ensure there is river to jump over - not just land gap
                    # Check that squares between are indeed river squares
                    c1, c2 = sorted((c, nc))
                    has_river_between = False
                    for cc in range(c1+1, c2):
                        if is_river(r, cc):
                            has_river_between = True
                        else:
                            has_river_between = False
                            break
                    if not has_river_between:
                        continue
                    # Tiger allowed, Lion allowed
                    # For Tiger, east-west is only jump allowed (prompt), so this is tiger's jump - allowed.
                    # For Lion, also allowed.
                    if is_den(nr, nc) and den_owner(nr, nc) == side:
                        continue
                    if is_jump_blocked(board, r,c, nr,nc):
                        continue
                    dest = board[nr][nc]
                    if dest is None:
                        moves.append(Move(r,c,nr,nc,pt,side, is_capture=False, is_jump=True))
                    else:
                        d_side, d_pt = dest
                        if d_side == side:
                            continue
                        if can_capture_full(board, r,c, nr,nc):
                            moves.append(Move(r,c,nr,nc,pt,side, is_capture=True, is_jump=True))
                # north-south 4 rows (horizontal per prompt) - only Lion
                if pt == PieceType.LION:
                    for dr, dc in [(4,0),(-4,0)]:
                        nr, nc = r+dr, c+dc
                        if not in_bounds(nr, nc):
                            continue
                        if is_river(r,c) or is_river(nr,nc):
                            continue
                        if c not in (1,2,4,5):
                            continue
                        # Need to be jumping over river: cols 1,2,4,5 at rows 3-5
                        # From and to rows are 2 and 6 (adjacent to river)
                        # Check intermediate squares are river
                        r1, r2 = sorted((r, nr))
                        # Should span 4: e.g., 2->6 over 3,4,5
                        if r2 - r1 != 4:
                            continue
                        has_river = True
                        for rr in range(r1+1, r2):
                            if not is_river(rr, c):
                                has_river = False
                                break
                        if not has_river:
                            continue
                        if is_den(nr, nc) and den_owner(nr, nc) == side:
                            continue
                        if is_jump_blocked(board, r,c, nr,nc):
                            continue
                        dest = board[nr][nc]
                        if dest is None:
                            moves.append(Move(r,c,nr,nc,pt,side, is_capture=False, is_jump=True))
                        else:
                            d_side, d_pt = dest
                            if d_side == side:
                                continue
                            if can_capture_full(board, r,c, nr,nc):
                                moves.append(Move(r,c,nr,nc,pt,side, is_capture=True, is_jump=True))
    return moves

def generate_moves_for_square(board, side_to_move: Side, r:int,c:int) -> list[Move]:
    all_moves = generate_moves(board, side_to_move)
    return [m for m in all_moves if m.from_r==r and m.from_c==c]

def is_legal_move(board, side_to_move: Side, move: Move) -> bool:
    # Check that move is in generated list
    legal = generate_moves(board, side_to_move)
    return move in legal

def is_terminal(board, side_to_move: Side) -> bool:
    # win by den or no moves? Caller also checks winner.
    # Terminal if someone already won (den occupied) or side_to_move has no moves but game ends? That's win for previous player.
    # We consider terminal if den win condition met or no legal moves.
    winner = get_winner(board)
    if winner is not None:
        return True
    if not generate_moves(board, side_to_move):
        return True
    return False

def get_winner(board) -> Optional[Side]:
    # Check dens occupied by opponent
    # Top den (0,3) if occupied by BOTTOM -> BOTTOM wins
    piece = board[0][3]
    if piece is not None and piece[0] == Side.BOTTOM:
        return Side.BOTTOM
    piece = board[8][3]
    if piece is not None and piece[0] == Side.TOP:
        return Side.TOP
    return None

def is_win_by_den(board, move: Move) -> bool:
    # After move, if piece moved into opponent den, win
    if move.to_r == 0 and move.to_c == 3 and move.side == Side.BOTTOM:
        return True
    if move.to_r == 8 and move.to_c == 3 and move.side == Side.TOP:
        return True
    return False
