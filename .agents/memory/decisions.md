# Quyết định kỹ thuật Perlingual

## [2026-12-15] Use Tauri + React/TypeScript + Rust for the desktop shell, not pure Rust + GPUI

**Decision:** Dùng Tauri + React/TypeScript + Rust làm stack desktop; Rust giữ audio native, lifecycle và điều phối, React giữ UI; chỉ đóng gói Python sidecar khi một model/runtime thực sự cần Python.
**Alternatives considered:** Rust thuần + GPUI cho UI kết hợp Python cho AI; giữ nguyên trạng ứng viên chưa chốt.
**Reason:** Chủ dự án ưu tiên trải nghiệm và tốc độ lặp UI hơn tối ưu performance thuần; React cho phép lặp nhanh trạng thái PTT, transcript và các màn hình học, Tauri có cơ chế sidecar Python được tài liệu hóa chính thức, trong khi GPUI còn pre-1.0 với rủi ro API churn và ecosystem/hiring pool nhỏ hơn (xem `artifacts/research/tauri-vs-gpui-perlingual-research.md`).
**Consequences:** Không xây đường audio song song qua WebView; Rust sở hữu capture/playback, UI IPC chỉ chuyển trạng thái mức lượt; chấp nhận điều kiện phân phối WebView2 trên Windows; đảo ngược quyết định chỉ khi prototype chứng minh WebView2 cản trải nghiệm và cần chủ dự án chấp thuận.

## [2026-12-16] Use split inference engines whisper.cpp + llama.cpp + ORT, not unified ONNX Runtime

**Decision:** Chạy STT bằng whisper.cpp, LLM bằng llama.cpp (GGUF), TTS bằng ONNX Runtime trong một tiến trình do Rust điều phối; không Python runtime bắt buộc.
**Alternatives considered:** ONNX Runtime thống nhất cho cả ba; phương án giữa ORT cho STT+TTS giữ llama.cpp cho LLM; faster-whisper/CTranslate2 sidecar.
**Reason:** llama.cpp đọc trực tiếp Qwen2.5-1.5B Q4_K_M GGUF và stream token trên CPU, trong khi ORT cần bản ONNX lượng tử hóa tương đương plus đường sinh token/KV cache đã kiểm chứng — việc thêm mà lợi chưa chứng minh; whisper.cpp nhẹ và chuyên biệt cho Whisper; Kokoro đã có bản ONNX nên ORT ở TTS là tự nhiên (advisor C01 đồng thuận, `artifacts/research/model-selection.md`).
**Consequences:** Chấp nhận nhiều toolchain C/C++ và kiểm kê license; giữ phương án giữa (ORT cho STT+TTS) làm fallback nếu đóng gói Windows gặp khó; mọi tuyên bố latency phải đo A/B p50/p95 nhả-PTT-đến-audio-đầu trên đúng i5-11320H trước khi chốt ngưỡng.
