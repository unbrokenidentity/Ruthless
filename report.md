# Profile Summary: `profile.json.gz`

**Target output (tail):**
```text
info depth 11 seldepth 20 score cp 10 nodes 35784 nps 397600 hashfull 828 time 90 pv d4d3 a5a4 d3a3 a4a3 f3a3 e1c3 d7e6 c3d2 a3h3 d2h6 h3h5
info depth 12 seldepth 21 score cp 12 nodes 44283 nps 395383 hashfull 829 time 112 pv d4d3 a5a4 d3a3 a4a3 f3a3 e1c3 d7e6 c3d2 a3h3 d2h6 h3h5 h6e3
Bench: 3275139 nodes 224012 nps
```

## Thread `t-3` (Thread <14340>) -- CPU: 7947.2 ms

### Component Breakdown (by Self CPU %)
| Component | Self % | Max Total % | Funcs | Top Function |
|---|---:|---:|---:|---|
| `Ruthless::nnue` | 48.7% | 7.0% | 57 | `Ruthless::nnue::forward::l1_forward_avx2() (inl)` |
| `Ruthless::movepick` | 8.1% | 2.8% | 11 | `Ruthless::movepick::MovePicker::next()` |
| `Ruthless::search` | 7.0% | 3.1% | 6 | `Ruthless::search::Searcher::negamax()` |
| `Ruthless::board` | 5.1% | 1.3% | 10 | `Ruthless::board::Board::make_move()` |
| `Ruthless::types` | 4.5% | 1.8% | 10 | `Ruthless::types::impl$51::eq() (inl)` |
| `Ruthless::bitboard` | 4.0% | 1.7% | 7 | `Ruthless::bitboard::impl$2::bitand() (inl?)` |
| `Ruthless::tt` | 3.1% | 1.5% | 5 | `Ruthless::tt::TranspositionTable::probe() (inl?)` |
| `[std]` | 3.1% | 2.1% | 14 | `core::ptr::non_null::impl$15::eq() (inl?)` |
| `Ruthless::attacks` | 1.7% | 0.6% | 5 | `Ruthless::attacks::SliderTables::bishop_attacks() (inl?)` |
| `[external]` | 1.3% | 0.6% | 4 | `fun_2a5e30` |
| `[simd]` | 1.2% | 3.7% | 7 | `core::core_arch::x86::avx::_mm256_store_si256() (inl?)` |
| `Ruthless::setwise` | 0.8% | 0.5% | 2 | `Ruthless::setwise::extract_moves() (inl?)` |
| `Ruthless::see` | 0.6% | 0.4% | 2 | `Ruthless::see::see()` |
| `Ruthless::pawn_pairs` | 0.6% | 0.3% | 2 | `Ruthless::pawn_pairs::pawn_pair_index() (inl?)` |
| `[atomic]` | 0.3% | 1.9% | 2 | `core::sync::atomic::atomic_store() (inl?)` |
| `Ruthless::movegen` | 0.2% | 0.2% | 1 | `Ruthless::movegen::generate_pawn_captures_pseudo() (inl?)` |
| `__chkstk()` | 0.2% | 0.2% | 1 | `__chkstk()` |
| `Ruthless::alloc` | 0.2% | 0.2% | 1 | `Ruthless::alloc::impl$1::deref() (inl?)` |
| `[os:vcruntime140.dll]` | 0.2% | 0.2% | 1 | `memmove` |
| `Ruthless::zobrist` | 0.2% | 0.2% | 1 | `Ruthless::zobrist::h2() (inl)` |

### Hot Functions (Self %)
| Handle | Function | Component | Self % | Total % |
|---|---|---|---:|---:|
| `f-342` | `core::core_arch::x86::avx2::_mm256_add_epi16() (inl?)` | `[simd]` | 11.7% | 11.7% |
| `f-339` | `core::core_arch::x86::avx2::_mm256_sub_epi16() (inl?)` | `[simd]` | 7.2% | 7.2% |
| `f-329` | `core::core_arch::x86::avx2::_mm256_maddubs_epi16() (inl)` | `[simd]` | 7.0% | 7.0% |
| `f-535` | `core::core_arch::x86::avx::_mm256_load_si256() (inl?)` | `[simd]` | 3.7% | 3.7% |
| `f-317` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 3.1% | 3.1% |
| `f-354` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 2.8% | 2.8% |
| `f-386` | `core::core_arch::x86::sse2::_mm_load_si128() (inl?)` | `[simd]` | 2.5% | 2.5% |
| `f-345` | `core::ptr::non_null::impl$15::eq() (inl?)` | `[std]` | 2.1% | 2.1% |
| `f-403` | `core::core_arch::x86::sse::_mm_prefetch() (inl?)` | `[simd]` | 2.0% | 2.0% |
| `f-346` | `Ruthless::nnue::threats::append_changed_square_threats_both()` | `Ruthless::nnue` | 2.0% | 2.0% |
| `f-395` | `core::sync::atomic::atomic_load() (inl?)` | `[atomic]` | 1.9% | 1.9% |
| `f-321` | `Ruthless::search::Searcher::corrected_eval() (inl?)` | `Ruthless::search` | 1.9% | 1.9% |
| `f-406` | `Ruthless::types::impl$51::eq() (inl)` | `Ruthless::types` | 1.8% | 1.8% |
| `f-480` | `Ruthless::bitboard::impl$2::bitand() (inl?)` | `Ruthless::bitboard` | 1.7% | 1.7% |
| `f-469` | `Ruthless::movepick::MovePicker::score_quiets_with() (inl)` | `Ruthless::movepick` | 1.5% | 1.5% |
| `f-419` | `core::core_arch::x86::avx2::_mm256_madd_epi16() (inl)` | `[simd]` | 1.4% | 1.4% |
| `f-463` | `Ruthless::board::Board::make_move()` | `Ruthless::board` | 1.3% | 1.3% |
| `f-462` | `Ruthless::nnue::threats::collect_xray_threat_diffs_both()` | `Ruthless::nnue` | 1.3% | 1.3% |
| `f-475` | `Ruthless::movepick::MovePicker::pick_best() (inl)` | `Ruthless::movepick` | 1.1% | 1.1% |
| `f-322` | `Ruthless::search::Searcher::quiescence()` | `Ruthless::search` | 1.0% | 1.0% |

### Top Inclusive Functions (Total %)
| Handle | Function | Component | Total % |
|---|---|---|---:|
| `f-303` | `Ruthless::uci::run_bench_cli()` | `Ruthless::uci` | 99.4% |
| `f-307` | `Ruthless::uci::run_bench()` | `Ruthless::uci` | 99.4% |
| `f-317` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 99.2% |
| `f-315` | `Ruthless::threadpool::ThreadPool::start_search()` | `Ruthless::threadpool` | 99.2% |
| `f-316` | `Ruthless::search::Searcher::search()` | `Ruthless::search` | 99.2% |
| `f-323` | `Ruthless::eval::evaluate()` | `Ruthless::eval` | 61.5% |
| `f-325` | `Ruthless::nnue::evaluate_scaled()` | `Ruthless::nnue` | 61.4% |
| `f-322` | `Ruthless::search::Searcher::quiescence()` | `Ruthless::search` | 46.5% |
| `f-332` | `Ruthless::board::Board::ensure_threats_ready()` | `Ruthless::board` | 29.6% |
| `f-333` | `Ruthless::board::Board::ensure_threats_ready_slow()` | `Ruthless::board` | 29.4% |
| `f-341` | `Ruthless::board::Board::update_threat_frame_step()` | `Ruthless::board` | 20.2% |
| `f-348` | `Ruthless::board::Board::ensure_accumulator_ready()` | `Ruthless::board` | 17.2% |
| `f-349` | `Ruthless::board::Board::ensure_accumulator_ready_slow()` | `Ruthless::board` | 17.2% |
| `f-354` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 15.3% |
| `f-335` | `Ruthless::nnue::accumulator::ThreatAccumulator::apply_lists_from()` | `Ruthless::nnue` | 14.8% |
| `f-336` | `Ruthless::nnue::simd::apply_threat_delta_from_simd()` | `Ruthless::nnue` | 14.8% |
| `f-337` | `Ruthless::nnue::simd::apply_threat_delta_from_avx2()` | `Ruthless::nnue` | 14.8% |
| `f-326` | `Ruthless::nnue::forward::forward_multilayer_raw()` | `Ruthless::nnue` | 14.3% |
| `f-338` | `Ruthless::nnue::simd::apply_threat_chunk_12()` | `Ruthless::nnue` | 11.5% |
| `f-350` | `Ruthless::nnue::accumulator::refresh_side_with_finny()` | `Ruthless::nnue` | 9.8% |

### Hot Source Annotations

#### `Ruthless::search::Searcher::negamax()` (`f-317` -- self: 3.1%, total: 3.1%)
```text
Self time: 474 samples, Total time: 14970 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\search\negamax.rs (1150 lines)
  492 of 14993 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  921                               }
  922                   
  923       9        9              if is_quiet && quiet_count < 64 {
  924                2                  quiet_moves[quiet_count].write(m);
  925       1        1                  quiet_count += 1;
  926       1        1              } else if !is_quiet && noisy_count < 32 {
  927                1                  noisy_moves[noisy_count].write(m);
  928       1        1                  noisy_count += 1;
  929                               }
  930                   
  931                               if (ply as usize) < MAX_PLY {
  932       2        2                  self.played_moves[ply as usize] = m;
  933                                   self.played_pieces[ply as usize] = board.piece_on[m.from()];
  934       5        5                  self.prev_is_capture[ply as usize] = is_capture;
  935       2       12                  self.prev_victim[ply as usize] = if is_capture { noisy_victim_index(board, m) as u8 } else { 0 };
  936                5                  let pt = picker.pawn_threats(board);
  937       4       11                  self.played_threat_state[ply as usize] = ((pt.contains(m.from()) as u8) << 1) | (pt.contains(m.to()) as u8);
  938                               }
  939                   
  940       1        1              let nodes_before = if ply == 0 { self.nodes } else { 0 };
  941                               let lmr_depth_threshold = if tt_pv { 2 } else { 1 };
  942       6        6              let lmr_applies = depth >= 2 && moves_searched >= lmr_depth_threshold && (!tt_pv || is_quiet);
  943       2        2              let is_see_ge_zero = lmr_applies && !is_quiet && picker.last_see_ge_zero;
  944                   
  945      12       13              let direct_check = if moves_searched == 0 {
  946               33                  board.gives_direct_check(m)
  947                               } else {
  948               17                  picker.gives_check(board, m)
  949                               };
  950                   
```

#### `Ruthless::movepick::MovePicker::next()` (`f-354` -- self: 2.8%, total: 2.8%)
```text
Self time: 415 samples, Total time: 2314 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\movepick.rs (784 lines)
  1145 of 2424 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  620                       ) {
  621                           let us = board.side_to_move as usize;
  622                1          let pawn_threats = self.pawn_threats(board);
  623                           let p_idx = (board.pawn_hash as usize) & 511;
  624                   
  625       1        7          for i in start..self.moves.count {
  626                               let m = self.moves.get(i);
  627               14              let from = m.from();
  628               10              let to = m.to();
  629       1        1              let piece = board.piece_on[from];
  630               25              let pt = piece.piece_type();
  631                8              let from_threat = pawn_threats.contains(from) as usize;
  632               35              let to_threat = pawn_threats.contains(to) as usize;
  633                   
  634                               debug_assert!(from.is_valid() && to.is_valid() && (piece as usize) < 12);
  635                               let mut hist = unsafe {
  636      76       82                  *history
  637                                       .get_unchecked(us)
  638                1                      .get_unchecked(from_threat)
  639                3                      .get_unchecked(to_threat)
  640                1                      .get_unchecked(from as usize)
  641                2                      .get_unchecked(to as usize) as i32
  642       1        8                      + *pawn_history.get_unchecked(p_idx).get_unchecked(piece as usize).get_unchecked(to as usize) as i32
  643                               };
  644                   
  645                               if CONT_LEN >= 1 {
  646      50       85                  hist += unsafe { *cont_slices[0].get_unchecked(pt as usize).get_unchecked(to as usize) } as i32;
  647                               }
  648                               if CONT_LEN >= 2 {
  649      42       49                  hist += unsafe { *cont_slices[1].get_unchecked(pt as usize).get_unchecked(to as usize) } as i32;
```

#### `Ruthless::nnue::threats::append_changed_square_threats_both()` (`f-346` -- self: 2.0%, total: 2.0%)
```text
Self time: 304 samples, Total time: 698 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\nnue\threats.rs (831 lines)
  994 of 1475 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  568                   }
  569                   
  570      39       39  pub fn append_changed_square_threats_both(board: &Board, scan: &SharedThreatScan, changed: Bitboard, need: [bool; 2], out: &mut [ThreatList; 2]) {
  571       7        9      let non_kings = board.occupied & !scan.kings;
  572                       let mut sqs = changed & non_kings;
  573                   
  574     237      239      while !sqs.is_empty() {
  575                1          let sq = sqs.pop_lsb();
  576                           let piece = board.piece_on[sq];
  577                7          let pkind = piece.piece_type() as usize;
  578                   
  579                           let sq_lbl_0 = (sq as u8 ^ scan.masks[0]) as usize;
```

### Call Tree (Top-Down)
```text
[Thread: t-3 (Thread <14340>, Ruthless.exe) | View: Full profile | Full: 14,935s]

Thread: Thread <14340>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Top-Down Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

.. [skipped 13 startup/std frames]
   f-303. Ruthless.exe!Ruthless::uci::run_bench_cli() (inl) [total: 99.4%, self: 0.0%]
   ├─ f-307. Ruthless.exe!Ruthless::uci::run_bench() [total: 99.4%, self: 0.0%]
   │  ├─ f-315. Ruthless.exe!Ruthless::threadpool::ThreadPool::start_search() [total: 99.2%, self: 0.0%]
   │  │  f-316. Ruthless.exe!Ruthless::search::Searcher::search() (inl) [total: 99.2%, self: 0.0%]
   │  │  ├─ f-317. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 99.0%, self: 0.0%]
   │  │  ├─ .. [collapsed 22 repeated recursive frames of Ruthless::search::Searcher::negamax() (99.0% -> 1.6%, self sum: 2.8%)]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (7 more children: combined 1.5%, max 0.9%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (13 more children: combined 0.6%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (11 more children: combined 1.1%, max 0.7%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (16 more children: combined 1.4%, max 0.7%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-322. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.4%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-323. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 0.9%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.9%, max 0.9%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (7 more children: combined 0.5%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (18 more children: combined 0.7%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-322. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.6%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-323. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 1.1%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-325. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 1.1%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (4 more children: combined 1.1%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (8 more children: combined 0.5%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (19 more children: combined 1.1%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-322. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 2.5%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-323. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 1.5%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-325. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 1.5%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (3 more children: combined 1.5%, max 0.6%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-322. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (12 more children: combined 0.7%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (11 more children: combined 0.2%, max 0.1%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-323. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 0.9%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-325. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 0.9%, self: 0.0%]
```

### Call Tree (Bottom-Up)
```text
[Thread: t-3 (Thread <14340>, Ruthless.exe) | View: Full profile | Full: 14,935s]

Thread: Thread <14340>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Bottom-Up Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

f-342. Ruthless.exe!core::core_arch::x86::avx2::_mm256_add_epi16() (inl?) [total: 11.7%, self: 11.7%]
├─ f-338. Ruthless.exe!Ruthless::nnue::simd::apply_threat_chunk_12() (inl) [total: 5.1%, self: 0.0%]
│  f-337. Ruthless.exe!Ruthless::nnue::simd::apply_threat_delta_from_avx2() [total: 5.1%, self: 0.0%]
│  f-336. Ruthless.exe!Ruthless::nnue::simd::apply_threat_delta_from_simd() (inl?) [total: 5.1%, self: 0.0%]
│  f-335. Ruthless.exe!Ruthless::nnue::accumulator::ThreatAccumulator::apply_lists_from() (inl?) [total: 5.1%, self: 0.0%]
│  ├─ f-341. Ruthless.exe!Ruthless::board::Board::update_threat_frame_step() [total: 3.6%, self: 0.0%]
│  │  f-333. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready_slow() [total: 3.6%, self: 0.0%]
│  │  f-332. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready() (inl?) [total: 3.6%, self: 0.0%]
│  │  f-325. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl?) [total: 3.6%, self: 0.0%]
│  │  f-323. Ruthless.exe!Ruthless::eval::evaluate() (inl?) [total: 3.6%, self: 0.0%]
│  │  ├─ f-322. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 2.2%, self: 0.0%]
│  │  │  ├─ f-317. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 1.3%, self: 0.0%]
│  │  │  ├─ .. [collapsed 8 repeated recursive frames of Ruthless::search::Searcher::negamax() (1.3% -> 1.1%, self sum: 0.0%)]
│  │  │  │  │  │  │  │  │  │  └─ ... (2 more children: combined 1.1%, max 1.1%)
│  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  │  │  │  │  │  └─ ... (2 more children: combined 0.0%, max 0.0%)
│  │  │  │  │  │  └─ ... (2 more children: combined 0.0%, max 0.0%)
│  │  │  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  │  │  └─ ... (2 more children: combined 0.0%, max 0.0%)
│  │  │  ├─ f-322. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.9%, self: 0.0%]
│  │  │  │  └─ ... (2 more children: combined 0.9%, max 0.5%)
│  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  └─ f-317. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 1.5%, self: 0.0%]
│  │  └─ .. [collapsed 9 repeated recursive frames of Ruthless::search::Searcher::negamax() (1.5% -> 1.0%, self sum: 0.0%)]
│  │     │  │  │  │  │  │  └─ ... (2 more children: combined 1.0%, max 0.8%)
│  │     │  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │     │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │     │  │  │  └─ ... (2 more children: combined 0.1%, max 0.1%)
│  │     │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │     │  └─ ... (1 more children: combined 0.1%, max 0.1%)
```

