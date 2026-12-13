use super::*;
use crate::eval::evaluate;
use crate::movegen::{generate_legal_moves, generate_noisy_pseudo, generate_quiet_pseudo};

fn pseudo_legal(board: &Board) -> crate::types::MoveList {
    let mut list = crate::types::MoveList::new();
    generate_noisy_pseudo(board, &mut list);
    generate_quiet_pseudo(board, &mut list);
    list
}

fn play(board: &mut Board, s: &str) {
    let moves = generate_legal_moves(board);
    for &m in moves.as_slice() {
        if m.to_string() == s {
            board.make_move(m);
            return;
        }
    }
    panic!("move not found: {}", s);
}

#[test]
fn ep_square_and_king_validation() {
    assert!(Board::from_fen("8/8/8/8/8/8/8/8 w - - 0 1").is_err());

    let mut board = Board::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap();
    play(&mut board, "e2e4");
    assert!(!board.ep_square.is_valid());
    assert_eq!(board.hash, Board::from_fen("4k3/8/8/8/4P3/8/8/4K3 b - - 0 1").unwrap().hash);

    let mut board = Board::from_fen("4k3/8/8/8/3p4/8/4P3/4K3 w - - 0 1").unwrap();
    play(&mut board, "e2e4");
    assert_eq!(board.ep_square, Square::E3);
}

#[test]
fn pseudo_legal_rejects_unencoded_promotions() {
    let board = Board::from_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap();
    let quiet_push = Move::new(Square::A7, Square::A8, PieceType::None, MoveType::Normal);
    assert!(!board.is_pseudo_legal(quiet_push));

    let promo = Move::new(Square::A7, Square::A8, PieceType::Queen, MoveType::Promotion);
    assert!(board.is_pseudo_legal(promo));

    let board = Board::from_fen("4k3/8/8/8/8/8/p7/4K3 b - - 0 1").unwrap();
    let quiet_push = Move::new(Square::A2, Square::A1, PieceType::None, MoveType::Normal);
    assert!(!board.is_pseudo_legal(quiet_push));

    let board = Board::from_fen("4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1").unwrap();
    let fake = Move::new(Square::H1, Square::G1, PieceType::None, MoveType::Castling);
    assert!(!board.is_pseudo_legal(fake));
}

#[test]
fn fen_drops_castling_rights_without_pieces() {
    let board = Board::from_fen("4k3/8/8/8/8/8/8/4K3 w KQkq - 0 1").unwrap();
    assert_eq!(board.castling_rights, 0);

    let board = Board::from_fen("4k3/8/8/8/8/8/8/4K2R w KQ - 0 1").unwrap();
    assert_eq!(board.castling_rights, Board::CASTLE_WK);

    let board = Board::from_fen("4k3/8/8/8/8/8/8/3K3R w KQ - 0 1").unwrap();
    assert_eq!(board.castling_rights, 0);
}

#[test]
fn fen_rejects_side_not_to_move_in_check() {
    assert!(Board::from_fen("4k3/8/8/8/8/8/4R3/4K3 w - - 0 1").is_err());
    assert!(Board::from_fen("4k3/8/8/8/8/8/4R3/4K3 b - - 0 1").is_ok());
}

#[test]
fn fen_rejects_pawns_on_back_ranks() {
    assert!(Board::from_fen("P3k3/8/8/8/8/8/8/4K3 w - - 0 1").is_err());
    assert!(Board::from_fen("4k3/8/8/8/8/8/8/P3K3 w - - 0 1").is_err());
    assert!(Board::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").is_ok());
}

#[test]
fn fifty_move_rule_does_not_mask_checkmate() {
    let board = Board::from_fen("7k/6Q1/6K1/8/8/8/8/8 b - - 100 1").unwrap();
    assert!(board.in_check());
    assert!(generate_legal_moves(&board).count == 0);
    assert!(!board.is_draw());
}

#[test]
fn repetition_needs_threefold_before_root() {
    let mut board = Board::default();
    for s in ["g1f3", "g8f6", "f3g1", "f6g8"] {
        play(&mut board, s);
    }

    board.root_ply = board.hist_len;
    assert!(!board.is_repetition());

    board.root_ply = 0;
    assert!(board.is_repetition());
}

#[test]
fn gives_direct_check_promotion_and_castling() {
    let board = Board::from_fen("8/4k1P1/8/8/8/8/8/K7 w - - 0 1").unwrap();
    let knight_promo = generate_legal_moves(&board)
        .as_slice()
        .iter()
        .copied()
        .find(|m| m.move_type() == MoveType::Promotion && m.promo_type() == PieceType::Knight)
        .unwrap();
    assert!(board.gives_direct_check(knight_promo));

    let castle = Board::from_fen("5k2/8/8/8/8/8/8/4K2R w K - 0 1").unwrap();
    let castle_move = generate_legal_moves(&castle)
        .as_slice()
        .iter()
        .copied()
        .find(|m| m.move_type() == MoveType::Castling)
        .unwrap();
    assert!(castle.gives_direct_check(castle_move));
}

#[test]
fn check_squares_match_direct_check() {
    let check = |board: &Board, fen: &str| {
        let squares = board.check_squares();
        for &m in pseudo_legal(board).as_slice() {
            if m.move_type() == MoveType::Castling {
                continue;
            }
            assert_eq!(
                board.gives_check_with(m, &squares),
                board.gives_direct_check(m),
                "check detection mismatch on {} in {}",
                m,
                fen
            );
        }
    };

    let promos = Board::from_fen("4k3/6P1/8/8/8/8/1p6/K7 w - - 0 1").unwrap();
    check(&promos, "promotions");

    let mut board = Board::default();
    let mut rng: u64 = 0x0BAD_F00D_1234_5678;
    for _ in 0..200 {
        check(&board, "random walk");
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
fn debug_game_position() {
    let mut board = Board::default();
    for s in [
        "e2e4", "g8f6", "e4e5", "b8c6", "e5f6", "e7f6", "d2d4", "d7d5", "f1b5", "f8b4", "c1d2", "e8g8", "d2b4", "c6d4", "d1d4", "c8h3", "g2h3", "f8e8",
        "b5e8", "c7c5", "d4c5", "d8e8", "g1e2", "e8e6", "b1c3",
    ] {
        play(&mut board, s);
    }
    println!("side_to_move = {:?}", board.side_to_move);
    println!("eval (side to move) = {}", evaluate(&mut board));
    println!("is_draw = {}", board.is_draw());
    println!("upcoming_repetition = {}", board.upcoming_repetition());
    println!("is_repetition = {}", board.is_repetition());
    println!("halfmove = {}", board.halfmove_clock);

    let mut start = Board::default();
    println!("eval startpos (white to move) = {}", evaluate(&mut start));
    let mut noq = Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNB1KBNR w KQkq - 0 1").unwrap();
    println!("eval white-no-queen (white to move) = {}", evaluate(&mut noq));
}

fn assert_threat_state(board: &mut Board, weights: &crate::nnue::ThreatWeights, ply: usize, stage: &str) {
    let mut fresh = crate::nnue::ThreatAccumulator::new();
    for side in 0..2 {
        let mut list = crate::nnue::ThreatList::new();
        crate::nnue::collect_threats_unsorted(board, Color::from_index(side), &mut list);
        if weights.has_pawn_pairs {
            crate::pawn_pairs::collect_pawn_pairs_side(board, Color::from_index(side), crate::nnue::TOTAL_THREATS, &mut list);
        }
        fresh.refresh_side(side, &list, weights);
    }
    for side in 0..2 {
        assert_eq!(fresh.vals[side], *board.threat_side_immut(side), "{stage}: threat accumulator at ply {ply}, side {side}");
    }
}

#[test]
fn threat_accumulator_roundtrip_random_walk() {
    let synthetic;
    let weights: &crate::nnue::ThreatWeights = match crate::nnue::threat_weights() {
        Some(weights) => weights,
        None => {
            synthetic = crate::nnue::ThreatWeights::random(0x51EE_DD00);
            &synthetic
        }
    };

    let mut board = Board::default();
    board.refresh_threats();
    assert_threat_state(&mut board, weights, 0, "root");

    let mut rng: u64 = 0x1234_5678_9ABC_DEF0;
    let mut ply = 0;
    for _ in 0..1000 {
        let moves = generate_legal_moves(&board);
        if moves.count == 0 {
            break;
        }
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let m = moves.get((rng as usize) % moves.count);

        let undo = board.make_move(m);
        board.ensure_threats_ready();
        assert_threat_state(&mut board, weights, ply, "after make");

        board.undo_move(m, undo);
        board.ensure_threats_ready();
        assert_threat_state(&mut board, weights, ply, "after undo");
        ply += 1;
    }

    assert!(ply > 500, "the walk should reach a reasonable depth ({ply} plies)");
}

#[test]
fn threat_accumulator_handles_king_bucket_changes() {
    let synthetic;
    let weights: &crate::nnue::ThreatWeights = match crate::nnue::threat_weights() {
        Some(weights) => weights,
        None => {
            synthetic = crate::nnue::ThreatWeights::random(0xF00D_1234);
            &synthetic
        }
    };

    let mut board = Board::from_fen("4k3/8/8/3n4/4P3/8/8/4K3 w - - 0 1").unwrap();
    board.ensure_threats_ready();
    assert_threat_state(&mut board, weights, 0, "root");

    for (ply, text) in ["e1d1", "e8d8", "d1c1", "d8c8", "c1b1", "c8d8", "b1b2", "d8e8", "b2a2"].iter().enumerate() {
        play(&mut board, text);
        board.ensure_threats_ready();
        assert_threat_state(&mut board, weights, ply, text);
    }
}

#[test]
fn accumulator_roundtrip_random_walk() {
    let mut board = Board::default();
    let mut rng: u64 = 0x1234_5678_9ABC_DEF0;
    for _ in 0..400 {
        let moves = generate_legal_moves(&board);
        if moves.count == 0 {
            break;
        }
        for &m in moves.as_slice() {
            board.ensure_accumulator_ready();
            let before = board.accumulator().vals;
            let undo = board.make_move(m);
            board.ensure_accumulator_ready();
            let mut check = board.clone();
            check.refresh_accumulator();
            assert_eq!(board.accumulator().vals, check.accumulator().vals, "make mismatch on {}", m);
            board.undo_move(m, undo);
            board.ensure_accumulator_ready();
            assert_eq!(board.accumulator().vals, before, "undo mismatch on {}", m);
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
fn accumulator_roundtrip_bench_positions() {
    let fens = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        "8/8/1k1NK3/r7/2R2P1P/3n2P1/8/8 b - - 0 59",
        "8/3k4/3b3p/R1p1p2P/p1Pr4/P2P1r2/2K1R3/4B3 b - - 4 75",
    ];

    for fen in fens {
        let mut board = Board::from_fen(fen).unwrap();
        let mut rng: u64 = 0x9E37_79B9_7F4A_7C15;
        for _ in 0..24 {
            let moves = generate_legal_moves(&board);
            if moves.count == 0 {
                break;
            }
            for &m in moves.as_slice() {
                board.ensure_accumulator_ready();
                let before = board.accumulator().vals;
                let undo = board.make_move(m);
                board.ensure_accumulator_ready();
                let mut check = board.clone();
                check.refresh_accumulator();
                assert_eq!(board.accumulator().vals, check.accumulator().vals, "make mismatch on {} in {}", m, fen);
                board.undo_move(m, undo);
                board.ensure_accumulator_ready();
                assert_eq!(board.accumulator().vals, before, "undo mismatch on {}", m);
            }

            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            board.make_move(moves.get((rng as usize) % moves.count));
            board.reset_accumulator_stack();
        }
    }
}

#[test]
fn threat_accumulator_deferred_king_mirror_cross() {
    let synthetic;
    let weights: &crate::nnue::ThreatWeights = match crate::nnue::threat_weights() {
        Some(weights) => weights,
        None => {
            synthetic = crate::nnue::ThreatWeights::random(0xBEEF_CAFE);
            &synthetic
        }
    };

    let mut board = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap();
    board.refresh_threats();

    play(&mut board, "e1c1");
    play(&mut board, "a6b5");
    board.ensure_threats_ready();
    assert_threat_state(&mut board, weights, 2, "deferred kiwipete castle");
}

#[test]
fn is_legal_matches_make_unmake() {
    let fens = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        "r4rk1/1pp4p/p1pb4/4P3/8/1P3N2/PBP2PPP/R5K1 w - - 0 1",
        "1r4k1/3q1ppp/p3bn2/2pP4/2P1B3/1P6/P4PPP/2R1Q1K1 w - - 0 1",
    ];

    for fen in fens {
        let mut board = Board::from_fen(fen).unwrap();
        let moves = pseudo_legal(&board);
        assert!(!moves.as_slice().is_empty(), "no moves generated from {}", fen);

        for &m in moves.as_slice() {
            let us = board.side_to_move;
            let rule = board.is_legal(m);
            let undo = board.make_move(m);
            let our_ksq = board.king_square(us);
            let still_legal = !board.is_square_attacked(our_ksq, board.side_to_move);
            board.undo_move(m, undo);

            assert_eq!(rule, still_legal, "is_legal mismatch on {} in {}", m, fen);
        }
    }
}

#[test]
fn perft() {
    let cases: [(&str, u32, u64); 3] = [
        ("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", 4, 197_281),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 4, 43_238),
        ("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 3, 97_862),
    ];

    for (fen, depth, expected) in cases {
        let mut board = Board::from_fen(fen).unwrap();
        let nodes = perft_impl(&mut board, depth);
        assert_eq!(nodes, expected, "perft mismatch for FEN {}", fen);
    }
}

fn perft_impl(board: &mut Board, depth: u32) -> u64 {
    let moves = generate_legal_moves(board);
    if depth <= 1 {
        return moves.count as u64;
    }
    let mut nodes = 0;
    for &m in moves.as_slice() {
        let undo = board.make_move(m);
        nodes += perft_impl(board, depth - 1);
        board.undo_move(m, undo);
    }
    nodes
}