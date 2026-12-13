use super::{Board, castling_rook_squares};
use crate::bitboard::Bitboard;
use crate::nnue::{Accumulator, FeatureBases, ThreatAccumulator};
use crate::types::{Color, Move, MoveType, Piece, PieceType, Square};

// above this many pending non null moves a full threat refresh is cheaper
const THREAT_INCREMENTAL_LIMIT: usize = 4;

impl Board {
    pub fn reset_accumulator_stack(&mut self) {
        self.acc_depth = 0;
        self.acc_meta[0].dirty = [true, true];
        self.acc_meta[0].refresh = [false, false];
        let phase = if self.has_phase_buckets {
            crate::nnue::psq_phase(self.non_pawn_material)
        } else {
            0
        };
        self.acc_meta[0].bases = FeatureBases::from_kings(self.king_square(Color::White), self.king_square(Color::Black), phase);
        self.threat_meta[0].dirty = true;
    }

    #[inline(always)]
    #[allow(dead_code)]
    pub fn accumulator(&mut self) -> &mut Accumulator {
        self.ensure_accumulator_ready();
        &mut self.acc_vals[self.acc_depth]
    }

    #[inline(always)]
    pub fn accumulator_immut(&self) -> &Accumulator {
        &self.acc_vals[self.acc_depth]
    }

    pub fn refresh_accumulator(&mut self) {
        let w_ksq = self.king_square(Color::White);
        let b_ksq = self.king_square(Color::Black);
        let pieces = self.pieces;
        let d = self.acc_depth;

        let net = crate::nnue::network();
        let phase = if net.has_phase_buckets {
            crate::nnue::psq_phase(self.non_pawn_material)
        } else {
            0
        };
        let bases = FeatureBases::from_kings(w_ksq, b_ksq, phase);

        crate::nnue::refresh_side_with_finny(
            &mut self.finny[0][bases.bucket(0)][bases.mirrored(0) as usize],
            &pieces,
            &bases,
            0,
            net,
            &mut self.acc_vals[d].vals[0],
        );
        crate::nnue::refresh_side_with_finny(
            &mut self.finny[1][bases.bucket(1)][bases.mirrored(1) as usize],
            &pieces,
            &bases,
            1,
            net,
            &mut self.acc_vals[d].vals[1],
        );

        self.acc_meta[d].dirty = [false, false];
        self.acc_meta[d].refresh = [false, false];
        self.acc_meta[d].bases = bases;

        self.threat_vals[d] = ThreatAccumulator::new();
        self.threat_meta[d].threat_base = [d, d];
        self.threat_meta[d].dirty = true;
        self.threat_meta[d].threat_king_mirrored = [w_ksq.file() >= 4, b_ksq.file() >= 4];
        self.threat_meta[d].last_move = Move::NULL;
        self.threat_meta[d].last_captured = Piece::None;
        self.refresh_threats();
    }

    #[inline(always)]
    pub fn ensure_accumulator_ready(&mut self) {
        let d = self.acc_depth;
        if !self.acc_meta[d].dirty[0] && !self.acc_meta[d].dirty[1] {
            return;
        }
        self.ensure_accumulator_ready_slow();
    }

    #[inline(never)]
    fn ensure_accumulator_ready_slow(&mut self) {
        let d = self.acc_depth;
        let net = crate::nnue::network();
        for side in 0..2 {
            if !self.acc_meta[d].dirty[side] {
                continue;
            }

            let mut anc = d;
            while anc > 0 && self.acc_meta[anc].dirty[side] && !self.acc_meta[anc].refresh[side] {
                anc -= 1;
            }

            if self.acc_meta[anc].dirty[side] {
                let bases = if anc == 0 {
                    let phase = if net.has_phase_buckets {
                        crate::nnue::psq_phase(self.non_pawn_material)
                    } else {
                        0
                    };
                    let b = FeatureBases::from_kings(self.king_square(Color::White), self.king_square(Color::Black), phase);
                    self.acc_meta[d].bases = b;
                    b
                } else {
                    self.acc_meta[d].bases
                };
                let bucket = bases.bucket(side);
                let mirrored = bases.mirrored(side);
                let pieces = self.pieces;
                crate::nnue::refresh_side_with_finny(
                    &mut self.finny[side][bucket][mirrored as usize],
                    &pieces,
                    &bases,
                    side,
                    net,
                    &mut self.acc_vals[d].vals[side],
                );
                self.acc_meta[d].dirty[side] = false;
            } else {
                if anc < d {
                    self.acc_meta[anc + 1].delta.prefetch_side(net, side);
                }
                for k in (anc + 1)..=d {
                    let delta = self.acc_meta[k].delta;
                    let (left, right) = self.acc_vals.split_at_mut(k);
                    if k < d {
                        self.acc_meta[k + 1].delta.prefetch_side(net, side);
                    }
                    right[0].apply_delta_from_side(&left[k - 1], side, &delta, net);
                    self.acc_meta[k].dirty[side] = false;
                }
            }
        }
    }

    pub fn refresh_threats(&mut self) {
        let Some(ml) = crate::nnue::network().multilayer.as_deref() else {
            let w_ksq = self.king_square(Color::White);
            let b_ksq = self.king_square(Color::Black);
            let d = self.acc_depth;
            self.threat_vals[d] = ThreatAccumulator::new();
            self.threat_meta[d].threat_base = [d, d];
            self.threat_meta[d].dirty = false;
            self.threat_meta[d].threat_king_mirrored = [w_ksq.file() >= 4, b_ksq.file() >= 4];
            self.threat_meta[d].last_move = Move::NULL;
            self.threat_meta[d].last_captured = Piece::None;
            return;
        };
        let Some(weights) = ml.threat_weights.as_deref() else {
            let w_ksq = self.king_square(Color::White);
            let b_ksq = self.king_square(Color::Black);
            let d = self.acc_depth;
            self.threat_meta[d].threat_base = [d, d];
            self.threat_meta[d].dirty = false;
            self.threat_meta[d].threat_king_mirrored = [w_ksq.file() >= 4, b_ksq.file() >= 4];
            self.threat_meta[d].last_move = Move::NULL;
            self.threat_meta[d].last_captured = Piece::None;
            return;
        };

        let mut lists_buf = std::mem::MaybeUninit::<[crate::nnue::ThreatList; 2]>::uninit();
        let lists = crate::nnue::ThreatList::init_pair(&mut lists_buf);
        let mirrored = [self.king_square(Color::White).file() >= 4, self.king_square(Color::Black).file() >= 4];

        crate::nnue::collect_threats_both_unsorted(self, [true, true], lists);
        if weights.has_pawn_pairs {
            crate::pawn_pairs::collect_pawn_pairs_both(self, [true, true], crate::nnue::TOTAL_THREATS, lists);
        }

        let d = self.acc_depth;
        self.threat_meta[d].threat_base = [d, d];

        for side in 0..2 {
            self.threat_vals[d].refresh_side(side, &lists[side], weights);
            self.threat_meta[d].threat_king_mirrored[side] = mirrored[side];
        }
        self.threat_meta[d].dirty = false;
        self.threat_meta[d].last_move = Move::NULL;
        self.threat_meta[d].last_captured = Piece::None;
    }

    #[inline(never)]
    fn update_threat_frame_step(&mut self, src_idx: usize, dst_idx: usize, m: Move, captured: Piece, weights: &crate::nnue::ThreatWeights) {
        let src_base = self.threat_meta[src_idx].threat_base;
        let mirrored = [self.king_square(Color::White).file() >= 4, self.king_square(Color::Black).file() >= 4];
        let prev_mirrored = self.threat_meta[src_idx].threat_king_mirrored;
        let need_inc = [mirrored[0] == prev_mirrored[0], mirrored[1] == prev_mirrored[1]];

        let mut subs_buf = std::mem::MaybeUninit::<[crate::nnue::ThreatList; 2]>::uninit();
        let mut adds_buf = std::mem::MaybeUninit::<[crate::nnue::ThreatList; 2]>::uninit();
        let subs = crate::nnue::ThreatList::init_pair(&mut subs_buf);
        let adds = crate::nnue::ThreatList::init_pair(&mut adds_buf);

        if need_inc[0] || need_inc[1] {
            let changed = self.move_changed_squares(m);
            let occ_after = self.occupied;
            let occ_before = self.occupancy_before(m, captured);
            let scan = crate::nnue::SharedThreatScan::new(self);

            let from = m.from();
            let to = m.to();
            let move_type = m.move_type();
            let moved_now = self.piece_on[to];
            let is_quiet_king = move_type == MoveType::Normal && captured == Piece::None && moved_now.piece_type() == PieceType::King;

            if !is_quiet_king {
                crate::nnue::append_changed_square_threats_both(self, &scan, changed, need_inc, adds);
            }
            let slider_cache = crate::nnue::collect_xray_threat_diffs_both(self, &scan, changed, occ_before, occ_after, need_inc, subs, adds);

            if !is_quiet_king {
                let mut before_entries = [(Square::None, Piece::None); 2];
                let mut before_len = 0usize;
                match move_type {
                    MoveType::Normal => {
                        if moved_now.piece_type() != PieceType::King {
                            before_entries[before_len] = (from, moved_now);
                            before_len += 1;
                        }
                        if captured != Piece::None {
                            before_entries[before_len] = (to, captured);
                            before_len += 1;
                        }
                    }
                    MoveType::Promotion => {
                        before_entries[before_len] = (from, Piece::new(moved_now.color(), PieceType::Pawn));
                        before_len += 1;
                        if captured != Piece::None {
                            before_entries[before_len] = (to, captured);
                            before_len += 1;
                        }
                    }
                    MoveType::EnPassant => {
                        before_entries[before_len] = (from, moved_now);
                        before_len += 1;
                        let cap_sq = Square::from_coords(to.file(), from.rank());
                        before_entries[before_len] = (cap_sq, Piece::new(!moved_now.color(), PieceType::Pawn));
                        before_len += 1;
                    }
                    MoveType::Castling => {
                        let (rook_from, rook_to) = castling_rook_squares(to);
                        before_entries[before_len] = (rook_from, self.piece_on[rook_to]);
                        before_len += 1;
                    }
                }

                if before_len > 0 {
                    crate::nnue::append_before_changed_square_threats_both(
                        self,
                        &scan,
                        changed,
                        occ_before,
                        &before_entries,
                        before_len,
                        &slider_cache,
                        need_inc,
                        subs,
                    );
                }

                if weights.has_pawn_pairs {
                    let moving_before = if move_type == MoveType::Promotion {
                        Piece::new(moved_now.color(), PieceType::Pawn)
                    } else {
                        moved_now
                    };
                    if moving_before.piece_type() == PieceType::Pawn || captured.piece_type() == PieceType::Pawn {
                        crate::pawn_pairs::append_move_pawn_pair_diffs(
                            self,
                            m,
                            moving_before,
                            captured,
                            true,
                            scan.masks,
                            need_inc,
                            crate::nnue::TOTAL_THREATS,
                            subs,
                            adds,
                        );
                    }
                }
            }
        }

        for side in 0..2 {
            if need_inc[side] {
                if subs[side].is_empty() && adds[side].is_empty() {
                    self.threat_meta[dst_idx].threat_base[side] = src_base[side];
                } else {
                    let (left, right) = self.threat_vals.split_at_mut(dst_idx);
                    if side == 0 && need_inc[1] && subs[0].as_slice().len() + adds[0].as_slice().len() <= 8 && (!subs[1].is_empty() || !adds[1].is_empty()) {
                        crate::nnue::prefetch_threat_delta(weights, subs[1].as_slice(), adds[1].as_slice());
                    }
                    right[0].apply_lists_from(&left[src_base[side]], side, weights, subs[side].as_slice(), adds[side].as_slice());
                    self.threat_meta[dst_idx].threat_base[side] = dst_idx;
                }
            } else {
                let mut full_buf = std::mem::MaybeUninit::<crate::nnue::ThreatList>::uninit();
                let full = crate::nnue::ThreatList::init_one(&mut full_buf);
                crate::nnue::collect_threats_unsorted(self, Color::from_index(side), full);
                if weights.has_pawn_pairs {
                    crate::pawn_pairs::collect_pawn_pairs_side(self, Color::from_index(side), crate::nnue::TOTAL_THREATS, full);
                }
                self.threat_vals[dst_idx].refresh_side(side, full, weights);
                self.threat_meta[dst_idx].threat_base[side] = dst_idx;
            }
            self.threat_meta[dst_idx].threat_king_mirrored[side] = mirrored[side];
        }
        self.threat_meta[dst_idx].dirty = false;
    }

    // assumes board is at the position before move m leaves board after m
    #[inline(never)]
    fn update_threat_frame_step_pre(&mut self, src_idx: usize, dst_idx: usize, m: Move, captured: Piece, weights: &crate::nnue::ThreatWeights) {
        let src_base = self.threat_meta[src_idx].threat_base;
        let moving_piece = self.piece_on[m.from()];
        let mut mirrored = [self.king_square(Color::White).file() >= 4, self.king_square(Color::Black).file() >= 4];
        if moving_piece.piece_type() == PieceType::King {
            mirrored[moving_piece.color() as usize] = m.to().file() >= 4;
        }
        let prev_mirrored = self.threat_meta[src_idx].threat_king_mirrored;
        let need_inc = [mirrored[0] == prev_mirrored[0], mirrored[1] == prev_mirrored[1]];

        let mut subs_buf = std::mem::MaybeUninit::<[crate::nnue::ThreatList; 2]>::uninit();
        let mut adds_buf = std::mem::MaybeUninit::<[crate::nnue::ThreatList; 2]>::uninit();
        let subs = crate::nnue::ThreatList::init_pair(&mut subs_buf);
        let adds = crate::nnue::ThreatList::init_pair(&mut adds_buf);

        let move_type = m.move_type();
        let is_quiet_normal = captured == Piece::None && move_type == MoveType::Normal;
        let is_quiet_king = is_quiet_normal && moving_piece.piece_type() == PieceType::King;

        if need_inc[0] || need_inc[1] {
            let changed = self.move_changed_squares(m);
            let occ_before = self.occupied;
            let mut scan = crate::nnue::SharedThreatScan::new(self);

            if !is_quiet_king {
                crate::nnue::append_changed_square_threats_both(self, &scan, changed, need_inc, subs);

                if weights.has_pawn_pairs && (moving_piece.piece_type() == PieceType::Pawn || captured.piece_type() == PieceType::Pawn) {
                    crate::pawn_pairs::append_move_pawn_pair_diffs(
                        self,
                        m,
                        moving_piece,
                        captured,
                        false,
                        scan.masks,
                        need_inc,
                        crate::nnue::TOTAL_THREATS,
                        subs,
                        adds,
                    );
                }
            }

            self.toggle_pieces_forward(m, captured);

            if !is_quiet_normal {
                scan.refresh_pieces(self);
            }

            if !is_quiet_king {
                crate::nnue::append_changed_square_threats_both(self, &scan, changed, need_inc, adds);
            }
            let occ_after = self.occupied;
            let _ = crate::nnue::collect_xray_threat_diffs_both(self, &scan, changed, occ_before, occ_after, need_inc, subs, adds);
        } else {
            self.toggle_pieces_forward(m, captured);
        }

        for side in 0..2 {
            if need_inc[side] {
                if subs[side].is_empty() && adds[side].is_empty() {
                    self.threat_meta[dst_idx].threat_base[side] = src_base[side];
                } else {
                    let (left, right) = self.threat_vals.split_at_mut(dst_idx);
                    if side == 0 && need_inc[1] && subs[0].as_slice().len() + adds[0].as_slice().len() <= 8 && (!subs[1].is_empty() || !adds[1].is_empty()) {
                        crate::nnue::prefetch_threat_delta(weights, subs[1].as_slice(), adds[1].as_slice());
                    }
                    right[0].apply_lists_from(&left[src_base[side]], side, weights, subs[side].as_slice(), adds[side].as_slice());
                    self.threat_meta[dst_idx].threat_base[side] = dst_idx;
                }
            } else {
                let mut full_buf = std::mem::MaybeUninit::<crate::nnue::ThreatList>::uninit();
                let full = crate::nnue::ThreatList::init_one(&mut full_buf);
                crate::nnue::collect_threats_unsorted(self, Color::from_index(side), full);
                if weights.has_pawn_pairs {
                    crate::pawn_pairs::collect_pawn_pairs_side(self, Color::from_index(side), crate::nnue::TOTAL_THREATS, full);
                }
                self.threat_vals[dst_idx].refresh_side(side, full, weights);
                self.threat_meta[dst_idx].threat_base[side] = dst_idx;
            }
            self.threat_meta[dst_idx].threat_king_mirrored[side] = mirrored[side];
        }
        self.threat_meta[dst_idx].dirty = false;
    }

    #[inline(always)]
    pub fn ensure_threats_ready(&mut self) {
        let d = self.acc_depth;
        if !self.threat_meta[d].dirty {
            return;
        }
        self.ensure_threats_ready_slow();
    }

    #[inline(never)]
    fn ensure_threats_ready_slow(&mut self) {
        let d = self.acc_depth;
        let Some(ml) = crate::nnue::network().multilayer.as_deref() else {
            let w_ksq = self.king_square(Color::White);
            let b_ksq = self.king_square(Color::Black);
            self.threat_vals[d] = ThreatAccumulator::new();
            self.threat_meta[d].threat_base = [d, d];
            self.threat_meta[d].dirty = false;
            self.threat_meta[d].threat_king_mirrored = [w_ksq.file() >= 4, b_ksq.file() >= 4];
            return;
        };
        let Some(weights) = ml.threat_weights.as_deref() else {
            let w_ksq = self.king_square(Color::White);
            let b_ksq = self.king_square(Color::Black);
            self.threat_meta[d].threat_base = [d, d];
            self.threat_meta[d].dirty = false;
            self.threat_meta[d].threat_king_mirrored = [w_ksq.file() >= 4, b_ksq.file() >= 4];
            return;
        };

        let mut anc = d;
        let mut non_null_count = 0usize;
        while anc > 0 && self.threat_meta[anc].dirty {
            if self.threat_meta[anc].last_move != Move::NULL {
                non_null_count += 1;
            }
            anc -= 1;
        }

        if self.threat_meta[anc].dirty || non_null_count >= THREAT_INCREMENTAL_LIMIT {
            self.refresh_threats();
            return;
        }

        if non_null_count == 0 {
            let prev_base = self.threat_meta[anc].threat_base;
            let prev_mirrored = self.threat_meta[anc].threat_king_mirrored;
            for k in (anc + 1)..=d {
                self.threat_meta[k].threat_base = prev_base;
                self.threat_meta[k].threat_king_mirrored = prev_mirrored;
                self.threat_meta[k].dirty = false;
            }
            return;
        }

        // advance past leading null moves without touching the board
        while anc < d && self.threat_meta[anc + 1].last_move == Move::NULL {
            let prev_base = self.threat_meta[anc].threat_base;
            let prev_mirrored = self.threat_meta[anc].threat_king_mirrored;
            anc += 1;
            self.threat_meta[anc].threat_base = prev_base;
            self.threat_meta[anc].threat_king_mirrored = prev_mirrored;
            self.threat_meta[anc].dirty = false;
        }

        let mut last_non_null = d;
        while last_non_null > anc && self.threat_meta[last_non_null].last_move == Move::NULL {
            last_non_null -= 1;
        }

        if last_non_null == anc + 1 {
            let m = self.threat_meta[last_non_null].last_move;
            let cap = self.threat_meta[last_non_null].last_captured;
            self.update_threat_frame_step(anc, last_non_null, m, cap, weights);
            let base = self.threat_meta[last_non_null].threat_base;
            let mirrored = self.threat_meta[last_non_null].threat_king_mirrored;
            for k in (last_non_null + 1)..=d {
                self.threat_meta[k].threat_base = base;
                self.threat_meta[k].threat_king_mirrored = mirrored;
                self.threat_meta[k].dirty = false;
            }
            return;
        }

        // if both kings crossed the mirror file a full refresh avoids rollback+replay
        let prev_mirrored = self.threat_meta[anc].threat_king_mirrored;
        let w_mirrored = self.king_square(Color::White).file() >= 4;
        let b_mirrored = self.king_square(Color::Black).file() >= 4;
        if w_mirrored != prev_mirrored[0] && b_mirrored != prev_mirrored[1] {
            self.refresh_threats();
            return;
        }

        for k in ((anc + 1)..=last_non_null).rev() {
            let m = self.threat_meta[k].last_move;
            if m != Move::NULL {
                let cap = self.threat_meta[k].last_captured;
                self.toggle_pieces_backward(m, cap);
            }
        }

        for k in (anc + 1)..=last_non_null {
            let m = self.threat_meta[k].last_move;
            if m == Move::NULL {
                self.threat_meta[k].threat_base = self.threat_meta[k - 1].threat_base;
                self.threat_meta[k].threat_king_mirrored = self.threat_meta[k - 1].threat_king_mirrored;
                self.threat_meta[k].dirty = false;
            } else {
                let cap = self.threat_meta[k].last_captured;
                self.update_threat_frame_step_pre(k - 1, k, m, cap, weights);
            }
        }

        let base = self.threat_meta[last_non_null].threat_base;
        let mirrored = self.threat_meta[last_non_null].threat_king_mirrored;
        for k in (last_non_null + 1)..=d {
            self.threat_meta[k].threat_base = base;
            self.threat_meta[k].threat_king_mirrored = mirrored;
            self.threat_meta[k].dirty = false;
        }
    }

    #[inline(always)]
    pub fn threat_side_immut(&self, side: usize) -> &[i16; crate::nnue::HIDDEN_SIZE] {
        let d = self.acc_depth;
        let base = self.threat_meta[d].threat_base[side];
        &self.threat_vals[base].vals[side]
    }

    pub(crate) fn move_changed_squares(&self, m: Move) -> Bitboard {
        let mut changed = Bitboard::from_square(m.from()) | Bitboard::from_square(m.to());
        match m.move_type() {
            MoveType::EnPassant => {
                changed |= Bitboard::from_square(Square::from_coords(m.to().file(), m.from().rank()));
            }
            MoveType::Castling => {
                let (rook_from, rook_to) = castling_rook_squares(m.to());
                changed |= Bitboard::from_square(rook_from) | Bitboard::from_square(rook_to);
            }
            _ => {}
        }
        changed
    }

    #[inline(always)]
    pub(crate) fn occupancy_before(&self, m: Move, captured: Piece) -> Bitboard {
        let mut occ = self.occupied;
        if captured == Piece::None {
            occ.clear(m.to());
        }
        occ.set(m.from());
        match m.move_type() {
            MoveType::EnPassant => {
                occ.set(Square::from_coords(m.to().file(), m.from().rank()));
            }
            MoveType::Castling => {
                let (rook_from, rook_to) = castling_rook_squares(m.to());
                occ.clear(rook_to);
                occ.set(rook_from);
            }
            _ => {}
        }
        occ
    }
}