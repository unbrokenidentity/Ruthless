# Profile Summary: `profile.json.gz`

**Target output (tail):**
```text
info depth 11 seldepth 20 score cp 8 nodes 32733 nps 371965 hashfull 618 time 88 pv d4d3 a5a4 d3a3 a4a3 f3a3 e1d2 a3h3 d2h6 h3h5 h6e3 e5e4
info depth 12 seldepth 21 score cp 10 nodes 52168 nps 364811 hashfull 623 time 143 pv d4d3 a5a4 d3a3 a4a3 f3a3 e1d2 a3h3 d2h6 h3h5 h6e3 d7e6 c2d2
Bench: 2281837 nodes 297729 nps
```

## Thread `t-4` (Thread <11704>) -- CPU: 6336.7 ms

### Component Breakdown (by Self CPU %)
| Component | Self % | Max Total % | Funcs | Top Function |
|---|---:|---:|---:|---|
| `Ruthless::nnue` | 50.5% | 6.8% | 65 | `Ruthless::nnue::l1_forward_avx2() (inl)` |
| `Ruthless::search` | 9.9% | 5.7% | 7 | `Ruthless::search::Searcher::negamax()` |
| `Ruthless::movepick` | 8.1% | 2.8% | 8 | `Ruthless::movepick::MovePicker::next()` |
| `Ruthless::board` | 3.9% | 0.9% | 11 | `Ruthless::board::Board::make_move()` |
| `Ruthless::bitboard` | 3.7% | 1.9% | 5 | `Ruthless::bitboard::impl$2::bitand() (inl?)` |
| `Ruthless::types` | 3.0% | 0.6% | 9 | `Ruthless::types::Move::move_type() (inl?)` |
| `Ruthless::tt` | 2.4% | 1.5% | 3 | `Ruthless::tt::TranspositionTable::probe() (inl?)` |
| `[std]` | 2.4% | 1.3% | 13 | `core::cmp::impls::impl$58::lt() (inl?)` |
| `Ruthless::attacks` | 1.7% | 0.5% | 5 | `Ruthless::attacks::SliderTables::rook_attacks() (inl?)` |
| `Ruthless::setwise` | 1.5% | 0.5% | 5 | `Ruthless::setwise::extract_moves() (inl?)` |
| `Ruthless::pawn_pairs` | 1.3% | 0.6% | 4 | `Ruthless::pawn_pairs::pawn_pair_index() (inl?)` |
| `[simd]` | 0.7% | 4.5% | 3 | `core::core_arch::x86::avx::_mm256_store_si256() (inl?)` |
| `Ruthless::zobrist` | 0.5% | 0.3% | 2 | `Ruthless::zobrist::h2() (inl)` |
| `[external]` | 0.5% | 0.3% | 2 | `fun_2a56d0` |
| `Ruthless::see` | 0.4% | 0.4% | 1 | `Ruthless::see::see()` |
| `Ruthless::movegen` | 0.3% | 0.3% | 1 | `Ruthless::movegen::generate_pawn_captures_pseudo() (inl?)` |
| `[atomic]` | 0.2% | 2.1% | 1 | `core::sync::atomic::atomic_load() (inl?)` |

### Hot Functions (Self %)
| Handle | Function | Component | Self % | Total % |
|---|---|---|---:|---:|
| `f-349` | `core::core_arch::x86::avx2::_mm256_add_epi16() (inl?)` | `[simd]` | 14.2% | 14.2% |
| `f-424` | `core::core_arch::x86::avx2::_mm256_maddubs_epi16() (inl)` | `[simd]` | 6.8% | 6.8% |
| `f-336` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 5.7% | 5.7% |
| `f-421` | `core::core_arch::x86::avx2::_mm256_sub_epi16() (inl?)` | `[simd]` | 4.5% | 4.5% |
| `f-425` | `core::core_arch::x86::sse2::_mm_load_si128() (inl?)` | `[simd]` | 4.0% | 4.0% |
| `f-342` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 2.8% | 2.8% |
| `f-366` | `core::core_arch::x86::avx::_mm256_load_si256() (inl?)` | `[simd]` | 2.4% | 2.4% |
| `f-341` | `core::sync::atomic::atomic_load() (inl?)` | `[atomic]` | 2.1% | 2.1% |
| `f-352` | `Ruthless::movepick::MovePicker::score_quiets() (inl)` | `Ruthless::movepick` | 2.0% | 2.0% |
| `f-410` | `Ruthless::bitboard::impl$2::bitand() (inl?)` | `Ruthless::bitboard` | 1.9% | 1.9% |
| `f-371` | `Ruthless::search::Searcher::corrected_eval() (inl?)` | `Ruthless::search` | 1.9% | 1.9% |
| `f-348` | `Ruthless::nnue::refresh_threat_side_avx2() (inl)` | `Ruthless::nnue` | 1.8% | 1.8% |
| `f-357` | `Ruthless::nnue::apply_threat_chunk_12()` | `Ruthless::nnue` | 1.6% | 1.6% |
| `f-426` | `Ruthless::movepick::MovePicker::pick_best() (inl)` | `Ruthless::movepick` | 1.3% | 1.3% |
| `f-362` | `core::ptr::const_ptr::impl$0::add() (inl?)` | `[std]` | 1.3% | 1.3% |
| `f-489` | `core::core_arch::x86::avx::_mm256_store_si256() (inl?)` | `[simd]` | 1.1% | 1.1% |
| `f-416` | `core::core_arch::x86::avx2::_mm256_madd_epi16() (inl)` | `[simd]` | 1.1% | 1.1% |
| `f-448` | `core::core_arch::x86::sse::_mm_prefetch() (inl?)` | `[simd]` | 1.0% | 1.0% |
| `f-367` | `Ruthless::nnue::collect_xray_threat_diffs_both()` | `Ruthless::nnue` | 1.0% | 1.0% |
| `f-372` | `Ruthless::board::Board::make_move()` | `Ruthless::board` | 0.9% | 0.9% |

### Top Inclusive Functions (Total %)
| Handle | Function | Component | Total % |
|---|---|---|---:|
| `f-336` | `Ruthless::search::Searcher::negamax()` | `Ruthless::search` | 99.5% |
| `f-332` | `Ruthless::uci::run_bench_cli()` | `Ruthless::uci` | 99.5% |
| `f-333` | `Ruthless::uci::run_bench()` | `Ruthless::uci` | 99.4% |
| `f-334` | `Ruthless::threadpool::ThreadPool::start_search()` | `Ruthless::threadpool` | 99.4% |
| `f-335` | `Ruthless::search::Searcher::search()` | `Ruthless::search` | 99.4% |
| `f-343` | `Ruthless::eval::evaluate()` | `Ruthless::eval` | 62.1% |
| `f-344` | `Ruthless::nnue::evaluate_scaled()` | `Ruthless::nnue` | 62.1% |
| `f-337` | `Ruthless::search::Searcher::quiescence()` | `Ruthless::search` | 48.5% |
| `f-345` | `Ruthless::board::Board::ensure_threats_ready()` | `Ruthless::board` | 32.8% |
| `f-353` | `Ruthless::board::Board::ensure_threats_ready_slow()` | `Ruthless::board` | 17.4% |
| `f-350` | `Ruthless::board::Board::ensure_accumulator_ready()` | `Ruthless::board` | 15.7% |
| `f-342` | `Ruthless::movepick::MovePicker::next()` | `Ruthless::movepick` | 15.7% |
| `f-351` | `Ruthless::board::Board::ensure_accumulator_ready_slow()` | `Ruthless::board` | 15.7% |
| `f-346` | `Ruthless::board::Board::refresh_threats()` | `Ruthless::board` | 15.4% |
| `f-385` | `Ruthless::nnue::forward_multilayer_raw()` | `Ruthless::nnue` | 13.4% |
| `f-354` | `Ruthless::board::Board::update_threat_frame_step()` | `Ruthless::board` | 12.9% |
| `f-347` | `Ruthless::nnue::ThreatAccumulator::refresh_side()` | `Ruthless::nnue` | 12.2% |
| `f-348` | `Ruthless::nnue::refresh_threat_side_avx2()` | `Ruthless::nnue` | 12.1% |
| `f-481` | `Ruthless::nnue::refresh_side_with_finny()` | `Ruthless::nnue` | 9.2% |
| `f-355` | `Ruthless::nnue::ThreatAccumulator::apply_lists_from()` | `Ruthless::nnue` | 9.1% |

### Hot Source Annotations

#### `Ruthless::search::Searcher::negamax()` (`f-336` -- self: 5.7%, total: 5.7%)
```text
Self time: 447 samples, Total time: 7783 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\search.rs (2031 lines)
  797 of 7801 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
 1378                               let lmr_applies = depth >= 2 && moves_searched >= lmr_depth_threshold && (!tt_pv || is_quiet);
 1379                               // the picker already ran SEE on every noisy move it returned
 1380       1        1              let is_see_ge_zero = lmr_applies && !is_quiet && picker.last_see_ge_zero;
 1381                   
 1382                               let direct_check = if moves_searched == 0 {
 1383               12                  board.gives_direct_check(m)
 1384                               } else {
 1385               13                  picker.gives_check(board, m)
 1386                               };
 1387                   
 1388                               let f = m.from();
 1389       7        7              let may_discover = !direct_check
 1390                                   && m.move_type() != MoveType::EnPassant
 1391                                   && (f.rank() == their_king.rank()
 1392                1                      || f.file() == their_king.file()
 1393       1        1                      || (f.rank() as i32 - their_king.rank() as i32).abs() == (f.file() as i32 - their_king.file() as i32).abs());
 1394       3        3              let is_discovered = may_discover && {
 1395               16                  let dc = *discovered_candidates.get_or_insert_with(|| board.discovered_check_candidates());
 1396                1                  dc.contains(f) && !crate::attacks::aligned(f, m.to(), their_king)
 1397                               };
 1398                   
 1399       6      165              let undo = board.make_move(m);
 1400                8              self.tt.prefetch(board.tt_hash);
 1401     148      150              let gives_check = direct_check || is_discovered || (m.move_type() == MoveType::EnPassant && board.in_check());
 1402                               debug_assert_eq!(gives_check, board.in_check(), "gives_check mismatch on {m}");
 1403                   
 1404                               let ext = if m == tt_move { extension } else { 0 };
 1405                   
 1406       1        1              let score = if moves_searched == 0 {
 1407                                   let next_depth = (depth as i32 - 1 + ext).max(0).min(MAX_PLY as i32 - 1) as u8;
```

#### `Ruthless::movepick::MovePicker::next()` (`f-342` -- self: 2.8%, total: 2.8%)
```text
Self time: 221 samples, Total time: 1230 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\movepick.rs (834 lines)
  561 of 1283 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
  671                           let mut cont_len = 0usize;
  672                           for (layer, &offset) in offsets.iter().enumerate() {
  673       3        3              if ply_idx >= offset {
  674                                   let prev_idx = ply_idx - offset;
  675       3        4                  let prev_piece = played_pieces[prev_idx];
  676       4        4                  let prev_move = played_moves[prev_idx];
  677                                   if prev_piece != Piece::None && prev_move != Move::NULL {
  678       2        3                      cont_slices[cont_len] = &conthist[layer][prev_piece.piece_type() as usize][prev_move.to() as usize];
  679       2        2                      cont_len += 1;
  680                                   }
  681                               }
  682                           }
  683                   
  684       4       11          let check_squares = *self.check_squares.get_or_insert_with(|| board.check_squares());
  685                   
  686                3          for i in start..self.moves.count {
  687                               let m = self.moves.get(i);
  688                2              let from = m.from();
  689                4              let to = m.to();
  690                               let piece = board.piece_on[from];
  691                               let pt = piece.piece_type();
  692                6              let from_threat = pawn_threats.contains(from) as usize;
  693                9              let to_threat = pawn_threats.contains(to) as usize;
  694                   
  695                               debug_assert!(from.is_valid() && to.is_valid() && (piece as usize) < 12);
  696                               let mut hist = unsafe {
  697      29       29                  *history
  698                                       .get_unchecked(us as usize)
  699                2                      .get_unchecked(from_threat)
  700                3                      .get_unchecked(to_threat)
```

#### `Ruthless::bitboard::impl$2::bitand() (inl?)` (`f-410` -- self: 1.9%, total: 1.9%)
```text
Self time: 149 samples, Total time: 149 samples
Source file: D:\library\Desktop\help\Ruthless\Ruthless\src\bitboard.rs (130 lines)
  284 of 337 samples have line number information
 Line    Self    Total  Source
────────────────────────────────────────────────────────────────────────────────
   64                       #[inline(always)]
   65                       fn bitand(self, rhs: Self) -> Self::Output {
   66     149      149          Self(self.0 & rhs.0)
   67                       }
   68                   }
       ...
   37                       #[inline(always)]
   38                       pub fn set(&mut self, sq: Square) {
   39      14       14          self.0 |= 1u64 << (sq as u8);
   40                       }
   41                   
   42                       #[inline(always)]
   43                       pub fn clear(&mut self, sq: Square) {
   44      32       33          self.0 &= !(1u64 << (sq as u8));
   45                       }
   46                   
   47                       #[inline(always)]
   48                       pub const fn contains(self, sq: Square) -> bool {
   49      29       31          (self.0 & (1u64 << (sq as u8))) != 0
   50                       }
   51                   }
       ...
   79                       #[inline(always)]
   80                       fn bitor(self, rhs: Self) -> Self::Output {
   81      45       45          Self(self.0 | rhs.0)
   82                       }
   83                   }
```

### Call Tree (Top-Down)
```text
[Thread: t-4 (Thread <11704>, Ruthless.exe) | View: Full profile | Full: 8,521s]

Thread: Thread <11704>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Top-Down Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

.. [skipped 13 startup/std frames]
   f-332. Ruthless.exe!Ruthless::uci::run_bench_cli() (inl) [total: 99.5%, self: 0.0%]
   ├─ f-333. Ruthless.exe!Ruthless::uci::run_bench() [total: 99.4%, self: 0.0%]
   │  ├─ f-334. Ruthless.exe!Ruthless::threadpool::ThreadPool::start_search() [total: 99.4%, self: 0.0%]
   │  │  f-335. Ruthless.exe!Ruthless::search::Searcher::search() (inl) [total: 99.4%, self: 0.0%]
   │  │  ├─ f-336. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 99.3%, self: 0.0%]
   │  │  ├─ .. [collapsed 22 repeated recursive frames of Ruthless::search::Searcher::negamax() (99.3% -> 1.3%, self sum: 5.3%)]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (5 more children: combined 1.3%, max 1.0%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (6 more children: combined 0.3%, max 0.2%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (7 more children: combined 0.6%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (6 more children: combined 0.4%, max 0.2%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-337. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (9 more children: combined 0.7%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (7 more children: combined 0.4%, max 0.2%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-337. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (8 more children: combined 0.8%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (8 more children: combined 0.6%, max 0.2%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-337. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 1.4%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-343. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 0.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-344. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 0.8%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (3 more children: combined 0.8%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (7 more children: combined 0.6%, max 0.4%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (14 more children: combined 1.0%, max 0.5%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-337. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 2.4%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-343. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 1.5%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  f-344. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl) [total: 1.5%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (3 more children: combined 1.5%, max 0.7%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-337. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 0.7%, self: 0.0%]
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (6 more children: combined 0.6%, max 0.3%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  └─ ... (6 more children: combined 0.3%, max 0.1%)
   │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  │  ├─ f-343. Ruthless.exe!Ruthless::eval::evaluate() (inl) [total: 0.9%, self: 0.0%]
```

### Call Tree (Bottom-Up)
```text
[Thread: t-4 (Thread <11704>, Ruthless.exe) | View: Full profile | Full: 8,521s]

Thread: Thread <11704>

Note: active samples only (idle excluded) — use --include-idle to include idle samples.

Bottom-Up Call Tree:
Note: (inl) = inlined by the compiler into the nearest non-inlined ancestor above. (inl?) = some calls were inlined by the compiler.

f-349. Ruthless.exe!core::core_arch::x86::avx2::_mm256_add_epi16() (inl?) [total: 14.2%, self: 14.2%]
├─ f-348. Ruthless.exe!Ruthless::nnue::refresh_threat_side_avx2() (inl) [total: 6.6%, self: 0.0%]
│  f-347. Ruthless.exe!Ruthless::nnue::ThreatAccumulator::refresh_side() [total: 6.6%, self: 0.0%]
│  ├─ f-346. Ruthless.exe!Ruthless::board::Board::refresh_threats() [total: 6.3%, self: 0.0%]
│  │  f-345. Ruthless.exe!Ruthless::board::Board::ensure_threats_ready() (inl?) [total: 6.3%, self: 0.0%]
│  │  f-344. Ruthless.exe!Ruthless::nnue::evaluate_scaled() (inl?) [total: 6.3%, self: 0.0%]
│  │  f-343. Ruthless.exe!Ruthless::eval::evaluate() (inl?) [total: 6.3%, self: 0.0%]
│  │  ├─ f-336. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 3.6%, self: 0.0%]
│  │  ├─ .. [collapsed 12 repeated recursive frames of Ruthless::search::Searcher::negamax() (3.6% -> 1.0%, self sum: 0.0%)]
│  │  │  │  │  │  │  │  │  │  │  │  └─ ... (2 more children: combined 1.0%, max 0.5%)
│  │  │  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.3%, max 0.3%)
│  │  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.4%, max 0.4%)
│  │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.5%, max 0.5%)
│  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.4%, max 0.4%)
│  │  │  │  │  │  │  └─ ... (1 more children: combined 0.5%, max 0.5%)
│  │  │  │  │  │  └─ ... (1 more children: combined 0.2%, max 0.2%)
│  │  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │  └─ f-337. Ruthless.exe!Ruthless::search::Searcher::quiescence() [total: 2.7%, self: 0.0%]
│  │     ├─ f-336. Ruthless.exe!Ruthless::search::Searcher::negamax() [total: 2.6%, self: 0.0%]
│  │     ├─ .. [collapsed 11 repeated recursive frames of Ruthless::search::Searcher::negamax() (2.6% -> 1.2%, self sum: 0.0%)]
│  │     │  │  │  │  │  │  │  │  │  └─ ... (2 more children: combined 1.2%, max 0.8%)
│  │     │  │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.4%, max 0.4%)
│  │     │  │  │  │  │  │  │  └─ ... (1 more children: combined 0.3%, max 0.3%)
│  │     │  │  │  │  │  │  └─ ... (1 more children: combined 0.3%, max 0.3%)
│  │     │  │  │  │  │  └─ ... (1 more children: combined 0.2%, max 0.2%)
│  │     │  │  │  │  └─ ... (1 more children: combined 0.2%, max 0.2%)
│  │     │  │  │  └─ ... (1 more children: combined 0.1%, max 0.1%)
│  │     │  │  └─ ... (1 more children: combined 0.0%, max 0.0%)
│  │     │  └─ ... (1 more children: combined 0.0%, max 0.0%)
```

