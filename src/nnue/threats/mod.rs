mod geometry;

pub use geometry::collect_move_threat_diffs;

use super::features::{oriented_piece, perspective_mask};
use super::{MAX_THREATS, TOTAL_THREATS};
use crate::bitboard::Bitboard;
use crate::board::Board;
use crate::types::{Color, Piece, PieceType, SQUARE_NB, Square};
use std::mem::MaybeUninit;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, Ordering};

pub(in crate::nnue) const THREAT_SENTINEL: u16 = u16::MAX;

#[rustfmt::skip]
const PIECE_TARGET_MAP: [[i8; 6]; 6] = [
    [0, 1, -1, 2, -1, -1],
    [0, 1, 2, 3, 4, -1],
    [0, 1, 2, 3, -1, -1],
    [0, 1, 2, 3, -1, -1],
    [0, 1, 2, 3, 4, -1],
    [-1, -1, -1, -1, -1, -1],
];

#[rustfmt::skip]
pub(in crate::nnue) const PIECE_TARGET_COUNT: [u16; 6] = [3, 5, 4, 4, 5, 0];

pub(in crate::nnue) struct ThreatTables {
    pub(in crate::nnue) offsets: [[[u16; 64]; 6]; 2],
    pub(in crate::nnue) span: [[u16; 6]; 2],
    pub(in crate::nnue) global: [[u16; 6]; 2],
    pub(in crate::nnue) attack: [[[[[u16; 2]; 6]; 2]; 6]; 2],
    pub(in crate::nnue) pseudo_attacks: [[[Bitboard; 64]; 6]; 2],
    pub(in crate::nnue) attack_by_piece: [[[[u16; 2]; 12]; 12]; 2],
    pub(in crate::nnue) offsets_by_piece: [[[u16; 64]; 12]; 2],
    pub(in crate::nnue) pseudo_by_piece: [[[Bitboard; 64]; 12]; 2],
}

static THREAT_TABLES_PTR: AtomicPtr<ThreatTables> = AtomicPtr::new(std::ptr::null_mut());
static THREAT_TABLES_INIT: OnceLock<ThreatTables> = OnceLock::new();

#[inline(always)]
pub(in crate::nnue) fn threat_tables() -> &'static ThreatTables {
    let ptr = THREAT_TABLES_PTR.load(Ordering::Acquire);
    if !ptr.is_null() {
        return unsafe { &*ptr };
    }
    init_threat_tables_cold()
}

#[cold]
#[inline(never)]
fn init_threat_tables_cold() -> &'static ThreatTables {
    let tables = THREAT_TABLES_INIT.get_or_init(init_threat_tables);
    THREAT_TABLES_PTR.store(tables as *const ThreatTables as *mut ThreatTables, Ordering::Release);
    tables
}

#[inline(always)]
fn threat_attacks(piece: Piece, sq: Square, occ: Bitboard) -> Bitboard {
    match piece.piece_type() {
        PieceType::Pawn => crate::attacks::pawn_attacks(piece.color(), sq),
        PieceType::Knight => crate::attacks::knight_attacks(sq),
        PieceType::Bishop => crate::attacks::bishop_attacks(sq, occ),
        PieceType::Rook => crate::attacks::rook_attacks(sq, occ),
        PieceType::Queen => crate::attacks::bishop_attacks(sq, occ) | crate::attacks::rook_attacks(sq, occ),
        PieceType::King => crate::attacks::king_attacks(sq),
        PieceType::None => Bitboard::EMPTY,
    }
}

#[inline(always)]
fn threat_attacks_with(tables: &crate::attacks::SliderTables, piece: Piece, sq: Square, occ: Bitboard) -> Bitboard {
    match piece.piece_type() {
        PieceType::Pawn => crate::attacks::pawn_attacks(piece.color(), sq),
        PieceType::Knight => crate::attacks::knight_attacks(sq),
        PieceType::Bishop => tables.bishop_attacks(sq, occ),
        PieceType::Rook => tables.rook_attacks(sq, occ),
        PieceType::Queen => tables.bishop_attacks(sq, occ) | tables.rook_attacks(sq, occ),
        PieceType::King => crate::attacks::king_attacks(sq),
        PieceType::None => Bitboard::EMPTY,
    }
}

fn init_threat_tables() -> ThreatTables {
    let mut tables: ThreatTables = unsafe { std::mem::zeroed() };

    let mut global = 0u32;
    for color in 0..2 {
        for (kind, &target_count) in PIECE_TARGET_COUNT.iter().enumerate() {
            let piece = Piece::new(Color::from_index(color), PieceType::from_index(kind));
            let mut offset = 0u16;
            for sq in 0..SQUARE_NB {
                let square = Square::new(sq as u8);
                tables.offsets[color][kind][sq] = offset;
                let back_rank = kind == 0 && (square.rank() == 0 || square.rank() == 7);
                if !back_rank {
                    offset += threat_attacks(piece, square, Bitboard::EMPTY).count() as u16;
                }
            }
            tables.span[color][kind] = offset;
            tables.global[color][kind] = global as u16;
            global += 2 * u32::from(target_count) * u32::from(offset);
        }
    }
    assert_eq!(global as usize, TOTAL_THREATS);

    for color in 0..2 {
        for kind in 0..6 {
            let piece = Piece::new(Color::from_index(color), PieceType::from_index(kind));
            for from in 0..SQUARE_NB {
                let square = Square::new(from as u8);
                tables.pseudo_attacks[color][kind][from] = threat_attacks(piece, square, Bitboard::EMPTY);
            }
        }
    }

    for acolor in 0..2 {
        for (akind, targets) in PIECE_TARGET_MAP.iter().enumerate() {
            for vcolor in 0..2 {
                for (vkind, &map) in targets.iter().enumerate() {
                    let opposed = acolor != vcolor;
                    let semi_excluded = akind == vkind && (opposed || akind != 0);
                    for below in 0..2 {
                        if map < 0 || (below == 1 && semi_excluded) {
                            tables.attack[acolor][akind][vcolor][vkind][below] = THREAT_SENTINEL;
                        } else {
                            let color_base = vcolor as u32 * u32::from(PIECE_TARGET_COUNT[akind]);
                            let feature = u32::from(tables.global[acolor][akind]) + (color_base + map as u32) * u32::from(tables.span[acolor][akind]);
                            tables.attack[acolor][akind][vcolor][vkind][below] = feature as u16;
                        }
                    }
                }
            }
        }
    }

    for side in 0..2 {
        let view = Color::from_index(side);
        for ap in 0..12 {
            let oa = oriented_piece(Piece::from_index(ap), view);
            let (acolor, akind) = (oa / 6, oa % 6);
            tables.offsets_by_piece[side][ap] = tables.offsets[acolor][akind];
            tables.pseudo_by_piece[side][ap] = tables.pseudo_attacks[acolor][akind];
            for vp in 0..12 {
                let ov = oriented_piece(Piece::from_index(vp), view);
                let (vcolor, vkind) = (ov / 6, ov % 6);
                tables.attack_by_piece[side][ap][vp] = tables.attack[acolor][akind][vcolor][vkind];
            }
        }
    }

    tables
}

#[inline(always)]
pub(super) fn threat_index_fast(
    tables: &'static ThreatTables,
    side: usize,
    mask: u8,
    attacker: Piece,
    from: Square,
    victim: Piece,
    to: Square,
) -> Option<u16> {
    let a = attacker as usize;
    let v = victim as usize;
    debug_assert!(a < 12 && v < 12);
    let from_lbl = (from as u8 ^ mask) as usize;
    let to_lbl = (to as u8 ^ mask) as usize;
    let base = unsafe {
        *tables.attack_by_piece.get_unchecked(side).get_unchecked(a).get_unchecked(v).get_unchecked(usize::from(from_lbl < to_lbl))
    };
    if base == THREAT_SENTINEL {
        return None;
    }
    let attacks = unsafe { *tables.pseudo_by_piece.get_unchecked(side).get_unchecked(a).get_unchecked(from_lbl) };
    let offset = unsafe { *tables.offsets_by_piece.get_unchecked(side).get_unchecked(a).get_unchecked(from_lbl) };
    let below_mask = (1u64 << to_lbl) - 1;
    Some(base + offset + (attacks.0 & below_mask).count_ones() as u16)
}

#[derive(Copy, Clone)]
pub struct ThreatList {
    indices: [MaybeUninit<u16>; MAX_THREATS],
    count: usize,
}

impl std::fmt::Debug for ThreatList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.as_slice().iter()).finish()
    }
}

impl ThreatList {
    #[inline(always)]
    pub fn new() -> Self {
        Self {
            indices: [MaybeUninit::uninit(); MAX_THREATS],
            count: 0,
        }
    }

    #[inline(always)]
    pub fn init_one(slot: &mut MaybeUninit<Self>) -> &mut Self {
        unsafe {
            let p = slot.as_mut_ptr();
            std::ptr::addr_of_mut!((*p).count).write(0);
            slot.assume_init_mut()
        }
    }

    #[inline(always)]
    pub fn init_pair(slot: &mut MaybeUninit<[Self; 2]>) -> &mut [Self; 2] {
        unsafe {
            let p = slot.as_mut_ptr() as *mut Self;
            std::ptr::addr_of_mut!((*p).count).write(0);
            std::ptr::addr_of_mut!((*p.add(1)).count).write(0);
            slot.assume_init_mut()
        }
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[u16] {
        unsafe { std::slice::from_raw_parts(self.indices.as_ptr().cast::<u16>(), self.count) }
    }

    #[inline(always)]
    pub(crate) fn push(&mut self, index: u16) {
        assert!(self.count < MAX_THREATS, "too many active threat features");
        self.indices[self.count].write(index);
        self.count += 1;
    }

    #[inline(always)]
    fn sort(&mut self) {
        unsafe {
            std::slice::from_raw_parts_mut(self.indices.as_mut_ptr().cast::<u16>(), self.count).sort_unstable();
        }
    }
}

struct ThreatScan {
    tables: &'static ThreatTables,
    slider_tables: &'static crate::attacks::SliderTables,
    mask: u8,
    kings: Bitboard,
    by_type: [Bitboard; 6],
    victims: [Bitboard; 6],
}

impl ThreatScan {
    fn new(board: &Board, view: Color) -> Self {
        let ksq = board.king_square(view);
        let mask = perspective_mask(ksq, view);

        let mut by_type = [Bitboard::EMPTY; 6];
        for (kind, slot) in by_type.iter_mut().enumerate() {
            for color in 0..2 {
                *slot |= board.pieces[Piece::new(Color::from_index(color), PieceType::from_index(kind))];
            }
        }

        let mut victims = [Bitboard::EMPTY; 6];
        for (akind, targets) in PIECE_TARGET_MAP.iter().enumerate() {
            for (vkind, &map) in targets.iter().enumerate() {
                if map >= 0 {
                    victims[akind] |= by_type[vkind];
                }
            }
        }

        Self {
            tables: threat_tables(),
            slider_tables: crate::attacks::slider_tables(),
            mask,
            kings: by_type[PieceType::King as usize],
            by_type,
            victims,
        }
    }
}

#[inline(always)]
fn emit_attacker_threats(board: &Board, scan: &ThreatScan, view: Color, from: Square, out: &mut ThreatList) {
    let attacker = board.piece_on[from];
    let akind = attacker.piece_type() as usize;
    let from_label = (from as u8 ^ scan.mask) as usize;

    let mut same_type = scan.by_type[akind];
    if akind == PieceType::Pawn as usize {
        same_type &= board.occupied_co[!attacker.color()];
    }

    let mut targets = threat_attacks_with(scan.slider_tables, attacker, from, board.occupied) & !scan.kings & scan.victims[akind];
    while !targets.is_empty() {
        let to = targets.pop_lsb();
        if same_type.contains(to) && (to as u8 ^ scan.mask) as usize > from_label {
            continue;
        }
        let victim = board.piece_on[to];
        if let Some(index) = threat_index_fast(scan.tables, view as usize, scan.mask, attacker, from, victim, to) {
            out.push(index);
        }
    }
}

pub fn collect_threats_unsorted(board: &Board, view: Color, out: &mut ThreatList) {
    out.count = 0;
    let scan = ThreatScan::new(board, view);
    let mut attackers = board.occupied & !scan.kings;
    while !attackers.is_empty() {
        let from = attackers.pop_lsb();
        emit_attacker_threats(board, &scan, view, from, out);
    }
}

pub fn collect_threats(board: &Board, view: Color, out: &mut ThreatList) {
    collect_threats_unsorted(board, view, out);
    out.sort();
}

pub(crate) struct SharedThreatScan {
    tables: &'static ThreatTables,
    slider_tables: &'static crate::attacks::SliderTables,
    pub(crate) masks: [u8; 2],
    pub(crate) kings: Bitboard,
    pub(crate) by_type: [Bitboard; 6],
    pub(crate) victims: [Bitboard; 6],
}

impl SharedThreatScan {
    pub(crate) fn new(board: &Board) -> Self {
        let masks = [
            perspective_mask(board.king_square(Color::White), Color::White),
            perspective_mask(board.king_square(Color::Black), Color::Black),
        ];
        let mut scan = Self {
            tables: threat_tables(),
            slider_tables: crate::attacks::slider_tables(),
            masks,
            kings: Bitboard::EMPTY,
            by_type: [Bitboard::EMPTY; 6],
            victims: [Bitboard::EMPTY; 6],
        };
        scan.refresh_pieces(board);
        scan
    }

    #[inline(always)]
    pub(crate) fn refresh_pieces(&mut self, board: &Board) {
        for kind in 0..6 {
            let w = board.pieces[kind];
            let b = board.pieces[kind + 6];
            self.by_type[kind] = w | b;
        }
        self.kings = self.by_type[PieceType::King as usize];
        let b = &self.by_type;
        let non_king = board.occupied & !self.kings;
        self.victims[PieceType::Pawn as usize] = b[0] | b[1] | b[3];
        self.victims[PieceType::Knight as usize] = non_king;
        self.victims[PieceType::Bishop as usize] = b[0] | b[1] | b[2] | b[3];
        self.victims[PieceType::Rook as usize] = b[0] | b[1] | b[2] | b[3];
        self.victims[PieceType::Queen as usize] = non_king;
        self.victims[PieceType::King as usize] = Bitboard::EMPTY;
    }
}

#[inline(always)]
fn emit_attacker_threats_both(board: &Board, scan: &SharedThreatScan, from: Square, need: [bool; 2], out: &mut [ThreatList; 2]) {
    let attacker = board.piece_on[from];
    let akind = attacker.piece_type() as usize;
    let mut same_type = scan.by_type[akind];
    if akind == PieceType::Pawn as usize {
        same_type &= board.occupied_co[!attacker.color()];
    }

    let mut targets = threat_attacks_with(scan.slider_tables, attacker, from, board.occupied) & !scan.kings & scan.victims[akind];
    while !targets.is_empty() {
        let to = targets.pop_lsb();
        let victim = board.piece_on[to];
        let is_same = same_type.contains(to);
        for side in 0..2 {
            if !need[side] {
                continue;
            }
            let mask = scan.masks[side];
            let from_label = (from as u8 ^ mask) as usize;
            if is_same && (to as u8 ^ mask) as usize > from_label {
                continue;
            }
            if let Some(index) = threat_index_fast(scan.tables, side, mask, attacker, from, victim, to) {
                out[side].push(index);
            }
        }
    }
}

pub fn collect_threats_both_unsorted(board: &Board, need: [bool; 2], out: &mut [ThreatList; 2]) {
    if need[0] {
        out[0].count = 0;
    }
    if need[1] {
        out[1].count = 0;
    }
    let scan = SharedThreatScan::new(board);
    let mut attackers = board.occupied & !scan.kings;
    while !attackers.is_empty() {
        let from = attackers.pop_lsb();
        emit_attacker_threats_both(board, &scan, from, need, out);
    }
}