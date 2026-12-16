# Perlingual

Ứng dụng desktop luyện nói tiếng Anh ngay trên máy (không cần mạng khi sử dụng).
Ngăn xếp: Tauri + React/TypeScript + Rust.

## Yêu cầu trước khi chạy

Trên Windows, cài sẵn:

- [Node.js](https://nodejs.org/) (bản LTS, kèm npm)
- [Rust](https://www.rust-lang.org/tools/install) với toolchain MSVC
  (`x86_64-pc-windows-msvc`)
- Visual Studio Build Tools kèm workload C++ (Microsoft Visual C++ build tools),
  để có trình liên kết MSVC và Windows SDK
- Microsoft Edge WebView2 Runtime (thường đã có sẵn trên Windows 11)
- LLVM để bindgen sinh bindings cho whisper.cpp và llama.cpp, kèm `libclang.dll`. Cài bằng
  `winget install LLVM.LLVM`; nếu build không tự tìm thấy, đặt
  `LIBCLANG_PATH=C:\Program Files\LLVM\bin` (hoặc trỏ tới thư mục chứa `libclang.dll` sẵn có;
  máy đã phát triển hiện dùng bản LLVM giải nén trong repo tại `.tmp/llvm/bin`).
- Windows SDK kèm `rc.exe` (trình biên dịch tài nguyên). Nếu build báo lỗi không tìm thấy
  `RC.EXE`, đặt biến môi trường `RC` trỏ tới file `rc.exe` của Windows SDK, ví dụ
  `C:\Program Files (x86)\Windows Kits\10\bin\<phiên bản>\x64\rc.exe`.

## Cài đặt phụ thuộc (cần mạng, chỉ làm một lần)

Từ thư mục gốc của repo:

```powershell
npm install
```

## Chạy ứng dụng ở chế độ phát triển

```powershell
npm run tauri dev
```

Lệnh này khởi động máy chủ phát triển cục bộ của Vite (chỉ trên máy này,
cổng 1420) rồi mở cửa sổ ứng dụng với màn hình luyện nói.

## Dựng bản chạy độc lập (không cần máy chủ phát triển)

```powershell
npm run tauri build
```

Ứng dụng dựng xong nằm trong `src-tauri/target/release/` (kèm bộ cài trong
thư mục `bundle/` nếu môi trường đủ điều kiện đóng gói). Bản dựng này nhúng
toàn bộ giao diện vào file chạy: mở ứng dụng khi đã ngắt mạng vẫn hoạt động,
không khởi động bất kỳ dịch vụ trực tuyến nào.

## Thu âm bằng mic

Giữ nút **Giữ để nói** để bắt đầu thu âm qua mic mặc định của Windows, thả nút để kết thúc lượt;
phần âm thanh vừa thu được giao cho bước xử lý tiếp theo. Nếu Windows hoặc thiết bị âm thanh
không cho dùng mic, màn hình sẽ nêu cách xử lý tương ứng:

- Mic bị từ chối quyền: mở Cài đặt Windows → Quyền riêng tư & bảo mật → Micrô, bật quyền truy
  cập micrô cho ứng dụng rồi thử lại.
- Không có mic hoặc mic mất kết nối: kết nối lại mic (nếu dùng mic rời), mở Cài đặt Windows →
  Hệ thống → Âm thanh → Đầu vào để chọn mic đang hoạt động rồi thử lại.

## Nhận diện giọng nói trên máy (transcript)

Giữ nút để nói, thả nút để ứng dụng nhận diện tiếng Anh ngay trên máy (không cần mạng) và hiện
transcript trong phần **Lời vừa nói**. Nhận diện chạy bằng whisper.cpp với đúng một model tiếng
Anh cần cài sẵn một lần (cần mạng một lần để tải):

```powershell
# Từ thư mục gốc của repo, tải model ~466 MB
New-Item -ItemType Directory -Force models | Out-Null
curl.exe -L --fail -o models/ggml-small.en.bin https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.en.bin
```

Kiểm tra toàn vẹn nếu muốn: `Get-FileHash models/ggml-small.en.bin -Algorithm SHA256` cho ra
`c6138d6d58ecc8322097e0f987c32f1be8bb0a18532a3f88f734d1bbf9c41e5d`. File phải nằm tại
`models/ggml-small.en.bin` (thư mục gốc của repo); thay vào đó có thể trỏ biến môi trường
`PERLINGUAL_WHISPER_MODEL` tới đường dẫn file model. Không cần model nào khác.

- Chưa nhận diện được lời nói trong đoạn thu: màn hình mời giữ nút, nói tiếng Anh gần mic
  thật rõ rồi thả nút để thử lại.
- Thiếu model hoặc model không nạp được (file hỏng, tải chưa đầy đủ): màn hình hướng dẫn
  đặt lại file `ggml-small.en.bin` vào thư mục `models/` (hoặc chỉnh `PERLINGUAL_WHISPER_MODEL`)
  rồi thử lại. Ứng dụng không tự chuyển sang dịch vụ trực tuyến; đặt file xong có thể thử lại
  ngay, không cần cài thêm gì.

## Sinh lời đáp trên máy (LLM)

Thả nút sau khi xem transcript: ứng dụng gửi câu vừa nói cho model ngôn ngữ chạy ngay trên
máy (llama.cpp) và hiện lời đáp tiếng Anh ngắn trong phần **Lời đáp**. Lời đáp được giữ
ngắn gọn để đọc/nghe nhanh (tối đa 80 token sinh ra). Model cần cài sẵn một lần (cần mạng
một lần để tải), đúng một file Q4_K_M (~1,12 GB) từ kho GGUF chính thức của Qwen:

```powershell
# Từ thư mục gốc của repo, tải model ~1,12 GB
New-Item -ItemType Directory -Force models | Out-Null
curl.exe -L --fail -o models/qwen2.5-1.5b-instruct-q4_k_m.gguf https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/qwen2.5-1.5b-instruct-q4_k_m.gguf
```

Kiểm tra toàn vẹn nếu muốn: `Get-FileHash models/qwen2.5-1.5b-instruct-q4_k_m.gguf -Algorithm SHA256` cho ra
`6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e`. File phải nằm tại
`models/qwen2.5-1.5b-instruct-q4_k_m.gguf` (thư mục gốc của repo); thay vào đó có thể trỏ biến
môi trường `PERLINGUAL_LLM_MODEL` tới đường dẫn file model. Không cần model LLM nào khác.

- Thiếu model hoặc model không nạp được (file hỏng, tải chưa đầy đủ): màn hình hướng dẫn
  đặt lại file `qwen2.5-1.5b-instruct-q4_k_m.gguf` vào thư mục `models/` (hoặc chỉnh
  `PERLINGUAL_LLM_MODEL`) rồi giữ nút để thử lại; transcript của lượt vừa nói vẫn hiện trên
  màn hình. Ứng dụng không tự sinh lời đáp thay thế từ dịch vụ trực tuyến; đặt file xong có
  thể thử lại ngay, không cần cài thêm gì.
- Ghi chú khi build: llama.cpp được liên kết động (file `llama.dll`, `ggml.dll`, …) vì bản
  ggml tĩnh của nó trùng với bản whisper.cpp dùng chung sẽ khiến trình liên kết MSVC báo
  trùng ký tự. Script build tự sao chép các DLL này vào cạnh file chạy (`target/debug/` và
  `target/debug/deps/`) để chạy dev và `cargo test` trực tiếp được; khi đóng gói bản cài đặt
  cần mang theo các DLL đó cùng ứng dụng.

## Đọc lời đáp trên máy (TTS)

Thả nút sau khi lời đáp hiện: ứng dụng chuyển lời đáp tiếng Anh thành giọng nói ngay trên
máy (ONNX Runtime với model Kokoro-82M) và phát qua thiết bị đầu ra đang chọn, theo đúng
đường phát đã dùng cho âm kiểm tra. Lời đáp dài được tổng hợp theo từng đoạn vừa với model
rồi nối thành một luồng phát duy nhất. Cần cài sẵn một lần (cần mạng một lần để tải), đúng
hai file từ kho ONNX chính thức của Kokoro: model đã lượng tử `model_q8f16.onnx` (~86 MB)
và đúng một giọng tiếng Anh `af_bella.bin` (~0,5 MB):

```powershell
# Từ thư mục gốc của repo, tải model ~86 MB và giọng ~0,5 MB
New-Item -ItemType Directory -Force models | Out-Null
curl.exe -L --fail -o models/model_q8f16.onnx https://huggingface.co/onnx-community/Kokoro-82M-ONNX/resolve/main/onnx/model_q8f16.onnx
curl.exe -L --fail -o models/af_bella.bin https://huggingface.co/onnx-community/Kokoro-82M-ONNX/resolve/main/voices/af_bella.bin
```

Kiểm tra toàn vẹn nếu muốn: `Get-FileHash models/model_q8f16.onnx -Algorithm SHA256` cho ra
`6e4e74139c6f1445f34428cad44206e8bdc7c4d703954d3248f5865c03379f86`; với `models/af_bella.bin`
cho ra `38e12d4b9b31a751282ab9154fb083dad3df3a749772687cde7873da107160fa`. Hai file phải nằm
tại `models/model_q8f16.onnx` và `models/af_bella.bin` (thư mục gốc của repo); thay vào đó
có thể trỏ biến môi trường `PERLINGUAL_TTS_MODEL` tới file model và `PERLINGUAL_TTS_VOICE`
tới file giọng. Không cần model TTS nào khác.

- Thiếu một trong hai file hoặc model/giọng không nạp được (file hỏng, tải chưa đầy đủ):
  màn hình hướng dẫn đặt lại hai file vào thư mục `models/` (hoặc chỉnh
  `PERLINGUAL_TTS_MODEL` / `PERLINGUAL_TTS_VOICE`) rồi giữ nút để thử lại; lời đáp của lượt
  vừa nói vẫn hiện trên màn hình. Ứng dụng không tự chuyển sang dịch vụ trực tuyến; đặt file
  xong có thể thử lại ngay, không cần cài thêm gì.
- Ghi chú khi build: ONNX Runtime được nạp động từ `onnxruntime.dll` (cùng
  `onnxruntime_providers_shared.dll`) đặt cạnh file chạy, lấy từ bản phát hành chính
  thức của Microsoft. Phải đúng bản 1.31.0: đó là bản runtime mà crate `ort` dùng trong
  mã nguồn này được dựng theo và đã được kiểm chứng cùng model ở đây.
  Tải một lần (cần mạng) rồi đặt vào thư mục `runtime/` ở thư mục gốc của repo; script
  build tự sao chép vào `target/debug/` và `target/debug/deps/` để chạy dev và
  `cargo test` trực tiếp được; khi đóng gói bản cài đặt cần mang theo hai DLL đó cùng
  ứng dụng. Không dùng bản liên kết tĩnh do crate tải sẵn vì nó cần phiên bản MSVC STL
  mới hơn bộ công cụ tại đây. Việc chuyển chữ thành phiên âm tiếng Anh chạy
  bằng Misaki với từ điển tiếng Anh nhúng trong crate (bản US đầy đủ nhất), không cần tải
  thêm model phiên âm; từ hoàn toàn không có trong từ điển sẽ bị bỏ qua thay vì suy đoán.
  Cố ý không bật eSpeak-NG của crate: bản dựng sẵn của nó lệch CRT với bản build dev của
  ứng dụng khiến chương trình dừng ở hộp thoại lỗi heap khi chạy thử.

```powershell
# Từ thư mục gốc của repo, tải ONNX Runtime 1.31.0 win-x64 (~79 MB) một lần
New-Item -ItemType Directory -Force runtime | Out-Null
curl.exe -L --fail -o .tmp/onnxruntime-win-x64-1.31.0.zip https://github.com/microsoft/onnxruntime/releases/download/v1.31.0/onnxruntime-win-x64-1.31.0.zip
Expand-Archive .tmp/onnxruntime-win-x64-1.31.0.zip -DestinationPath .tmp/ort -Force
Copy-Item .tmp/ort/onnxruntime-win-x64-1.31.0/lib/onnxruntime.dll runtime/
Copy-Item .tmp/ort/onnxruntime-win-x64-1.31.0/lib/onnxruntime_providers_shared.dll runtime/
```

## Nghe âm kiểm tra qua loa/tai nghe

Bấm **Nghe âm kiểm tra** để phát một đoạn âm ngắn qua thiết bị đầu ra mặc định của Windows.
Màn hình báo **Đang phát…** trong lúc đoạn âm phát, rồi báo đã phát xong (hoặc đã dừng khi bấm
**Dừng phát**) với tên thiết bị, tần số lấy mẫu và số kênh. Nếu thiết bị đầu ra không khả dụng
hoặc mất kết nối trong lúc phát, màn hình nêu cách xử lý:

- Không có thiết bị đầu ra hoặc thiết bị mất kết nối: kết nối lại loa/tai nghe (kể cả Bluetooth),
  mở Cài đặt Windows → Hệ thống → Âm thanh → Đầu ra để chọn thiết bị đang hoạt động rồi thử
  phát lại; ứng dụng phát lại được ngay sau khi khôi phục thiết bị.

## Một lượt thoại hoàn chỉnh trên máy

Giữ nút **Giữ để nói**, nói tiếng Anh gần mic, rồi thả nút: ứng dụng nhận diện câu vừa nói
hiện ở phần **Lời vừa nói**, sinh lời đáp tiếng Anh hiện ở phần **Lời đáp**, rồi đọc lời đáp
đó qua loa/tai nghe — toàn bộ ngay trên máy, không cần mạng và không bao giờ tự chuyển sang
dịch vụ trực tuyến, kể cả khi một bước local lỗi. Trạng thái lượt luôn hiện trên màn hình:
**Chờ → Đang nghe… → Đang xử lý… → Đang phát… → Chờ**, hoặc **Có lỗi cần xử lý** khi một
bước cần bạn xử lý. Trong lúc đang xử lý hoặc đang phát, nút giữ không bắt đầu lượt mới được.
Lượt không thu được âm thanh, hoặc mic thu được nhưng không nhận diện được lời nói, sẽ không
gọi các bước phía sau mà mời bạn nói lại; mỗi lỗi (mic bị từ chối/không khả dụng, thiếu hoặc
hỏng một model, thiết bị phát không khả dụng) đều nêu đúng bước xử lý của khâu đó, và sau khi
khắc phục xong bạn giữ nút để thử một lượt mới ngay — lời đáp cũ không bao giờ được phát lại.

## Cấu trúc thư mục

- `src/` — giao diện React/TypeScript (màn hình luyện nói)
- `src-tauri/` — khung desktop Tauri và backend Rust
- `docs/` — tài liệu sản phẩm và kế hoạch
