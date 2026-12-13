use super::{Board, CASTLING_RIGHTS_MASK, NON_PAWN_VALUES, UndoState, castling_rook_squares};
use crate::attacks::pawn_attacks;
use crate::bitboard::Bitboard;
use crate::nnue::{FeatureBases, FeatureDelta};
use crate::types::{Color, Move, MoveType, Piece, PieceType, Square};
use crate::zobrist::{castling_key, ep_key, fiftymove_key, piece_key, side_key};

impl Board {
    #[inline(always)]
    pub fn put_piece(&mut self, piece: Piece, sq: Square) {
        self.pieces[piece].set(sq);
        self.occupied_co[piece.color()].set(sq);
        self.occupied.set(sq);
        self.piece_on[sq] = piece;
        let key = piece_key(piece, sq);
        self.hash ^= key;
        if piece.piece_type() == PieceType::Pawn {
            self.pawn_hash ^= key;
        } else if piece.piece_type() != PieceType::None {
            self.non_pawn_hash[piece.color() as usize] ^= key;
        }
        self.non_pawn_material += NON_PAWN_VALUES[piece as usize];
    }

    #[inline(always)]
    pub fn remove_piece(&mut self, sq: Square) -> Piece {
        let piece = self.piece_on[sq];
        if piece != Piece::None {
            self.pieces[piece].clear(sq);
            self.occupied_co[piece.color()].clear(sq);
            self.occupied.clear(sq);
            self.piece_on[sq] = Piece::None;
            let key = piece_key(piece, sq);
            self.hash ^= key;
            if piece.piece_type() == PieceType::Pawn {
                self.pawn_hash ^= key;
            } else if piece.piece_type() != PieceType::None {
                self.non_pawn_hash[piece.color() as usize] ^= key;
            }
            self.non_pawn_material -= NON_PAWN_VALUES[piece as usize];
        }
        piece
    }

    #[inline(always)]
    fn move_piece(&mut self, piece: Piece, from: Square, to: Square) {
        let bb = Bitboard::from_square(from) | Bitboard::from_square(to);
        self.pieces[piece] ^= bb;
        self.occupied_co[piece.color()] ^= bb;
        self.occupied ^= bb;
        self.piece_on[from] = Piece::None;
        self.piece_on[to] = piece;
        let key = piece_key(piece, from) ^ piece_key(piece, to);
        self.hash ^= key;
        if piece.piece_type() == PieceType::Pawn {
            self.pawn_hash ^= key;
        } else {
            self.non_pawn_hash[piece.color() as usize] ^= key;
        }
    }

    #[inline(always)]
    fn put_piece_no_hash(&mut self, piece: Piece, sq: Square) {
        self.pieces[piece].set(sq);
        self.occupied_co[piece.color()].set(sq);
        self.occupied.set(sq);
        self.piece_on[sq] = piece;
    }

    #[inline(always)]
    fn remove_piece_no_hash(&mut self, sq: Square) -> Piece {
        let piece = self.piece_on[sq];
        if piece != Piece::None {
            self.pieces[piece].clear(sq);
            self.occupied_co[piece.color()].clear(sq);
            self.occupied.clear(sq);
            self.piece_on[sq] = Piece::None;
        }
        piece
    }

    #[inline(always)]
    fn move_piece_no_hash(&mut self, piece: Piece, from: Square, to: Square) {
        let bb = Bitboard::from_square(from) | Bitboard::from_square(to);
        self.pieces[piece] ^= bb;
        self.occupied_co[piece.color()] ^= bb;
        self.occupied ^= bb;
        self.piece_on[from] = Piece::None;
        self.piece_on[to] = piece;
    }

    #[inline(always)]
    pub(super) fn toggle_pieces_backward(&mut self, m: Move, captured: Piece) {
        let from = m.from();
        let to = m.to();
        match m.move_type() {
            MoveType::Normal => {
                let moved = self.piece_on[to];
                self.move_piece_no_hash(moved, to, from);
                if captured != Piece::None {
                    self.put_piece_no_hash(captured, to);
                }
            }
            MoveType::Castling => {
                let moved = self.piece_on[to];
                self.move_piece_no_hash(moved, to, from);
                let (rook_from, rook_to) = castling_rook_squares(to);
                let rook = self.piece_on[rook_to];
                self.move_piece_no_hash(rook, rook_to, rook_from);
            }
            MoveType::EnPassant => {
                let moved = self.piece_on[to];
                self.move_piece_no_hash(moved, to, from);
                let cap_sq = Square::from_coords(to.file(), from.rank());
                self.put_piece_no_hash(Piece::new(!moved.color(), PieceType::Pawn), cap_sq);
            }
            MoveType::Promotion => {
                let promo = self.remove_piece_no_hash(to);
                self.put_piece_no_hash(Piece::new(promo.color(), PieceType::Pawn), from);
                if captured != Piece::None {
                    self.put_piece_no_hash(captured, to);
                }
            }
        }
    }

    #[inline(always)]
    pub(super) fn toggle_pieces_forward(&mut self, m: Move, captured: Piece) {
        let from = m.from();
        let to = m.to();
        match m.move_type() {
            MoveType::Normal => {
                let moved = self.piece_on[from];
                if captured != Piece::None {
                    self.remove_piece_no_hash(to);
                }
                self.move_piece_no_hash(moved, from, to);
            }
            MoveType::Castling => {
                let moved = self.piece_on[from];
                self.move_piece_no_hash(moved, from, to);
                let (rook_from, rook_to) = castling_rook_squares(to);
                let rook = self.piece_on[rook_from];
                self.move_piece_no_hash(rook, rook_from, rook_to);
            }
            MoveType::EnPassant => {
                let moved = self.piece_on[from];
                let cap_sq = Square::from_coords(to.file(), from.rank());
                self.remove_piece_no_hash(cap_sq);
                self.move_piece_no_hash(moved, from, to);
            }
            MoveType::Promotion => {
                let moved = self.remove_piece_no_hash(from);
                if captured != Piece::None {
                    self.remove_piece_no_hash(to);
                }
                self.put_piece_no_hash(Piece::new(moved.color(), m.promo_type()), to);
            }
        }
    }

    pub fn make_null_move(&mut self) -> UndoState {
        let undo = UndoState {
            castling_rights: self.castling_rights,
            ep_square: self.ep_square,
            halfmove_clock: self.halfmove_clock,
            captured: Piece::None,
            hash: self.hash,
            tt_hash: self.tt_hash,
            pawn_hash: self.pawn_hash,
            non_pawn_hash: self.non_pawn_hash,
            non_pawn_material: self.non_pawn_material,
        };
        self.history[self.hist_len] = self.hash;
        self.hist_len += 1;

        let next_d = self.acc_depth + 1;
        let cur_bases = self.acc_meta[self.acc_depth].bases;
        {
            let af = &mut self.acc_meta[next_d];
            af.delta = FeatureDelta::new();
            af.dirty = [true, true];
            af.refresh = [false, false];
            af.bases = cur_bases;
        }
        {
            let tf = &mut self.threat_meta[next_d];
            tf.dirty = true;
            tf.threat_base = [next_d, next_d];
            tf.last_move = Move::NULL;
            tf.last_captured = Piece::None;
        }
        self.acc_depth = next_d;

        if self.ep_square.is_valid() {
            self.hash ^= ep_key(self.ep_square.file());
            self.ep_square = Square::None;
        }

        self.side_to_move = !self.side_to_move;
        self.hash ^= side_key();
        self.halfmove_clock = 0;
        self.tt_hash = self.hash ^ fiftymove_key(0);

        undo
    }

    pub fn undo_null_move(&mut self, undo: UndoState) {
        self.hist_len -= 1;
        self.acc_depth -= 1;
        self.side_to_move = !self.side_to_move;
        self.castling_rights = undo.castling_rights;
        self.ep_square = undo.ep_square;
        self.halfmove_clock = undo.halfmove_clock;
        self.hash = undo.hash;
        self.pawn_hash = undo.pawn_hash;
        self.tt_hash = undo.tt_hash;
        self.non_pawn_hash = undo.non_pawn_hash;
    }

    pub fn make_move(&mut self, m: Move) -> UndoState {
        let from = m.from();
        let to = m.to();
        let move_type = m.move_type();
        let us = self.side_to_move;
        let them = !us;
        let moving_piece = self.piece_on[from];
        let is_king_move = moving_piece.piece_type() == PieceType::King;
        let captured = self.piece_on[to];

        let undo = UndoState {
            castling_rights: self.castling_rights,
            ep_square: self.ep_square,
            halfmove_clock: self.halfmove_clock,
            captured,
            hash: self.hash,
            tt_hash: self.tt_hash,
            pawn_hash: self.pawn_hash,
            non_pawn_hash: self.non_pawn_hash,
            non_pawn_material: self.non_pawn_material,
        };

        let next_d = self.acc_depth + 1;
        let mut bases = self.acc_meta[self.acc_depth].bases;

        let delta_npm = if captured != Piece::None || move_type == MoveType::Promotion {
            let cap_val = NON_PAWN_VALUES[captured as usize];
            let promo_val = if move_type == MoveType::Promotion {
                NON_PAWN_VALUES[Piece::new(us, m.promo_type()) as usize]
            } else {
                0
            };
            promo_val - cap_val
        } else {
            0
        };

        let mut refresh = [false, false];
        if self.has_phase_buckets && delta_npm != 0 {
            let old_phase = crate::nnue::psq_phase(undo.non_pawn_material);
            let new_phase = crate::nnue::psq_phase(undo.non_pawn_material + delta_npm);
            if new_phase != old_phase {
                let w_ksq = if is_king_move && us == Color::White { to } else { self.king_square(Color::White) };
                let b_ksq = if is_king_move && us == Color::Black { to } else { self.king_square(Color::Black) };
                bases = FeatureBases::from_kings(w_ksq, b_ksq, new_phase);
                refresh = [true, true];
            } else if is_king_move {
                let old = bases;
                bases.set_king(to, us as usize, new_phase);
                refresh[us as usize] = move_type == MoveType::Castling || bases != old;
            }
        } else if is_king_move {
            let phase = if self.has_phase_buckets {
                crate::nnue::psq_phase(undo.non_pawn_material)
            } else {
                0
            };
            let old = bases;
            bases.set_king(to, us as usize, phase);
            refresh[us as usize] = move_type == MoveType::Castling || bases != old;
        }

        self.acc_meta[next_d].dirty = [true, true];
        self.acc_meta[next_d].bases = bases;
        self.acc_meta[next_d].refresh = refresh;

        {
            let tf = &mut self.threat_meta[next_d];
            tf.dirty = true;
            tf.threat_base = [next_d, next_d];
            tf.last_move = m;
            tf.last_captured = captured;
        }

        self.history[self.hist_len] = self.hash;
        self.hist_len += 1;
        if self.ep_square.is_valid() {
            self.hash ^= ep_key(self.ep_square.file());
            self.ep_square = Square::None;
        }

        self.halfmove_clock = self.halfmove_clock.saturating_add(1);
        if moving_piece.piece_type() == PieceType::Pawn || captured != Piece::None {
            self.halfmove_clock = 0;
        }

        let skip = refresh;
        let mut delta = FeatureDelta::new();
        delta.sub(moving_piece, from, &bases, skip);
        if move_type != MoveType::Promotion {
            delta.add(moving_piece, to, &bases, skip);
        }

        match move_type {
            MoveType::Normal => {
                if captured != Piece::None {
                    self.remove_piece(to);
                    delta.sub(captured, to, &bases, skip);
                }
                self.move_piece(moving_piece, from, to);

                if moving_piece.piece_type() == PieceType::Pawn && ((from as i8) - (to as i8)).abs() == 16 {
                    let ep = Square::new(((from as u8) + (to as u8)) / 2);
                    let enemy_pawns = self.pieces[Piece::new(them, PieceType::Pawn)];
                    if !(pawn_attacks(us, ep) & enemy_pawns).is_empty() {
                        self.ep_square = ep;
                        self.hash ^= ep_key(ep.file());
                    }
                }
            }
            MoveType::Castling => {
                self.move_piece(moving_piece, from, to);

                let (rook_from, rook_to) = castling_rook_squares(to);
                let rook = self.piece_on[rook_from];
                self.move_piece(rook, rook_from, rook_to);

                delta.sub(rook, rook_from, &bases, skip);
                delta.add(rook, rook_to, &bases, skip);
            }
            MoveType::EnPassant => {
                let cap_sq = Square::from_coords(to.file(), from.rank());
                let cap_pawn = self.remove_piece(cap_sq);
                delta.sub(cap_pawn, cap_sq, &bases, skip);
                self.move_piece(moving_piece, from, to);
            }
            MoveType::Promotion => {
                self.remove_piece(from);
                if captured != Piece::None {
                    self.remove_piece(to);
                    delta.sub(captured, to, &bases, skip);
                }
                let promo_piece = Piece::new(us, m.promo_type());
                self.put_piece(promo_piece, to);
                delta.add(promo_piece, to, &bases, skip);
            }
        }

        self.acc_meta[next_d].delta = delta;
        self.acc_depth = next_d;

        let new_castling = self.castling_rights & CASTLING_RIGHTS_MASK[from as usize] & CASTLING_RIGHTS_MASK[to as usize];
        if new_castling != self.castling_rights {
            self.hash ^= castling_key(self.castling_rights);
            self.hash ^= castling_key(new_castling);
            self.castling_rights = new_castling;
        }

        if us == Color::Black {
            self.fullmove_number = self.fullmove_number.saturating_add(1);
        }
        self.side_to_move = them;
        self.hash ^= side_key();
        self.refresh_tt_hash();

        undo
    }

    pub fn undo_move(&mut self, m: Move, undo: UndoState) {
        self.hist_len -= 1;
        self.acc_depth -= 1;
        self.side_to_move = !self.side_to_move;
        let us = self.side_to_move;

        let from = m.from();
        let to = m.to();
        let move_type = m.move_type();

        if us == Color::Black {
            self.fullmove_number = self.fullmove_number.saturating_sub(1);
        }

        match move_type {
            MoveType::Normal => {
                let moved_piece = self.piece_on[to];
                self.move_piece_no_hash(moved_piece, to, from);
                if undo.captured != Piece::None {
                    self.put_piece_no_hash(undo.captured, to);
                }
            }
            MoveType::Castling => {
                let moved_piece = self.piece_on[to];
                self.move_piece_no_hash(moved_piece, to, from);
                let (rook_from, rook_to) = castling_rook_squares(to);
                let rook = self.piece_on[rook_to];
                self.move_piece_no_hash(rook, rook_to, rook_from);
            }
            MoveType::EnPassant => {
                let moved_piece = self.piece_on[to];
                self.move_piece_no_hash(moved_piece, to, from);
                let cap_sq = Square::from_coords(to.file(), from.rank());
                self.put_piece_no_hash(Piece::new(!us, PieceType::Pawn), cap_sq);
            }
            MoveType::Promotion => {
                self.remove_piece_no_hash(to);
                self.put_piece_no_hash(Piece::new(us, PieceType::Pawn), from);
                if undo.captured != Piece::None {
                    self.put_piece_no_hash(undo.captured, to);
                }
            }
        }

        self.castling_rights = undo.castling_rights;
        self.ep_square = undo.ep_square;
        self.halfmove_clock = undo.halfmove_clock;
        self.hash = undo.hash;
        self.pawn_hash = undo.pawn_hash;
        self.tt_hash = undo.tt_hash;
        self.non_pawn_hash = undo.non_pawn_hash;
        self.non_pawn_material = undo.non_pawn_material;
    }
}