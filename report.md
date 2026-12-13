# Profile Summary: `profile.json.gz`

**Target output (tail):**
```text
info depth 11 seldepth 20 score cp 12 nodes 26960 nps 240714 hashfull 420 time 112 pv d4d3 a5a4 d3a3 a4a3 f3a3 e1d2 a3h3 d2h6 h3h5 h6e3 h5h4
info depth 12 seldepth 20 score cp 12 nodes 29272 nps 248067 hashfull 420 time 118 pv d4d3 a5a4 d3a3 a4a3 f3a3 e1d2 a3h3 d2h6 h3h5 h6e3 h5h4 c2d3
Bench: 2258569 nodes 166257 nps
```

## Thread `t-3` (Thread <10980>) -- CPU: 6352.7 ms

### Component Breakdown (by Self CPU %)
| Component | Self % | Max Total % | Funcs | Top Function |
|---|---:|---:|---:|---|
| `Ruthless::nnue` | 53.1% | 6.2% | 51 | `Ruthless::nnue::forward::kernels::l1_forward_avx2() (inl)` |
| `Ruthless::movepick` | 8.8% | 3.2% | 10 | `Ruthless::movepick::MovePicker::next()` |
| `Ruthless::search` | 8.7% | 5.2% | 4 | `Ruthless::search::Searcher::negamax()` |
| `Ruthless::board` | 3.9% | 1.4% | 6 | `Ruthless::board::Board::ensure_combined_slow()` |
| `Ruthless::bitboard` | 3.3% | 1.6% | 5 | `Ruthless::bitboard::impl$2::bitand() (inl?)` |
| `Ruthless::tt` | 2.3% | 1.0% | 5 | `Ruthless::tt::TranspositionTable::probe() (inl?)` |
| `[std]` | 2.2% | 0.6% | 13 | `core::ptr::non_null::impl$15::eq() (inl?)` |
| `Ruthless::types` | 2.0% | 0.3% | 9 | `Ruthless::types::Piece::color() (inl?)` |
| `[external]` | 1.7% | 0.7% | 6 | `fun_2a5e30` |
| `Ruthless::attacks` | 1.4% | 0.4% | 5 | `Ruthless::attacks::pawn_attacks() (inl?)` |
| `Ruthless::pawn_pairs` | 1.2% | 0.6% | 3 | `Ruthless::pawn_pairs::pawn_pair_index() (inl?)` |
| `[simd]` | 0.7% | 3.8% | 4 | `core::core_arch::x86::avx::_mm256_store_si256() (inl?)` |
| `Ruthless::setwise` | 0.6% | 0.4% | 2 | `Ruthless::setwise::extract_moves() (inl?)` |
| `Ruthless::see` | 0.5% | 0.5% | 1 | `Ruthless::see::see()` |
| `Ruthless::zobrist` | 0.3% | 0.3% | 1 | `Ruthless::zobrist::h2() (inl)` |
| `Ruthless::movegen` | 0.2% | 0.2% | 1 | `Ruthless::movegen::generate_pawn_captures_pseudo() (inl?)` |
| `[atomic]` | 0.2% | 1.4% | 1 | `core::sync::atomic::atomic_load() (inl?)` |

### Hot Functions (Self %)
| Handle | Function | Component | Self % | Total % |
|---|---|---|---:|---:|
| `f-381` | `core::core_arch::x86::avx2::_mm256_add_epi16() (inl?)` | `[simd]` | 12.1% | 12.1% |
| `f-417` | `core::core_arch::x86::sse::_mm_prefetch() (inl?)` | `[simd]` | 7.9% | 7.9% |
| `f-414` | `core::core_arch::x86::avx2::_mm256_maddubs_epi16() (inl)` | `[simd]` | 6.2% | 6.2% |
| `f-364` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 5.2% | 5.2% |
| `f-376` | `core::core_arch::x86::avx2::_mm256_sub_epi16() (inl?)` | `[simd]` | 4.4% | 4.4% |
| `f-397` | `Ruthless::nnue::threats::geometry::scan_rays_avx2() (inl)` | `Ruthless::nnue` | 4.2% | 4.2% |
| `f-398` | `core::core_arch::x86::sse2::_mm_load_si128() (inl?)` | `[simd]` | 3.8% | 3.8% |
| `f-366` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 3.2% | 3.2% |
| `f-436` | `Ruthless::search::Searcher::corrected_eval() (inl?)` | `Ruthless::search` | 2.3% | 2.3% |
| `f-444` | `core::core_arch::x86::avx::_mm256_load_si256() (inl?)` | `[simd]` | 1.9% | 1.9% |
| `f-383` | `Ruthless::movepick::MovePicker::score_quiets_with() (inl)` | `Ruthless::movepick` | 1.8% | 1.8% |
| `f-456` | `Ruthless::nnue::threats::threat_index_fast() (inl?)` | `Ruthless::nnue` | 1.8% | 1.8% |
| `f-423` | `Ruthless::bitboard::impl$2::bitand() (inl?)` | `Ruthless::bitboard` | 1.6% | 1.6% |
| `f-407` | `core::sync::atomic::atomic_load() (inl?)` | `[atomic]` | 1.4% | 1.4% |
| `f-370` | `Ruthless::board::Board::ensure_combined_slow()` | `Ruthless::board` | 1.4% | 1.4% |
| `f-508` | `Ruthless::movepick::MovePicker::pick_best() (inl)` | `Ruthless::movepick` | 1.3% | 1.3% |
| `f-468` | `core::core_arch::x86::avx2::_mm256_madd_epi16() (inl)` | `[simd]` | 1.3% | 1.3% |
| `f-380` | `Ruthless::nnue::simd::avx2::refresh_threat_combined_avx2()` | `Ruthless::nnue` | 1.2% | 1.2% |
| `f-469` | `Ruthless::board::Board::make_move()` | `Ruthless::board` | 1.0% | 1.0% |
| `f-408` | `Ruthless::nnue::accumulator::update_finny_entry() (inl?)` | `Ruthless::nnue` | 0.7% | 0.7% |

### Top Inclusive Functions (Total %)
| Handle | Function | Component | Total % |
|---|---|---|---:|
| `f-350` | `Ruthless::uci::run_bench_cli()` | `Ruthless::uci` | 99.6% |
| `f-351` | `Ruthless::uci::run_bench()` | `Ruthless::uci` | 99.6% |
| `f-364` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 99.5% |
| `f-362` | `Ruthless::threadpool::ThreadPool::start_search()` | `Ruthless::threadpool` | 99.4% |
| `f-363` | `Ruthless::search::Searcher::search()` | `Ruthless::search` | 99.4% |
| `f-367` | `Ruthless::eval::evaluate()` | `Ruthless::eval` | 63.8% |
| `f-368` | `Ruthless::nnue::evaluate_scaled()` | `Ruthless::nnue` | 63.7% |
| `f-369` | `Ruthless::board::Board::ensure_accumulator_ready()` | `Ruthless::board` | 51.1% |
| `f-370` | `Ruthless::board::Board::ensure_combined_slow()` | `Ruthless::board` | 51.0% |
| `f-365` | `Ruthless::search::Searcher::quiescence()` | `Ruthless::search` | 48.2% |
| `f-378` | `Ruthless::nnue::accumulator::refresh_combined_side_with_finny()` | `Ruthless::nnue` | 23.0% |
| `f-366` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 15.0% |
| `f-379` | `Ruthless::nnue::threats::ThreatList::as_slice()` | `Ruthless::nnue` | 13.5% |
| `f-380` | `Ruthless::nnue::simd::avx2::refresh_threat_combined_avx2()` | `Ruthless::nnue` | 13.5% |
| `f-372` | `Ruthless::nnue::accumulator::Accumulator::apply_combined_delta_from_side()` | `Ruthless::nnue` | 12.8% |
| `f-388` | `Ruthless::nnue::forward::forward_multilayer_raw()` | `Ruthless::nnue` | 12.3% |
| `f-373` | `Ruthless::nnue::simd::apply_combined_delta_simd()` | `Ruthless::nnue` | 10.7% |
| `f-374` | `Ruthless::nnue::simd::avx2::apply_combined_delta_avx2()` | `Ruthless::nnue` | 10.7% |
| `f-408` | `Ruthless::nnue::accumulator::update_finny_entry()` | `Ruthless::nnue` | 9.5% |
| `f-409` | `Ruthless::nnue::simd::apply_psq_lists()` | `Ruthless::nnue` | 8.4% |

### Hot Source Annotations

#### `Ruthless::search::Searcher::negamax()` (`f-364` -- self: 5.2%, total: 5.2%)
```text
Self time: 728 samples, Total time: 13946 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\search\negamax.rs (843 lines)
  732 of 13946 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  646                               }
  647                   
  648       7        7              if is_quiet && quiet_count < 64 {
  649                                   quiet_moves[quiet_count].write(m);
  650       8        8                  quiet_count += 1;
  651       2        2              } else if !is_quiet && noisy_count < 32 {
  652                1                  noisy_moves[noisy_count].write(m);
  653                                   noisy_count += 1;
  654                               }
  655                   
  656                               if (ply as usize) < MAX_PLY {
  657       5        5                  self.played_moves[ply as usize] = m;
  658                                   self.played_pieces[ply as usize] = board.piece_on[m.from()];
  659                                   self.prev_is_capture[ply as usize] = is_capture;
  660       2        4                  self.prev_victim[ply as usize] = if is_capture { noisy_victim_index(board, m) as u8 } else { 0 };
  661                4                  let pt = picker.pawn_threats(board);
  662       8       10                  self.played_threat_state[ply as usize] = ((pt.contains(m.from()) as u8) << 1) | (pt.contains(m.to()) as u8);
  663                               }
  664                   
  665                               let nodes_before = if ply == 0 { self.nodes } else { 0 };
  666       2        2              let is_see_ge_zero = lmr_applies && !is_quiet && picker.last_see_ge_zero;
  667                   
  668               55              let direct_check = picker.gives_check(board, m);
  669                   
  670                               let f = m.from();
  671       8        8              let may_discover = !direct_check
  672                4                  && m.move_type() != MoveType::EnPassant
  673       5       50                  && !LINE[f as usize][their_king as usize].is_empty();
  674                               let is_discovered = may_discover && {
  675       3       28                  let dc = *discovered_candidates.get_or_insert_with(|| board.discovered_check_candidates());
```

#### `Ruthless::nnue::threats::geometry::scan_rays_avx2() (inl)` (`f-397` -- self: 4.2%, total: 4.2%)
```text
Self time: 588 samples, Total time: 725 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\nnue\threats\geometry.rs (446 lines)
  742 of 1088 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  224                       use std::arch::x86_64::*;
  225                       unsafe {
  226      13       13          let mut pieces = [Piece::None as u8; 64];
  227      12       12          let mut bits = [0u8; 64];
  228               30          for i in 0..64 {
  229     189      197              let sq = *perm.get_unchecked(i);
  230      52       53              if sq < 64 {
  231      62       64                  let p = *mailbox.get_unchecked(sq as usize) as u8;
  232      77       84                  *pieces.get_unchecked_mut(i) = p;
  233     173      178                  *bits.get_unchecked_mut(i) = *PIECE_TO_BIT_LUT.get_unchecked((p & 15) as usize);
  234                               }
  235                           }
  236                   
  237               26          let b_lo = _mm256_loadu_si256(bits.as_ptr() as *const __m256i);
  238               18          let b_hi = _mm256_loadu_si256(bits.as_ptr().add(32) as *const __m256i);
  239                           let zero = _mm256_setzero_si256();
  240                   
```

#### `Ruthless::movepick::MovePicker::next()` (`f-366` -- self: 3.2%, total: 3.2%)
```text
Self time: 450 samples, Total time: 2106 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\movepick\mod.rs (520 lines)
  791 of 2268 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  468                           let mut i = self.cur_idx;
  469                           let count = self.moves.count;
  470       4        4          let s0 = unsafe { self.scores[i].assume_init() };
  471       6        6          let mut best0 = ((s0 as i64) << 16) | ((255 - i) as i64);
  472                           i += 1;
  473                   
  474       7        7          if i < count {
  475       1        1              let s1 = unsafe { self.scores[i].assume_init() };
  476       6        6              let mut best1 = ((s1 as i64) << 16) | ((255 - i) as i64);
  477                               i += 1;
  478                   
  479      35       35              while i + 1 < count {
  480      22       22                  let a = unsafe { self.scores[i].assume_init() };
  481      16       18                  let b = unsafe { self.scores[i + 1].assume_init() };
  482       7        7                  let cand0 = ((a as i64) << 16) | ((255 - i) as i64);
  483       9        9                  let cand1 = ((b as i64) << 16) | ((254 - i) as i64);
  484               37                  best0 = best0.max(cand0);
  485               10                  best1 = best1.max(cand1);
  486                                   i += 2;
  487                               }
  488                   
  489      28       28              if i < count {
  490       9        9                  let a = unsafe { self.scores[i].assume_init() };
  491       3        4                  let cand = ((a as i64) << 16) | ((255 - i) as i64);
  492                1                  best0 = best0.max(cand);
  493                               }
  494                   
  495                8              best0 = best0.max(best1);
  496                           }
  497                   
```

### Call Tree (Top-Down)
```text
[Thread: t-3 (Thread <10980>, Ruthless.exe) | View: Full profile | Full: 13,833s]

Thread: Thread <10980>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Top-Down Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

.. [skipped 13 startup/std frames]
   f-350. Ruthless.exe!Ruthless::uci::run_bench_cli() (inl) [total: 99.6%, self: 0.0%]
   ├─ f-351. Ruthless.exe!Ruthless::uci::run_bench() [total: 99.6%, self: 0.0%]
   │  ├─ f-362. Ruthless.exe!Ruthless::threadpool::ThreadPool::start_search() [total: 99.4%, self: 0.0%]
   │  │  f-363. Ruthless.exe!Ruthless::search::Searcher::search() (inl) [total: 99.4%, self: 0.0%]
   │  │  ├─ f-364. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 99.3%, self: 0.0%]
   │  │  ├─ .. [collapsed 20 repeated recursive frames of Ruthless::search::Searcher::negamax() (99.3% -> 1.2%, self sum: 5.0%)]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (8 more children: combined 1.2%, max 0.6%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (9 more children: combined 0.7%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-365. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (4 more children: combined 0.8%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (8 more children: combined 0.5%, max 0.2%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-365. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.1%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-367. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 0.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-368. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 0.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (2 more children: combined 0.8%, max 0.7%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (5 more children: combined 0.3%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (14 more children: combined 0.8%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-365. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 2.0%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-367. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 1.2%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-368. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 1.2%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-369. Ruthless.exe!Ruthless::board::Board::ensure_accumulator_ready() (inl) [total: 1.0%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-370. Ruthless.exe!Ruthless::board::Board::ensure_combined_slow() [total: 1.0%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (8 more children: combined 1.0%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.2%, max 0.2%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-365. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.6%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (6 more children: combined 0.6%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (10 more children: combined 0.2%, max 0.0%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-367. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 0.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-368. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 0.8%, self: 0.0%]
```

### Call Tree (Bottom-Up)
```text
[Thread: t-3 (Thread <10980>, Ruthless.exe) | View: Full profile | Full: 13,833s]

Thread: Thread <10980>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Bottom-Up Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

f-381. Ruthless.exe!core::core_arch::x86::avx2::_mm256_add_epi16() (inl?) [total: 12.1%, self: 12.1%]
├─ f-380. Ruthless.exe!Ruthless::nnue::simd::avx2::refresh_threat_combined_avx2() [total: 5.4%, self: 0.0%]
│  f-379. Ruthless.exe!Ruthless::nnue::threats::ThreatList::as_slice() (inl) [total: 5.4%, self: 0.0%]
│  f-378. Ruthless.exe!Ruthless::nnue::accumulator::refresh_combined_side_with_finny() (inl) [total: 5.4%, self: 0.0%]
│  f-370. Ruthless.exe!Ruthless::board::Board::ensure_combined_slow() [total: 5.4%, self: 0.0%]
│  f-369. Ruthless.exe!Ruthless::board::Board::ensure_accumulator_ready() (inl?) [total: 5.4%, self: 0.0%]
│  f-368. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl?) [total: 5.4%, self: 0.0%]
│  f-367. Ruthless.exe!Ruthless::eval::evaluate() (inl?) [total: 5.4%, self: 0.0%]
│  ├─ f-365. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 3.3%, self: 0.0%]
│  │  ├─ f-364. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 2.6%, self: 0.0%]
│  │  ├─ .. [collapsed 11 repeated recursive frames of Ruthless::search::Searcher::negamax() (2.6% -> 1.6%, self sum: 0.0%)]
│  │  │  │  │  │  │  │  │  │  │  │  └─ ... (2 more children: combined 1.6%, max 0.8%)
│  │  │  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.2%, max 0.2%)
│  │  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.2%, max 0.2%)
│  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.3%, max 0.3%)
│  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │  │  │  │  │  │  └─ ... (2 more children: combined 0.1%, max 0.1%)
│  │  │  │  │  │  └─ ... (2 more children: combined 0.0%, max 0.0%)
│  │  │  │  │  └─ ... (2 more children: combined 0.0%, max 0.0%)
│  │  │  │  └─ ... (2 more children: combined 0.0%, max 0.0%)
│  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  ├─ f-365. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.7%, self: 0.0%]
│  │  ├─ .. [collapsed 1 repeated recursive frames of Ruthless::search::Searcher::quiescence() (0.7% -> 0.5%, self sum: 0.0%)]
│  │  │  │  └─ ... (3 more children: combined 0.5%, max 0.4%)
│  │  │  └─ ... (2 more children: combined 0.2%, max 0.2%)
│  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  └─ f-364. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 2.1%, self: 0.0%]
│  └─ .. [collapsed 10 repeated recursive frames of Ruthless::search::Searcher::negamax() (2.1% -> 1.2%, self sum: 0.0%)]
│     │  │  │  │  │  │  │  │  │  └─ ... (2 more children: combined 1.2%, max 0.9%)
│     │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.2%, max 0.2%)
│     │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.3%, max 0.3%)
```

