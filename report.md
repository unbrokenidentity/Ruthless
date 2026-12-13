# Profile Summary: `profile.json.gz`

**Target output (tail):**
```text
info depth 11 seldepth 20 score cp 10 nodes 35784 nps 144874 hashfull 828 time 247 pv d4d3 a5a4 d3a3 a4a3 f3a3 e1c3 d7e6 c3d2 a3h3 d2h6 h3h5
info depth 12 seldepth 21 score cp 12 nodes 44283 nps 151136 hashfull 829 time 293 pv d4d3 a5a4 d3a3 a4a3 f3a3 e1c3 d7e6 c3d2 a3h3 d2h6 h3h5 h6e3
Bench: 3275139 nodes 113819 nps
```

## Thread `t-3` (Thread <11800>) -- CPU: 8957.1 ms

### Component Breakdown (by Self CPU %)
| Component | Self % | Max Total % | Funcs | Top Function |
|---|---:|---:|---:|---|
| `Ruthless::nnue` | 48.3% | 7.8% | 54 | `Ruthless::nnue::forward::l1_forward_avx2() (inl)` |
| `Ruthless::movepick` | 8.3% | 2.9% | 11 | `Ruthless::movepick::MovePicker::next()` |
| `Ruthless::search` | 7.2% | 3.6% | 5 | `Ruthless::search::Searcher::negamax()` |
| `Ruthless::board` | 5.5% | 0.9% | 13 | `Ruthless::board::Board::make_move()` |
| `Ruthless::bitboard` | 4.2% | 1.9% | 7 | `Ruthless::bitboard::impl$2::bitand() (inl?)` |
| `Ruthless::types` | 3.8% | 1.9% | 9 | `Ruthless::types::impl$51::eq() (inl)` |
| `[std]` | 2.7% | 1.6% | 11 | `core::cmp::impls::impl$58::lt() (inl?)` |
| `Ruthless::tt` | 2.7% | 1.2% | 4 | `Ruthless::tt::TranspositionTable::probe() (inl?)` |
| `Ruthless::attacks` | 2.0% | 0.7% | 6 | `Ruthless::attacks::SliderTables::bishop_attacks() (inl?)` |
| `Ruthless::setwise` | 1.2% | 0.7% | 3 | `Ruthless::setwise::extract_moves() (inl?)` |
| `[simd]` | 0.9% | 12.3% | 6 | `core::core_arch::x86::avx::_mm256_store_si256() (inl?)` |
| `[external]` | 0.7% | 0.5% | 2 | `fun_2a5e30` |
| `Ruthless::pawn_pairs` | 0.6% | 0.3% | 3 | `Ruthless::pawn_pairs::append_move_pawn_pair_diffs()` |
| `Ruthless::see` | 0.5% | 0.5% | 1 | `Ruthless::see::see()` |
| `Ruthless::alloc` | 0.3% | 0.3% | 1 | `Ruthless::alloc::impl$1::deref() (inl?)` |
| `Ruthless::zobrist` | 0.3% | 0.3% | 1 | `Ruthless::zobrist::h2() (inl)` |
| `Ruthless::movegen` | 0.3% | 0.3% | 1 | `Ruthless::movegen::generate_pawn_captures_pseudo() (inl?)` |
| `[atomic]` | 0.2% | 1.8% | 1 | `core::sync::atomic::atomic_load() (inl?)` |
| `__chkstk()` | 0.2% | 0.2% | 1 | `__chkstk()` |

### Hot Functions (Self %)
| Handle | Function | Component | Self % | Total % |
|---|---|---|---:|---:|
| `f-398` | `core::core_arch::x86::avx2::_mm256_add_epi16() (inl?)` | `[simd]` | 12.3% | 12.3% |
| `f-472` | `core::core_arch::x86::avx2::_mm256_maddubs_epi16() (inl)` | `[simd]` | 7.8% | 7.8% |
| `f-397` | `core::core_arch::x86::avx2::_mm256_sub_epi16() (inl?)` | `[simd]` | 7.7% | 7.7% |
| `f-365` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 3.6% | 3.6% |
| `f-404` | `core::core_arch::x86::avx::_mm256_load_si256() (inl?)` | `[simd]` | 3.0% | 3.0% |
| `f-417` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 2.9% | 2.9% |
| `f-381` | `core::core_arch::x86::sse2::_mm_load_si128() (inl?)` | `[simd]` | 2.5% | 2.5% |
| `f-440` | `Ruthless::search::Searcher::corrected_eval() (inl?)` | `Ruthless::search` | 2.1% | 2.1% |
| `f-378` | `core::core_arch::x86::sse::_mm_prefetch() (inl?)` | `[simd]` | 2.0% | 2.0% |
| `f-501` | `Ruthless::bitboard::impl$2::bitand() (inl?)` | `Ruthless::bitboard` | 1.9% | 1.9% |
| `f-497` | `Ruthless::types::impl$51::eq() (inl)` | `Ruthless::types` | 1.9% | 1.9% |
| `f-388` | `core::sync::atomic::atomic_load() (inl?)` | `[atomic]` | 1.8% | 1.8% |
| `f-421` | `core::ptr::non_null::impl$15::eq() (inl?)` | `[std]` | 1.6% | 1.6% |
| `f-484` | `Ruthless::movepick::MovePicker::score_quiets_with() (inl)` | `Ruthless::movepick` | 1.5% | 1.5% |
| `f-423` | `Ruthless::nnue::threats::collect_xray_threat_diffs_both()` | `Ruthless::nnue` | 1.4% | 1.4% |
| `f-418` | `core::core_arch::x86::avx2::_mm256_madd_epi16() (inl)` | `[simd]` | 1.3% | 1.3% |
| `f-511` | `Ruthless::movepick::MovePicker::pick_best() (inl)` | `Ruthless::movepick` | 1.3% | 1.3% |
| `f-513` | `core::core_arch::x86::avx::_mm256_store_si256() (inl?)` | `[simd]` | 1.2% | 1.2% |
| `f-408` | `Ruthless::board::Board::make_move()` | `Ruthless::board` | 0.9% | 0.9% |
| `f-456` | `Ruthless::nnue::accumulator::refresh_side_with_finny() (inl)` | `Ruthless::nnue` | 0.9% | 0.9% |

### Top Inclusive Functions (Total %)
| Handle | Function | Component | Total % |
|---|---|---|---:|
| `f-346` | `Ruthless::uci::run_bench_cli()` | `Ruthless::uci` | 99.5% |
| `f-352` | `Ruthless::uci::run_bench()` | `Ruthless::uci` | 99.5% |
| `f-363` | `Ruthless::threadpool::ThreadPool::start_search()` | `Ruthless::threadpool` | 99.3% |
| `f-364` | `Ruthless::search::Searcher::search()` | `Ruthless::search` | 99.3% |
| `f-365` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 99.3% |
| `f-367` | `Ruthless::eval::evaluate()` | `Ruthless::eval` | 61.3% |
| `f-368` | `Ruthless::nnue::evaluate_scaled()` | `Ruthless::nnue` | 61.2% |
| `f-366` | `Ruthless::search::Searcher::quiescence()` | `Ruthless::search` | 46.8% |
| `f-370` | `Ruthless::board::Board::ensure_threats_ready()` | `Ruthless::board` | 29.4% |
| `f-371` | `Ruthless::board::Board::ensure_threats_ready_slow()` | `Ruthless::board` | 29.2% |
| `f-372` | `Ruthless::board::Board::update_threat_frame_step()` | `Ruthless::board` | 20.3% |
| `f-392` | `Ruthless::board::Board::ensure_accumulator_ready()` | `Ruthless::board` | 16.6% |
| `f-393` | `Ruthless::board::Board::ensure_accumulator_ready_slow()` | `Ruthless::board` | 16.5% |
| `f-375` | `Ruthless::nnue::simd::apply_threat_delta_from_avx2()` | `Ruthless::nnue` | 15.9% |
| `f-373` | `Ruthless::nnue::accumulator::ThreatAccumulator::apply_lists_from()` | `Ruthless::nnue` | 15.9% |
| `f-374` | `Ruthless::nnue::simd::apply_threat_delta_from_simd()` | `Ruthless::nnue` | 15.9% |
| `f-417` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 15.7% |
| `f-382` | `Ruthless::nnue::forward::forward_multilayer_raw()` | `Ruthless::nnue` | 14.9% |
| `f-376` | `Ruthless::nnue::simd::apply_threat_chunk_12()` | `Ruthless::nnue` | 12.1% |
| `f-383` | `Ruthless::nnue::forward::l1_forward()` | `Ruthless::nnue` | 10.5% |

### Hot Source Annotations

#### `Ruthless::search::Searcher::negamax()` (`f-365` -- self: 3.6%, total: 3.6%)
```text
Self time: 1067 samples, Total time: 29131 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\search\negamax.rs (1150 lines)
  1112 of 29183 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  921                               }
  922                   
  923      27       27              if is_quiet && quiet_count < 64 {
  924                                   quiet_moves[quiet_count].write(m);
  925       6        6                  quiet_count += 1;
  926       3        3              } else if !is_quiet && noisy_count < 32 {
  927                                   noisy_moves[noisy_count].write(m);
  928       1        1                  noisy_count += 1;
  929                               }
  930                   
  931                               if (ply as usize) < MAX_PLY {
  932       6        7                  self.played_moves[ply as usize] = m;
  933       4       16                  self.played_pieces[ply as usize] = board.piece_on[m.from()];
  934      16       16                  self.prev_is_capture[ply as usize] = is_capture;
  935       3       11                  self.prev_victim[ply as usize] = if is_capture { noisy_victim_index(board, m) as u8 } else { 0 };
  936               12                  let pt = picker.pawn_threats(board);
  937       9       25                  self.played_threat_state[ply as usize] = ((pt.contains(m.from()) as u8) << 1) | (pt.contains(m.to()) as u8);
  938                               }
  939                   
  940       1        1              let nodes_before = if ply == 0 { self.nodes } else { 0 };
  941                               let lmr_depth_threshold = if tt_pv { 2 } else { 1 };
  942       3        3              let lmr_applies = depth >= 2 && moves_searched >= lmr_depth_threshold && (!tt_pv || is_quiet);
  943       3        3              let is_see_ge_zero = lmr_applies && !is_quiet && picker.last_see_ge_zero;
  944                   
  945      12       12              let direct_check = if moves_searched == 0 {
  946               85                  board.gives_direct_check(m)
  947                               } else {
  948               49                  picker.gives_check(board, m)
  949                               };
  950                   
```

#### `Ruthless::movepick::MovePicker::next()` (`f-417` -- self: 2.9%, total: 2.9%)
```text
Self time: 856 samples, Total time: 4619 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\movepick.rs (784 lines)
  2379 of 4882 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  466                           let mut i = self.cur_idx;
  467                           let count = self.moves.count;
  468      26       26          let s0 = unsafe { self.scores[i].assume_init() };
  469       3        3          let mut best0 = ((s0 as i64) << 16) | ((255 - i) as i64);
  470      19       19          i += 1;
  471                   
  472                           if i < count {
  473      16       16              let s1 = unsafe { self.scores[i].assume_init() };
  474       5        5              let mut best1 = ((s1 as i64) << 16) | ((255 - i) as i64);
  475                               i += 1;
  476                   
  477      81       81              while i + 1 < count {
  478      40       41                  let a = unsafe { self.scores[i].assume_init() };
  479      41       42                  let b = unsafe { self.scores[i + 1].assume_init() };
  480      13       15                  let cand0 = ((a as i64) << 16) | ((255 - i) as i64);
  481      27       28                  let cand1 = ((b as i64) << 16) | ((254 - i) as i64);
  482               32                  best0 = best0.max(cand0);
  483               14                  best1 = best1.max(cand1);
  484                                   i += 2;
  485                               }
  486                   
  487      52       52              if i < count {
  488      11       11                  let a = unsafe { self.scores[i].assume_init() };
  489       3        3                  let cand = ((a as i64) << 16) | ((255 - i) as i64);
  490                3                  best0 = best0.max(cand);
  491                               }
  492                   
  493               13              best0 = best0.max(best1);
  494                           }
  495                   
```

#### `Ruthless::search::Searcher::corrected_eval() (inl?)` (`f-440` -- self: 2.1%, total: 2.1%)
```text
Self time: 621 samples, Total time: 696 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\search\history.rs (366 lines)
  1001 of 1135 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
   32                       #[inline(always)]
   33                       pub(super) fn corrected_eval(&self, board: &Board, ply: u8, raw: i32) -> i32 {
   34       9        9          let side = board.side_to_move as usize;
   35       8       17          let bucket = (board.halfmove_clock as usize >> 4).min(CORR_BUCKETS - 1);
   36                   
   37       2        2          let p_idx = (board.pawn_hash as usize) & (CORR_ENTRIES - 1);
   38       2        2          let w_np_idx = (board.non_pawn_hash[0] as usize) & (CORR_ENTRIES - 1);
   39       1        1          let b_np_idx = (board.non_pawn_hash[1] as usize) & (CORR_ENTRIES - 1);
   40                   
   41                           let (pawn_term, np_term) = unsafe {
   42       2       15              let p = *self.pawn_corr.get_unchecked(bucket).get_unchecked(side).get_unchecked(p_idx) as i32;
   43     188      193              let w = *self.non_pawn_corr.get_unchecked(bucket).get_unchecked(0).get_unchecked(side).get_unchecked(w_np_idx) as i32;
   44     203      210              let b = *self.non_pawn_corr.get_unchecked(bucket).get_unchecked(1).get_unchecked(side).get_unchecked(b_np_idx) as i32;
   45                               (p, w + b)
   46                           };
       ...
   10                   pub(super) fn update_history_i16(val: &mut i16, bonus: i32) {
   11                       let clamped = bonus.clamp(-1600, 1600);
   12     198      207      let update = clamped - (*val as i32 * clamped.abs()) / 16384;
   13      14       23      *val = (*val as i32 + update).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
   14                   }
   15                   
   16                   #[inline(always)]
   17                   pub(super) fn update_corr(val: &mut i16, bonus: i32) {
   18      24       32      *val += (bonus - (*val as i32 * bonus.abs()) / 16384) as i16;
   19                   }
   20                   
```

### Call Tree (Top-Down)
```text
[Thread: t-3 (Thread <11800>, Ruthless.exe) | View: Full profile | Full: 29,409s]

Thread: Thread <11800>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Top-Down Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

.. [skipped 13 startup/std frames]
   f-346. Ruthless.exe!Ruthless::uci::run_bench_cli() (inl) [total: 99.5%, self: 0.0%]
   ├─ f-352. Ruthless.exe!Ruthless::uci::run_bench() [total: 99.5%, self: 0.0%]
   │  ├─ f-363. Ruthless.exe!Ruthless::threadpool::ThreadPool::start_search() [total: 99.3%, self: 0.0%]
   │  │  f-364. Ruthless.exe!Ruthless::search::Searcher::search() (inl) [total: 99.3%, self: 0.0%]
   │  │  ├─ f-365. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 99.2%, self: 0.0%]
   │  │  ├─ .. [collapsed 22 repeated recursive frames of Ruthless::search::Searcher::negamax() (99.2% -> 1.7%, self sum: 3.2%)]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (12 more children: combined 1.7%, max 1.1%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (11 more children: combined 0.7%, max 0.6%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (15 more children: combined 1.3%, max 0.7%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (16 more children: combined 1.2%, max 0.8%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-366. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.4%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (13 more children: combined 1.4%, max 0.7%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (19 more children: combined 0.8%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-366. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.2%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-367. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 0.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (2 more children: combined 0.8%, max 0.8%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (8 more children: combined 0.4%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (26 more children: combined 1.0%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-366. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 2.2%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-367. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 1.3%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-368. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 1.3%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (3 more children: combined 1.3%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-366. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.7%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (12 more children: combined 0.7%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (11 more children: combined 0.3%, max 0.1%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-367. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 0.7%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-368. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 0.7%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (3 more children: combined 0.7%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (21 more children: combined 0.7%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-366. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 2.6%, self: 0.0%]
```

### Call Tree (Bottom-Up)
```text
[Thread: t-3 (Thread <11800>, Ruthless.exe) | View: Full profile | Full: 29,409s]

Thread: Thread <11800>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Bottom-Up Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

f-398. Ruthless.exe!core::core_arch::x86::avx2::_mm256_add_epi16() (inl?) [total: 12.3%, self: 12.3%]
├─ f-376. Ruthless.exe!Ruthless::nnue::simd::apply_threat_chunk_12() (inl) [total: 5.3%, self: 0.0%]
│  f-375. Ruthless.exe!Ruthless::nnue::simd::apply_threat_delta_from_avx2() [total: 5.3%, self: 0.0%]
│  f-374. Ruthless.exe!Ruthless::nnue::simd::apply_threat_delta_from_simd() (inl?) [total: 5.3%, self: 0.0%]
│  f-373. Ruthless.exe!Ruthless::nnue::accumulator::ThreatAccumulator::apply_lists_from() (inl?) [total: 5.3%, self: 0.0%]
│  ├─ f-372. Ruthless.exe!Ruthless::board::Board::update_threat_frame_step() [total: 3.7%, self: 0.0%]
│  │  f-371. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready_slow() [total: 3.7%, self: 0.0%]
│  │  f-370. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready() (inl?) [total: 3.7%, self: 0.0%]
│  │  f-368. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl?) [total: 3.7%, self: 0.0%]
│  │  f-367. Ruthless.exe!Ruthless::eval::evaluate() (inl?) [total: 3.7%, self: 0.0%]
│  │  ├─ f-366. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 2.3%, self: 0.0%]
│  │  │  ├─ f-365. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 1.5%, self: 0.0%]
│  │  │  ├─ .. [collapsed 9 repeated recursive frames of Ruthless::search::Searcher::negamax() (1.5% -> 1.1%, self sum: 0.0%)]
│  │  │  │  │  │  │  │  │  │  │  └─ ... (2 more children: combined 1.1%, max 1.0%)
│  │  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  │  │  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  │  │  │  │  └─ ... (2 more children: combined 0.0%, max 0.0%)
│  │  │  │  │  └─ ... (2 more children: combined 0.2%, max 0.2%)
│  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  │  ├─ f-366. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.8%, self: 0.0%]
│  │  │  ├─ .. [collapsed 1 repeated recursive frames of Ruthless::search::Searcher::quiescence() (0.8% -> 0.5%, self sum: 0.0%)]
│  │  │  │  │  └─ ... (2 more children: combined 0.5%, max 0.4%)
│  │  │  │  └─ ... (1 more children: combined 0.3%, max 0.3%)
│  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  └─ f-365. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 1.4%, self: 0.0%]
│  │  └─ .. [collapsed 9 repeated recursive frames of Ruthless::search::Searcher::negamax() (1.4% -> 1.1%, self sum: 0.0%)]
│  │     │  │  │  │  │  │  │  └─ ... (2 more children: combined 1.1%, max 1.0%)
│  │     │  │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │     │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
```

