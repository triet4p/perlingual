# Checkpoint — S01-T07 exact snapshot (Full route)

- **scope_id:** perlingual-s01t07-checkpoint · **intent:** checkpoint · **dispatch_id:** D13 · **mode:** checkpoint (`T07Checkpoint`, operator)
- **Repository / worktree / git-dir:** `F:/ai-ml/perlingual` (`F:/ai-ml/perlingual/.git`) · **target ref:** `main`
- **Expected base:** none — `main` was unborn (no commits) at checkpoint start; first commit has no parent.
- **PASS reference:** reviewer `T07ReviewR2`, cycle RV1 round 2 **PASS**, report `artifacts/sprint-1/reviews/S01-T07-RV1-R2.md`; manifest `artifacts/sprint-1/reviews/S01-T07-RV1-R2.manifest.json`, `snapshot_sha256` `2774ae771a45cdb011b123ce0d28d386156372fb0d8605a9f29d1bb3b081469b` (base_commit_sha null).
- **Approved snapshot (contract):** `src/App.tsx` `f2d5908497c3ddfdbc60620d7b928f91148ce222179f66d013b5177104306e68`, `README.md` `86faece51170f255431543d9d35ea551953d357830b0aa142f176a523492a330`, `CHANGELOG.md` `d2745a08fa1415eb3a577618f2e302997b4698b4345211b9ca4b770919df1d49`, `artifacts/sprint-1/turn-full-after.png` `43145d0b5e044d7693471dc1975f93bebbcb4727ba1214ebf7008e7fa598ce18`, plus all other T01–T07 task-owned working-tree paths (sprint plan, `artifacts/sprint-1/**`, `.agents/memory/**`, source, configs). Gitignored model/runtime binaries stay out.

## Pre-commit freeze (observed)

- Real index was empty (`git diff --cached` empty); all 84 snapshot paths were untracked additions, no deletions/mode changes (no base), no mixed-ownership hunks found (every path wholly task-owned; commit tool attribution was per prior task agents, selected explicitly per path with `only(...)`, never blanket-staged).
- Freeze list (sha256 per path for all 84 paths) recorded in ignored scratch `.tmp/checkpoint-freeze-S01T07.txt` (list sha256 `349f9a89e64f28cdbf7e0b5883714c6fadd654dfff342824e2413557a0cffcb4`); the four anchor hashes above matched the PASS report exactly before committing.
- Ignored and excluded, verified via `git status --ignored`: `.tmp/`, `dist/`, `models/*.bin|*.gguf|*.onnx`, `node_modules/`, `runtime/`, `src-tauri/gen/`, `src-tauri/target/`. No secret-named paths among the 84.

## Commits (stack, bottom-up; ~800-line/~10-file budget split)

The snapshot exceeds the per-commit budget, so it landed as a stack of 22 scoped Conventional Commits under the same authorization (generated lockfiles isolated; `Cargo.lock` landed separately after the icons commit — commit `354bbe0` contains only `package-lock.json` despite its subject, `ef83693` contains `src-tauri/Cargo.lock`; no amend performed).

| # | SHA | Parent | Subject |
|---|---|---|---|
| 1 | `a26bf7fab32dad3a6b0981557d7912d2f1206fa250a824d573a16812f760992b` | — (root) | chore(repo): add scaffold configs and ignore rules |
| 2 | `354bbe0d2cec80a338209bf805002c9a6494843e4ed06d1fddb002f20f981306` | a26bf7f | chore(deps): add package and Cargo lockfiles |
| 3 | `cf21ffbb6088502ea4819b8b22a0837445aaf028ae88513cbf023b0f5ec55940` | 354bbe0 | chore(assets): add Tauri application icons |
| 4 | `ef8369322aff7bd06bb7f1f1df7463d41f044b7c496a323f3fb8552b188b78eb` | cf21ffb | chore(deps): add Cargo lockfile |
| 5 | `7cfb368307068e8c8b71e6c40307f930bbb314c32640e27a51a766114275e747` | ef83693 | feat(capture): add Rust audio capture |
| 6 | `f39659b7a2f0a7a77cec8f8286c11acf2694ad55988cdbd3a30399f147dd5346` | 7cfb368 | feat(speech): add Rust text-to-speech synthesis |
| 7 | `c1aa518a9188fc26e5e6776c5830a1ba1cbac2974a32ca4e1dfe6796716b9214` | f39659b | feat(transcription): add Rust speech-to-text |
| 8 | `d0f23425dc882dbfe48fe82d4c5047508d7ee2be5491253c7063da3de6636568` | c1aa518 | feat(playback): add Rust audio playback |
| 9 | `1d2dfc516dff771908aed07d28949ba3543ca6ac35fa913308dd8e130cdb76db` | d0f2342 | test(playback): add Rust playback tests |
| 10 | `1a181fbc777faf12574f7a5b07fec1b97b5c534e13a4409499ca956b8f398790` | 1d2dfc5 | feat(reply): add Rust local LLM replies |
| 11 | `0b0c68dab1180410f2da72d793cbc44478da9d5ce46f95f514131d0ab1990846` | 1a181fb | feat(backend): wire Tauri entry points |
| 12 | `ee961684605d19304635b6e507a4cddab089d39f4ab0cf5335b8bd0660c61392` | 0b0c68d | feat(clients): add TypeScript service clients |
| 13 | `23ac749e56af5d9a2f87eef27f9b8709bde2e02074ac8a79876458047640eb64` | ee96168 | feat(ui): add practice screen and push-to-talk turn |
| 14 | `56dc130fdcd512a276aa3548feaf09a8d33a8bc8668048f15b4178fc73285214` | 23ac749 | docs: add project documentation and sprint plan |
| 15 | `fd6eb269aa16ee33a3a4afaa82514c3e7d5cba2cb2c99ed00119a7156a098f19` | 56dc130 | docs(research): add model research and project memory |
| 16 | `755973c7339930aa1957032b9a06f4d2df679300ff4eba62048791dff031c09c` | fd6eb26 | docs(evidence): add sprint-1 state records and T07 result |
| 17 | `e8b2a9791f5744eb5d02a277828d0edef43aab50237d3b5252f495b36b263ae8` | 755973c | docs(review): add S01-T07 RV1 review reports and manifest |
| 18 | `d02d0dda151e1a802d7cc4540e543ecf6eb819c2c8a13e3b777b1580faf497d0` | e8b2a97 | docs(evidence): add early task screenshots T01-T05 |
| 19 | `cae99a218e115c55ec207de0083efeee45ad0afc6c75696adc8e5ba4844751c3` | d02d0dd | docs(evidence): add full-turn and empty-capture screenshots |
| 20 | `9a62933345b3e27ef43c049ef5dcfbcbea1a346b42cd8d1182556dc4e119fb81` | cae99a2 | docs(evidence): add mic-denied screenshots |
| 21 | `308b09d1956bd060fe6cddfb051c52333574451e0badc04ef16811df9d330a1e` | 9a62933 | docs(evidence): add LLM failure screenshots |
| 22 | `616cd03050110322239ff838102241635f6f6a91dba5674723c434fde7365082` | 308b09d | docs(evidence): add TTS failure screenshots |

## Post-commit verification (observed)

- `git rev-parse --verify main` = `616cd03050110322239ff838102241635f6f6a91dba5674723c434fde7365082` = HEAD (tip above).
- `git rev-list --reverse --parents main` = the 22-commit chain above; first commit parentless, each subsequent parent is the previous SHA, back to the approved (empty) base.
- Committed tree (`git ls-tree -r main`) = exactly the 84 frozen paths — no extras, none missing.
- Content check: for all 84 paths, sha256 of `git show main:<path>` and of the worktree file both equal the frozen sha256 — **84 checked, 0 mismatches** (includes the four PASS anchor hashes).
- `git status --porcelain -uall` clean and `git diff --cached` empty immediately before this record was written; no task paths remain staged or dirty. This checkpoint record itself is written after the commits (its content cites the tip SHA) and is the only resulting untracked path.
- No push performed (`origin` untouched); no amend, no reset/stash/checkout used; commits made only via the selective commit tool with explicit per-commit path lists.

## Outcome

**Checkpointed.** Tip `616cd03050110322239ff838102241635f6f6a91dba5674723c434fde7365082` on `main`, 22-commit stack over the empty base, cumulative tree exactly the approved 84-path RV1-round-2 PASS snapshot. Outstanding: this record file is untracked by design; Main decides sprint status from this report.
