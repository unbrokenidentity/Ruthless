# Profile Summary: `profile.json.gz`

**Target output (tail):**
```text
info depth 11 seldepth 24 score cp 1 nodes 64112 nps 377129 hashfull 827 time 170 pv d4d3 a5a4 d7e6 e1d2 f3h3 d2h6 d3c3 c2b2 c3b3 b2a2 b3b8
info depth 12 seldepth 25 score cp 10 nodes 96340 nps 382301 hashfull 831 time 252 pv d4d3 a5a4 d7e6 e1d2 d3a3 a4a3 f3a3 d2h6 a3h3 h6c1 h3h5 c2d3
Bench: 3385923 nodes 207387 nps
```

## Thread `t-4` (Thread <16980>) -- CPU: 8385.3 ms

### Component Breakdown (by Self CPU %)
| Component | Self % | Max Total % | Funcs | Top Function |
|---|---:|---:|---:|---|
| `Ruthless::nnue` | 43.6% | 7.0% | 54 | `Ruthless::nnue::l1_forward_avx2() (inl)` |
| `Ruthless::movepick` | 9.4% | 3.1% | 11 | `Ruthless::movepick::MovePicker::next()` |
| `Ruthless::search` | 7.9% | 3.4% | 6 | `Ruthless::search::Searcher::negamax()` |
| `Ruthless::types` | 5.5% | 2.8% | 9 | `Ruthless::types::Move::move_type() (inl?)` |
| `Ruthless::board` | 4.4% | 1.0% | 9 | `Ruthless::board::Board::make_move()` |
| `Ruthless::bitboard` | 4.3% | 2.7% | 6 | `Ruthless::bitboard::impl$2::bitand() (inl?)` |
| `Ruthless::tt` | 3.3% | 1.1% | 5 | `Ruthless::tt::TranspositionTable::probe() (inl?)` |
| `[std]` | 3.2% | 0.9% | 13 | `core::ptr::const_ptr::impl$0::add() (inl?)` |
| `[external]` | 2.1% | 0.9% | 6 | `fun_2a5e30` |
| `Ruthless::attacks` | 1.8% | 0.6% | 5 | `Ruthless::attacks::SliderTables::bishop_attacks() (inl?)` |
| `[simd]` | 1.3% | 7.9% | 8 | `core::core_arch::x86::avx::_mm256_store_si256() (inl?)` |
| `Ruthless::setwise` | 1.0% | 0.5% | 4 | `Ruthless::setwise::extract_moves() (inl?)` |
| `Ruthless::pawn_pairs` | 0.6% | 0.4% | 2 | `Ruthless::pawn_pairs::append_move_pawn_pair_diffs()` |
| `Ruthless::see` | 0.5% | 0.5% | 1 | `Ruthless::see::see()` |
| `Ruthless::movegen` | 0.4% | 0.4% | 1 | `Ruthless::movegen::generate_pawn_captures_pseudo() (inl?)` |
| `Ruthless::alloc` | 0.3% | 0.3% | 1 | `Ruthless::alloc::impl$1::deref() (inl?)` |
| `__chkstk()` | 0.3% | 0.3% | 1 | `__chkstk()` |
| `Ruthless::zobrist` | 0.3% | 0.3% | 1 | `Ruthless::zobrist::h2() (inl)` |
| `[atomic]` | 0.2% | 1.8% | 1 | `core::sync::atomic::atomic_load() (inl?)` |
| `[os:vcruntime140.dll]` | 0.2% | 0.2% | 1 | `memmove` |

### Hot Functions (Self %)
| Handle | Function | Component | Self % | Total % |
|---|---|---|---:|---:|
| `f-330` | `core::core_arch::x86::sse::_mm_prefetch() (inl?)` | `[simd]` | 7.9% | 7.9% |
| `f-359` | `core::core_arch::x86::avx2::_mm256_maddubs_epi16() (inl)` | `[simd]` | 7.0% | 7.0% |
| `f-341` | `core::core_arch::x86::avx2::_mm256_add_epi16() (inl?)` | `[simd]` | 4.5% | 4.5% |
| `f-316` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 3.4% | 3.4% |
| `f-425` | `core::core_arch::x86::avx::_mm256_load_si256() (inl?)` | `[simd]` | 3.3% | 3.3% |
| `f-376` | `core::core_arch::x86::avx2::_mm256_sub_epi16() (inl?)` | `[simd]` | 3.2% | 3.2% |
| `f-340` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 3.1% | 3.1% |
| `f-390` | `Ruthless::types::Move::move_type() (inl?)` | `Ruthless::types` | 2.8% | 2.8% |
| `f-437` | `Ruthless::bitboard::impl$2::bitand() (inl?)` | `Ruthless::bitboard` | 2.7% | 2.7% |
| `f-339` | `core::core_arch::x86::sse2::_mm_load_si128() (inl?)` | `[simd]` | 2.5% | 2.5% |
| `f-405` | `Ruthless::search::Searcher::corrected_eval() (inl?)` | `Ruthless::search` | 2.2% | 2.2% |
| `f-338` | `Ruthless::nnue::apply_threat_chunk_12()` | `Ruthless::nnue` | 2.1% | 2.1% |
| `f-345` | `core::sync::atomic::atomic_load() (inl?)` | `[atomic]` | 1.8% | 1.8% |
| `f-397` | `Ruthless::movepick::MovePicker::pick_best() (inl)` | `Ruthless::movepick` | 1.7% | 1.7% |
| `f-385` | `core::core_arch::x86::avx2::_mm256_madd_epi16() (inl)` | `[simd]` | 1.5% | 1.5% |
| `f-382` | `core::core_arch::x86::avx::_mm256_store_si256() (inl?)` | `[simd]` | 1.5% | 1.5% |
| `f-377` | `Ruthless::nnue::collect_xray_threat_diffs_both()` | `Ruthless::nnue` | 1.5% | 1.5% |
| `f-393` | `Ruthless::movepick::MovePicker::score_quiets_with() (inl)` | `Ruthless::movepick` | 1.3% | 1.3% |
| `f-317` | `Ruthless::search::Searcher::quiescence()` | `Ruthless::search` | 1.2% | 1.2% |
| `f-449` | `Ruthless::tt::TranspositionTable::store() (inl?)` | `Ruthless::tt` | 1.1% | 1.1% |

### Top Inclusive Functions (Total %)
| Handle | Function | Component | Total % |
|---|---|---|---:|
| `f-302` | `Ruthless::uci::run_bench_cli()` | `Ruthless::uci` | 99.4% |
| `f-316` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 99.4% |
| `f-308` | `Ruthless::uci::run_bench()` | `Ruthless::uci` | 99.4% |
| `f-314` | `Ruthless::threadpool::ThreadPool::start_search()` | `Ruthless::threadpool` | 99.4% |
| `f-315` | `Ruthless::search::Searcher::search()` | `Ruthless::search` | 99.4% |
| `f-321` | `Ruthless::eval::evaluate()` | `Ruthless::eval` | 57.8% |
| `f-322` | `Ruthless::nnue::evaluate_scaled()` | `Ruthless::nnue` | 57.7% |
| `f-317` | `Ruthless::search::Searcher::quiescence()` | `Ruthless::search` | 46.6% |
| `f-323` | `Ruthless::board::Board::ensure_threats_ready()` | `Ruthless::board` | 28.3% |
| `f-324` | `Ruthless::board::Board::ensure_threats_ready_slow()` | `Ruthless::board` | 28.2% |
| `f-325` | `Ruthless::board::Board::update_threat_frame_step()` | `Ruthless::board` | 19.7% |
| `f-340` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 18.0% |
| `f-370` | `Ruthless::board::Board::ensure_accumulator_ready()` | `Ruthless::board` | 15.2% |
| `f-371` | `Ruthless::board::Board::ensure_accumulator_ready_slow()` | `Ruthless::board` | 15.1% |
| `f-327` | `Ruthless::nnue::apply_threat_delta_from_avx2()` | `Ruthless::nnue` | 14.6% |
| `f-356` | `Ruthless::nnue::forward_multilayer_raw()` | `Ruthless::nnue` | 13.9% |
| `f-326` | `Ruthless::nnue::ThreatAccumulator::apply_lists_from()` | `Ruthless::nnue` | 10.9% |
| `f-338` | `Ruthless::nnue::apply_threat_chunk_12()` | `Ruthless::nnue` | 10.8% |
| `f-357` | `Ruthless::nnue::l1_forward()` | `Ruthless::nnue` | 8.9% |
| `f-358` | `Ruthless::nnue::l1_forward_avx2()` | `Ruthless::nnue` | 8.8% |

### Hot Source Annotations

#### `Ruthless::search::Searcher::negamax()` (`f-316` -- self: 3.4%, total: 3.4%)
```text
Self time: 577 samples, Total time: 16696 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\search\negamax.rs (1104 lines)
  584 of 16705 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  798                   
  799                           let mut picker_buf = std::mem::MaybeUninit::<MovePicker>::uninit();
  800               16          let picker = MovePicker::init_in_place(&mut picker_buf, tt_move, killers, counter_move, in_check);
  801       3        3          let mut discovered_candidates: Option<Bitboard> = None;
  802               11          let their_king = board.king_square(!board.side_to_move);
  803                   
  804      77     2598          while let Some(m) = picker.next(
  805                               board,
  806                               &self.history,
  807               13              &self.pawn_history,
  808                               &self.conthist,
  809                3              &self.noisy_history,
  810                               ply,
  811                               &self.played_pieces,
  812                               &self.played_moves,
  813                           ) {
  814                1              if m == excluded_move {
  815                                   continue;
  816                               }
  817                   
  818       4       32              let is_capture = board.piece_on[m.to()] != Piece::None || m.move_type() == MoveType::EnPassant;
  819                               let is_quiet = !is_capture && m.move_type() != MoveType::Promotion;
  820       1        1              let hist = if moves_searched == 0 {
  821                                   0
  822       2        2              } else if picker.last_has_hist {
  823       1        2                  picker.last_hist
  824                               } else if is_quiet {
  825                2                  let pt = picker.pawn_threats(board);
  826               53                  self.quiet_history_score(board, ply, m, pt)
  827                               } else {
```

#### `Ruthless::movepick::MovePicker::next()` (`f-340` -- self: 3.1%, total: 3.1%)
```text
Self time: 518 samples, Total time: 3016 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\movepick.rs (762 lines)
  1410 of 3235 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  443                           let mut i = self.cur_idx;
  444                           let count = self.moves.count;
  445       8        8          let s0 = unsafe { self.scores[i].assume_init() };
  446      11       12          let mut best0 = ((s0 as i64) << 16) | ((255 - i) as i64);
  447       2        2          i += 1;
  448                   
  449       1        1          if i < count {
  450       6        6              let s1 = unsafe { self.scores[i].assume_init() };
  451       3        3              let mut best1 = ((s1 as i64) << 16) | ((255 - i) as i64);
  452                               i += 1;
  453                   
  454      39       43              while i + 1 < count {
  455      34       35                  let a = unsafe { self.scores[i].assume_init() };
  456      18       20                  let b = unsafe { self.scores[i + 1].assume_init() };
  457      67       69                  let cand0 = ((a as i64) << 16) | ((255 - i) as i64);
  458      19       19                  let cand1 = ((b as i64) << 16) | ((254 - i) as i64);
  459               33                  best0 = best0.max(cand0);
  460               11                  best1 = best1.max(cand1);
  461                                   i += 2;
  462                               }
  463                   
  464      19       20              if i < count {
  465      16       17                  let a = unsafe { self.scores[i].assume_init() };
  466      12       12                  let cand = ((a as i64) << 16) | ((255 - i) as i64);
  467                                   best0 = best0.max(cand);
  468                               }
  469                   
  470                9              best0 = best0.max(best1);
  471                           }
  472                   
```

#### `Ruthless::types::Move::move_type() (inl?)` (`f-390` -- self: 2.8%, total: 2.8%)
```text
Self time: 468 samples, Total time: 483 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\types.rs (406 lines)
  1031 of 1089 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  330                       #[inline(always)]
  331                       pub const fn move_type(self) -> MoveType {
  332     462      476          match (self.0 >> 14) & 3 {
  333                               0 => MoveType::Normal,
  334       6        7              1 => MoveType::Castling,
  335                               2 => MoveType::EnPassant,
  336                               3 => MoveType::Promotion,
       ...
  309                       #[inline(always)]
  310                       pub const fn from(self) -> Square {
  311      41       41          Square::new((self.0 & 0x3F) as u8)
  312                       }
  313                   
  314                       #[inline(always)]
  315                       pub const fn to(self) -> Square {
  316      54       57          Square::new(((self.0 >> 6) & 0x3F) as u8)
  317                       }
  318                   
  319                       #[inline(always)]
  320                       pub const fn promo_type(self) -> PieceType {
  321     128      128          match (self.0 >> 12) & 3 {
  322                               0 => PieceType::Knight,
  323                               1 => PieceType::Bishop,
  324                               2 => PieceType::Rook,
  325       3        3              3 => PieceType::Queen,
  326                               _ => PieceType::None,
  327                           }
```

### Call Tree (Top-Down)
```text
[Thread: t-4 (Thread <16980>, Ruthless.exe) | View: Full profile | Full: 16,543s]

Thread: Thread <16980>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Top-Down Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

.. [skipped 13 startup/std frames]
   │  f-302. Ruthless.exe!Ruthless::uci::run_bench_cli() (inl) [total: 99.4%, self: 0.0%]
   │  ├─ f-308. Ruthless.exe!Ruthless::uci::run_bench() [total: 99.4%, self: 0.0%]
   │  │  ├─ f-314. Ruthless.exe!Ruthless::threadpool::ThreadPool::start_search() [total: 99.4%, self: 0.0%]
   │  │  │  f-315. Ruthless.exe!Ruthless::search::Searcher::search() (inl) [total: 99.4%, self: 0.0%]
   │  │  │  ├─ f-316. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 99.3%, self: 0.0%]
   │  │  │  ├─ .. [collapsed 23 repeated recursive frames of Ruthless::search::Searcher::negamax() (99.3% -> 1.4%, self sum: 3.3%)]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (8 more children: combined 1.4%, max 1.0%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (11 more children: combined 0.7%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (11 more children: combined 0.5%, max 0.2%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (12 more children: combined 1.1%, max 0.7%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-317. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.7%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (9 more children: combined 0.7%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (10 more children: combined 0.7%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-317. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.4%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-321. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 0.7%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.7%, max 0.7%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (9 more children: combined 0.7%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (15 more children: combined 0.9%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-317. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.5%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-321. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 1.0%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-322. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 1.0%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (3 more children: combined 1.0%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (5 more children: combined 0.5%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (21 more children: combined 1.1%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-317. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 2.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-321. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 1.5%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-322. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 1.5%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (3 more children: combined 1.5%, max 0.6%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-317. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.1%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (11 more children: combined 1.0%, max 0.6%)
```

### Call Tree (Bottom-Up)
```text
[Thread: t-4 (Thread <16980>, Ruthless.exe) | View: Full profile | Full: 16,543s]

Thread: Thread <16980>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Bottom-Up Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

f-330. Ruthless.exe!core::core_arch::x86::sse::_mm_prefetch() (inl?) [total: 7.9%, self: 7.9%]
├─ f-389. Ruthless.exe!core::ptr::const_ptr::impl$0::add() (inl?) [total: 4.8%, self: 0.0%]
│  ├─ f-338. Ruthless.exe!Ruthless::nnue::apply_threat_chunk_12() [total: 2.0%, self: 0.0%]
│  │  f-327. Ruthless.exe!Ruthless::nnue::apply_threat_delta_from_avx2() [total: 2.0%, self: 0.0%]
│  │  ├─ f-326. Ruthless.exe!Ruthless::nnue::ThreatAccumulator::apply_lists_from() (inl) [total: 1.5%, self: 0.0%]
│  │  │  f-325. Ruthless.exe!Ruthless::board::Board::update_threat_frame_step() [total: 1.5%, self: 0.0%]
│  │  │  f-324. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready_slow() [total: 1.5%, self: 0.0%]
│  │  │  f-323. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready() (inl?) [total: 1.5%, self: 0.0%]
│  │  │  f-322. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl?) [total: 1.5%, self: 0.0%]
│  │  │  f-321. Ruthless.exe!Ruthless::eval::evaluate() (inl?) [total: 1.5%, self: 0.0%]
│  │  │  ├─ f-317. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.0%, self: 0.0%]
│  │  │  │  ├─ f-316. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 0.6%, self: 0.0%]
│  │  │  │  ├─ .. [collapsed 2 repeated recursive frames of Ruthless::search::Searcher::negamax() (0.6% -> 0.6%, self sum: 0.0%)]
│  │  │  │  │  └─ ... (1 more children: combined 0.6%, max 0.6%)
│  │  │  │  └─ ... (1 more children: combined 0.4%, max 0.4%)
│  │  │  └─ f-316. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 0.4%, self: 0.0%]
│  │  │     └─ ... (1 more children: combined 0.4%, max 0.4%)
│  │  └─ f-402. Ruthless.exe!Ruthless::nnue::ThreatList::as_slice() (inl) [total: 0.6%, self: 0.0%]
│  │     f-346. Ruthless.exe!Ruthless::board::Board::update_threat_frame_step_pre() [total: 0.6%, self: 0.0%]
│  │     f-324. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready_slow() [total: 0.6%, self: 0.0%]
│  │     f-323. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready() (inl?) [total: 0.6%, self: 0.0%]
│  │     f-322. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl?) [total: 0.6%, self: 0.0%]
│  │     f-321. Ruthless.exe!Ruthless::eval::evaluate() (inl?) [total: 0.6%, self: 0.0%]
│  │     ├─ f-317. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.4%, self: 0.0%]
│  │     │  └─ ... (2 more children: combined 0.4%, max 0.2%)
│  │     └─ ... (1 more children: combined 0.2%, max 0.2%)
│  ├─ f-514. Ruthless.exe!Ruthless::nnue::prefetch_psq_seq() (inl?) [total: 1.6%, self: 0.0%]
│  │  ├─ f-491. Ruthless.exe!Ruthless::nnue::apply_psq_lists_avx2() [total: 1.2%, self: 0.0%]
│  │  │  f-490. Ruthless.exe!Ruthless::nnue::apply_psq_lists() (inl) [total: 1.2%, self: 0.0%]
│  │  │  f-472. Ruthless.exe!Ruthless::nnue::refresh_side_with_finny() (inl) [total: 1.2%, self: 0.0%]
│  │  │  f-371. Ruthless.exe!Ruthless::board::Board::ensure_accumulator_ready_slow() [total: 1.2%, self: 0.0%]
```

