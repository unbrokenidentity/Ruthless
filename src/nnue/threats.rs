use super::features::{oriented_piece, perspective_mask};
use super::{MAX_THREATS, TOTAL_THREATS};
use crate::bitboard::Bitboard;
use crate::board::Board;
use crate::types::{Color, PIECE_NB, Piece, PieceType, SQUARE_NB, Square};
use std::mem::MaybeUninit;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, Ordering};

pub(super) const THREAT_SENTINEL: u16 = u16::MAX;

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
pub(super) const PIECE_TARGET_COUNT: [u16; 6] = [3, 5, 4, 4, 5, 0];

pub(super) struct ThreatTables {
    pub(super) offsets: [[[u16; 64]; 6]; 2],
    pub(super) span: [[u16; 6]; 2],
    pub(super) global: [[u16; 6]; 2],
    pub(super) attack: [[[[[u16; 2]; 6]; 2]; 6]; 2],
    pub(super) pseudo_attacks: [[[Bitboard; 64]; 6]; 2],
    pub(super) attack_by_piece: [[[[u16; 2]; 12]; 12]; 2],
    pub(super) offsets_by_piece: [[[u16; 64]; 12]; 2],
    pub(super) pseudo_by_piece: [[[Bitboard; 64]; 12]; 2],
}

static THREAT_TABLES_PTR: AtomicPtr<ThreatTables> = AtomicPtr::new(std::ptr::null_mut());
static THREAT_TABLES_INIT: OnceLock<ThreatTables> = OnceLock::new();

#[inline(always)]
pub(super) fn threat_tables() -> &'static ThreatTables {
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
fn threat_index_fast(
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

#[inline(always)]
fn push_threat_both(scan: &SharedThreatScan, attacker: Piece, from: Square, victim: Piece, to: Square, need: [bool; 2], out: &mut [ThreatList; 2]) {
    for side in 0..2 {
        if !need[side] {
            continue;
        }
        if let Some(index) = threat_index_fast(scan.tables, side, scan.masks[side], attacker, from, victim, to) {
            out[side].push(index);
        }
    }
}

#[inline(always)]
fn push_threat_to_sq(
    scan: &SharedThreatScan,
    attacker: Piece,
    from: Square,
    victim: Piece,
    to_lbl_0: usize,
    to_lbl_1: usize,
    below_0: u64,
    below_1: u64,
    need: [bool; 2],
    out: &mut [ThreatList; 2],
) {
    let a = attacker as usize;
    let v = victim as usize;
    debug_assert!(a < 12 && v < 12);
    if need[0] {
        let from_lbl = (from as u8 ^ scan.masks[0]) as usize;
        let base = unsafe {
            *scan
                .tables
                .attack_by_piece
                .get_unchecked(0)
                .get_unchecked(a)
                .get_unchecked(v)
                .get_unchecked(usize::from(from_lbl < to_lbl_0))
        };
        if base != THREAT_SENTINEL {
            let attacks = unsafe { *scan.tables.pseudo_by_piece.get_unchecked(0).get_unchecked(a).get_unchecked(from_lbl) };
            let offset = unsafe { *scan.tables.offsets_by_piece.get_unchecked(0).get_unchecked(a).get_unchecked(from_lbl) };
            out[0].push(base + offset + (attacks.0 & below_0).count_ones() as u16);
        }
    }
    if need[1] {
        let from_lbl = (from as u8 ^ scan.masks[1]) as usize;
        let base = unsafe {
            *scan
                .tables
                .attack_by_piece
                .get_unchecked(1)
                .get_unchecked(a)
                .get_unchecked(v)
                .get_unchecked(usize::from(from_lbl < to_lbl_1))
        };
        if base != THREAT_SENTINEL {
            let attacks = unsafe { *scan.tables.pseudo_by_piece.get_unchecked(1).get_unchecked(a).get_unchecked(from_lbl) };
            let offset = unsafe { *scan.tables.offsets_by_piece.get_unchecked(1).get_unchecked(a).get_unchecked(from_lbl) };
            out[1].push(base + offset + (attacks.0 & below_1).count_ones() as u16);
        }
    }
}

pub(crate) struct OccBeforeSliders {
    pub squares: [Square; 4],
    pub bishop: [Bitboard; 4],
    pub rook: [Bitboard; 4],
    pub has_bishop: bool,
    pub has_rook: bool,
    pub len: usize,
}

impl OccBeforeSliders {
    #[inline(always)]
    fn empty() -> Self {
        Self {
            squares: [Square::None; 4],
            bishop: [Bitboard::EMPTY; 4],
            rook: [Bitboard::EMPTY; 4],
            has_bishop: false,
            has_rook: false,
            len: 0,
        }
    }

    #[inline(always)]
    fn bishop_or_compute(&self, sq: Square, occ_before: Bitboard, tables: &crate::attacks::SliderTables) -> Bitboard {
        for i in 0..self.len {
            if self.squares[i] == sq {
                return self.bishop[i];
            }
        }
        tables.bishop_attacks(sq, occ_before)
    }

    #[inline(always)]
    fn rook_or_compute(&self, sq: Square, occ_before: Bitboard, tables: &crate::attacks::SliderTables) -> Bitboard {
        for i in 0..self.len {
            if self.squares[i] == sq {
                return self.rook[i];
            }
        }
        tables.rook_attacks(sq, occ_before)
    }
}

struct ThreatEmitter<'a> {
    need: [bool; 2],
    masks: [u8; 2],
    from_lbl: [usize; 2],
    attack: [&'a [[u16; 2]; 12]; 2],
    pseudo: [Bitboard; 2],
    offset: [u16; 2],
}

impl<'a> ThreatEmitter<'a> {
    #[inline(always)]
    fn new(scan: &'a SharedThreatScan, a: usize, need: [bool; 2], from_lbl_0: usize, from_lbl_1: usize) -> Self {
        Self {
            need,
            masks: scan.masks,
            from_lbl: [from_lbl_0, from_lbl_1],
            attack: [&scan.tables.attack_by_piece[0][a], &scan.tables.attack_by_piece[1][a]],
            pseudo: [scan.tables.pseudo_by_piece[0][a][from_lbl_0], scan.tables.pseudo_by_piece[1][a][from_lbl_1]],
            offset: [scan.tables.offsets_by_piece[0][a][from_lbl_0], scan.tables.offsets_by_piece[1][a][from_lbl_1]],
        }
    }

    #[inline(always)]
    fn push(&self, victim: Piece, to: Square, out: &mut [ThreatList; 2]) {
        let v = victim as usize;
        if v >= 12 {
            return;
        }
        if self.need[0] {
            let to_lbl = (to as u8 ^ self.masks[0]) as usize;
            let base = unsafe { *self.attack[0].get_unchecked(v).get_unchecked(usize::from(self.from_lbl[0] < to_lbl)) };
            if base != THREAT_SENTINEL {
                let below_mask = (1u64 << to_lbl) - 1;
                out[0].push(base + self.offset[0] + (self.pseudo[0].0 & below_mask).count_ones() as u16);
            }
        }
        if self.need[1] {
            let to_lbl = (to as u8 ^ self.masks[1]) as usize;
            let base = unsafe { *self.attack[1].get_unchecked(v).get_unchecked(usize::from(self.from_lbl[1] < to_lbl)) };
            if base != THREAT_SENTINEL {
                let below_mask = (1u64 << to_lbl) - 1;
                out[1].push(base + self.offset[1] + (self.pseudo[1].0 & below_mask).count_ones() as u16);
            }
        }
    }
}

pub fn append_changed_square_threats_both(board: &Board, scan: &SharedThreatScan, changed: Bitboard, need: [bool; 2], out: &mut [ThreatList; 2]) {
    let non_kings = board.occupied & !scan.kings;
    let mut sqs = changed & non_kings;

    while !sqs.is_empty() {
        let sq = sqs.pop_lsb();
        let piece = board.piece_on[sq];
        let pkind = piece.piece_type() as usize;

        let sq_lbl_0 = (sq as u8 ^ scan.masks[0]) as usize;
        let sq_lbl_1 = (sq as u8 ^ scan.masks[1]) as usize;
        let below_0 = (1u64 << sq_lbl_0) - 1;
        let below_1 = (1u64 << sq_lbl_1) - 1;

        let mut targets = threat_attacks_with(scan.slider_tables, piece, sq, board.occupied) & !scan.kings & scan.victims[pkind];
        if !targets.is_empty() {
            let emitter = ThreatEmitter::new(scan, piece as usize, need, sq_lbl_0, sq_lbl_1);
            while !targets.is_empty() {
                let to = targets.pop_lsb();
                emitter.push(board.piece_on[to], to, out);
            }
        }

        let mut attackers = attackers_to_square(&board.pieces, board.occupied, sq, scan.slider_tables, pkind) & !changed;
        while !attackers.is_empty() {
            let from = attackers.pop_lsb();
            push_threat_to_sq(scan, board.piece_on[from], from, piece, sq_lbl_0, sq_lbl_1, below_0, below_1, need, out);
        }
    }
}

pub(crate) fn append_before_changed_square_threats_both(
    board: &Board,
    scan: &SharedThreatScan,
    changed: Bitboard,
    occ_before: Bitboard,
    before_entries: &[(Square, Piece); 2],
    before_len: usize,
    slider_cache: &OccBeforeSliders,
    need: [bool; 2],
    out: &mut [ThreatList; 2],
) {
    let non_changed_victims = !scan.kings & !changed;

    for i in 0..before_len {
        let (sq, piece) = before_entries[i];
        let pkind = piece.piece_type() as usize;

        let sq_lbl_0 = (sq as u8 ^ scan.masks[0]) as usize;
        let sq_lbl_1 = (sq as u8 ^ scan.masks[1]) as usize;
        let below_0 = (1u64 << sq_lbl_0) - 1;
        let below_1 = (1u64 << sq_lbl_1) - 1;

        let att = threat_attacks_with(scan.slider_tables, piece, sq, occ_before);
        let mut targets = att & scan.victims[pkind] & non_changed_victims;
        if !targets.is_empty() {
            let emitter = ThreatEmitter::new(scan, piece as usize, need, sq_lbl_0, sq_lbl_1);
            while !targets.is_empty() {
                let to = targets.pop_lsb();
                emitter.push(board.piece_on[to], to, out);
            }
        }

        if before_len == 2 {
            let (other_sq, other_piece) = before_entries[i ^ 1];
            if att.contains(other_sq) {
                push_threat_both(scan, piece, sq, other_piece, other_sq, need, out);
            }
        }

        let mut attackers = attackers_to_square_before(&board.pieces, occ_before, sq, scan.slider_tables, pkind, changed, slider_cache);
        while !attackers.is_empty() {
            let from = attackers.pop_lsb();
            push_threat_to_sq(scan, board.piece_on[from], from, piece, sq_lbl_0, sq_lbl_1, below_0, below_1, need, out);
        }
    }
}

pub(crate) fn collect_xray_threat_diffs_both(
    board: &Board,
    scan: &SharedThreatScan,
    changed: Bitboard,
    occ_before: Bitboard,
    occ_after: Bitboard,
    need: [bool; 2],
    subs: &mut [ThreatList; 2],
    adds: &mut [ThreatList; 2],
) -> OccBeforeSliders {
    let mut cache = OccBeforeSliders::empty();
    let occ_delta = occ_before ^ occ_after;
    if occ_delta.is_empty() {
        return cache;
    }

    let mut d = occ_delta;
    while !d.is_empty() {
        cache.squares[cache.len] = d.pop_lsb();
        cache.len += 1;
    }

    let non_changed = !changed;
    let non_changed_victims = non_changed & !scan.kings;
    let queens = scan.by_type[PieceType::Queen as usize];

    let tables = scan.slider_tables;
    let diag_pieces = (scan.by_type[PieceType::Bishop as usize] | queens) & non_changed;
    if !diag_pieces.is_empty() {
        cache.has_bishop = true;
        let mut diag_sliders = Bitboard::EMPTY;
        for i in 0..cache.len {
            let att = tables.bishop_attacks(cache.squares[i], occ_before);
            cache.bishop[i] = att;
            diag_sliders |= att & diag_pieces;
        }
        while !diag_sliders.is_empty() {
            let from = diag_sliders.pop_lsb();
            let attacker = board.piece_on[from];
            let akind = attacker.piece_type() as usize;
            let vic_mask = non_changed_victims & scan.victims[akind];

            let att_b = tables.bishop_attacks(from, occ_before) & vic_mask;
            let att_a = tables.bishop_attacks(from, occ_after) & vic_mask;

            let mut lost = att_b & !att_a;
            let mut gained = att_a & !att_b;
            if !lost.is_empty() || !gained.is_empty() {
                let from_lbl_0 = (from as u8 ^ scan.masks[0]) as usize;
                let from_lbl_1 = (from as u8 ^ scan.masks[1]) as usize;
                let emitter = ThreatEmitter::new(scan, attacker as usize, need, from_lbl_0, from_lbl_1);

                while !lost.is_empty() {
                    let to = lost.pop_lsb();
                    emitter.push(board.piece_on[to], to, subs);
                }

                while !gained.is_empty() {
                    let to = gained.pop_lsb();
                    emitter.push(board.piece_on[to], to, adds);
                }
            }
        }
    }

    let orth_pieces = (scan.by_type[PieceType::Rook as usize] | queens) & non_changed;
    if !orth_pieces.is_empty() {
        cache.has_rook = true;
        let mut orth_sliders = Bitboard::EMPTY;
        for i in 0..cache.len {
            let att = tables.rook_attacks(cache.squares[i], occ_before);
            cache.rook[i] = att;
            orth_sliders |= att & orth_pieces;
        }
        while !orth_sliders.is_empty() {
            let from = orth_sliders.pop_lsb();
            let attacker = board.piece_on[from];
            let akind = attacker.piece_type() as usize;
            let vic_mask = non_changed_victims & scan.victims[akind];

            let att_b = tables.rook_attacks(from, occ_before) & vic_mask;
            let att_a = tables.rook_attacks(from, occ_after) & vic_mask;

            let mut lost = att_b & !att_a;
            let mut gained = att_a & !att_b;
            if !lost.is_empty() || !gained.is_empty() {
                let from_lbl_0 = (from as u8 ^ scan.masks[0]) as usize;
                let from_lbl_1 = (from as u8 ^ scan.masks[1]) as usize;
                let emitter = ThreatEmitter::new(scan, attacker as usize, need, from_lbl_0, from_lbl_1);

                while !lost.is_empty() {
                    let to = lost.pop_lsb();
                    emitter.push(board.piece_on[to], to, subs);
                }

                while !gained.is_empty() {
                    let to = gained.pop_lsb();
                    emitter.push(board.piece_on[to], to, adds);
                }
            }
        }
    }

    cache
}

#[inline(always)]
fn attackers_to_square(pieces: &[Bitboard; PIECE_NB], occ: Bitboard, sq: Square, tables: &crate::attacks::SliderTables, victim_kind: usize) -> Bitboard {
    use crate::attacks::{knight_attacks, pawn_attacks};

    let knights = pieces[Piece::WhiteKnight as usize] | pieces[Piece::BlackKnight as usize];
    let queens = pieces[Piece::WhiteQueen as usize] | pieces[Piece::BlackQueen as usize];
    let mut attackers = if !knights.is_empty() { knight_attacks(sq) & knights } else { Bitboard::EMPTY };

    if victim_kind == PieceType::Queen as usize {
        if !queens.is_empty() {
            attackers |= (tables.bishop_attacks(sq, occ) | tables.rook_attacks(sq, occ)) & queens;
        }
        return attackers;
    }

    let bq = pieces[Piece::WhiteBishop as usize] | pieces[Piece::BlackBishop as usize] | queens;
    if !bq.is_empty() {
        attackers |= tables.bishop_attacks(sq, occ) & bq;
    }
    let rq = pieces[Piece::WhiteRook as usize] | pieces[Piece::BlackRook as usize] | queens;
    if !rq.is_empty() {
        attackers |= tables.rook_attacks(sq, occ) & rq;
    }

    if victim_kind != PieceType::Bishop as usize {
        attackers |= pawn_attacks(Color::Black, sq) & pieces[Piece::WhitePawn as usize]
            | pawn_attacks(Color::White, sq) & pieces[Piece::BlackPawn as usize];
    }

    attackers
}

#[inline(always)]
fn attackers_to_square_before(
    pieces: &[Bitboard; PIECE_NB],
    occ_before: Bitboard,
    sq: Square,
    tables: &crate::attacks::SliderTables,
    victim_kind: usize,
    changed: Bitboard,
    slider_cache: &OccBeforeSliders,
) -> Bitboard {
    use crate::attacks::{knight_attacks, pawn_attacks};

    let non_changed = !changed;
    let knights = (pieces[Piece::WhiteKnight as usize] | pieces[Piece::BlackKnight as usize]) & non_changed;
    let queens = (pieces[Piece::WhiteQueen as usize] | pieces[Piece::BlackQueen as usize]) & non_changed;
    let mut attackers = if !knights.is_empty() { knight_attacks(sq) & knights } else { Bitboard::EMPTY };

    if victim_kind == PieceType::Queen as usize {
        if !queens.is_empty() {
            if slider_cache.has_bishop {
                attackers |= slider_cache.bishop_or_compute(sq, occ_before, tables) & queens;
            }
            if slider_cache.has_rook {
                attackers |= slider_cache.rook_or_compute(sq, occ_before, tables) & queens;
            }
        }
        return attackers;
    }

    if slider_cache.has_bishop {
        let bq = (pieces[Piece::WhiteBishop as usize] | pieces[Piece::BlackBishop as usize]) & non_changed | queens;
        attackers |= slider_cache.bishop_or_compute(sq, occ_before, tables) & bq;
    }
    if slider_cache.has_rook {
        let rq = (pieces[Piece::WhiteRook as usize] | pieces[Piece::BlackRook as usize]) & non_changed | queens;
        attackers |= slider_cache.rook_or_compute(sq, occ_before, tables) & rq;
    }

    if victim_kind != PieceType::Bishop as usize {
        attackers |= (pawn_attacks(Color::Black, sq) & pieces[Piece::WhitePawn as usize]
            | pawn_attacks(Color::White, sq) & pieces[Piece::BlackPawn as usize])
            & non_changed;
    }

    attackers
}