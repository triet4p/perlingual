# Perlingual: Tauri + React/Rust hay Rust + GPUI + Python?

## Executive Summary & Recommended Approach

**Khuyến nghị mặc định cho Sprint 01: Tauri + React/TypeScript + Rust; giữ Python là runtime AI tùy chọn, không phải phụ thuộc mặc định.** Dùng React cho màn hình luyện tối thiểu và các trạng thái hội thoại dễ lặp; giữ xử lý giao diện/trạng thái, quyền hệ thống và đường audio native trong Rust; chỉ đóng gói Python sidecar nếu một model/runtime thực sự cần Python. Nếu dùng capture qua WebView thay vì Rust audio, cần cấu hình và kiểm thử riêng quyền microphone WebView/Windows. Tauri có cơ chế đóng gói sidecar Python được tài liệu hóa chính thức; điều đó không xóa được chi phí phân phối một runtime/model lớn.

Lý do chính không phải Tauri nhanh hơn hay GPUI chậm hơn: sản phẩm ưu tiên **trải nghiệm và tốc độ lặp UI** hơn tối ưu hiệu năng thuần. Ngay Sprint 01, chất lượng PTT, trạng thái nghe/xử lý/phát/lỗi, transcript dễ đọc, và xử lý trường hợp mic/model lỗi là phần nhìn thấy trực tiếp. React/TypeScript cho phép xây giao diện với nền tảng component/web rộng; GPUI cũng có thể làm các màn hình này, nhưng đòi hỏi xây giao diện bằng Rust và tự lắp ráp component, trong khi framework đang ở giai đoạn pre-1.0 có thể có breaking changes. GPUI có hỗ trợ Windows chính thức, vì vậy rủi ro là mức trưởng thành/độ sâu hệ sinh thái và tuyển người quen framework, **không phải “không chạy Windows”**.

**Điều kiện đảo ngược:** đổi sang GPUI + Rust UI + Python AI nếu Perlingual xác nhận (qua prototype chạy trên máy Windows mục tiêu, với flow PTT/transcript/accessibility đại diện) rằng giao diện React/WebView2 thực sự gây trở ngại đo được hoặc lặp lại cho cảm giác native, UX/accessibility, tích hợp/độ trễ mà Rust/CPAL/IPC không giải quyết được, **và** nhóm chấp nhận đầu tư tạo/duy trì các component UI cùng quy trình nâng cấp GPUI. Không đổi chỉ vì “native Rust chắc sẽ nhanh hơn”.

## Verified Technical Details

### 1. UI iteration, speaking experience, and component ecosystem

| Tiêu chí | Tauri + React/TypeScript + Rust | Rust + GPUI + Python AI |
|---|---|---|
| Lặp UI PTT / transcript / trạng thái | Tái sử dụng React component và TypeScript props/state; các màn hình tương lai có thể dùng chung hệ sinh thái web. Đây phù hợp với ưu tiên nhanh thử nghiệm trạng thái và phản hồi. React chỉ là UI framework; lựa chọn thư viện/component cụ thể vẫn cần chọn và kiểm chứng. | Views/elements, `Render` và component `RenderOnce` là cơ chế chính; có thể đạt giao diện hoàn toàn custom và nhất quán, nhưng component viết bằng Rust. GPUI core docs mô tả cơ chế dựng component, không cung cấp cùng kiểu “catalog mặc định” như hệ sinh thái web rộng. Có dự án community component riêng, cần đánh giá tương thích/bảo trì. |
| Chất lượng trạng thái nói | React xử lý tốt state presentation, nhưng audio callback/điều phối không nên đặt trong UI; gửi event/state updates từ Rust. Tauri command request-response và event fire-and-forget đều là message passing. | Có thể xây UI và backend trong một ứng dụng Rust; dùng native audio và state nội bộ, hoặc vẫn tạo tiến trình Python riêng. GPUI có async/background work và accessibility APIs. |
| WebView/IPC cost | WebView2 là kiến trúc đa tiến trình; giao tiếp frontend↔Rust qua Tauri IPC. Commands serialize arguments/results thành JSON; events gửi một chiều. Có thêm ranh giới WebView và JSON/message passing nên thiết kế luồng cập nhật gọn, không gửi từng frame audio/transcript token qua UI nếu không cần. Chưa có số benchmark Perlingual để kết luận đây là nút thắt. | Không có WebView2/IPC Tauri. Nếu Python tách thành process thì vẫn cần giao thức Rust↔Python (stdio/socket/RPC) và xử lý lifecycle/serialization; “Rust thuần UI” không loại bỏ process boundary của Python AI. |
| Rủi ro dễ gây ảnh hưởng trải nghiệm | Cần quản lý lỗi cầu nối, lifecycle async, và permission nếu dùng API mic của WebView. Với Rust native capture, có thể giữ đường capture ngoài web permission flow. | Lặp thiết kế/đổi tương tác cần compile/test giao diện Rust; nếu thiếu component sẵn dùng, UI iteration có thể tốn công hơn (đánh giá định tính, cần prototype để xác nhận). GPUI đổi API trước 1.0 có thể tạo thêm maintenance churn. |

**Áp dụng vào flow học:** UI nên ưu tiên mục tiêu hiện tại và câu hỏi AI, trạng thái rõ ràng, PTT dùng được bằng bàn phím, transcript có thể đối chiếu và lời mời nói lại khi nghe không rõ; feedback học tập không che hội thoại. Đây là quyết định UX từ IDEA.md, không phải ưu điểm độc quyền của framework nào. React giúp thử nhanh layout/state; GPUI cũng biểu đạt được UI đó nhưng yêu cầu tự thực hiện các component với GPUI APIs.

### 2. Offline local STT → LLM → TTS và Python

- Cả hai stack có thể đáp ứng offline: chọn stack UI **không làm** model offline tự có; model files, runtime, native dependencies, license, GPU/CPU compatibility và packaging vẫn phải xác minh theo runtime/model được chọn. Product scope yêu cầu không fallback cloud.
- **Tauri route:** React UI → Rust app commands/events → Rust orchestration/audio và/hoặc Python sidecar AI. Tauri chính thức hỗ trợ external binaries/sidecar; docs nêu Python CLI/API server đóng gói PyInstaller là use case. Tauri sidecar cần executable phù hợp target Windows/architecture và có lifecycle/permissions được cấu hình. Vì vậy đây là lối tích hợp có sẵn, không phải Python code chạy bên trong Rust.
- **GPUI route:** Rust GPUI app → Rust audio/orchestration → Python AI process. Có cùng lựa chọn “Python process” về mặt kiến trúc, nhưng chưa có lợi thế Tauri externalBin/shell plugin tích hợp. Cần tự chọn và duy trì process launch, protocol, packaging, error handling và updates. Có thể dùng Python embedded thay vì sidecar, nhưng đó là một thiết kế khác cần đánh giá riêng; docs Python xác nhận có embeddable package cho Windows.
- **Audio:** CPAL cung cấp Rust host/device/stream abstraction cho input và output. Python `sounddevice` cung cấp streams/record/play trên PortAudio, bao gồm callback và blocking APIs; nếu chọn Python làm audio owner, phải thiết kế quyền mic, device selection, trạng thái phát và callback lifecycle ở service đó. Đề xuất mặc định là giữ audio capture/playback ở Rust (CPAL hoặc Tauri-compatible native implementation), AI inference ở Python chỉ khi cần; như vậy lỗi device/âm thanh không bị lẫn với tiến trình model.
- **IPC:** Khi AI chạy sidecar, truyền nguyên lượt PTT đã thu hoặc file/buffer qua giao thức; trả tiến trình/trạng thái/error, transcript/result và audio output bằng contract có định dạng rõ. Tauri IPC docs mô tả UI↔Rust, không thay thế giao thức Rust↔Python. Không có dữ liệu đo cho Perlingual để định lượng latency IPC; đừng gửi audio chunk nếu Sprint 01 chỉ xử lý PTT theo lượt.

### 3. Windows distribution, microphone/speaker permissions, accessibility

- **Tauri:** Windows render qua Microsoft Edge WebView2. Tauri Windows installer docs có các mode để tải bootstrapper, nhúng bootstrapper, cài offline runtime hoặc dùng fixed runtime; lựa chọn offline tránh cần Internet khi cài nhưng thêm dung lượng installer đáng kể (docs hiện nêu khoảng 127 MB cho offline installer, 180 MB fixed runtime; cần xem lại khi chốt release). Chế độ mặc định giả định runtime có thể lấy từ hệ thống/download bootstrapper, không phù hợp mọi môi trường offline.
- **Mic/loa:** Web API capture trong WebView phụ thuộc permission của WebView và privacy settings Windows. Tauri exposes `on_permission_request` trên WebviewWindowBuilder; API reference xác nhận callback, còn Windows WebView2 có permission-request mechanism. Không nên tự động cho quyền rộng nếu có remote/untrusted content. Đường audio Rust qua CPAL tránh xin mic qua `getUserMedia`, nhưng vẫn phải phát hiện device, lỗi stream và hướng dẫn người dùng kiểm tra quyền Windows. Speaker output không phải cùng permission gate như microphone, nhưng cần chọn device và phản hồi lỗi/disconnect như task yêu cầu.
- **GPUI:** tài liệu GPUI xác nhận Windows dùng Win32, Direct3D 11 và DirectWrite; cần MSVC C++ tools, Windows SDK và GPU/driver hỗ trợ D3D11. Đây là support kỹ thuật thực sự nhưng có prerequisites hệ thống build. GPUI accessibility dùng AccessKit; nhà phát triển phải khai báo stable IDs, roles, names, state và actions; docs nêu adapter UI Automation cho Windows. Accessibility không tự động đến từ việc framework native.
- **Web accessibility:** Tauri/WebView2 hiển thị web frontend; semantic HTML, accessible names, keyboard operation, focus management, status/error announcements và screen reader testing vẫn là trách nhiệm UI, không tự được bảo đảm bởi IPC. Với app luyện nói, PTT cần keyboard-operable và state phải thông báo được cho assistive technology.
- Cả hai cần kiểm tra cài sạch, thiết bị mic/loa không khả dụng, Windows privacy settings, device disconnect/reconnect và screen reader thực tế. Việc distribution app không đồng nghĩa được phép tự cấp quyền mic.

### 4. Learning curve, components, and contributor pool

- React/TypeScript có tài liệu chính thức về component props/typing và hệ sinh thái web lâu đời; việc tìm cộng tác viên có hiểu biết React/TypeScript và component UI nhìn chung dễ hơn một framework Rust GUI chuyên biệt. Đây là suy luận từ độ phổ biến/hệ sinh thái, không phải thống kê tuyển dụng định lượng trong nghiên cứu này.
- GPUI giúp một ngôn ngữ Rust xuyên suốt UI/native app và có cộng đồng riêng, issue tracker, example gallery; nhưng contributor cần học cả Rust và GPUI, và có ít người có kinh nghiệm GPUI sẵn hơn React. Community GPUI Component là dự án độc lập; dependency version/Windows behavior phải được rà soát trước khi đặt nền app lên đó.
- Tauri vẫn cần người hiểu Rust cho backend/native integration và React/TypeScript cho frontend. Có hai ngôn ngữ/ngữ cảnh lập trình, nhưng phân chia rõ UI/native-runtime giúp cộng tác viên web góp UI mà không phải học Rust ngay.

### 5. GPUI maturity and the actual comparative risk

- GPUI docs label framework pre-1.0 and warn releases can introduce breaking changes; docs advise upgrading paired `gpui`/`gpui_platform` versions together and testing each shipped platform. Đây là rủi ro nâng cấp rõ ràng, không chỉ ý kiến chung.
- Windows support đã có hướng dẫn cụ thể, Win32/D3D11/DirectWrite và yêu cầu MSVC/SDK. Vì vậy không nên mô tả GPUI là unsupported. Tuy nhiên, platform setup, driver prerequisite, API churn và nhỏ hơn của component/hiring pool là rủi ro vận hành thực tế cần tính.
- Tauri tránh việc Perlingual tự xây toàn bộ GUI widgets; đổi lại, Tauri sử dụng WebView2 process và message-passing IPC. Trong v0.1 UX vừa đủ, chưa có benchmark chứng minh WebView/IPC là bottleneck cho PTT loop. Ưu tiên nên là không gửi stream audio qua bridge UI, đo STT/LLM/TTS và time-to-first-audio như plan quy định, sau đó mới xem xét đổi.

### 6. Effect on Sprint 01 task boundaries

**Không cần đổi ranh giới hành vi của T01–T08 nếu thay stack.** Sprint plan đã định nghĩa các task theo trách nhiệm/contract, không ấn định thư mục hay công nghệ: T01 boot/màn hình; T02 PTT capture; T03 playback; T04 STT+transcript; T05 LLM; T06 TTS qua đường phát; T07 nối một lượt offline và hiển thị trạng thái; T08 diagnostic logs. Các acceptance criteria vẫn đúng với GPUI hoặc Tauri.

Nếu đổi sang GPUI, cần đổi **implementation ownership** nhưng không phá dependency/task split: T01 dựng GPUI shell; T02/T03 tiếp tục là audio input/output; T04/T05/T06 giữ adapter cho model; T07 vẫn integration gate. Nếu Python inference tách process, cập nhật thiết kế kỹ thuật/acceptance nội bộ để có sidecar lifecycle, protocol/error/offline verification, không nhập process management vào UI task và không để T07 thay runtime/model. Chỉ sửa task boundary nếu prototype chứng minh một adapter không thể tách theo contract hiện có; hiện không có bằng chứng như vậy.

**Lựa chọn Tauri giảm rủi ro Sprint 01:** có đường frontend component quen thuộc và sidecar đóng gói chính thức. Tauri không thay đổi logic task, và S01-T07 vẫn phải kiểm tra trạng thái, lỗi phục hồi và offline behavior end-to-end. Nếu GPUI được chọn thì T07 Full review/checkpoint vẫn giữ nguyên vì rủi ro tích hợp/UX không đổi.

## Evaluated Alternatives & Trade-offs

### Phương án khuyến nghị

**Tauri + React/TypeScript + Rust, Python sidecar theo nhu cầu.** Rust làm owner cho native audio, lifecycle, orchestration và tích hợp hệ thống. React làm UI conversation / future home/profile/history. Python sidecar chỉ được thêm khi model stack cần Python ecosystem; nếu Rust runtime đạt chất lượng/khả năng đóng gói, không thêm Python mặc định.

### Phương án thay thế

**Rust + GPUI + Python sidecar** đáng thử nếu team muốn native Rust rendering/data-flow, muốn tránh WebView2 và có nguồn lực chuyên Rust/GPUI cùng thiết kế component/accessibility, hoặc prototype cho thấy WebView2/UI boundary đang cản trải nghiệm. Hãy xem GPUI pre-1.0 upgrade churn, component layer, onboarding/hiring, Windows toolchain, accessibility tests và Python process lifecycle như một gói chi phí chứ không chỉ so “Rust vs Web”.

### Bảng so sánh ngắn

| Chiều | Tauri + React + Rust | Rust + GPUI + Python | Nhận định cho Perlingual |
|---|---|---|---|
| UI iteration & UX | Ưu thế thực dụng: React/TS và component ecosystem giúp lặp nhanh trạng thái/layout. | UI custom, nhưng widgets/components và screen flow viết Rust/GPUI. | Ưu tiên Tauri do experience/iteration > tối ưu performance. |
| PTT/audio | Rust/CPAL capture/output; tránh đưa audio qua React/WebView. | Rust/CPAL capture/output tích hợp tự nhiên trong app. | Cả hai có thể đạt contract; native audio separation hạn chế latency/race risks. |
| Local AI Python | Sidecar được Tauri hỗ trợ chính thức; đóng gói executable theo target. | Python sidecar phải tự thiết kế lifecycle/protocol/package. | Tauri ít công tích hợp khi thật sự cần Python. |
| Offline Windows install | WebView2 runtime là điều kiện phân phối; có lựa chọn offline/fixed có size tradeoff. | Không phụ thuộc WebView2; cần GPUI native prerequisites/build stack và bundle app/models. | Tauri có known installer choice; model/runtime vẫn là phần cần hoạch định cho cả hai. |
| Accessibility | Dùng semantic web UI + WebView2 tree; vẫn phải test/implement. | AccessKit roles/names/state/actions + Windows UIA; phải implement/test. | Không bên nào tự động accessible; React semantics giảm gánh dựng controls. |
| Maturity | Stack phổ thông, Tauri IPC and packaging docs mature, nhưng web/native permission boundaries. | Windows supported, GPUI pre-1.0 breaking changes. | Rủi ro GPUI framework/version/hiring lớn hơn; rủi ro Tauri là WebView2 and bridge discipline. |
| Contributor pool | Rộng hơn: web UI contributor cộng Rust native contributor. | Hẹp hơn do Rust GUI + GPUI-specific experience; có thể tuyển Rust developers học được nhưng onboarding phải tính. | Tauri mặc định thuận lợi cho open-source contribution. |
| Sprint 01 task edges | Giữ nguyên T01–T08, implementation theo stack đề xuất. | Giữ nguyên T01–T08; đổi phần T01 surface và adapter mechanics nếu Python process. | Không đổi task boundary chỉ để phản ánh framework. |

### Rủi ro lớn nhất mỗi phía

- **Tauri:** WebView2 runtime/installer and browser permission boundary tạo thêm biến thể đóng gói/quyền mic trên Windows; IPC/UI state có thể bị thiết kế chatty hoặc mắc kẹt nếu lifecycle/error không rõ. Giảm thiểu: Rust sở hữu capture/playback; UI IPC chuyển trạng thái theo sự kiện ở mức lượt; cấu hình permission tối thiểu; kiểm thử installer offline và privacy settings.
- **GPUI:** framework pre-1.0 có API churn và component/hiring ecosystem nhỏ hơn, gây chậm vòng lặp UI trong sản phẩm mà trạng thái học là phần UX trọng yếu. Giảm thiểu: prototype UI flow có đầy đủ PTT, transcript, lỗi và accessibility trước quyết định; pin cặp phiên bản GPUI; tự sở hữu component layer gọn.

## References & Web Sources

1. [Perlingual IDEA.md — trải nghiệm desktop, stack ứng viên, offline boundary](docs/IDEA.md) — nguồn yêu cầu sản phẩm/ưu tiên, repository source (không phải web citation).
2. [Perlingual Sprint 01 — task boundaries and acceptance](docs/sprint-plans/sprint-1.md) — kiểm tra T01–T08 và S01-T07 Full integration gate, repository source.
3. [Tauri Process Model](https://v2.tauri.app/concept/process-model/) — WebView2 Windows, multi-process architecture.
4. [Tauri Inter-Process Communication](https://v2.tauri.app/concept/inter-process-communication/) — commands/events message passing and permission control.
5. [Tauri Embedding External Binaries / Sidecar](https://v2.tauri.app/develop/sidecar/) — Python/PyInstaller sidecars, target-specific executable setup and process APIs.
6. [Tauri Windows Installer](https://v2.tauri.app/distribute/windows-installer/) — installer modes, WebView2 runtime options and current added-size estimates.
7. [Tauri WebviewWindowBuilder API](https://docs.rs/tauri/latest/tauri/webview/struct.WebviewWindowBuilder.html) — verified `on_permission_request` callback API exists. Note: exact permission semantics can vary by Tauri/WebView2 version; validate chosen version.
8. [GPUI Windows platform guide](https://gpui.rs/docs/platforms/windows/) — Windows MSVC/SDK prerequisites, Win32, Direct3D 11 and DirectWrite.
9. [GPUI Accessibility](https://gpui.rs/docs/app/accessibility/) — accessibility elements and Windows platform support.
10. [GPUI Views and Elements](https://gpui.rs/docs/concepts/views-elements/) — `Render`, `RenderOnce`, and component implementation.
11. [GPUI Versioning and Releases](https://gpui.rs/docs/reference/versioning/) — pre-1.0 status, breaking-change warning and version pairing.
12. [GPUI Community](https://gpui.rs/community/) — issue tracker, Discord, community projects and production feedback channel.
13. [React: Using TypeScript](https://react.dev/learn/typescript) — typed component props/JSX support.
14. [CPAL documentation](https://docs.rs/cpal/latest/cpal/) — host/device/input/output stream API.
15. [python-sounddevice Usage](https://python-sounddevice.readthedocs.io/en/latest/usage.html) — recording/playback and callback/blocking stream options.
16. [Microsoft: Turn on app permissions for your microphone in Windows](https://support.microsoft.com/en-us/windows/privacy/turn-on-app-permissions-for-your-microphone-in-windows?force_isolation=true) — Windows microphone privacy controls for desktop apps.
17. [Python on Windows: Embeddable package](https://docs.python.org/3/using/windows.html#the-embeddable-package) — official alternative packaging mechanism if embedding Python is considered instead of sidecar.
