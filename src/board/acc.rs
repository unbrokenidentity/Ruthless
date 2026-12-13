use super::Board;
use crate::nnue::{Accumulator, FeatureBases, ThreatList, ThreatWeights};
use crate::types::{Color, Move, MoveType, Piece, PieceType};

const THREAT_INCREMENTAL_LIMIT: usize = 4;

impl Board {
    pub fn reset_accumulator_stack(&mut self) {
        self.acc_depth = 0;
        self.acc_meta[0].dirty = [true, true];
        self.acc_meta[0].refresh = [false, false];
        let w_ksq = self.king_square(Color::White);
        let b_ksq = self.king_square(Color::Black);
        let phase = if self.has_phase_buckets {
            crate::nnue::psq_phase(self.non_pawn_material)
        } else {
            0
        };
        self.acc_meta[0].bases = FeatureBases::from_kings(w_ksq, b_ksq, phase);
        self.acc_meta[0].king_mirrored = [w_ksq.file() >= 4, b_ksq.file() >= 4];
        self.acc_meta[0].last_move = Move::NULL;
        self.acc_meta[0].last_captured = Piece::None;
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
        let mirrored = [w_ksq.file() >= 4, b_ksq.file() >= 4];

        if let Some(weights) = net.multilayer.as_deref().and_then(|ml| ml.threat_weights.as_deref()) {
            let mut lists_buf = std::mem::MaybeUninit::<[ThreatList; 2]>::uninit();
            let lists = ThreatList::init_pair(&mut lists_buf);
            crate::nnue::collect_threats_both_unsorted(self, [true, true], lists);
            if weights.has_pawn_pairs {
                crate::pawn_pairs::collect_pawn_pairs_both(self, [true, true], crate::nnue::TOTAL_THREATS, lists);
            }
            for side in 0..2 {
                crate::nnue::refresh_combined_side_with_finny(
                    &mut self.finny[side][bases.bucket(side)][bases.mirrored(side) as usize],
                    &pieces,
                    &bases,
                    side,
                    net,
                    weights,
                    &lists[side],
                    &mut self.acc_vals[d].vals[side],
                );
            }
        } else {
            for side in 0..2 {
                crate::nnue::refresh_side_with_finny(
                    &mut self.finny[side][bases.bucket(side)][bases.mirrored(side) as usize],
                    &pieces,
                    &bases,
                    side,
                    net,
                    &mut self.acc_vals[d].vals[side],
                );
            }
        }

        self.acc_meta[d].dirty = [false, false];
        self.acc_meta[d].refresh = [false, false];
        self.acc_meta[d].bases = bases;
        self.acc_meta[d].king_mirrored = mirrored;
        self.acc_meta[d].last_move = Move::NULL;
        self.acc_meta[d].last_captured = Piece::None;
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
        let threat_weights = net.multilayer.as_deref().and_then(|ml| ml.threat_weights.as_deref());

        let Some(weights) = threat_weights else {
            self.ensure_psq_only_slow(d, net);
            return;
        };

        self.ensure_combined_slow(d, net, weights);
    }

    fn ensure_psq_only_slow(&mut self, d: usize, net: &'static crate::nnue::Network) {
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

    fn ensure_combined_slow(&mut self, d: usize, net: &'static crate::nnue::Network, weights: &ThreatWeights) {
        let mut anc = [d, d];
        let mut need_refresh = [false, false];
        let mut need_inc = [false, false];

        for side in 0..2 {
            if !self.acc_meta[d].dirty[side] {
                continue;
            }
            let mut a = d;
            let mut non_null_count = 0usize;
            while a > 0 && self.acc_meta[a].dirty[side] && !self.acc_meta[a].refresh[side] {
                if self.acc_meta[a].last_move != Move::NULL {
                    non_null_count += 1;
                    if non_null_count >= THREAT_INCREMENTAL_LIMIT {
                        break;
                    }
                }
                a -= 1;
            }
            if self.acc_meta[a].dirty[side] || non_null_count >= THREAT_INCREMENTAL_LIMIT {
                need_refresh[side] = true;
            } else {
                anc[side] = a;
                need_inc[side] = true;
            }
        }

        if need_inc[0] || need_inc[1] {
            let earliest = match (need_inc[0], need_inc[1]) {
                (true, true) => anc[0].min(anc[1]),
                (true, false) => anc[0],
                (false, true) => anc[1],
                (false, false) => d,
            };

            let mut subs_buf = std::mem::MaybeUninit::<[ThreatList; 2]>::uninit();
            let mut adds_buf = std::mem::MaybeUninit::<[ThreatList; 2]>::uninit();

            for k in (earliest + 1)..=d {
                let active = [need_inc[0] && k > anc[0], need_inc[1] && k > anc[1]];
                if !active[0] && !active[1] {
                    continue;
                }

                let m = self.acc_meta[k].last_move;
                if m == Move::NULL {
                    let (left, right) = self.acc_vals.split_at_mut(k);
                    for side in 0..2 {
                        if active[side] {
                            right[0].vals[side] = left[k - 1].vals[side];
                            self.acc_meta[k].dirty[side] = false;
                        }
                    }
                    continue;
                }

                let captured = self.acc_meta[k].last_captured;
                let masks = self.acc_meta[k].bases.mask;
                let subs = ThreatList::init_pair(&mut subs_buf);
                let adds = ThreatList::init_pair(&mut adds_buf);

                crate::nnue::collect_move_threat_diffs(&self.prev_mailboxes[k], m, captured, masks, active, subs, adds);

                if weights.has_pawn_pairs {
                    let moving_before = self.prev_mailboxes[k][m.from() as usize];
                    if moving_before.piece_type() == PieceType::Pawn || captured.piece_type() == PieceType::Pawn {
                        let [wp, bp] = self.acc_meta[k].prev_pawns;
                        crate::pawn_pairs::append_move_pawn_pair_diffs_from_pawns(
                            wp,
                            bp,
                            m,
                            moving_before,
                            captured,
                            false,
                            masks,
                            active,
                            crate::nnue::TOTAL_THREATS,
                            subs,
                            adds,
                        );
                    }
                }

                let delta = self.acc_meta[k].delta;
                let (left, right) = self.acc_vals.split_at_mut(k);
                for side in 0..2 {
                    if active[side] {
                        right[0].apply_combined_delta_from_side(
                            &left[k - 1],
                            side,
                            &delta,
                            weights,
                            subs[side].as_slice(),
                            adds[side].as_slice(),
                            net,
                        );
                        self.acc_meta[k].dirty[side] = false;
                    }
                }
            }
        }

        if need_refresh[0] || need_refresh[1] {
            let mut lists_buf = std::mem::MaybeUninit::<[ThreatList; 2]>::uninit();
            let lists = ThreatList::init_pair(&mut lists_buf);
            if need_refresh[0] && need_refresh[1] {
                crate::nnue::collect_threats_both_unsorted(self, need_refresh, lists);
                if weights.has_pawn_pairs {
                    crate::pawn_pairs::collect_pawn_pairs_both(self, need_refresh, crate::nnue::TOTAL_THREATS, lists);
                }
            } else {
                let side = usize::from(need_refresh[1]);
                crate::nnue::collect_threats_unsorted(self, Color::from_index(side), &mut lists[side]);
                if weights.has_pawn_pairs {
                    crate::pawn_pairs::collect_pawn_pairs_side(self, Color::from_index(side), crate::nnue::TOTAL_THREATS, &mut lists[side]);
                }
            }

            let bases = if d == 0 {
                let phase = if net.has_phase_buckets {
                    crate::nnue::psq_phase(self.non_pawn_material)
                } else {
                    0
                };
                let b = FeatureBases::from_kings(self.king_square(Color::White), self.king_square(Color::Black), phase);
                self.acc_meta[0].bases = b;
                b
            } else {
                self.acc_meta[d].bases
            };
            let pieces = self.pieces;

            for side in 0..2 {
                if !need_refresh[side] {
                    continue;
                }
                let bucket = bases.bucket(side);
                let mirrored = bases.mirrored(side);
                crate::nnue::refresh_combined_side_with_finny(
                    &mut self.finny[side][bucket][mirrored as usize],
                    &pieces,
                    &bases,
                    side,
                    net,
                    weights,
                    &lists[side],
                    &mut self.acc_vals[d].vals[side],
                );
                self.acc_meta[d].dirty[side] = false;
            }
        }
    }
}