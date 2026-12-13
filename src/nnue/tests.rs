use super::features::{LEGACY_BUCKET_SOURCE, legacy_king_bucket};
use super::forward::{
    PAIRWISE_PACK_ORDER, forward_multilayer, forward_scalar, l1_forward_avx2, l1_forward_scalar, l2_forward_avx2_32, l2_forward_scalar,
    pairwise_side_avx2, pairwise_side_scalar, rebuild_l1_transposed, rebuild_l2_transposed,
};
use super::loader::{NETWORK_BYTES, allocate_network, load_legacy_network, load_multilayer_bytes};
#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
use super::simd::evaluate_avx512;
#[cfg(target_arch = "x86_64")]
use super::simd::evaluate_avx2;
use super::simd::{evaluate_scalar, screlu};
use super::threats::{PIECE_TARGET_COUNT, THREAT_SENTINEL, threat_tables};
use super::*;
use crate::board::Board;
use crate::movegen::generate_legal_moves;
use crate::types::{Color, Square};

#[test]
fn king_buckets_cover_the_new_layout() {
    let mut seen = [false; NUM_KING_BUCKETS];
    for s in 0..64u8 {
        let sq = Square::new(s);
        let bucket = king_bucket(sq);
        assert!(bucket < NUM_KING_BUCKETS);
        seen[bucket] = true;
        let mirrored = Square::from_coords(7 - sq.file(), sq.rank());
        assert_eq!(bucket, king_bucket(mirrored), "mirror mismatch on {sq}");
    }
    assert!(seen.iter().all(|&used| used), "not all buckets are used");
}

#[test]
fn expanding_legacy_weights_preserves_bucket_semantics() {
    for s in 0..64u8 {
        let sq = Square::new(s);
        assert_eq!(
            LEGACY_BUCKET_SOURCE[king_bucket(sq)],
            legacy_king_bucket(sq),
            "bucket {} of {sq} no longer maps to the legacy bucket",
            king_bucket(sq)
        );
    }
}

#[test]
fn expanded_buckets_share_the_legacy_rows() {
    let mut bytes = vec![0u8; LEGACY_NET_BYTES];
    for feature in 0..FEATURES_PER_BUCKET * LEGACY_NUM_INPUT_BUCKETS {
        let base = feature * HIDDEN_SIZE * 2;
        for lane in 0..HIDDEN_SIZE {
            let value = (feature * 31 + lane) as i16;
            bytes[base + lane * 2..base + lane * 2 + 2].copy_from_slice(&value.to_le_bytes());
        }
    }
    let net = allocate_network();
    load_legacy_network(&bytes, net);
    for feature in 0..FEATURES_PER_BUCKET {
        for (bucket, &source) in LEGACY_BUCKET_SOURCE.iter().enumerate() {
            for (other, &other_source) in LEGACY_BUCKET_SOURCE.iter().enumerate() {
                if other_source == source {
                    assert_eq!(
                        net.feature_weights[bucket * FEATURES_PER_BUCKET + feature].vals,
                        net.feature_weights[other * FEATURES_PER_BUCKET + feature].vals
                    );
                }
            }
        }
    }
}

#[test]
fn accumulator_refresh_only_on_bucket_or_mirror_change() {
    assert!(needs_accumulator_refresh(Square::E1, Square::D1, Color::White));
    assert!(!needs_accumulator_refresh(Square::A3, Square::B3, Color::White));
    assert!(needs_accumulator_refresh(Square::A1, Square::A3, Color::White));
    assert!(needs_accumulator_refresh(Square::E8, Square::D8, Color::Black));
    assert!(!needs_accumulator_refresh(Square::A6, Square::B6, Color::Black));
    assert!(needs_accumulator_refresh(Square::A8, Square::A6, Color::Black));
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn centered(&mut self, span: i32) -> i32 {
        (self.next() % span as u64) as i32 - span / 2
    }
}

fn random_head(seed: u64) -> Box<MultilayerNet> {
    let mut net: Box<MultilayerNet> = Box::new(MultilayerNet {
        head: unsafe { std::mem::zeroed() },
        threat_weights: None,
    });
    let mut rng = Rng(seed | 1);
    for bucket in 0..NUM_OUTPUT_BUCKETS {
        let head = &mut net.head;
        for j in 0..L1_SIZE {
            for i in 0..HIDDEN_SIZE {
                head.l1_weights[bucket][j][i] = (rng.next() & 0xFF) as u8 as i8;
            }
            head.l1_bias[bucket][j] = rng.centered(8192);
        }
        for j in 0..L2_SIZE {
            for i in 0..L2_IN {
                head.l2_weights[bucket][j][i] = (rng.next() & 0xFF) as i8 as i16;
            }
        }
        for j in 0..L2_SIZE {
            head.l2_bias[bucket][j] = rng.centered(4096);
        }
        for i in 0..L2_SIZE {
            head.l3_weights[bucket][i][0] = rng.centered(4096);
        }
        head.l3_bias[bucket][0] = rng.centered(4096);
    }
    rebuild_l1_transposed(&mut net.head);
    rebuild_l2_transposed(&mut net.head);
    net.head.l2_size = L2_SIZE;
    net
}

fn random_accumulator(seed: u64) -> Accumulator {
    let mut rng = Rng(seed | 1);
    let mut acc = Accumulator {
        vals: [[0i16; HIDDEN_SIZE]; 2],
    };
    for side in 0..2 {
        for i in 0..HIDDEN_SIZE {
            acc.vals[side][i] = rng.centered(1200) as i16;
        }
    }
    acc
}

#[test]
fn pairwise_avx2_matches_scalar() {
    #[cfg(target_arch = "x86_64")]
    {
        if !is_x86_feature_detected!("avx2") {
            return;
        }
        let check = |packed_layout: bool, vals: &[i16; HIDDEN_SIZE], logical: &[u8; PAIR_COUNT]| {
            let mut expected = *logical;
            if packed_layout {
                for chunk in (0..PAIR_COUNT).step_by(32) {
                    for p in 0..32 {
                        expected[chunk + p] = logical[chunk + PAIRWISE_PACK_ORDER[p]];
                    }
                }
            }
            let mut actual = [0u8; PAIR_COUNT];
            let nnz = if packed_layout {
                unsafe { pairwise_side_avx2::<true>(vals, &mut actual) }
            } else {
                unsafe { pairwise_side_avx2::<false>(vals, &mut actual) }
            };
            assert_eq!(actual, expected, "packed layout: {packed_layout}");

            let mut expected_nnz = 0u64;
            for block in (0..PAIR_COUNT).step_by(4) {
                if expected[block..block + 4].iter().any(|&value| value != 0) {
                    expected_nnz |= 1u64 << (block / 4);
                }
            }
            assert_eq!(nnz, expected_nnz, "packed layout: {packed_layout}");
        };

        let mut rng = Rng(0x5EED);
        for _ in 0..64 {
            let acc = random_accumulator(rng.next());
            for side in 0..2 {
                let mut logical = [0u8; PAIR_COUNT];
                pairwise_side_scalar(&acc.vals[side], &mut logical);
                check(true, &acc.vals[side], &logical);
                check(false, &acc.vals[side], &logical);
            }
        }
    }
}

#[test]
fn l1_avx2_matches_scalar() {
    #[cfg(target_arch = "x86_64")]
    {
        if !is_x86_feature_detected!("avx2") {
            return;
        }
        let net = random_head(0xABCD);
        let mut rng = Rng(0x1234);
        for _ in 0..16 {
            let acc = random_accumulator(rng.next());
            let mut input = [0u8; HIDDEN_SIZE];
            let nnz0 = pairwise_side_scalar(&acc.vals[0], (&mut input[..PAIR_COUNT]).try_into().unwrap());
            let nnz1 = pairwise_side_scalar(&acc.vals[1], (&mut input[PAIR_COUNT..]).try_into().unwrap());
            let mut packed_input = [0u8; HIDDEN_SIZE];
            for chunk in (0..HIDDEN_SIZE).step_by(32) {
                for p in 0..32 {
                    packed_input[chunk + p] = input[chunk + PAIRWISE_PACK_ORDER[p]];
                }
            }
            for bucket in 0..NUM_OUTPUT_BUCKETS {
                let mut expected = [0i16; L2_IN];
                l1_forward_scalar(&net.head.l1_weights[bucket], &net.head.l1_bias[bucket], &input, &mut expected);
                let mut actual = [0i16; L2_IN];
                unsafe {
                    l1_forward_avx2(
                        &net.head.l1_weights_t[bucket],
                        &net.head.l1_bias[bucket],
                        &packed_input,
                        [nnz0, nnz1],
                        &mut actual,
                    )
                };
                assert_eq!(actual, expected, "bucket {bucket}");
            }
        }
    }
}

#[test]
fn l2_avx2_matches_scalar() {
    #[cfg(target_arch = "x86_64")]
    {
        if !is_x86_feature_detected!("avx2") {
            return;
        }
        let net = random_head(0x9876);
        let mut rng = Rng(0x4321);
        for _ in 0..32 {
            let mut input = [0i16; L2_IN];
            for value in input.iter_mut() {
                *value = rng.centered(1 << 13) as i16;
            }
            for bucket in 0..NUM_OUTPUT_BUCKETS {
                let mut expected = [0i32; L2_SIZE];
                l2_forward_scalar(&net.head.l2_weights[bucket], &net.head.l2_bias[bucket], &input, L2_SIZE, &mut expected);
                let mut actual = [0i32; L2_SIZE];
                unsafe { l2_forward_avx2_32(&net.head.l2_weights_t[bucket], &net.head.l2_bias[bucket], &input, &mut actual) };
                assert_eq!(actual, expected, "bucket {bucket}");
            }
        }
    }
}

#[test]
fn multilayer_head_simd_matches_scalar() {
    let net = random_head(0x00DD_BA11);
    let mut rng = Rng(0xFEED);
    for _ in 0..32 {
        let acc = random_accumulator(rng.next());
        let us = (rng.next() & 1) as usize;
        let them = us ^ 1;
        for bucket in 0..NUM_OUTPUT_BUCKETS {
            let expected = forward_scalar(&acc, us, them, bucket, &net.head);
            let actual = forward_multilayer(&acc, us, them, bucket, &net.head);
            assert_eq!(actual, expected, "bucket {bucket}");
        }
    }
}

#[test]
fn head_input_shapes_match_the_kernels() {
    assert_eq!(L2_IN, 2 * L1_SIZE);
    assert_eq!(L2_SIZE % 8, 0);
    assert_eq!(PAIR_COUNT % 32, 0);
    assert_eq!(HIDDEN_SIZE % 32, 0);
    assert_eq!(L1_SHIFT, 8);
    assert_eq!(QUANT_FOURTH, 16_777_216);
}

#[test]
fn network_storage_is_aligned_for_simd() {
    let net = network() as *const Network as usize;
    assert_eq!(net % 64, 0, "the network must be 64-byte aligned");
}

#[test]
fn detect_format_recognizes_both_layouts() {
    assert_eq!(detect_format(LEGACY_NET_BYTES), Some(NetFormat::Legacy));
    assert!(detect_format(NETWORK_BYTES.len()).is_some());
    assert_eq!(detect_format(MULTILAYER_NET_BYTES), Some(NetFormat::Multilayer));
    assert_eq!(detect_format(MULTILAYER_PP_NET_BYTES), Some(NetFormat::MultilayerPawnPairs));
    assert_eq!(detect_format(MULTILAYER_V2_NET_BYTES), Some(NetFormat::MultilayerV2));
    assert_eq!(detect_format(MULTILAYER_NET_BYTES - 1), Some(NetFormat::Legacy));
    assert_eq!(detect_format(0), None);
    assert_eq!(detect_format(MULTILAYER_NET_BYTES + 1), None);
}

#[test]
fn multilayer_loader_reads_the_disk_layout() {
    let mut bytes = vec![0u8; MULTILAYER_NET_BYTES];
    let ft_bytes = FEATURES_PER_BUCKET * NUM_KING_BUCKETS * HIDDEN_SIZE * 2;
    let threat_bytes = TOTAL_THREATS * HIDDEN_SIZE;
    let bias_bytes = HIDDEN_SIZE * 2;
    let l1_bytes = HIDDEN_SIZE * L1_SIZE * NUM_OUTPUT_BUCKETS;
    let l1_bias_bytes = NUM_OUTPUT_BUCKETS * L1_SIZE * 4;
    let l2_bytes = L2_IN * NUM_OUTPUT_BUCKETS * 16 * 4;
    let l2_bias_bytes = NUM_OUTPUT_BUCKETS * 16 * 4;
    let l3_bytes = 16 * NUM_OUTPUT_BUCKETS * 4;

    let put_i16 = |bytes: &mut [u8], offset: usize, value: i16| {
        bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    };
    let put_i32 = |bytes: &mut [u8], offset: usize, value: i32| {
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    };

    let last_feature = FEATURES_PER_BUCKET * NUM_KING_BUCKETS - 1;
    put_i16(&mut bytes, last_feature * HIDDEN_SIZE * 2 + 511 * 2, -1234);
    bytes[ft_bytes + (TOTAL_THREATS - 1) * HIDDEN_SIZE + 511] = 0x80;
    put_i16(&mut bytes, ft_bytes + threat_bytes + 511 * 2, 777);
    let l1_base = ft_bytes + threat_bytes + bias_bytes;
    bytes[l1_base + ((511 * NUM_OUTPUT_BUCKETS + 7) * L1_SIZE + 31)] = 0xF9;
    let l1_bias_base = l1_base + l1_bytes;
    put_i32(&mut bytes, l1_bias_base + (7 * L1_SIZE + 31) * 4, 123_456);
    let l2_base = l1_bias_base + l1_bias_bytes;
    put_i32(&mut bytes, l2_base + ((63 * NUM_OUTPUT_BUCKETS + 7) * 16 + 15) * 4, -123);
    let l2_bias_base = l2_base + l2_bytes;
    put_i32(&mut bytes, l2_bias_base + (7 * 16 + 15) * 4, 4242);
    let l3_base = l2_bias_base + l2_bias_bytes;
    put_i32(&mut bytes, l3_base + (15 * NUM_OUTPUT_BUCKETS + 7) * 4, 99);
    let l3_bias_base = l3_base + l3_bytes;
    put_i32(&mut bytes, l3_bias_base + 7 * 4, -99);

    let net = allocate_network();
    load_multilayer_bytes(&bytes, net).expect("the synthetic network must load");

    assert_eq!((net as *mut Network as usize) % 64, 0);
    assert_eq!(net.feature_weights[last_feature].vals[511], -1234);
    assert_eq!(net.feature_bias.vals[511], 777);

    let multilayer = net.multilayer.as_ref().expect("head must be present");
    assert_eq!(multilayer.head.l1_weights[7][31][511], -7);
    assert_eq!(multilayer.head.l1_bias[7][31], 123_456);
    assert_eq!(multilayer.head.l2_weights[7][15][63], -123);
    assert_eq!(multilayer.head.l2_bias[7][15], 4242);
    assert_eq!(multilayer.head.l3_weights[7][15][0], 99);
    assert_eq!(multilayer.head.l3_bias[7][0], -99);

    let rows = &multilayer.threat_weights.as_ref().unwrap().rows;
    assert_eq!(rows[(TOTAL_THREATS - 1) * HIDDEN_SIZE + 511], -128);
    assert_eq!(rows.len(), TOTAL_THREATS * HIDDEN_SIZE);
}

#[test]
fn multilayer_loader_rejects_other_sizes() {
    let net = allocate_network();
    let short = vec![0u8; MULTILAYER_NET_BYTES - 8];
    assert!(load_multilayer_bytes(&short, net).is_err());
}

const THREAT_TEST_FENS: [&str; 7] = [
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "r2q1rk1/ppp2ppp/2n1bn2/2b1p3/3pP3/3P1N2/PPPN1PPP/R1BQKB1R w KQ - 0 1",
    "4k3/8/8/8/8/8/8/4K3 w - - 0 1",
    "2r1k3/8/8/8/8/8/8/R3K3 w - - 0 1",
    "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 0 1",
];

fn mirror_fen(fen: &str) -> String {
    let mut parts = fen.split_whitespace();
    let placement = parts.next().unwrap();
    let side = parts.next().unwrap_or("w");
    let ranks: Vec<String> = placement.split('/').map(|rank| rank.chars().rev().collect()).collect();
    format!("{} {side} - - 0 1", ranks.join("/"))
}

#[test]
fn threat_index_space_is_exactly_60144_features() {
    let tables = threat_tables();
    let mut total = 0usize;
    for color in 0..2 {
        for (kind, &target_count) in PIECE_TARGET_COUNT.iter().enumerate() {
            let span = tables.span[color][kind] as usize;
            total += 2 * target_count as usize * span;
            assert_eq!(tables.offsets[color][kind][0], 0);
            assert!(tables.offsets[color][kind].windows(2).all(|w| w[0] <= w[1]));
            for below in 0..2 {
                for vcolor in 0..2 {
                    for vkind in 0..6 {
                        let base = tables.attack[color][kind][vcolor][vkind][below];
                        assert!(base == THREAT_SENTINEL || (base as usize) < TOTAL_THREATS);
                    }
                }
            }
        }
    }
    assert_eq!(total, TOTAL_THREATS);
}

#[test]
fn threat_features_track_a_single_pawn_attack() {
    let board = Board::from_fen("7k/8/8/3n4/4P3/8/8/K7 w - - 0 1").unwrap();
    let mut list = ThreatList::new();

    collect_threats(&board, Color::White, &mut list);
    assert_eq!(list.as_slice().len(), 1);
    let white_index = list.as_slice()[0];

    collect_threats(&board, Color::Black, &mut list);
    assert_eq!(list.as_slice().len(), 1);
    assert_ne!(white_index, list.as_slice()[0]);
}

#[test]
fn threat_features_are_mirror_invariant() {
    for fen in THREAT_TEST_FENS {
        let board = Board::from_fen(fen).unwrap();
        let mirrored = Board::from_fen(&mirror_fen(fen)).unwrap();
        for view in [Color::White, Color::Black] {
            let mut plain = ThreatList::new();
            let mut flipped = ThreatList::new();
            collect_threats(&board, view, &mut plain);
            collect_threats(&mirrored, view, &mut flipped);
            assert_eq!(plain.as_slice(), flipped.as_slice(), "{fen} for {view:?}");
        }
    }
}

#[test]
fn threat_lists_are_deterministic_and_unique() {
    let mut board = Board::default();
    let mut rng: u64 = 0xDEAD_BEEF_1234_5678;
    for ply in 0..200 {
        for view in [Color::White, Color::Black] {
            let mut first = ThreatList::new();
            let mut second = ThreatList::new();
            collect_threats(&board, view, &mut first);
            collect_threats(&board, view, &mut second);
            assert_eq!(first.as_slice(), second.as_slice(), "ply {ply}");
            assert!(first.as_slice().iter().all(|&index| (index as usize) < TOTAL_THREATS));
            for pair in first.as_slice().windows(2) {
                assert!(pair[0] < pair[1], "duplicate threat index at ply {ply}");
            }
        }

        let moves = generate_legal_moves(&board);
        if moves.count == 0 {
            break;
        }
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        board.make_move(moves.get((rng as usize) % moves.count));
        board.reset_accumulator_stack();
    }
}

#[test]
fn geometry_threat_diffs_match_full_collection() {
    let mut rng: u64 = 0xCAFE_1234_5678_9ABC;
    for fen in THREAT_TEST_FENS {
        let mut board = Board::from_fen(fen).unwrap();
        for _ in 0..20 {
            let moves = generate_legal_moves(&board);
            if moves.count == 0 {
                break;
            }
            for &m in moves.as_slice() {
                let prev_mailbox = board.piece_on;
                let captured = prev_mailbox[m.to() as usize];
                let prev_masks = [
                    perspective_mask(board.king_square(Color::White), Color::White),
                    perspective_mask(board.king_square(Color::Black), Color::Black),
                ];
                let mut before = [ThreatList::new(), ThreatList::new()];
                collect_threats(&board, Color::White, &mut before[0]);
                collect_threats(&board, Color::Black, &mut before[1]);

                let mut subs = [ThreatList::new(), ThreatList::new()];
                let mut adds = [ThreatList::new(), ThreatList::new()];
                let undo = board.make_move(m);
                let after_masks = [
                    perspective_mask(board.king_square(Color::White), Color::White),
                    perspective_mask(board.king_square(Color::Black), Color::Black),
                ];
                let need = [prev_masks[0] == after_masks[0], prev_masks[1] == after_masks[1]];
                collect_move_threat_diffs(&prev_mailbox, m, captured, prev_masks, need, &mut subs, &mut adds);

                let mut after = [ThreatList::new(), ThreatList::new()];
                collect_threats(&board, Color::White, &mut after[0]);
                collect_threats(&board, Color::Black, &mut after[1]);

                for side in 0..2 {
                    if need[side] {
                        let mut sim = before[side].as_slice().to_vec();
                        for &s in subs[side].as_slice() {
                            let pos = sim.iter().position(|&x| x == s).expect("missing sub threat");
                            sim.swap_remove(pos);
                        }
                        sim.extend_from_slice(adds[side].as_slice());
                        sim.sort_unstable();
                        assert_eq!(sim, after[side].as_slice(), "threat diff mismatch on {m} in {fen} side {side}");
                    }
                }
                board.undo_move(m, undo);
            }
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            board.make_move(moves.get((rng as usize) % moves.count));
            board.reset_accumulator_stack();
        }
    }
}

fn eval_ordering(board: &mut Board, swap: bool) -> i32 {
    let net = network();
    let us = board.side_to_move as usize;
    let them = (!board.side_to_move) as usize;
    let bucket = output_bucket(board);
    let (a, b) = if swap { (them, us) } else { (us, them) };
    let acc = board.accumulator_immut();
    let mut output = 0i64;
    for i in 0..HIDDEN_SIZE {
        output += screlu(acc.vals[a][i]) as i64 * i64::from(net.output_weights[bucket][i]);
    }
    for i in 0..HIDDEN_SIZE {
        output += screlu(acc.vals[b][i]) as i64 * i64::from(net.output_weights[bucket][HIDDEN_SIZE + i]);
    }
    output /= i64::from(QA);
    output += i64::from(net.output_bias[bucket]);
    output *= SCALE as i64;
    output /= i64::from(QA) * i64::from(QB);
    output as i32
}

#[test]
fn debug_eval_orderings() {
    let cases = [
        ("K vs K w", "4k3/8/8/8/8/8/8/4K3 w - - 0 1"),
        ("K w vs K b", "4k3/8/8/8/8/8/8/4K3 b - - 0 1"),
        ("K+R w", "4k3/8/8/8/8/8/8/R3K3 w - - 0 1"),
        ("startpos w", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"),
        ("midgame white +R", "r1bqk2r/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/R1BQK2R w KQkq - 0 1"),
    ];
    for (name, fen) in cases {
        let mut board = Board::from_fen(fen).unwrap();
        println!(
            "{}: normal={} swapped={}",
            name,
            eval_ordering(&mut board, false),
            eval_ordering(&mut board, true)
        );
    }
}

#[test]
#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw"))]
fn avx512_matches_scalar_random_walk() {
    let mut board = Board::default();
    let mut rng: u64 = 0xC0FF_EE00_1234_5678;
    for _ in 0..400 {
        let moves = generate_legal_moves(&board);
        if moves.count == 0 {
            break;
        }
        for &m in moves.as_slice() {
            let undo = board.make_move(m);
            let net = network();
            let bucket = output_bucket(&board);
            let us = board.side_to_move as usize;
            let them = us ^ 1;
            let acc = board.accumulator_immut();
            let expected = evaluate_scalar(acc, us, them, bucket, net);
            let got = unsafe { evaluate_avx512(acc, us, them, bucket, net) };
            assert_eq!(got, expected, "AVX-512 mismatch after {}", m);
            board.undo_move(m, undo);
        }
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let pick = (rng as usize) % moves.count;
        board.make_move(moves.get(pick));
        board.reset_accumulator_stack();
    }
}

#[test]
#[cfg(target_arch = "x86_64")]
fn avx2_matches_scalar_random_walk() {
    if !is_x86_feature_detected!("avx2") {
        return;
    }
    let mut board = Board::default();
    let mut rng: u64 = 0xC0FF_EE00_1234_5678;
    for _ in 0..400 {
        let moves = generate_legal_moves(&board);
        if moves.count == 0 {
            break;
        }
        for &m in moves.as_slice() {
            let undo = board.make_move(m);
            let net = network();
            let bucket = output_bucket(&board);
            let us = board.side_to_move as usize;
            let them = us ^ 1;
            let acc = board.accumulator_immut();
            let expected = evaluate_scalar(acc, us, them, bucket, net);
            let got = unsafe { evaluate_avx2(acc, us, them, bucket, net) };
            assert_eq!(got, expected, "AVX2 mismatch after {}", m);
            board.undo_move(m, undo);
        }
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let pick = (rng as usize) % moves.count;
        board.make_move(moves.get(pick));
        board.reset_accumulator_stack();
    }
}