use super::Board;
use crate::attacks::pawn_attacks;
use crate::bitboard::Bitboard;
use crate::types::{COLOR_NB, Color, PIECE_NB, Piece, PieceType, SQUARE_NB, Square};
use crate::zobrist::{castling_key, ep_key, piece_key, side_key};

impl Board {
    pub fn from_fen(fen: &str) -> Result<Self, String> {
        let mut board = Self::new();
        board.parse_fen_fields(fen)?;
        board.refresh_accumulator();
        Ok(board)
    }

    pub fn reset_from_fen(&mut self, fen: &str) -> Result<(), String> {
        let backup = self.snapshot();
        if let Err(err) = self.parse_fen_fields(fen) {
            self.load_snapshot(&backup);
            return Err(err);
        }
        self.reset_accumulator_stack();
        Ok(())
    }

    fn parse_fen_fields(&mut self, fen: &str) -> Result<(), String> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.is_empty() {
            return Err("Empty FEN string".to_string());
        }

        let ranks: Vec<&str> = parts[0].split('/').collect();
        if ranks.len() != 8 {
            return Err("Invalid number of ranks in FEN".to_string());
        }

        self.pieces = [Bitboard::EMPTY; PIECE_NB];
        self.occupied_co = [Bitboard::EMPTY; COLOR_NB];
        self.occupied = Bitboard::EMPTY;
        self.piece_on = [Piece::None; SQUARE_NB];
        self.side_to_move = Color::White;
        self.castling_rights = 0;
        self.ep_square = Square::None;
        self.halfmove_clock = 0;
        self.fullmove_number = 1;
        self.hash = 0;
        self.tt_hash = 0;
        self.pawn_hash = 0;
        self.non_pawn_hash = [0; 2];
        self.non_pawn_material = 0;
        self.hist_len = 0;
        self.root_ply = 0;
        self.acc_depth = 0;

        for (rank_idx, rank_str) in ranks.iter().enumerate() {
            let rank = 7 - (rank_idx as u8);
            let mut file: u8 = 0;

            for ch in rank_str.chars() {
                if let Some(digit) = ch.to_digit(10) {
                    file = file.saturating_add(digit as u8);
                    if file > 8 {
                        return Err("Too many squares in a FEN rank".to_string());
                    }
                } else {
                    if file >= 8 {
                        return Err("Invalid file index in FEN".to_string());
                    }
                    let sq = Square::from_coords(file, rank);
                    let piece = match ch {
                        'P' => Piece::WhitePawn,
                        'N' => Piece::WhiteKnight,
                        'B' => Piece::WhiteBishop,
                        'R' => Piece::WhiteRook,
                        'Q' => Piece::WhiteQueen,
                        'K' => Piece::WhiteKing,
                        'p' => Piece::BlackPawn,
                        'n' => Piece::BlackKnight,
                        'b' => Piece::BlackBishop,
                        'r' => Piece::BlackRook,
                        'q' => Piece::BlackQueen,
                        'k' => Piece::BlackKing,
                        _ => return Err(format!("Invalid piece character: {}", ch)),
                    };
                    if piece.piece_type() == PieceType::Pawn && (rank == 0 || rank == 7) {
                        return Err("Pawn on invalid rank in FEN".to_string());
                    }
                    self.put_piece(piece, sq);
                    file += 1;
                }
            }
        }

        if parts.len() > 1 {
            self.side_to_move = match parts[1] {
                "w" => Color::White,
                "b" => Color::Black,
                _ => return Err("Invalid side to move in FEN".to_string()),
            };
        }

        if parts.len() > 2 {
            self.castling_rights = 0;
            for ch in parts[2].chars() {
                match ch {
                    'K' => self.castling_rights |= Self::CASTLE_WK,
                    'Q' => self.castling_rights |= Self::CASTLE_WQ,
                    'k' => self.castling_rights |= Self::CASTLE_BK,
                    'q' => self.castling_rights |= Self::CASTLE_BQ,
                    '-' => break,
                    _ => return Err(format!("Invalid castling character: {}", ch)),
                }
            }
        }

        let mut rights = self.castling_rights;
        if self.piece_on[Square::E1] != Piece::WhiteKing {
            rights &= !(Self::CASTLE_WK | Self::CASTLE_WQ);
        }
        if self.piece_on[Square::H1] != Piece::WhiteRook {
            rights &= !Self::CASTLE_WK;
        }
        if self.piece_on[Square::A1] != Piece::WhiteRook {
            rights &= !Self::CASTLE_WQ;
        }
        if self.piece_on[Square::E8] != Piece::BlackKing {
            rights &= !(Self::CASTLE_BK | Self::CASTLE_BQ);
        }
        if self.piece_on[Square::H8] != Piece::BlackRook {
            rights &= !Self::CASTLE_BK;
        }
        if self.piece_on[Square::A8] != Piece::BlackRook {
            rights &= !Self::CASTLE_BQ;
        }
        self.castling_rights = rights;

        if parts.len() > 3 {
            self.ep_square = match parts[3] {
                "-" => Square::None,
                s if s.len() == 2 => Square::from_str(s).unwrap_or(Square::None),
                _ => Square::None,
            };

            if self.ep_square.is_valid() {
                let us = self.side_to_move;
                let them = !us;
                let cap_rank = match us {
                    Color::White => 4,
                    Color::Black => 3,
                };
                let cap_sq = Square::from_coords(self.ep_square.file(), cap_rank);
                let our_pawns = self.pieces[Piece::new(us, PieceType::Pawn)];
                let attackers = pawn_attacks(them, self.ep_square) & our_pawns;

                if self.piece_on[cap_sq] != Piece::new(them, PieceType::Pawn) || attackers.is_empty() {
                    self.ep_square = Square::None;
                }
            }
        }

        if parts.len() > 4 {
            self.halfmove_clock = parts[4].parse::<u32>().unwrap_or(0).min(255) as u8;
        }

        if parts.len() > 5 {
            self.fullmove_number = parts[5].parse::<u16>().unwrap_or(1).max(1);
        }

        if self.pieces[Piece::WhiteKing].count() != 1 || self.pieces[Piece::BlackKing].count() != 1 {
            return Err("FEN must contain exactly one king per side".to_string());
        }

        if self.is_square_attacked(self.king_square(!self.side_to_move), self.side_to_move) {
            return Err("FEN has the side not to move in check".to_string());
        }

        self.hash = self.compute_hash();
        self.refresh_tt_hash();
        self.pawn_hash = self.compute_pawn_hash();
        self.non_pawn_hash = self.compute_non_pawn_hash();
        Ok(())
    }

    pub fn compute_hash(&self) -> u64 {
        let mut h = 0u64;
        for sq in 0..64 {
            let p = self.piece_on[sq];
            if p != Piece::None {
                h ^= piece_key(p, Square::new(sq as u8));
            }
        }
        if self.side_to_move == Color::Black {
            h ^= side_key();
        }
        h ^= castling_key(self.castling_rights);
        if self.ep_square.is_valid() {
            h ^= ep_key(self.ep_square.file());
        }
        h
    }

    pub fn compute_pawn_hash(&self) -> u64 {
        let mut h = 0u64;
        for sq in 0..64 {
            let p = self.piece_on[sq];
            if p != Piece::None && p.piece_type() == PieceType::Pawn {
                h ^= piece_key(p, Square::new(sq as u8));
            }
        }
        h
    }

    pub fn compute_non_pawn_hash(&self) -> [u64; 2] {
        let mut h = [0u64; 2];
        for sq in 0..64 {
            let p = self.piece_on[sq];
            if p != Piece::None && p.piece_type() != PieceType::Pawn {
                h[p.color() as usize] ^= piece_key(p, Square::new(sq as u8));
            }
        }
        h
    }
}