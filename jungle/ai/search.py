"""Negamax with alpha-beta, TT, killers, history, quiescence — stronger."""

from __future__ import annotations
import time
from typing import Optional, Dict
from jungle.engine.game import GameState
from jungle.engine.pieces import Side
from jungle.engine.move import Move
from jungle.ai.evaluator import evaluate
from jungle.engine import rules

INF = 10**9

class TTEntry:
    __slots__ = ("depth","value","flag","best_move")
    def __init__(self, depth, value, flag, best_move):
        self.depth=depth
        self.value=value
        self.flag=flag # 0 exact, 1 lower, 2 upper
        self.best_move=best_move

# History heuristic: (from_r,from_c,to_r,to_c) -> score
# Keep per-search but could be global; we use local dict passed around
def _move_key(m: Move):
    return (m.from_r, m.from_c, m.to_r, m.to_c, m.piece_type)

def _order_moves(state: GameState, moves: list[Move], tt_move: Optional[Move], killer: Optional[Move], history: Dict, is_quiet=False):
    def score(m: Move):
        s=0
        if tt_move and m==tt_move:
            return 20000
        # Winning den move — highest
        if rules.is_win_by_den(state.board, m) if hasattr(rules,'is_win_by_den') else False:
            # Actually check if to is opp den
            opp_den = (8,3) if m.side==Side.TOP else (0,3)
            if (m.to_r,m.to_c)==opp_den:
                return 15000
        # Also internal win detection: if m leads to immediate win (den), already above
        # Captures: MVV-LVA + victim value
        if m.is_capture:
            dest = state.board[m.to_r][m.to_c]
            if dest:
                victim = int(dest[1])
                attacker = int(m.piece_type)
                # MVV: higher victim better, LVA: lower attacker better for equal victim
                s += 1200 + victim*50 - attacker*2
                # bonus for capturing trapped piece
                from jungle.engine.board import is_trap, trap_owner
                if is_trap(m.to_r,m.to_c):
                    owner = trap_owner(m.to_r,m.to_c)
                    if owner is not None and owner != dest[0]:
                        s += 400
            else:
                s+=800
            # History still adds
            s += history.get(_move_key(m),0)//4
        elif m.is_jump:
            # Jumps are tactical, prioritize but after captures
            s += 600 + history.get(_move_key(m),0)//8
        else:
            # Quiet: history
            s += history.get(_move_key(m),0)
        if killer and m==killer:
            s+= 900
        # Central advancement bonus for ordering (try to search promising quiet first)
        # Encourage moves towards opponent den
        opp_den = (8,3) if m.side==Side.TOP else (0,3)
        dist_before = abs(m.from_r-opp_den[0])+abs(m.from_c-opp_den[1])
        dist_after = abs(m.to_r-opp_den[0])+abs(m.to_c-opp_den[1])
        if dist_after < dist_before:
            s += (dist_before - dist_after)*8
        return s
    return sorted(moves, key=score, reverse=True)

def _is_capture_or_tactical(state: GameState, m: Move) -> bool:
    # Captures, jumps, and moves into opponent trap/adjacent to den are tactical
    if m.is_capture or m.is_jump:
        return True
    # Move into opponent trap square
    from jungle.engine.board import is_trap, trap_owner
    if is_trap(m.to_r,m.to_c):
        owner = trap_owner(m.to_r,m.to_c)
        if owner is not None and owner != m.side:
            # moving into opponent trap? Actually opponent trap is where you would trap opponent? Wait moving into opponent trap not relevant.
            # For tactical, consider moving adjacent to den
            pass
    opp_den = (8,3) if m.side==Side.TOP else (0,3)
    if abs(m.to_r-opp_den[0])+abs(m.to_c-opp_den[1])<=1:
        return True
    return False

def quiescence(state: GameState, alpha: int, beta: int, tt: Dict[int, TTEntry], history: Dict, start_time: float, time_limit: float, nodes: list, depth: int=0) -> int:
    # depth limit to avoid explosion
    nodes[0]+=1
    if nodes[0] % 3072 ==0 and time_limit is not None and time_limit>0 and time.time()-start_time > time_limit:
        raise TimeoutError
    if state.is_terminal():
        # winner check
        w = state.winner()
        if w is not None:
            return 100000 if w==state.side_to_move else -100000
        return 0
    # Stand pat
    stand_pat = evaluate(state.board, state.side_to_move)
    if stand_pat >= beta:
        return beta
    if alpha < stand_pat:
        alpha = stand_pat
    # Generate only tactical moves (captures, jumps, den threats)
    all_moves = state.legal_moves()
    tacticals = [m for m in all_moves if _is_capture_or_tactical(state,m)]
    if not tacticals:
        return stand_pat
    # Order tacticals
    tacticals = _order_moves(state, tacticals, None, None, history)
    # Limit to top few if many to keep speed
    if len(tacticals) > 12:
        tacticals = tacticals[:12]
    for mv in tacticals:
        if time_limit is not None and time_limit>0 and time.time()-start_time > time_limit:
            raise TimeoutError
        state.apply_move(mv)
        try:
            score = -quiescence(state, -beta, -alpha, tt, history, start_time, time_limit, nodes, depth+1)
        except TimeoutError:
            state.undo()
            raise
        state.undo()
        if score >= beta:
            return beta
        if score > alpha:
            alpha = score
        # depth limit
        if depth > 4:
            break
    return alpha

def negamax(state: GameState, depth: int, alpha: int, beta: int, tt: Dict[int, TTEntry], killer_moves: Dict[int, Move], history: Dict, start_time: float, time_limit: float, nodes: list, ply: int) -> int:
    nodes[0]+=1
    if nodes[0] % 2048 ==0 and time_limit is not None and time_limit>0 and time.time()-start_time > time_limit:
        raise TimeoutError
    if state.is_terminal():
        w = state.winner()
        if w is not None:
            # Prefer faster wins
            return 100000 - ply if w==state.side_to_move else -100000 + ply
        return 0
    if depth==0:
        # Quiescence instead of direct eval
        return quiescence(state, alpha, beta, tt, history, start_time, time_limit, nodes, 0)

    h = state.hash()
    entry = tt.get(h)
    if entry and entry.depth >= depth:
        if entry.flag==0:
            return entry.value
        elif entry.flag==1:
            alpha = max(alpha, entry.value)
        elif entry.flag==2:
            beta = min(beta, entry.value)
        if alpha>=beta:
            return entry.value

    moves = state.legal_moves()
    if not moves:
        return -100000 + ply
    tt_move = entry.best_move if entry else None
    killer = killer_moves.get(ply)
    # Sort with history
    moves = _order_moves(state, moves, tt_move, killer, history)

    best_val = -INF
    best_move = None
    orig_alpha = alpha
    for mv in moves:
        state.apply_move(mv)
        try:
            val = -negamax(state, depth-1, -beta, -alpha, tt, killer_moves, history, start_time, time_limit, nodes, ply+1)
        except TimeoutError:
            state.undo()
            raise
        state.undo()
        if val > best_val:
            best_val = val
            best_move = mv
        # Update history for quiet moves that cause beta cutoff or good
        if val > alpha:
            alpha = val
            # history update for quiet moves
            if not mv.is_capture and not mv.is_jump:
                key = _move_key(mv)
                history[key] = history.get(key,0) + depth*depth
        if alpha >= beta:
            # beta cutoff — killer + history
            if not mv.is_capture:
                killer_moves[ply]=mv
                key = _move_key(mv)
                history[key] = history.get(key,0) + depth*depth
            break
    # TT store
    flag=0
    if best_val <= orig_alpha:
        flag=2
    elif best_val >= beta:
        flag=1
    else:
        flag=0
    # Depth preferred replacement
    if h not in tt or depth >= tt[h].depth:
        tt[h]=TTEntry(depth, best_val, flag, best_move)
    return best_val

def find_best_move(state: GameState, max_depth: int = 3, time_limit: float = 1.2) -> Optional[Move]:
    moves = state.legal_moves()
    if not moves:
        return None
    if len(moves)==1:
        return moves[0]
    # Immediate win check — if any move wins by den, take it instantly
    for mv in moves:
        opp_den = (8,3) if state.side_to_move==Side.TOP else (0,3)
        if (mv.to_r,mv.to_c)==opp_den:
            # Verify it's actually a den win (opponent den)
            return mv
    tt: Dict[int, TTEntry] = {}
    killer_moves: Dict[int, Move] = {}
    history: Dict = {}
    start = time.time()
    best_move = moves[0]
    best_score = -INF
    # iterative deepening with aspiration windows
    for depth in range(1, max_depth+1):
        if time_limit is not None and time_limit>0 and time.time()-start > time_limit*0.85:
            break
        nodes=[0]
        # Aspiration: for depth >=4, window around previous best_score
        alpha = -INF
        beta = INF
        if depth >= 4 and best_score != -INF:
            alpha = best_score - 50
            beta = best_score + 50
        # Order root moves by history + previous best
        ordered = _order_moves(state, moves, best_move, None, history)
        new_best = best_move
        new_best_score = -INF
        try:
            # Search root moves one by one with PVS-like ordering
            for i, mv in enumerate(ordered):
                if time_limit is not None and time_limit>0 and time.time()-start > time_limit - 0.02:
                    raise TimeoutError
                state.apply_move(mv)
                try:
                    if i==0:
                        # Full window for first move
                        val = -negamax(state, depth-1, -beta, -alpha, tt, killer_moves, history, start, time_limit, nodes, 1)
                    else:
                        # Null window search for rest
                        val = -negamax(state, depth-1, -alpha-1, -alpha, tt, killer_moves, history, start, time_limit, nodes, 1)
                        if val > alpha and val < beta:
                            # Re-search with full window
                            val = -negamax(state, depth-1, -beta, -alpha, tt, killer_moves, history, start, time_limit, nodes, 1)
                except TimeoutError:
                    state.undo()
                    raise
                state.undo()
                if val > new_best_score:
                    new_best_score = val
                    new_best = mv
                if val > alpha:
                    alpha = val
                if alpha >= beta:
                    break
            # Handle aspiration fail — if outside window, re-search with full window
            if depth >=4 and (new_best_score <= alpha or new_best_score >= beta):
                # redo this depth with full window
                alpha = -INF
                beta = INF
                new_best_score = -INF
                for mv in ordered:
                    if time_limit is not None and time.time()-start > time_limit:
                        raise TimeoutError
                    state.apply_move(mv)
                    try:
                        val = -negamax(state, depth-1, -beta, -alpha, tt, killer_moves, history, start, time_limit, nodes, 1)
                    except TimeoutError:
                        state.undo()
                        raise
                    state.undo()
                    if val > new_best_score:
                        new_best_score = val
                        new_best = mv
                    alpha = max(alpha, val)
        except TimeoutError:
            # Time up — keep best from previous depth
            break
        best_move = new_best
        best_score = new_best_score
        # Early win exit
        if best_score >= 90000:
            break
        # If time nearly up, break
        if time_limit is not None and time_limit>0 and time.time()-start > time_limit*0.9:
            break
    if best_move not in moves:
        best_move = moves[0]
    return best_move

def find_best_move_with_time(state: GameState, difficulty: str, time_limit: Optional[float]=None) -> Optional[Move]:
    presets = {
        "easy": (3, 0.7),
        "medium": (4, 1.6),
        "hard": (5, 2.8),
    }
    if difficulty == "hard":
        d, t = 5, 2.8
        if time_limit is not None:
            t = time_limit
        return find_best_move(state, max_depth=d, time_limit=t)
    d, t = presets.get(difficulty, (4,1.6))
    if time_limit is not None:
        t=time_limit
    return find_best_move(state, max_depth=d, time_limit=t)
