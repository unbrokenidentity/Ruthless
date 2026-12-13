use super::Board;
use crate::attacks::{BETWEEN, LINE, king_attacks, knight_attacks, pawn_attacks};
use crate::bitboard::Bitboard;
use crate::types::{Color, Move, MoveType, Piece, PieceType, SQUARE_NB, Square};

const BISHOP_RAYS: [Bitboard; SQUARE_NB] = init_rays([(-1, -1), (-1, 1), (1, -1), (1, 1)]);
const ROOK_RAYS: [Bitboard; SQUARE_NB] = init_rays([(-1, 0), (1, 0), (0, -1), (0, 1)]);

const fn init_rays(dirs: [(i8, i8); 4]) -> [Bitboard; SQUARE_NB] {
    let mut table = [Bitboard::EMPTY; SQUARE_NB];
    let mut sq = 0usize;
    while sq < 64 {
        let f = (sq % 8) as i8;
        let r = (sq / 8) as i8;
        let mut bb = 0u64;
        let mut d = 0usize;
        while d < 4 {
            let (df, dr) = dirs[d];
            let mut cf = f + df;
            let mut cr = r + dr;
            while cf >= 0 && cf < 8 && cr >= 0 && cr < 8 {
                bb |= 1u64 << (cr * 8 + cf);
                cf += df;
                cr += dr;
            }
            d += 1;
        }
        table[sq] = Bitboard(bb);
        sq += 1;
    }
    table
}

impl Board {
    #[inline(always)]
    pub fn is_square_attacked(&self, sq: Square, by_color: Color) -> bool {
        let opp_pawns = self.pieces[Piece::new(by_color, PieceType::Pawn)];
        if !(pawn_attacks(!by_color, sq) & opp_pawns).is_empty() {
            return true;
        }

        let opp_knights = self.pieces[Piece::new(by_color, PieceType::Knight)];
        if !(knight_attacks(sq) & opp_knights).is_empty() {
            return true;
        }

        let opp_king = self.pieces[Piece::new(by_color, PieceType::King)];
        if !(king_attacks(sq) & opp_king).is_empty() {
            return true;
        }

        let opp_queens = self.pieces[Piece::new(by_color, PieceType::Queen)];
        let opp_bishops_queens = self.pieces[Piece::new(by_color, PieceType::Bishop)] | opp_queens;
        let opp_rooks_queens = self.pieces[Piece::new(by_color, PieceType::Rook)] | opp_queens;

        if !opp_bishops_queens.is_empty() || !opp_rooks_queens.is_empty() {
            let tables = crate::attacks::slider_tables();
            if !opp_bishops_queens.is_empty() && !(tables.bishop_attacks(sq, self.occupied) & opp_bishops_queens).is_empty() {
                return true;
            }
            if !opp_rooks_queens.is_empty() && !(tables.rook_attacks(sq, self.occupied) & opp_rooks_queens).is_empty() {
                return true;
            }
        }

        false
    }

    #[inline(always)]
    pub fn in_check(&self) -> bool {
        let ksq = self.king_square(self.side_to_move);
        self.is_square_attacked(ksq, !self.side_to_move)
    }

    #[inline(always)]
    pub fn checkers(&self) -> Bitboard {
        let ksq = self.king_square(self.side_to_move);
        let them = !self.side_to_move;
        let pawns = self.pieces[Piece::new(them, PieceType::Pawn)];
        let knights = self.pieces[Piece::new(them, PieceType::Knight)];
        let queens = self.pieces[Piece::new(them, PieceType::Queen)];
        let bishops_queens = self.pieces[Piece::new(them, PieceType::Bishop)] | queens;
        let rooks_queens = self.pieces[Piece::new(them, PieceType::Rook)] | queens;
        let king = self.pieces[Piece::new(them, PieceType::King)];
        let mut res = (pawn_attacks(self.side_to_move, ksq) & pawns) | (knight_attacks(ksq) & knights) | (king_attacks(ksq) & king);
        if !bishops_queens.is_empty() || !rooks_queens.is_empty() {
            let tables = crate::attacks::slider_tables();
            if !bishops_queens.is_empty() {
                res |= tables.bishop_attacks(ksq, self.occupied) & bishops_queens;
            }
            if !rooks_queens.is_empty() {
                res |= tables.rook_attacks(ksq, self.occupied) & rooks_queens;
            }
        }
        res
    }

    #[inline(always)]
    fn slider_blockers(&self, sliders_bq: Bitboard, sliders_rq: Bitboard, ksq: Square, filter: Bitboard) -> Bitboard {
        if !ksq.is_valid() {
            return Bitboard::EMPTY;
        }
        let mut snipers = (BISHOP_RAYS[ksq as usize] & sliders_bq) | (ROOK_RAYS[ksq as usize] & sliders_rq);
        let mut result = Bitboard::EMPTY;
        while !snipers.is_empty() {
            let sniper = snipers.pop_lsb();
            let blockers = BETWEEN[sniper as usize][ksq as usize] & self.occupied;
            if blockers.count() == 1 {
                result |= blockers & filter;
            }
        }
        result
    }

    #[inline(always)]
    pub fn pinned_pieces(&self, color: Color) -> Bitboard {
        let ksq = self.king_square(color);
        let them = !color;
        let queens = self.pieces[Piece::new(them, PieceType::Queen)];
        let bq = self.pieces[Piece::new(them, PieceType::Bishop)] | queens;
        let rq = self.pieces[Piece::new(them, PieceType::Rook)] | queens;
        self.slider_blockers(bq, rq, ksq, self.occupied_co[color])
    }

    #[inline(always)]
    pub fn discovered_check_candidates(&self) -> Bitboard {
        let us = self.side_to_move;
        let ksq = self.king_square(!us);
        let queens = self.pieces[Piece::new(us, PieceType::Queen)];
        let bq = self.pieces[Piece::new(us, PieceType::Bishop)] | queens;
        let rq = self.pieces[Piece::new(us, PieceType::Rook)] | queens;
        self.slider_blockers(bq, rq, ksq, self.occupied_co[us])
    }

    pub fn is_pseudo_legal(&self, m: Move) -> bool {
        if m == Move::NULL {
            return false;
        }

        let from = m.from();
        let to = m.to();
        let piece = self.piece_on[from];

        if piece == Piece::None || piece.color() != self.side_to_move {
            return false;
        }

        let us = self.side_to_move;
        let them = !us;
        let dest_piece = self.piece_on[to];

        if dest_piece != Piece::None && dest_piece.color() == us {
            return false;
        }

        match m.move_type() {
            MoveType::Normal => {
                let pt = piece.piece_type();
                match pt {
                    PieceType::Pawn => {
                        let (forward, start_rank, promo_rank) = match us {
                            Color::White => (8i8, 1u8, 7u8),
                            Color::Black => (-8i8, 6u8, 0u8),
                        };

                        if to.rank() == promo_rank {
                            return false;
                        }

                        if dest_piece == Piece::None {
                            if to as i8 == from as i8 + forward {
                                return true;
                            }
                            if from.rank() == start_rank
                                && to as i8 == from as i8 + forward * 2
                                && self.piece_on[Square::new((from as i8 + forward) as u8)] == Piece::None
                            {
                                return true;
                            }
                            false
                        } else {
                            pawn_attacks(us, from).contains(to)
                        }
                    }
                    PieceType::Knight => knight_attacks(from).contains(to),
                    PieceType::Bishop => crate::attacks::slider_tables().bishop_attacks(from, self.occupied).contains(to),
                    PieceType::Rook => crate::attacks::slider_tables().rook_attacks(from, self.occupied).contains(to),
                    PieceType::Queen => {
                        let tables = crate::attacks::slider_tables();
                        (tables.bishop_attacks(from, self.occupied) | tables.rook_attacks(from, self.occupied)).contains(to)
                    }
                    PieceType::King => king_attacks(from).contains(to),
                    PieceType::None => false,
                }
            }
            MoveType::Promotion => {
                if piece.piece_type() != PieceType::Pawn {
                    return false;
                }
                let promo_rank = if us == Color::White { 7 } else { 0 };
                if to.rank() != promo_rank {
                    return false;
                }

                let forward = if us == Color::White { 8i8 } else { -8i8 };
                if dest_piece == Piece::None {
                    to as i8 == from as i8 + forward
                } else {
                    pawn_attacks(us, from).contains(to)
                }
            }
            MoveType::EnPassant => {
                if piece.piece_type() != PieceType::Pawn || to != self.ep_square {
                    return false;
                }
                let cap_sq = Square::from_coords(to.file(), from.rank());
                self.piece_on[cap_sq] == Piece::new(them, PieceType::Pawn) && pawn_attacks(us, from).contains(to)
            }
            MoveType::Castling => {
                if piece.piece_type() != PieceType::King {
                    return false;
                }
                let occ = self.occupied;
                match (us, from, to) {
                    (Color::White, Square::E1, Square::G1) => {
                        (self.castling_rights & Self::CASTLE_WK) != 0
                            && (occ.0 & ((1u64 << Square::F1 as u8) | (1u64 << Square::G1 as u8))) == 0
                            && !self.is_square_attacked(Square::E1, Color::Black)
                            && !self.is_square_attacked(Square::F1, Color::Black)
                            && !self.is_square_attacked(Square::G1, Color::Black)
                    }
                    (Color::White, Square::E1, Square::C1) => {
                        (self.castling_rights & Self::CASTLE_WQ) != 0
                            && (occ.0 & ((1u64 << Square::B1 as u8) | (1u64 << Square::C1 as u8) | (1u64 << Square::D1 as u8))) == 0
                            && !self.is_square_attacked(Square::E1, Color::Black)
                            && !self.is_square_attacked(Square::D1, Color::Black)
                            && !self.is_square_attacked(Square::C1, Color::Black)
                    }
                    (Color::Black, Square::E8, Square::G8) => {
                        (self.castling_rights & Self::CASTLE_BK) != 0
                            && (occ.0 & ((1u64 << Square::F8 as u8) | (1u64 << Square::G8 as u8))) == 0
                            && !self.is_square_attacked(Square::E8, Color::White)
                            && !self.is_square_attacked(Square::F8, Color::White)
                            && !self.is_square_attacked(Square::G8, Color::White)
                    }
                    (Color::Black, Square::E8, Square::C8) => {
                        (self.castling_rights & Self::CASTLE_BQ) != 0
                            && (occ.0 & ((1u64 << Square::B8 as u8) | (1u64 << Square::C8 as u8) | (1u64 << Square::D8 as u8))) == 0
                            && !self.is_square_attacked(Square::E8, Color::White)
                            && !self.is_square_attacked(Square::D8, Color::White)
                            && !self.is_square_attacked(Square::C8, Color::White)
                    }
                    _ => false,
                }
            }
        }
    }

    #[inline(always)]
    pub fn gives_direct_check(&self, m: Move) -> bool {
        let us = self.side_to_move;
        let ksq = self.king_square(!us);
        let from = m.from();
        let to = m.to();
        let occ = (self.occupied ^ Bitboard::from_square(from)) | Bitboard::from_square(to);

        if m.move_type() == MoveType::Castling {
            let (rook_from, rook_to) = match to {
                Square::G1 => (Square::H1, Square::F1),
                Square::C1 => (Square::A1, Square::D1),
                Square::G8 => (Square::H8, Square::F8),
                Square::C8 => (Square::A8, Square::D8),
                _ => return false,
            };
            let rook_occ = (occ ^ Bitboard::from_square(rook_from)) | Bitboard::from_square(rook_to);
            return crate::attacks::slider_tables().rook_attacks(rook_to, rook_occ).contains(ksq);
        }

        let pt = if m.move_type() == MoveType::Promotion {
            m.promo_type()
        } else {
            self.piece_on[from].piece_type()
        };

        match pt {
            PieceType::Knight => knight_attacks(to).contains(ksq),
            PieceType::Bishop => crate::attacks::slider_tables().bishop_attacks(to, occ).contains(ksq),
            PieceType::Rook => crate::attacks::slider_tables().rook_attacks(to, occ).contains(ksq),
            PieceType::Queen => {
                let tables = crate::attacks::slider_tables();
                (tables.bishop_attacks(to, occ) | tables.rook_attacks(to, occ)).contains(ksq)
            }
            PieceType::Pawn => pawn_attacks(us, to).contains(ksq),
            _ => false,
        }
    }

    #[inline(always)]
    pub fn check_squares(&self) -> [Bitboard; 6] {
        let us = self.side_to_move;
        let ksq = self.king_square(!us);
        let tables = crate::attacks::slider_tables();
        let bishop = tables.bishop_attacks(ksq, self.occupied);
        let rook = tables.rook_attacks(ksq, self.occupied);

        let mut squares = [Bitboard::EMPTY; 6];
        squares[PieceType::Pawn as usize] = pawn_attacks(!us, ksq);
        squares[PieceType::Knight as usize] = knight_attacks(ksq);
        squares[PieceType::Bishop as usize] = bishop;
        squares[PieceType::Rook as usize] = rook;
        squares[PieceType::Queen as usize] = bishop | rook;
        squares
    }

    #[inline(always)]
    pub fn gives_check_with(&self, m: Move, check_squares: &[Bitboard; 6]) -> bool {
        if m.move_type() == MoveType::Castling || m.move_type() == MoveType::Promotion {
            return self.gives_direct_check(m);
        }

        let pt = self.piece_on[m.from()].piece_type();
        pt != PieceType::None && check_squares[pt as usize].contains(m.to())
    }

    pub fn is_legal(&self, m: Move) -> bool {
        let us = self.side_to_move;
        self.is_legal_with(m, self.checkers(), self.pinned_pieces(us))
    }

    #[inline(always)]
    pub fn is_legal_with(&self, m: Move, checkers: Bitboard, pinned: Bitboard) -> bool {
        let us = self.side_to_move;
        let them = !us;
        let from = m.from();
        let to = m.to();
        let moving_piece = self.piece_on[from];
        let ksq = self.king_square(us);

        if m.move_type() == MoveType::Castling {
            return true;
        }

        let num_checkers = checkers.count();
        if num_checkers > 1 {
            if moving_piece.piece_type() != PieceType::King {
                return false;
            }
        } else if num_checkers == 1 && moving_piece.piece_type() != PieceType::King {
            let checker_sq = checkers.lsb();
            let ep_takes_checker = m.move_type() == MoveType::EnPassant && Square::from_coords(to.file(), from.rank()) == checker_sq;
            if !ep_takes_checker && !((BETWEEN[ksq as usize][checker_sq as usize] | checkers).contains(to)) {
                return false;
            }
        }

        if moving_piece.piece_type() == PieceType::King {
            let opp_pawns = self.pieces[Piece::new(them, PieceType::Pawn)];
            if !(pawn_attacks(us, to) & opp_pawns).is_empty() {
                return false;
            }
            let opp_knights = self.pieces[Piece::new(them, PieceType::Knight)];
            if !(knight_attacks(to) & opp_knights).is_empty() {
                return false;
            }
            let opp_king = self.pieces[Piece::new(them, PieceType::King)];
            if !(king_attacks(to) & opp_king).is_empty() {
                return false;
            }
            let occ = self.occupied ^ Bitboard::from_square(ksq);
            let queens = self.pieces[Piece::new(them, PieceType::Queen)];
            let opp_bishops_queens = self.pieces[Piece::new(them, PieceType::Bishop)] | queens;
            let opp_rooks_queens = self.pieces[Piece::new(them, PieceType::Rook)] | queens;
            if !opp_bishops_queens.is_empty() || !opp_rooks_queens.is_empty() {
                let tables = crate::attacks::slider_tables();
                if !opp_bishops_queens.is_empty() && !(tables.bishop_attacks(to, occ) & opp_bishops_queens).is_empty() {
                    return false;
                }
                if !opp_rooks_queens.is_empty() && !(tables.rook_attacks(to, occ) & opp_rooks_queens).is_empty() {
                    return false;
                }
            }
            return true;
        }

        if m.move_type() == MoveType::EnPassant {
            let cap_sq = Square::from_coords(to.file(), from.rank());
            if self.piece_on[cap_sq] != Piece::new(them, PieceType::Pawn) {
                return false;
            }

            let mut occ = self.occupied;
            occ.clear(from);
            occ.clear(cap_sq);
            occ.set(to);

            let queens = self.pieces[Piece::new(them, PieceType::Queen)];
            let opp_bishops_queens = self.pieces[Piece::new(them, PieceType::Bishop)] | queens;
            let opp_rooks_queens = self.pieces[Piece::new(them, PieceType::Rook)] | queens;
            let tables = crate::attacks::slider_tables();
            return (tables.bishop_attacks(ksq, occ) & opp_bishops_queens).is_empty()
                && (tables.rook_attacks(ksq, occ) & opp_rooks_queens).is_empty();
        }

        if pinned.contains(from) && !LINE[from as usize][ksq as usize].contains(to) {
            return false;
        }

        true
    }

    pub fn draw_by_material(&self) -> bool {
        let pawns = self.pieces[Piece::WhitePawn] | self.pieces[Piece::BlackPawn];
        let rooks = self.pieces[Piece::WhiteRook] | self.pieces[Piece::BlackRook];
        let queens = self.pieces[Piece::WhiteQueen] | self.pieces[Piece::BlackQueen];
        if !(pawns | rooks | queens).is_empty() {
            return false;
        }

        let count = self.occupied.count();
        if count <= 2 {
            return true;
        }
        if count == 3 {
            let knights = self.pieces[Piece::WhiteKnight] | self.pieces[Piece::BlackKnight];
            let bishops = self.pieces[Piece::WhiteBishop] | self.pieces[Piece::BlackBishop];
            if !(knights | bishops).is_empty() {
                return true;
            }
        }
        if count == 4 {
            let w_bishops = self.pieces[Piece::WhiteBishop];
            let b_bishops = self.pieces[Piece::BlackBishop];
            if w_bishops.count() == 1 && b_bishops.count() == 1 {
                let light_squares = Bitboard(0x55AA55AA55AA55AAu64);
                let w_light = !(w_bishops & light_squares).is_empty();
                let b_light = !(b_bishops & light_squares).is_empty();
                if w_light == b_light {
                    return true;
                }
            }
        }
        false
    }

    #[inline(always)]
    pub fn is_draw(&self) -> bool {
        self.is_repetition()
            || (self.halfmove_clock >= 100
                && (!self.in_check() || crate::movegen::generate_legal_moves(self).count > 0))
            || (self.occupied.count() <= 4 && self.draw_by_material())
    }

    #[inline(always)]
    pub fn opponent_pawn_threats(&self) -> Bitboard {
        let them = !self.side_to_move;
        let pawns = self.pieces[Piece::new(them, PieceType::Pawn)];
        match them {
            Color::White => (pawns & !Bitboard(0x8080808080808080u64)) << 9 | (pawns & !Bitboard(0x0101010101010101u64)) << 7,
            Color::Black => (pawns & !Bitboard(0x8080808080808080u64)) >> 7 | (pawns & !Bitboard(0x0101010101010101u64)) >> 9,
        }
    }

    #[allow(dead_code)]
    pub fn opponent_threats(&self) -> Bitboard {
        let them = !self.side_to_move;
        let mut threats = self.opponent_pawn_threats();

        let mut knights = self.pieces[Piece::new(them, PieceType::Knight)];
        while !knights.is_empty() {
            threats |= knight_attacks(knights.pop_lsb());
        }

        let occ = self.occupied;
        let tables = crate::attacks::slider_tables();
        let mut bishops_queens = self.pieces[Piece::new(them, PieceType::Bishop)] | self.pieces[Piece::new(them, PieceType::Queen)];
        while !bishops_queens.is_empty() {
            threats |= tables.bishop_attacks(bishops_queens.pop_lsb(), occ);
        }

        let mut rooks_queens = self.pieces[Piece::new(them, PieceType::Rook)] | self.pieces[Piece::new(them, PieceType::Queen)];
        while !rooks_queens.is_empty() {
            threats |= tables.rook_attacks(rooks_queens.pop_lsb(), occ);
        }

        threats |= king_attacks(self.king_square(them));
        threats
    }

    #[inline(always)]
    pub fn is_repetition(&self) -> bool {
        let count = self.hist_len;
        if count < 4 || self.halfmove_clock < 4 {
            return false;
        }

        let max_steps = (self.halfmove_clock as usize).min(count);
        let mut earlier_reps = 0;
        let mut i = 2;
        while i <= max_steps {
            let idx = count - i;
            if self.history[idx] == self.hash {
                // 2fold inside search tree 3fold across root
                if idx >= self.root_ply || earlier_reps > 0 {
                    return true;
                }
                earlier_reps += 1;
            }
            i += 2;
        }

        false
    }

    pub fn upcoming_repetition(&self) -> bool {
        let count = self.hist_len;
        let max_steps = (self.halfmove_clock as usize).min(count);
        if max_steps < 3 {
            return false;
        }

        let current_key = self.hash;
        let mut index = count - 1;
        let cuckoo = crate::zobrist::cuckoo();

        let mut compared_ply = 3;
        while compared_ply <= max_steps {
            index -= 2;

            let diff = current_key ^ self.history[index];
            let mut c_idx = crate::zobrist::h1(diff);

            if cuckoo.keys[c_idx] != diff {
                c_idx = crate::zobrist::h2(diff);
                if cuckoo.keys[c_idx] != diff {
                    compared_ply += 2;
                    continue;
                }
            }

            let sq1 = cuckoo.sq_a[c_idx];
            let sq2 = cuckoo.sq_b[c_idx];
            if (BETWEEN[sq1 as usize][sq2 as usize] & self.occupied).is_empty() {
                let p1 = self.piece_on[sq1];
                let (from, to) = if p1 != Piece::None && p1.color() == self.side_to_move {
                    (sq1, sq2)
                } else {
                    (sq2, sq1)
                };

                if self.piece_on[to] == Piece::None {
                    let m = Move::new(from, to, PieceType::None, MoveType::Normal);
                    if self.is_pseudo_legal(m) && self.is_legal(m) {
                        if index >= self.root_ply {
                            return true;
                        }
                        let repeated_key = self.history[index];
                        let mut j = index;
                        while j >= 2 {
                            j -= 2;
                            if self.history[j] == repeated_key {
                                return true;
                            }
                        }
                    }
                }
            }

            compared_ply += 2;
        }

        false
    }
}