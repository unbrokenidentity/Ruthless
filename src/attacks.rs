use crate::alloc::HugeBuffer;
use crate::bitboard::Bitboard;
use crate::types::{Color, SQUARE_NB, Square};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, Ordering};

#[repr(C, align(32))]
pub struct SliderEntry {
    pub attacks: *const Bitboard,
    pub mask: u64,
    pub magic: u64,
    pub shift: u8,
}

// sliderentry points into immutable huge buffer data owned by slider tables
unsafe impl Sync for SliderEntry {}
unsafe impl Send for SliderEntry {}

struct Magic {
    mask: u64,
    magic: u64,
    shift: u8,
    offset: usize,
}

pub struct SliderTables {
    bishop_entries: [SliderEntry; SQUARE_NB],
    rook_entries: [SliderEntry; SQUARE_NB],
    _attack_table: HugeBuffer<Bitboard>,
    use_pext: bool,
}

pub const PAWN_ATTACKS: [[Bitboard; SQUARE_NB]; 2] = init_pawn_attacks();
pub const KNIGHT_ATTACKS: [Bitboard; SQUARE_NB] = init_knight_attacks();
pub const KING_ATTACKS: [Bitboard; SQUARE_NB] = init_king_attacks();
pub const BETWEEN: [[Bitboard; SQUARE_NB]; SQUARE_NB] = init_between();
pub const LINE: [[Bitboard; SQUARE_NB]; SQUARE_NB] = init_line();

const fn init_pawn_attacks() -> [[Bitboard; SQUARE_NB]; 2] {
    let mut table = [[Bitboard::EMPTY; SQUARE_NB]; 2];
    let mut sq = 0;
    while sq < 64 {
        let bb = 1u64 << sq;
        let file = sq % 8;

        let w_left = if file > 0 { bb << 7 } else { 0 };
        let w_right = if file < 7 { bb << 9 } else { 0 };
        table[Color::White as usize][sq] = Bitboard(w_left | w_right);

        let b_left = if file > 0 { bb >> 9 } else { 0 };
        let b_right = if file < 7 { bb >> 7 } else { 0 };
        table[Color::Black as usize][sq] = Bitboard(b_left | b_right);

        sq += 1;
    }
    table
}

const fn init_knight_attacks() -> [Bitboard; SQUARE_NB] {
    let mut table = [Bitboard::EMPTY; SQUARE_NB];
    let offsets: [i8; 8] = [-17, -15, -10, -6, 6, 10, 15, 17];
    let mut sq = 0;
    while sq < 64 {
        let mut k = 0u64;
        let mut i = 0;
        while i < 8 {
            let to = sq as i8 + offsets[i];
            if to >= 0 && to < 64 && ((sq as i8 % 8) - (to % 8)).abs() <= 2 {
                k |= 1u64 << to;
            }
            i += 1;
        }
        table[sq] = Bitboard(k);
        sq += 1;
    }
    table
}

const fn init_king_attacks() -> [Bitboard; SQUARE_NB] {
    let mut table = [Bitboard::EMPTY; SQUARE_NB];
    let king_offsets: [i8; 8] = [-9, -8, -7, -1, 1, 7, 8, 9];
    let mut sq = 0;
    while sq < 64 {
        let mut kg = 0u64;
        let mut i = 0;
        while i < 8 {
            let to = sq as i8 + king_offsets[i];
            if to >= 0 && to < 64 && ((sq as i8 % 8) - (to % 8)).abs() <= 1 {
                kg |= 1u64 << to;
            }
            i += 1;
        }
        table[sq] = Bitboard(kg);
        sq += 1;
    }
    table
}

const fn init_between() -> [[Bitboard; SQUARE_NB]; SQUARE_NB] {
    let mut table = [[Bitboard::EMPTY; SQUARE_NB]; SQUARE_NB];
    let mut sq1 = 0;
    while sq1 < 64 {
        let f1 = (sq1 % 8) as i8;
        let r1 = (sq1 / 8) as i8;
        let mut sq2 = 0;
        while sq2 < 64 {
            if sq1 != sq2 {
                let f2 = (sq2 % 8) as i8;
                let r2 = (sq2 / 8) as i8;
                let df = (f2 - f1).signum();
                let dr = (r2 - r1).signum();

                if f1 == f2 || r1 == r2 || (f1 - f2).abs() == (r1 - r2).abs() {
                    let mut bb = 0u64;
                    let mut cf = f1 + df;
                    let mut cr = r1 + dr;
                    while cf != f2 || cr != r2 {
                        bb |= 1u64 << (cr * 8 + cf);
                        cf += df;
                        cr += dr;
                    }
                    table[sq1][sq2] = Bitboard(bb);
                }
            }
            sq2 += 1;
        }
        sq1 += 1;
    }
    table
}

const fn init_line() -> [[Bitboard; SQUARE_NB]; SQUARE_NB] {
    let mut table = [[Bitboard::EMPTY; SQUARE_NB]; SQUARE_NB];
    let mut sq1 = 0;
    while sq1 < 64 {
        let f1 = (sq1 % 8) as i8;
        let r1 = (sq1 / 8) as i8;
        let mut sq2 = 0;
        while sq2 < 64 {
            if sq1 != sq2 {
                let f2 = (sq2 % 8) as i8;
                let r2 = (sq2 / 8) as i8;
                let df = (f2 - f1).signum();
                let dr = (r2 - r1).signum();

                if f1 == f2 || r1 == r2 || (f1 - f2).abs() == (r1 - r2).abs() {
                    let mut bb = 0u64;
                    let mut cf = f1;
                    let mut cr = r1;
                    while cf >= 0 && cf < 8 && cr >= 0 && cr < 8 {
                        bb |= 1u64 << (cr * 8 + cf);
                        cf += df;
                        cr += dr;
                    }
                    cf = f1 - df;
                    cr = r1 - dr;
                    while cf >= 0 && cf < 8 && cr >= 0 && cr < 8 {
                        bb |= 1u64 << (cr * 8 + cf);
                        cf -= df;
                        cr -= dr;
                    }
                    table[sq1][sq2] = Bitboard(bb);
                }
            }
            sq2 += 1;
        }
        sq1 += 1;
    }
    table
}

static SLIDER_TABLES_PTR: AtomicPtr<SliderTables> = AtomicPtr::new(std::ptr::null_mut());
static SLIDER_TABLES_INIT: OnceLock<SliderTables> = OnceLock::new();

#[inline(always)]
pub fn slider_tables() -> &'static SliderTables {
    let ptr = SLIDER_TABLES_PTR.load(Ordering::Acquire);
    if !ptr.is_null() {
        return unsafe { &*ptr };
    }
    init_slider_tables_cold()
}

#[cold]
#[inline(never)]
fn init_slider_tables_cold() -> &'static SliderTables {
    let tables = SLIDER_TABLES_INIT.get_or_init(SliderTables::init);
    SLIDER_TABLES_PTR.store(tables as *const SliderTables as *mut SliderTables, Ordering::Release);
    tables
}

#[inline(always)]
pub fn pawn_attacks(color: Color, sq: Square) -> Bitboard {
    PAWN_ATTACKS[color as usize][sq as usize]
}

#[inline(always)]
pub fn knight_attacks(sq: Square) -> Bitboard {
    KNIGHT_ATTACKS[sq as usize]
}

#[inline(always)]
pub fn king_attacks(sq: Square) -> Bitboard {
    KING_ATTACKS[sq as usize]
}

#[inline(always)]
pub fn bishop_attacks(sq: Square, occ: Bitboard) -> Bitboard {
    slider_tables().bishop_attacks(sq, occ)
}

#[inline(always)]
pub fn rook_attacks(sq: Square, occ: Bitboard) -> Bitboard {
    slider_tables().rook_attacks(sq, occ)
}

#[inline(always)]
pub fn queen_attacks(sq: Square, occ: Bitboard) -> Bitboard {
    let tables = slider_tables();
    tables.bishop_attacks(sq, occ) | tables.rook_attacks(sq, occ)
}

#[inline(always)]
#[allow(dead_code)]
pub fn between(sq1: Square, sq2: Square) -> Bitboard {
    if !sq1.is_valid() || !sq2.is_valid() {
        return Bitboard::EMPTY;
    }
    BETWEEN[sq1 as usize][sq2 as usize]
}

#[inline(always)]
#[allow(dead_code)]
pub fn aligned(sq1: Square, sq2: Square, sq3: Square) -> bool {
    if !sq1.is_valid() || !sq2.is_valid() || !sq3.is_valid() {
        return false;
    }
    sq1 == sq3 || LINE[sq1 as usize][sq3 as usize].contains(sq2)
}

impl SliderTables {
    fn init() -> Self {
        let use_pext = crate::setwise::detect_slider_style();
        let mut total_entries = 0usize;
        for sq in 0..64 {
            total_entries += 1usize << Self::bishop_mask(sq).count_ones();
            total_entries += 1usize << Self::rook_mask(sq).count_ones();
        }

        let mut attack_table = HugeBuffer::<Bitboard>::zeroed(total_entries);
        let mut prng = Prng(1070372);
        let mut cursor = 0usize;

        let bishop_meta = Self::init_slider(true, use_pext, &mut attack_table, &mut cursor, &mut prng);
        let rook_meta = Self::init_slider(false, use_pext, &mut attack_table, &mut cursor, &mut prng);
        debug_assert_eq!(cursor, total_entries);

        let base_ptr = attack_table.as_ptr();
        let make_entries = |meta: &[Magic; SQUARE_NB]| -> [SliderEntry; SQUARE_NB] {
            std::array::from_fn(|sq| {
                let m = &meta[sq];
                SliderEntry {
                    attacks: unsafe { base_ptr.add(m.offset) },
                    mask: m.mask,
                    magic: m.magic,
                    shift: m.shift,
                }
            })
        };

        Self {
            bishop_entries: make_entries(&bishop_meta),
            rook_entries: make_entries(&rook_meta),
            _attack_table: attack_table,
            use_pext,
        }
    }

    #[inline(always)]
    pub fn bishop_attacks(&self, sq: Square, occ: Bitboard) -> Bitboard {
        let entry = &self.bishop_entries[sq as usize];
        #[cfg(all(target_arch = "x86_64", target_feature = "bmi2"))]
        if self.use_pext {
            return unsafe { *entry.attacks.add(crate::setwise::pext_index(occ.0, entry.mask)) };
        }
        unsafe { *entry.attacks.add(crate::setwise::magic_index(occ.0, entry.mask, entry.shift, entry.magic)) }
    }

    #[inline(always)]
    pub fn rook_attacks(&self, sq: Square, occ: Bitboard) -> Bitboard {
        let entry = &self.rook_entries[sq as usize];
        #[cfg(all(target_arch = "x86_64", target_feature = "bmi2"))]
        if self.use_pext {
            return unsafe { *entry.attacks.add(crate::setwise::pext_index(occ.0, entry.mask)) };
        }
        unsafe { *entry.attacks.add(crate::setwise::magic_index(occ.0, entry.mask, entry.shift, entry.magic)) }
    }

    fn init_slider(
        is_bishop: bool,
        use_pext: bool,
        table: &mut [Bitboard],
        cursor: &mut usize,
        prng: &mut Prng,
    ) -> [Magic; SQUARE_NB] {
        let mut magics = [const {
            Magic {
                mask: 0,
                magic: 0,
                shift: 0,
                offset: 0,
            }
        }; SQUARE_NB];

        for sq in 0..64 {
            let mask = if is_bishop { Self::bishop_mask(sq) } else { Self::rook_mask(sq) };
            let bits = mask.count_ones() as u8;
            let size = 1usize << bits;
            let shift = 64 - bits;
            let offset = *cursor;
            *cursor += size;

            if use_pext {
                for i in 0..size {
                    let occ = Self::index_to_occupancy(i, bits, mask);
                    table[offset + i] = if is_bishop {
                        Self::bishop_rays(sq, Bitboard(occ))
                    } else {
                        Self::rook_rays(sq, Bitboard(occ))
                    };
                }
                magics[sq] = Magic {
                    mask,
                    magic: 0,
                    shift,
                    offset,
                };
                continue;
            }

            let mut occupancies = vec![0u64; size];
            let mut attacks = vec![Bitboard::EMPTY; size];

            for i in 0..size {
                occupancies[i] = Self::index_to_occupancy(i, bits, mask);
                attacks[i] = if is_bishop {
                    Self::bishop_rays(sq, Bitboard(occupancies[i]))
                } else {
                    Self::rook_rays(sq, Bitboard(occupancies[i]))
                };
            }

            loop {
                let magic = prng.sparse();
                if ((mask.wrapping_mul(magic)) >> 56).count_ones() < 6 {
                    continue;
                }

                table[offset..offset + size].fill(Bitboard::EMPTY);
                let mut fail = false;

                for i in 0..size {
                    let idx = offset + (((occupancies[i].wrapping_mul(magic)) >> shift) as usize);
                    if table[idx] == Bitboard::EMPTY {
                        table[idx] = attacks[i];
                    } else if table[idx] != attacks[i] {
                        fail = true;
                        break;
                    }
                }

                if !fail {
                    magics[sq] = Magic {
                        mask,
                        magic,
                        shift,
                        offset,
                    };
                    break;
                }
            }
        }

        magics
    }

    fn index_to_occupancy(index: usize, bits: u8, mut mask: u64) -> u64 {
        let mut occ = 0u64;
        for i in 0..bits {
            let lsb = mask.trailing_zeros();
            mask &= mask - 1;
            if (index & (1 << i)) != 0 {
                occ |= 1u64 << lsb;
            }
        }
        occ
    }

    fn bishop_mask(sq: usize) -> u64 {
        let f = (sq % 8) as i8;
        let r = (sq / 8) as i8;
        let mut mask = 0u64;
        for (df, dr) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
            let (mut cf, mut cr) = (f + df, r + dr);
            while cf > 0 && cf < 7 && cr > 0 && cr < 7 {
                mask |= 1u64 << (cr * 8 + cf);
                cf += df;
                cr += dr;
            }
        }
        mask
    }

    fn rook_mask(sq: usize) -> u64 {
        let f = (sq % 8) as i8;
        let r = (sq / 8) as i8;
        let mut mask = 0u64;
        for (df, dr) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (mut cf, mut cr) = (f + df, r + dr);
            while (df != 0 && cf > 0 && cf < 7) || (dr != 0 && cr > 0 && cr < 7) {
                mask |= 1u64 << (cr * 8 + cf);
                cf += df;
                cr += dr;
            }
        }
        mask
    }

    fn bishop_rays(sq: usize, occ: Bitboard) -> Bitboard {
        let f = (sq % 8) as i8;
        let r = (sq / 8) as i8;
        let mut bb = 0u64;
        for (df, dr) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
            let (mut cf, mut cr) = (f + df, r + dr);
            while (0..8).contains(&cf) && (0..8).contains(&cr) {
                let bit = 1u64 << (cr * 8 + cf);
                bb |= bit;
                if (occ.0 & bit) != 0 {
                    break;
                }
                cf += df;
                cr += dr;
            }
        }
        Bitboard(bb)
    }

    fn rook_rays(sq: usize, occ: Bitboard) -> Bitboard {
        let f = (sq % 8) as i8;
        let r = (sq / 8) as i8;
        let mut bb = 0u64;
        for (df, dr) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (mut cf, mut cr) = (f + df, r + dr);
            while (0..8).contains(&cf) && (0..8).contains(&cr) {
                let bit = 1u64 << (cr * 8 + cf);
                bb |= bit;
                if (occ.0 & bit) != 0 {
                    break;
                }
                cf += df;
                cr += dr;
            }
        }
        Bitboard(bb)
    }
}

struct Prng(u64);
impl Prng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }

    fn sparse(&mut self) -> u64 {
        self.next() & self.next() & self.next()
    }
}