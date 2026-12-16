# Local model and inference-engine selection

## Executive Summary & Recommended Approach

**Recommendation for the verified i5-11320H / 16 GB Windows target:** start with three independently loaded local models and one Rust-owned orchestration process:

1. **Inference engines — `whisper.cpp` via `whisper-rs` for STT; `llama.cpp` via `llama-cpp-2` for SLM; ONNX Runtime via `ort` for TTS.** This avoids imposing Python on the baseline stack and uses the runtime best matched to each model family. Do not force one engine across all three: Whisper's optimized GGML path, autoregressive GGUF decoding and ONNX TTS graph execution have different kernels and integration tradeoffs. `whisper-rs` and `llama-cpp-2` are Rust bindings to native C/C++ runtimes; `ort` is the Rust gateway to ONNX Runtime. Rust bindings still require validating their native build/runtime packaging on Windows. For the initial TTS, the Kokoro Rust library may wrap ONNX Runtime for you, but adds dependencies and build complexity.
2. **STT — Whisper `small.en` in whisper.cpp format (~466 MiB disk).** Stronger robustness/accuracy-vs-footprint choice than `base.en` for non-native accents and technical terms; English-only matches the first-release language. Budget roughly **1–2+ GiB working memory as a planning estimate**, not a vendor guarantee. It is not incremental streaming: use push-to-talk capture, then decode immediately after release. If prototype latency is too high, benchmark `base.en` (~142 MiB) and `small.en` Q5 quantized before accepting a quality loss.
3. **SLM — Qwen2.5-1.5B-Instruct Q4_K_M GGUF (~1.12 GB download; ~1.04 GiB).** Apache-2.0, compact enough for concurrent 16 GB CPU use, instruction-tuned for short transcript repair/explanation. llama.cpp's incremental token generation can return early text, but real TTFB/TPS on this 4-core processor is unverified; short prompts, short output limits and no long conversation context are important. This is the default only if initial prototype quality is adequate; if educational explanation/technical reasoning is weak, compare Qwen2.5-3B or Qwen3-4B at the cost of materially slower CPU generation and larger memory.
4. **TTS — Kokoro 82M, ONNX quantized model (choose and validate `model_q8f16.onnx`, listed 86 MB) plus one English voice file.** Apache-2.0 model; low storage footprint, Rust library path exists and project documents Windows support. It can stream generated chunks from long text; verify actual first-chunk latency for brief replies. The library default build uses bundled eSpeak-NG through CMake, so expect native toolchain/build and dependency/license review. Do not substitute the Piper runtime casually: current Piper is GPL-3.0, voice licenses vary, and this conflicts with an unknown product license strategy.

**Why CPU-first:** Intel specifies this chip as 4 cores / 8 threads and AVX2-capable, with Iris Xe integrated graphics. There is no discrete NVIDIA GPU and the shared-memory iGPU is not a safe baseline acceleration target. Start CPU-only with tuned thread counts and SIMD enabled; reserve iGPU/DirectML experiments until CPU baselines pass. Do not dedicate all eight logical threads to one model in the full loop: STT, LLM and audio/UI share thermal and scheduling budget.

### Defaults and selection confidence

| Slot | Default | On-disk model / process RAM planning | Quality/latency evidence | License | Integration and PTT fit |
|---|---|---|---|---|---|
| Engines | whisper.cpp + llama.cpp + ONNX Runtime | engine libraries plus model footprints below; actual RAM measured in prototype | There is no comparable benchmark for this exact CPU. faster-whisper published small-model CPU results on i7-12700K (8 threads): whisper.cpp 2m05s / 1,049 MB vs faster-whisper int8 1m42s / 1,477 MB for 13 minutes audio. Useful proof of native CPU feasibility, not target prediction. | Code/runtime licenses differ; see details | Rust-native app backend route; no mandatory Python. Native Windows builds/dependencies remain a gate. PTT is naturally capture-then-transcribe, then stream SLM text/TTS audio. |
| STT | Whisper small.en, unquantized starting point | 466 MiB disk; plan 1–2+ GiB RAM, verify | Model-level evidence: Whisper quality/size family; no target CPU latency. English-only Whisper models are explicitly marked `.en`. | Whisper model terms follow OpenAI Whisper MIT; whisper.cpp MIT; check crate/dependencies separately | `whisper-rs` calls native whisper.cpp in Rust. PTT after-release decoding suits the engine. |
| SLM | Qwen2.5-1.5B-Instruct Q4_K_M | 1.12 GB download; plan 1.5–3+ GiB RAM depending context/cache/runtime; measure | Official Qwen task benchmark scores exist for original model, not this quantization/target. No reliable CPU token rate on i5-11320H found. | Apache-2.0 | GGUF to llama.cpp with Rust `llama-cpp-2`; no Python, but native build/API churn. Token streaming suitable for first audio once phrase/chunk policy is settled. |
| TTS | Kokoro-82M ONNX `model_q8f16.onnx` | 86 MB model + voice file (additional); plan <1 GiB RAM as estimate, measure | Published package has tiny model scale; no trustworthy target CPU benchmark found. Treat voice quality and first audio chunk as prototype questions. | Model Apache-2.0; library license and dependency notices require release audit | Rust Kokoro crate + ONNX Runtime. Offline, Windows documented, chunks supported. Synthesize in short clauses; overlap generation only after audio pipeline supports cancellation. |

*RAM figures labelled planning estimates are not official measurements; they are deliberately broad. Peak simultaneous memory (STT + LLM + TTS + UI/runtime) must be profiled with representative utterances.*

## Verified Technical Details

### 1. Engines: split by model family, keep orchestration in Rust

- **CPU backend:** Intel's official i5-11320H spec confirms 4 cores / 8 threads, AVX2 support, Iris Xe-eligible graphics and 28 W configurable TDP (35 W TDP-up). AVX2 makes CPU SIMD optimization relevant; GPU offload is not required for a useful first baseline. Let the libraries auto-detect supported instruction sets or build a portable MSVC binary; do not hardcode AVX-512 based on the chip's listing without verifying the exact target feature/build.
- **STT engine:** [whisper.cpp](https://github.com/ggml-org/whisper.cpp) is MIT and supplies a C/C++ Whisper implementation, quantization and offline inference. The model README lists the compact `.en` variants and disk sizes. [whisper-rs](https://docs.rs/crate/whisper-rs/latest) wraps native calls (context/state/full transcription, thread count). The CLI `stream` example is a naive rolling mic transcription, not proof of low-latency token streaming; PTT after-release is a better fit. Assess crate maintenance/API and Windows native dependency behavior before locking.
- **LLM engine:** [llama.cpp](https://github.com/ggml-org/llama.cpp) is a CPU-capable GGUF runtime with SIMD and token-by-token generation; [llama-cpp-2](https://docs.rs/llama-cpp-2/latest/llama_cpp_2/) supplies Rust bindings, but describes its API as tracking a fast-moving upstream and not stable. Pin versions and build the Windows MSVC target in a prototype. Its incremental decode permits token streaming, but audio should not start on arbitrary individual tokens; measure time to a usable phrase.
- **TTS engine:** [ONNX Runtime](https://onnxruntime.ai/) + the Rust [`ort`](https://ort.pyke.io/) binding is a reusable inference path for ONNX graphs. The current `ort` docs describe v2.0.0-rc.14 as production-ready/recommended, which is a release-candidate API; pin and test rather than assume stability. Kokoro's [Rust implementation](https://github.com/pguso/kokoro) advertises offline Windows support, ONNX Runtime acquisition on first build, optional/default eSpeak-NG G2P dependencies and chunked text streaming. That crate is a convenience wrapper, not the model's official runtime.
- **Unified engine alternative:** ONNX Runtime could potentially host speech and language ONNX exports in one backend, but conversion/export fidelity and Rust orchestration for each model are additional work. It does not directly consume the selected GGUF LLM. Conversely, llama.cpp/whisper.cpp are separate native libraries but share ggml lineage; that does not make them a single stable API/runtime. **Recommendation:** split runtimes, one Rust orchestration layer; avoid a Python sidecar for the baseline.
- **Sidecar path:** if Rust ABI/build integration proves too costly, Tauri officially supports bundled external binaries and spawning them from Rust. A sidecar isolates native dependencies but adds packaging, process lifetime, IPC, startup and licensing work; it is a contingency, not the preferred PTT low-latency path.

#### Engine alternatives (ranked)

1. **Split native/Rust integration (recommended):** whisper.cpp + llama.cpp + ONNX Runtime. Best fit to CPU constraints and Rust ownership; three native dependency surfaces and concurrent memory must be proven.
2. **CTranslate2 / faster-whisper sidecar:** most compelling STT speed/memory evidence: faster-whisper README reports small model, 13-minute audio, 8-thread i7-12700K: **1m42s / 1,477 MB** with int8 vs whisper.cpp fp32 **2m05s / 1,049 MB**. This is about 7.6× audio real-time for faster-whisper on a much newer/more capable 8-thread CPU, not expected i5 performance. CTranslate2 supports CPU int8 and project reports up to 4× vs original Whisper, but Python packaging adds sidecar complexity; excellent fallback if whisper.cpp misses latency or accuracy targets.
3. **ONNX Runtime for everything:** one common Rust session API is attractive, but model conversion, quantization quality, generated-token loop and unsupported/export-specific model requirements weaken the case; prototype only if team has proven ONNX tooling.
4. **Piper TTS:** smaller/fast CPU option and voice-specific compact models, but current OHF project runtime is GPL-3.0 and each voice has separate terms. Use only if the app's planned distribution is license-compatible and a particular voice wins quality/latency testing. Don't infer the old archived Piper project's MIT license applies to current Piper.

### 2. STT default — Whisper small.en

- **Download:** preconverted `ggml-small.en.bin` from [ggerganov/whisper.cpp model repository](https://huggingface.co/ggerganov/whisper.cpp/tree/main); upstream model inventory reports **466 MiB**. The source models are derived from OpenAI Whisper; `.en` means English-only. Avoid downloaded model bundles containing multiple variants; download only chosen weight file after prototype gates.
- **Model license:** OpenAI Whisper is MIT; the inference engine is separately MIT. Confirm the precise model repo card, tokenizer/assets and notices when preparing redistribution.
- **Quality/latency:** Whisper is a robust general speech model and English-first makes `.en` efficient. However, no source found provides a direct WER/latency benchmark for this exact CPU, accent distribution and tech-vocabulary task. The benchmark table above is a cross-engine, different-host datapoint, not model-only comparison. Check transcription behavior on non-native English, names/acronyms, noisy laptop mic and short PTT turns.
- **Integration:** `whisper-rs` invokes whisper.cpp native code within Rust; configure measured threads (test 2/4/6, not automatically 8), greedy decoding first, and cancel/ignore late results when PTT session has ended. Avoid calling repeated full-window transcription “streaming.”
- **Alternatives:** (1) `base.en` 142 MiB: lower RAM/disk and potentially faster but accuracy likely lower for accented/technical speech; (2) `small.en` Q5_0: quantized smaller memory/disk, must check WER; (3) `distil-large-v3` (~756M parameters, ~1.5 GB weights) with faster-whisper/CTranslate2, model card reports 6.3× relative latency vs large-v3 and near-large-v3 WER in its benchmark; but it is substantially larger, CPU evidence not target-specific, and whisper.cpp notes chunk-based strategy for distilled models is not implemented, which may cause suboptimal quality. Prefer only if extra accuracy is demonstrated to matter.

### 3. SLM default — Qwen2.5-1.5B-Instruct Q4_K_M

- **Download:** official [Qwen2.5-1.5B-Instruct-GGUF](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/tree/main), file `qwen2.5-1.5b-instruct-q4_k_m.gguf`, approximately **1.12 GB**. The official base card lists 1.54B parameters and Apache-2.0. Keep model prompt/context modest; context/KV cache and runtime overhead are in addition to weights.
- **Quality and latency evidence:** Qwen's original-model task scores are not benchmarked for the Q4_K_M file or our exact use case. A community report measured a Qwen2.5-Coder 1.5B Q4_K_M derivative at 39.5 tokens/s on an i5-11320H with 4 threads, and an i7-10700 community test reports 30.1 tokens/s for standard Qwen2.5-1.5B Q4_K_M; these are directional decode-rate datapoints, not official or independent reproducible target results, and neither supplies reliable end-to-end TTFB. The app should define a constrained task (correct transcript punctuation/normalization, concise tutor answer) and measure quality and first-token latency on learner examples, not rely on general benchmark scores.
- **PTT fit:** local prompt execution after transcription; streaming generated text supports low first-token latency, but first audio depends on clause completion, TTS synthesis and playback startup. Clamp output length, use a concise prompt and cancel stale generation when the user restarts PTT.
- **Alternatives:** (1) Qwen3-4B Q4_K_M (~2.5 GB weights, Apache-2.0) if stronger answer quality is necessary; higher CPU latency/context memory risk, and reasoning/thinking behavior should be controlled; (2) smaller Qwen2.5-0.5B if TTFB dominates, with material quality risk; (3) Phi-3.5-mini if its model license and GGUF quantization fit product distribution, but heavier than 1.5B. Reversal requires measured target quality or latency evidence.

### 4. TTS default — Kokoro 82M ONNX

- **Download:** [onnx-community/Kokoro-82M-ONNX](https://huggingface.co/onnx-community/Kokoro-82M-ONNX), Apache-2.0, English model. Its card lists multiple quantization choices: `model_q8f16.onnx` **86 MB**, `model_uint8f16.onnx` 114 MB, `model_q4f16.onnx` 154 MB, and others. Voice/style file(s) are separate and add size; retrieve only one chosen voice. The 82M parameter count is from the Kokoro card.
- **Quality/latency:** no comparable CPU result for the i5-11320H was found. A community Windows benchmark on a Ryzen 9 9950X3D reported Kokoro real-time factor and warm time-to-first-audio, but that desktop is not comparable to this mobile 4-core CPU, so do not treat those figures as a forecast. Quality depends materially on voice, pronunciation, names and chunk policy.
- **Integration:** [`pguso/kokoro`](https://github.com/pguso/kokoro) documents offline Windows support, Rust API, audio chunk streaming and CMake / Visual Studio C++ Build Tools for default eSpeak G2P; first build downloads ONNX Runtime and can compile eSpeak-NG. Test pronunciation of technical vocabulary and Windows packaging. Model Apache-2.0 does not establish every wrapper/dependency/voice license; audit all.
- **Alternatives:** (1) Piper voice/runtime if GPL-3.0 is acceptable and the specific English voice's license is redistributable; likely strong speed/compactness, but existing Rust/Windows integration and binary packaging need validation; (2) Kokoro FP32 / other quantized variant if audio quality differences justify size; (3) avoid additional large neural TTS until the Kokoro prototype misses language/latency needs.

## Evaluated Alternatives & Trade-offs

| Choice | Benefit | Cost / reversal trigger |
|---|---|---|
| Split engines, Rust in-process | No Python runtime; direct ownership and fewer process hops; native family-appropriate optimizations | Multiple C/C++ toolchains, dependency/license inventory, native build/API churn. Reverse if any required crate fails clean Windows MSVC build or stable packaging; use Tauri sidecar around proven runtime. |
| whisper.cpp over faster-whisper | Rust binding, direct ggml model path, lower memory in published 13m CPU example; one less Python runtime | Published test slower than faster-whisper int8 on i7-12700K; throughput on target uncertain. Switch to CTranslate2 sidecar if target misses PTT latency threshold and memory budget allows. |
| Whisper small.en | 466 MiB, likely safer accuracy starting point for accented/technical English than base | Larger CPU time/RAM; only English; no target WER evidence. Switch to base.en/Q5 if target time-to-transcript is unacceptable and benchmark subset confirms quality. |
| Qwen 1.5B Q4 | ~1.12 GB, Apache, short-response use; CPU-accessible GGUF | 4-core generation speed and instruction quality unknown. Move up only if measurable quality gap outweighs TTFB; move down if model dominates response latency. |
| Kokoro ONNX | Small 82M; Rust Windows path and Apache model; chunk support | Wrapper's G2P native build complexity; exact CPU first-audio and voice quality unverified. Switch to Piper only if measured improvement is substantial and GPL/voice distribution terms accepted. |

### Prototype measurements before locking / downloading large files

Do **not** start by downloading the ~1.5–2.5 GB alternatives. First gather:

1. **Baseline instrumentation:** record Windows edition, MSVC target, power mode, memory channel configuration, thermal sustained clock and free RAM. Confirm AVX2 path and CPU fallback; don't count Iris Xe acceleration as available in baseline.
2. **Pipeline latency:** end-of-PTT-to-final-transcript (p50/p95), end-of-PTT-to-first-LLM-token, end-of-PTT-to-first-audio, and full response completion. Include warm and cold starts; separate model load from inference; 10–20 repeated representative utterances.
3. **STT:** first test compact Whisper `base.en` or small-en sample in licensed test environment; compare `base.en`, `small.en` unquantized and Q5 on the same accented English/technical-vocab corpus. Measure WER/CER, proper-noun/acronym errors, 5/15/30-second PTT RTF and peak RSS at 2/4/6 threads. Decide if larger model download is justified.
4. **LLM:** on short realistic transcript prompts, measure first-token ms, decode tokens/s, peak RSS and correctness/verbosity for Qwen2.5-1.5B Q4_K_M, fixed context/output caps. Only download Qwen3-4B if 1.5B fails task-quality scoring.
5. **TTS:** measure Kokoro cold/warm first audio chunk, real-time factor and peak RSS for brief clauses; test int8/mixed precision vs other variant audio quality and pronunciation of names, contractions, acronyms and numbers. Validate one voice's license and local bundling before download.
6. **Concurrency & thermals:** run STT and LLM/TTS consecutively then overlap at the intended pipeline boundaries; capture process/total app peak RSS, audio underruns and sustained throughput after 5–10 minutes. 16 GB system RAM is shared with Windows, so require margin rather than only fitting isolated models.
7. **Windows release build:** prove Rust crate + native dependencies compile MSVC x64, package without internet, reload models from user data/model directory, and start audio without a second-process/console window. If in-process native dependencies are fragile, compare sidecar startup/IPC overhead.

**Suggested gates before final locking:** no arbitrary hard numbers are claimed from sources. Product should define thresholds; reasonable test signals are STT transcript by no later than a short response generation window, first audio soon after a concise LLM answer begins, no multi-second cold model load on each PTT (keep engines warm), no audio underruns, and stable memory under concurrent UI load.

### Reversal conditions

- **Engine split → sidecar/alternate:** failure to build or redistribute Rust bindings cleanly on Windows MSVC; unacceptable app startup, crashes or process memory; target STT slower than product PTT budget. First fallback is CTranslate2/faster-whisper sidecar for STT; use a Tauri sidecar only after comparing spawn and IPC overhead.
- **small.en → base/Q5:** measured small.en latency or memory breaches product limits, and held-out accented/technical test set shows acceptable WER after downgrade. Reverse upward if errors impair learning.
- **Qwen2.5 1.5B → 3B/4B:** human-reviewed task score below acceptance on explanations/corrections and larger model improves enough to justify measured first-token/TPS/memory cost. Reverse downward if 1.5B quality is adequate but response latency is dominant.
- **Kokoro → Piper:** Kokoro's pronunciation/audio quality or first chunk fails budget while Piper passes, and runtime + selected voice licenses are compatible with intended open-source distribution. Reverse to Kokoro if GPL creates distribution constraints or voice/model quality is worse.

## References & Web Sources

All access dates are 2026-12-16. Source links are primary project documentation, upstream model cards, or manufacturer specifications unless explicitly marked community benchmark.

### Hardware and inference runtimes
- [Intel Core i5-11320H specifications](https://www.intel.com/content/www/us/en/products/sku/217183/intel-core-i511320h-processor-8m-cache-up-to-4-50-ghz-with-ipu/specifications.html) — manufacturer CPU/GPU, cores, instructions, TDP.
- [whisper.cpp repository and README](https://github.com/ggml-org/whisper.cpp) — license, CPU/offline implementation, quantization/runtime capabilities.
- [whisper.cpp model inventory](https://github.com/ggml-org/whisper.cpp/blob/master/models/README.md) — model download and sizes, English-only naming, distil chunk caveat.
- [whisper-rs crate documentation](https://docs.rs/crate/whisper-rs/latest) — Rust API integration; verify current maintenance/version before pinning.
- [faster-whisper README](https://github.com/SYSTRAN/faster-whisper/blob/master/README.md) — CPU benchmark, int8 usage, Python requirement, model algorithm details.
- [CTranslate2 hardware support](https://opennmt.net/CTranslate2/hardware_support.html) — supported CPU compute types and hardware paths.
- [llama.cpp repository](https://github.com/ggml-org/llama.cpp) — CPU runtime and project capabilities.
- [llama-cpp-2 Rust crate](https://docs.rs/llama-cpp-2/latest/llama_cpp_2/) — binding behavior/API stability note.
- [ort Rust documentation](https://ort.pyke.io/) — Rust ONNX Runtime binding and version status.
- [Tauri external binaries / sidecars](https://v2.tauri.app/develop/sidecar/) — binary bundling and Rust process spawning if fallback needed.

### Models
- [Whisper source model repository](https://github.com/openai/whisper) — original model family and MIT license; confirm license text for model distribution.
- [Whisper.cpp converted model source](https://huggingface.co/ggerganov/whisper.cpp/tree/main) — downloadable GGML assets.
- [Distil-Whisper large-v3 model card](https://huggingface.co/distil-whisper/distil-large-v3) — parameter count, license, relative latency and WER tables (not target-hardware guarantee).
- [Qwen2.5-1.5B-Instruct model card](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct) — model size, license and published task metrics.
- [Qwen2.5-1.5B-Instruct-GGUF files](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/tree/main) — quantized format and file size.
- [Directional i5-11320H Qwen2.5-Coder 1.5B report](https://github.com/ThorOdinson246/whatisit-nl2sh) — community report only; derivative model/config and reproducibility caveats, not a guarantee for base Instruct.
- [Qwen2.5-1.5B CPU benchmark report](https://github.com/quanhua92/local-llm-lab/blob/main/reports/cpu.md) — community i7-10700 comparison.
- [Qwen3-4B model card](https://huggingface.co/Qwen/Qwen3-4B) and [official Qwen3 GGUF](https://huggingface.co/Qwen/Qwen3-4B-GGUF) — ranked larger SLM alternative and quantized file options.
- [Kokoro ONNX model card](https://huggingface.co/onnx-community/Kokoro-82M-ONNX) — Apache-2.0, English tag, quantized ONNX file sizes.
- [Kokoro Rust integration](https://github.com/pguso/kokoro) — Windows support, native build requirements, ORT download and chunked Rust path.
- [Kokoro source model card](https://huggingface.co/hexgrad/Kokoro-82M) — original model information/license.
- [OHF Piper current project](https://github.com/OHF-Voice/piper1-gpl) and [Piper voice catalog](https://huggingface.co/rhasspy/piper-voices) — current runtime and per-voice terms; exact voice must be checked before distribution.
- [Piper licensing guidance](https://github.com/OHF-Voice/piper1-gpl/blob/main/docs/LICENSING.md) — runtime GPL-3.0-or-later does not automatically license the weights; model training provenance and exact MODEL_CARD must be reviewed.
- [Piper commercial-use guidance](https://github.com/OHF-Voice/piper1-gpl/blob/main/docs/COMMERCIAL_USE.md) — project-maintained voice training-chain guidance.

### Explicitly non-comparable evidence
- [Community Windows TTS benchmark results](https://github.com/5uck1ess/tts-bench/blob/master/docs/results.md) — Ryzen 9 9950X3D comparison for Piper/Kokoro; cited only as evidence that measured first-audio varies by engine, **not** a target prediction.
