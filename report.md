# Profile Summary: `profile.json.gz`

**Target output (tail):**
```text
info depth 11 seldepth 24 score cp 1 nodes 64112 nps 238334 hashfull 827 time 269 pv d4d3 a5a4 d7e6 e1d2 f3h3 d2h6 d3c3 c2b2 c3b3 b2a2 b3b8
info depth 12 seldepth 25 score cp 10 nodes 96340 nps 241453 hashfull 831 time 399 pv d4d3 a5a4 d7e6 e1d2 d3a3 a4a3 f3a3 d2h6 a3h3 h6c1 h3h5 c2d3
Bench: 3385923 nodes 214242 nps
```

## Thread `t-4` (Thread <15604>) -- CPU: 8842.9 ms

### Component Breakdown (by Self CPU %)
| Component | Self % | Max Total % | Funcs | Top Function |
|---|---:|---:|---:|---|
| `Ruthless::nnue` | 47.2% | 7.0% | 57 | `Ruthless::nnue::forward::l1_forward_avx2() (inl)` |
| `Ruthless::movepick` | 9.1% | 3.0% | 10 | `Ruthless::movepick::MovePicker::next()` |
| `Ruthless::search` | 8.2% | 3.8% | 6 | `Ruthless::search::Searcher::negamax()` |
| `Ruthless::board` | 4.7% | 1.2% | 9 | `Ruthless::board::Board::make_move()` |
| `Ruthless::types` | 4.5% | 2.7% | 9 | `Ruthless::types::Move::move_type() (inl?)` |
| `Ruthless::bitboard` | 4.2% | 2.2% | 6 | `Ruthless::bitboard::impl$2::bitand() (inl?)` |
| `Ruthless::tt` | 2.7% | 1.3% | 4 | `Ruthless::tt::TranspositionTable::probe() (inl?)` |
| `[std]` | 2.4% | 1.5% | 12 | `core::ptr::write() (inl?)` |
| `Ruthless::attacks` | 1.9% | 0.7% | 5 | `Ruthless::attacks::SliderTables::bishop_attacks() (inl?)` |
| `Ruthless::setwise` | 1.0% | 0.5% | 3 | `Ruthless::setwise::extract_moves() (inl?)` |
| `[external]` | 1.0% | 0.7% | 2 | `fun_2a5e30` |
| `Ruthless::pawn_pairs` | 0.7% | 0.5% | 2 | `Ruthless::pawn_pairs::append_move_pawn_pair_diffs()` |
| `[simd]` | 0.7% | 3.3% | 4 | `core::core_arch::x86::avx::_mm256_store_si256() (inl?)` |
| `Ruthless::see` | 0.5% | 0.5% | 1 | `Ruthless::see::see()` |
| `Ruthless::zobrist` | 0.3% | 0.3% | 1 | `Ruthless::zobrist::h2() (inl)` |
| `Ruthless::movegen` | 0.2% | 0.2% | 1 | `Ruthless::movegen::generate_pawn_captures_pseudo() (inl?)` |
| `Ruthless::alloc` | 0.2% | 0.2% | 1 | `Ruthless::alloc::impl$1::deref() (inl?)` |
| `__chkstk()` | 0.2% | 0.2% | 1 | `__chkstk()` |

### Hot Functions (Self %)
| Handle | Function | Component | Self % | Total % |
|---|---|---|---:|---:|
| `f-326` | `core::core_arch::x86::avx2::_mm256_add_epi16() (inl?)` | `[simd]` | 11.7% | 11.7% |
| `f-345` | `core::core_arch::x86::avx2::_mm256_sub_epi16() (inl?)` | `[simd]` | 8.1% | 8.1% |
| `f-339` | `core::core_arch::x86::avx2::_mm256_maddubs_epi16() (inl)` | `[simd]` | 7.0% | 7.0% |
| `f-308` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 3.8% | 3.8% |
| `f-421` | `core::core_arch::x86::avx::_mm256_load_si256() (inl?)` | `[simd]` | 3.3% | 3.3% |
| `f-334` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 3.0% | 3.0% |
| `f-397` | `Ruthless::types::Move::move_type() (inl?)` | `Ruthless::types` | 2.7% | 2.7% |
| `f-344` | `core::core_arch::x86::sse2::_mm_load_si128() (inl?)` | `[simd]` | 2.5% | 2.5% |
| `f-316` | `Ruthless::search::Searcher::corrected_eval() (inl?)` | `Ruthless::search` | 2.2% | 2.2% |
| `f-330` | `Ruthless::bitboard::impl$2::bitand() (inl?)` | `Ruthless::bitboard` | 2.2% | 2.2% |
| `f-380` | `core::sync::atomic::atomic_load() (inl?)` | `[atomic]` | 1.7% | 1.7% |
| `f-340` | `Ruthless::movepick::MovePicker::score_quiets_with() (inl)` | `Ruthless::movepick` | 1.6% | 1.6% |
| `f-383` | `core::core_arch::x86::avx2::_mm256_madd_epi16() (inl)` | `[simd]` | 1.6% | 1.6% |
| `f-415` | `core::ptr::non_null::impl$15::eq() (inl?)` | `[std]` | 1.5% | 1.5% |
| `f-404` | `Ruthless::movepick::MovePicker::pick_best() (inl)` | `Ruthless::movepick` | 1.4% | 1.4% |
| `f-372` | `core::core_arch::x86::sse::_mm_prefetch() (inl?)` | `[simd]` | 1.4% | 1.4% |
| `f-384` | `Ruthless::nnue::threats::collect_xray_threat_diffs_both()` | `Ruthless::nnue` | 1.3% | 1.3% |
| `f-417` | `Ruthless::board::Board::make_move()` | `Ruthless::board` | 1.2% | 1.2% |
| `f-315` | `Ruthless::search::Searcher::quiescence()` | `Ruthless::search` | 1.0% | 1.0% |
| `f-401` | `core::core_arch::x86::avx::_mm256_store_si256() (inl?)` | `[simd]` | 1.0% | 1.0% |

### Top Inclusive Functions (Total %)
| Handle | Function | Component | Total % |
|---|---|---|---:|
| `f-297` | `Ruthless::uci::run_bench_cli()` | `Ruthless::uci` | 99.5% |
| `f-298` | `Ruthless::uci::run_bench()` | `Ruthless::uci` | 99.5% |
| `f-308` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 99.4% |
| `f-306` | `Ruthless::threadpool::ThreadPool::start_search()` | `Ruthless::threadpool` | 99.3% |
| `f-307` | `Ruthless::search::Searcher::search()` | `Ruthless::search` | 99.3% |
| `f-317` | `Ruthless::eval::evaluate()` | `Ruthless::eval` | 59.9% |
| `f-318` | `Ruthless::nnue::evaluate_scaled()` | `Ruthless::nnue` | 59.8% |
| `f-315` | `Ruthless::search::Searcher::quiescence()` | `Ruthless::search` | 46.3% |
| `f-319` | `Ruthless::board::Board::ensure_threats_ready()` | `Ruthless::board` | 27.8% |
| `f-320` | `Ruthless::board::Board::ensure_threats_ready_slow()` | `Ruthless::board` | 27.7% |
| `f-321` | `Ruthless::board::Board::update_threat_frame_step()` | `Ruthless::board` | 18.5% |
| `f-364` | `Ruthless::board::Board::ensure_accumulator_ready()` | `Ruthless::board` | 16.8% |
| `f-365` | `Ruthless::board::Board::ensure_accumulator_ready_slow()` | `Ruthless::board` | 16.8% |
| `f-334` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 16.6% |
| `f-336` | `Ruthless::nnue::forward::forward_multilayer_raw()` | `Ruthless::nnue` | 15.0% |
| `f-324` | `Ruthless::nnue::simd::apply_threat_delta_from_avx2()` | `Ruthless::nnue` | 14.8% |
| `f-322` | `Ruthless::nnue::accumulator::ThreatAccumulator::apply_lists_from()` | `Ruthless::nnue` | 14.8% |
| `f-323` | `Ruthless::nnue::simd::apply_threat_delta_from_simd()` | `Ruthless::nnue` | 14.8% |
| `f-325` | `Ruthless::nnue::simd::apply_threat_chunk_12()` | `Ruthless::nnue` | 11.7% |
| `f-409` | `Ruthless::nnue::accumulator::refresh_side_with_finny()` | `Ruthless::nnue` | 10.4% |

### Hot Source Annotations

#### `Ruthless::search::Searcher::negamax()` (`f-308` -- self: 3.8%, total: 3.8%)
```text
Self time: 610 samples, Total time: 16168 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\search\negamax.rs (1104 lines)
  622 of 16183 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  798                   
  799                           let mut picker_buf = std::mem::MaybeUninit::<MovePicker>::uninit();
  800               20          let picker = MovePicker::init_in_place(&mut picker_buf, tt_move, killers, counter_move, in_check);
  801       2        3          let mut discovered_candidates: Option<Bitboard> = None;
  802               11          let their_king = board.king_square(!board.side_to_move);
  803                   
  804      97     2372          while let Some(m) = picker.next(
  805                               board,
  806                               &self.history,
  807                3              &self.pawn_history,
  808                4              &self.conthist,
  809                5              &self.noisy_history,
  810                               ply,
  811                               &self.played_pieces,
```

#### `Ruthless::movepick::MovePicker::next()` (`f-334` -- self: 3.0%, total: 3.0%)
```text
Self time: 482 samples, Total time: 2697 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\movepick.rs (762 lines)
  1334 of 2792 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  443                           let mut i = self.cur_idx;
  444                           let count = self.moves.count;
  445       7        7          let s0 = unsafe { self.scores[i].assume_init() };
  446      11       11          let mut best0 = ((s0 as i64) << 16) | ((255 - i) as i64);
  447       1        1          i += 1;
  448                   
  449       1        1          if i < count {
  450       2        2              let s1 = unsafe { self.scores[i].assume_init() };
  451       3        3              let mut best1 = ((s1 as i64) << 16) | ((255 - i) as i64);
  452                               i += 1;
  453                   
  454      49       50              while i + 1 < count {
  455      29       29                  let a = unsafe { self.scores[i].assume_init() };
  456      30       30                  let b = unsafe { self.scores[i + 1].assume_init() };
  457       6        7                  let cand0 = ((a as i64) << 16) | ((255 - i) as i64);
  458      13       13                  let cand1 = ((b as i64) << 16) | ((254 - i) as i64);
  459               38                  best0 = best0.max(cand0);
  460               12                  best1 = best1.max(cand1);
  461                                   i += 2;
  462                               }
  463                   
  464      32       32              if i < count {
  465      15       16                  let a = unsafe { self.scores[i].assume_init() };
  466       5        6                  let cand = ((a as i64) << 16) | ((255 - i) as i64);
  467                1                  best0 = best0.max(cand);
  468                               }
  469                   
  470                9              best0 = best0.max(best1);
  471                           }
  472                   
```

#### `Ruthless::types::Move::move_type() (inl?)` (`f-397` -- self: 2.7%, total: 2.7%)
```text
Self time: 440 samples, Total time: 455 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\types.rs (406 lines)
  816 of 864 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  330                       #[inline(always)]
  331                       pub const fn move_type(self) -> MoveType {
  332     430      446          match (self.0 >> 14) & 3 {
  333                               0 => MoveType::Normal,
  334       2        2              1 => MoveType::Castling,
  335                               2 => MoveType::EnPassant,
  336                               3 => MoveType::Promotion,
       ...
  122                       #[inline(always)]
  123                       pub const fn color(self) -> Color {
  124      31       32          PIECE_COLORS[self as usize]
  125                       }
  126                   
  127                       #[inline(always)]
  128                       pub const fn piece_type(self) -> PieceType {
  129      82       87          PIECE_TYPES[self as usize]
  130                       }
  131                   }
       ...
  309                       #[inline(always)]
  310                       pub const fn from(self) -> Square {
  311      32       32          Square::new((self.0 & 0x3F) as u8)
  312                       }
  313                   
  314                       #[inline(always)]
  315                       pub const fn to(self) -> Square {
  316      44       44          Square::new(((self.0 >> 6) & 0x3F) as u8)
  317                       }
  318                   
```

### Call Tree (Top-Down)
```text
[Thread: t-4 (Thread <15604>, Ruthless.exe) | View: Full profile | Full: 16,044s]

Thread: Thread <15604>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Top-Down Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

.. [skipped 13 startup/std frames]
   f-297. Ruthless.exe!Ruthless::uci::run_bench_cli() (inl) [total: 99.5%, self: 0.0%]
   ├─ f-298. Ruthless.exe!Ruthless::uci::run_bench() [total: 99.5%, self: 0.0%]
   │  ├─ f-306. Ruthless.exe!Ruthless::threadpool::ThreadPool::start_search() [total: 99.3%, self: 0.0%]
   │  │  f-307. Ruthless.exe!Ruthless::search::Searcher::search() (inl) [total: 99.3%, self: 0.0%]
   │  │  ├─ f-308. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 99.2%, self: 0.0%]
   │  │  ├─ .. [collapsed 23 repeated recursive frames of Ruthless::search::Searcher::negamax() (99.2% -> 1.3%, self sum: 3.4%)]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (7 more children: combined 1.2%, max 0.9%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (11 more children: combined 0.6%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (14 more children: combined 0.7%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-315. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.9%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (8 more children: combined 0.9%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (12 more children: combined 0.6%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-315. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.0%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (7 more children: combined 1.0%, max 0.6%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (14 more children: combined 0.6%, max 0.2%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-315. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-317. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 1.0%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-318. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 1.0%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (3 more children: combined 1.0%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (9 more children: combined 0.7%, max 0.6%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (22 more children: combined 1.2%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-315. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.9%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-317. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 1.3%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-318. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 1.3%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (3 more children: combined 1.3%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (9 more children: combined 0.6%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-317. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 0.6%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.6%, max 0.6%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (16 more children: combined 0.7%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-315. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 3.2%, self: 0.0%]
```

### Call Tree (Bottom-Up)
```text
[Thread: t-4 (Thread <15604>, Ruthless.exe) | View: Full profile | Full: 16,044s]

Thread: Thread <15604>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Bottom-Up Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

f-326. Ruthless.exe!core::core_arch::x86::avx2::_mm256_add_epi16() (inl?) [total: 11.7%, self: 11.7%]
├─ f-325. Ruthless.exe!Ruthless::nnue::simd::apply_threat_chunk_12() (inl) [total: 5.1%, self: 0.0%]
│  f-324. Ruthless.exe!Ruthless::nnue::simd::apply_threat_delta_from_avx2() [total: 5.1%, self: 0.0%]
│  f-323. Ruthless.exe!Ruthless::nnue::simd::apply_threat_delta_from_simd() (inl?) [total: 5.1%, self: 0.0%]
│  f-322. Ruthless.exe!Ruthless::nnue::accumulator::ThreatAccumulator::apply_lists_from() (inl?) [total: 5.1%, self: 0.0%]
│  ├─ f-321. Ruthless.exe!Ruthless::board::Board::update_threat_frame_step() [total: 3.7%, self: 0.0%]
│  │  f-320. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready_slow() [total: 3.7%, self: 0.0%]
│  │  f-319. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready() (inl?) [total: 3.7%, self: 0.0%]
│  │  f-318. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl?) [total: 3.7%, self: 0.0%]
│  │  f-317. Ruthless.exe!Ruthless::eval::evaluate() (inl?) [total: 3.7%, self: 0.0%]
│  │  ├─ f-315. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.9%, self: 0.0%]
│  │  │  ├─ f-308. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 1.3%, self: 0.0%]
│  │  │  ├─ .. [collapsed 8 repeated recursive frames of Ruthless::search::Searcher::negamax() (1.3% -> 1.1%, self sum: 0.0%)]
│  │  │  │  │  │  │  │  │  │  └─ ... (2 more children: combined 1.1%, max 1.0%)
│  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │  │  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  │  └─ f-315. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.7%, self: 0.0%]
│  │  │     └─ ... (2 more children: combined 0.7%, max 0.4%)
│  │  └─ f-308. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 1.8%, self: 0.0%]
│  │  └─ .. [collapsed 9 repeated recursive frames of Ruthless::search::Searcher::negamax() (1.8% -> 1.4%, self sum: 0.0%)]
│  │     │  │  │  │  │  │  │  └─ ... (2 more children: combined 1.4%, max 1.1%)
│  │     │  │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │     │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │     │  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │     │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │     │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │     │  └─ ... (1 more children: combined 0.0%, max 0.0%)
```

