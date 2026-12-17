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

## Sinh câu hỏi nối tiếp trên máy (LLM)

Thả nút sau khi xem transcript: ứng dụng gửi bài luyện đang chọn, các lượt trao đổi thành
công trước đó trong buổi và câu vừa nói cho model ngôn ngữ chạy ngay trên máy (llama.cpp),
rồi hiện câu hỏi nối tiếp tiếng Anh ngắn trong phần **Câu hỏi nối tiếp**. Câu hỏi dùng một
chi tiết bạn vừa nói và tạo cơ hội luyện mục tiêu của bài; nó có thể hỏi sâu thêm hoặc gợi ý,
nhưng không bắt bạn lặp đúng một câu mẫu. Lượt trống hoặc lỗi không trở thành câu trả lời:
không sinh câu hỏi và không ghi vào buổi luyện, bạn giữ nút nói lại theo luồng thường. Câu
hỏi được giữ ngắn gọn để đọc/nghe nhanh (tối đa 80 token sinh ra). Model cần cài sẵn một lần (cần mạng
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
  màn hình. Ứng dụng không tự sinh câu hỏi thay thế từ dịch vụ trực tuyến; đặt file xong có
  thể thử lại ngay, không cần cài thêm gì.
- Ghi chú khi build: llama.cpp được liên kết động (file `llama.dll`, `ggml.dll`, …) vì bản
  ggml tĩnh của nó trùng với bản whisper.cpp dùng chung sẽ khiến trình liên kết MSVC báo
  trùng ký tự. Script build tự sao chép các DLL này vào cạnh file chạy (`target/debug/` và
  `target/debug/deps/`) để chạy dev và `cargo test` trực tiếp được; khi đóng gói bản cài đặt
  cần mang theo các DLL đó cùng ứng dụng.

## Đánh giá buổi nói từ bằng chứng trong buổi

Phần đánh giá (`src/assessment.ts`) xác định điều có thể kết luận từ mục tiêu của bài đang chọn,
các lượt người học đã nói và gợi ý đã đưa trong buổi, và không chấm phát âm.
Khi người học bấm **Kết thúc buổi** trên màn hình luyện, phần phản hồi cuối buổi hiện ngay tại
chỗ từ đúng các lượt đã ghi nhận của buổi đang mở (kèm số lượt của từng trích dẫn để đối chiếu
với transcript phía trên); nút kết thúc tạm khóa trong lúc một lượt đang chạy hoặc đang phát,
và kết thúc khi chưa có lượt nào đáng tin thì phần phản hồi nêu giới hạn của buổi thay vì nhận
xét — không tạo nhận xét khi thiếu bằng chứng. Bấm **Bắt đầu buổi mới** sẽ xóa các lượt của
buổi vừa kết thúc khỏi bộ nhớ, chọn lại bài đề xuất từ các quan sát đã lưu (xem mục dưới) và mở
lại phần chọn bài, nên khóa chọn bài giữa buổi chỉ kéo dài trong một buổi chứ không suốt lần
chạy ứng dụng. Báo cáo của
buổi vừa kết thúc vẫn nằm trên máy như mô tả ở mục dưới đây, không lẫn vào buổi mới.
Mỗi nhận xét dẫn đúng câu người học đã nói trong buổi (trích dẫn là chuỗi con nguyên vẹn của
transcript của lượt đó), giải thích vì sao nên sửa một điểm chưa có hoặc
vì sao một cách nói nghe tự nhiên hơn trong cùng tình huống, và đề xuất bước luyện tiếp theo.
Kết luận của từng phần trong mục tiêu phân biệt bốn trường hợp khác nhau: người học tự nói được
mà không cần gợi ý; dùng được với gợi ý (chữ dùng lại từ gợi ý hoặc câu mẫu ứng dụng đưa trước
lượt); đã có cơ hội trong hội thoại và đã thử nói về chủ đề nhưng phần đó chưa có; và chưa có cơ
hội (chưa thấy lượt nào được nhận diện là mời hay thử phần đó) — hai trường hợp cuối không bị gộp thành một.

Độ tin cậy của bằng chứng được xử lý rõ ràng. Nhận diện giọng nói hiện chỉ trả văn bản, không có tín hiệu độ tin cậy cho từng lượt, nên một trích dẫn khớp transcript chưa tự chứng minh máy đã
nghe đúng lời đã nói. Lượt bị loại khỏi bằng chứng khi transcript là dấu hiệu nhận diện cho đoạn
không có lời nói rõ ràng (ví dụ `[ Inaudible ]`), khi transcript trùng toàn bộ hoặc một đoạn liền
của lời ứng dụng do mic thu lại tiếng phát, khi không nhận diện được lời nói, và — với các mẫu đối
chiếu có sẵn lời đã nói — khi transcript không khớp mẫu đó. Lượt bị loại được nêu thành giới hạn
của buổi thay vì dùng để nhận xét người học; khi không còn lượt đáng tin, phần đánh giá nói rõ
chưa đủ bằng chứng để kết luận thay vì suy diễn tiến bộ hay chê phát âm. Nhận xét về một cách nói
tự nhiên hơn chỉ áp dụng trong tình huống của bài có cách nói đó, và phần giải thích cho phần
chưa đạt nói theo mẫu câu của bài đang luyện thay vì khẳng định người học chưa làm điều nào, vì
việc nhận diện theo mẫu có thể bỏ sót cách diễn đạt khác.

## Lưu buổi đã kết thúc trên máy

Khi bấm **Kết thúc buổi**, ứng dụng lưu buổi vừa kết thúc ngay trên máy này vào một cơ sở dữ liệu
SQLite trong thư mục dữ liệu cục bộ của ứng dụng (`data/learning.db` trong thư mục dữ liệu của
ứng dụng), rồi mới báo đã lưu. Mỗi buổi đã lưu gồm: bài, tình huống và mục tiêu của buổi; kết quả
đánh giá của buổi (kết luận từng phần của mục tiêu, nhận xét, bước luyện tiếp theo và giới hạn nếu
thiếu bằng chứng); transcript từng lượt của buổi như đã hiện và đã đánh giá — kể cả các lượt bị
loại khỏi bằng chứng, kèm lý do bị loại; và, khi buổi có bằng chứng đáng tin, các quan sát rút từ
những lượt đó (mỗi quan sát dẫn về đúng lượt đã nói câu trích dẫn). Buổi thiếu bằng chứng vẫn được
lưu cùng transcript và giới hạn của buổi, nhưng không tạo quan sát nào. Ứng dụng không lưu âm
thanh đã thu và không gửi dữ liệu học ra ngoài máy.

Chỉ buổi người học chủ động kết thúc mới được lưu: đóng ứng dụng giữa buổi, hay bắt đầu buổi mới
khi chưa kết thúc buổi đang luyện, thì buổi đó không được lưu như đã hoàn thành. Trong lúc đang lưu,
phần phản hồi hiện **Đang lưu buổi này trên máy** và chưa báo là đã lưu; lưu xong hiện **Đã lưu
buổi này trên máy**. Nếu lưu không được, phần phản hồi vẫn hiện để bạn đọc, nói rõ chưa lưu được
và có nút **Thử lưu lại** — thử lại dùng đúng bản ghi của buổi đó nên không tạo bản sao. Dữ liệu đã
lưu được giữ đến khi người học xóa. Trong lịch sử, mỗi buổi có nút xóa riêng: bấm **Xóa buổi
này** rồi xác nhận **Xóa hẳn buổi này** để xóa buổi đó cùng transcript, kết quả đánh giá và các
quan sát rút từ buổi đó; các buổi khác giữ nguyên như đã lưu. Muốn xóa sạch, mục **Xóa toàn bộ
dữ liệu học** ở cuối lịch sử cần bấm hai lần: lần đầu hiện cảnh báo nêu toàn bộ phạm vi xóa,
lần hai (**Nhấn lần nữa để xóa toàn bộ**) mới thực hiện. Xóa xong, danh sách được tải lại ngay,
chi tiết của buổi vừa xóa không còn hiện, và bài đề xuất cho buổi tiếp theo được tính lại từ dữ
liệu còn lại — đề xuất cũ dựa trên buổi vừa xóa được thay bằng đề xuất từ buổi còn lại, hoặc
bài khởi đầu khi không còn quan sát nào dùng được. Nếu chưa xóa được, lịch sử nói rõ chưa xóa
được và buổi vẫn còn để thử lại. Xóa toàn bộ khi chưa có buổi nào được lưu là thao tác thành
công nhưng không có gì thay đổi. Chỉ xóa được trong lúc lịch sử đang mở ở trạng thái nhàn rỗi:
lịch sử tự khóa như khi xem khi một lượt đang chạy hay đang phát, nên không xóa giữa buổi đang
luyện.

Bài đề xuất cho buổi tiếp theo dùng các quan sát đã lưu này. Khi mở ứng dụng, và khi bấm
**Bắt đầu buổi mới** sau một buổi đã lưu xong, ứng dụng đọc lại các quan sát từ những buổi đủ
bằng chứng và chọn một bài khác đưa cùng một kỹ năng mục tiêu vào luyện trong tình huống mới;
phần **Vì sao bài này** nói rõ buổi trước đã quan sát điều gì (kỹ năng nào, kết quả ra sao,
trong tình huống nào) và vì sao bài mới tạo cơ hội dùng lại kỹ năng đó. Thứ tự ưu tiên cố định:
đã thử nhưng chưa đạt trước, rồi làm được với gợi ý, rồi tự làm được không cần gợi ý; trong
cùng một mức thì quan sát gần đây hơn được chọn trước. Một quan sát là một lần xảy ra trong một
buổi, không phải điểm số, trình độ hay xu hướng lâu dài, và lý do đề xuất không gọi đó là điểm
yếu hay tiến bộ. Nếu chưa có quan sát đã lưu nào dùng được — hoặc chưa đọc được dữ liệu đã lưu
trên máy — ứng dụng hiện bài khởi đầu kèm lý do nói rõ đề xuất này không dựa trên lịch sử luyện
tập, thay vì viện dẫn một lịch sử không đọc được. Người học vẫn đổi sang bài khác trước lượt nói
đầu tiên; bài đã chọn khóa trong buổi như trước đây.

### Xem lại lịch sử các buổi đã lưu

Ngay trên màn hình luyện, nút **Mở lịch sử** hiện danh sách các buổi đã kết thúc và đã lưu trên
máy, mới nhất trước. Chạm vào một buổi để mở lại báo cáo của buổi đó như đã lưu: tình huống và
mục tiêu, kết quả từng phần của mục tiêu, các nhận xét kèm câu trích dẫn và số lượt, transcript
từng lượt của buổi, các quan sát rút từ buổi đó, giới hạn (nếu có) và bước luyện tiếp theo. Lượt
bị loại khỏi bằng chứng vẫn hiện trong transcript để đối chiếu, nhưng được đánh dấu rõ là lượt bị
loại — không dùng làm bằng chứng — kèm lý do bị loại. Mỗi buổi đã lưu gồm bài, tình huống và mục
tiêu, kết quả đánh giá, transcript từng lượt và các quan sát từ lượt đáng tin; ứng dụng không lưu
âm thanh đã thu. Chưa có buổi nào được lưu thì lịch sử hiện trạng thái “chưa có buổi nào”, khác với
trạng thái không đọc được dữ liệu đã lưu (kèm nút thử đọc lại). Lịch sử khóa trong lúc một lượt
đang chạy hoặc đang phát và khi phản hồi của buổi vừa kết thúc đang hiện; mở hay đóng lịch sử
không đổi bài đang chọn và không làm gián đoạn buổi đang luyện.

Thao tác xóa trong lịch sử gồm xóa một buổi và xóa toàn bộ dữ liệu học, như mô tả ở mục lưu buổi
ở trên. Chi tiết kỹ thuật: mỗi thao tác xóa chạy một giao dịch (transaction) duy nhất và dựa vào
ràng buộc khóa ngoại từ bảng buổi, nên transcript từng lượt và các quan sát của buổi bị xóa biến
mất trong cùng một lần ghi với chính buổi đó, không để sót quan sát nào của buổi đã xóa và không
đụng tới các buổi khác. Sau khi ghi xong, ứng dụng checkpoint ghi trước (WAL) để tệp phụ WAL —
nếu tệp dữ liệu đang ở chế độ WAL — không giữ lại các dòng vừa xóa; cơ sở dữ liệu hiện chạy chế
độ ghi nhật ký mặc định của SQLite nên thường không có tệp WAL. Xóa vẫn là xóa bản ghi khỏi ứng
dụng: các trang trống (freelist) còn lại trong tệp dữ liệu có thể giữ nội dung cũ cho đến khi
được dùng lại, nên ứng dụng không cam kết xóa an toàn tuyệt đối ở cấp tệp hay cấp pháp chứng, và
không bao gồm các bản sao ngoài ứng dụng (sao lưu hệ thống hay thư mục đã đồng bộ). Xóa dữ liệu
học không đụng tới nhật ký chẩn đoán, model, chủ đề hay tùy chọn giao diện, và không lưu âm thanh
thay cho dữ liệu đó.

## Đọc câu hỏi nối tiếp trên máy (TTS)

Thả nút sau khi câu hỏi nối tiếp hiện: ứng dụng chuyển câu hỏi nối tiếp tiếng Anh thành giọng nói ngay trên
máy (ONNX Runtime với model Kokoro-82M) và phát qua thiết bị đầu ra đang chọn, theo đúng
đường phát đã dùng cho âm kiểm tra. Câu hỏi nối tiếp dài được tổng hợp theo từng đoạn vừa với model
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
  `PERLINGUAL_TTS_MODEL` / `PERLINGUAL_TTS_VOICE`) rồi giữ nút để thử lại; câu hỏi nối tiếp của lượt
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
hiện ở phần **Lời vừa nói**, sinh câu hỏi nối tiếp tiếng Anh hiện ở phần **Câu hỏi nối tiếp**
theo bài luyện đang chọn và chi tiết bạn vừa nói, rồi đọc câu hỏi
đó qua loa/tai nghe — toàn bộ ngay trên máy, không cần mạng và không bao giờ tự chuyển sang
dịch vụ trực tuyến, kể cả khi một bước local lỗi. Trạng thái lượt luôn hiện trên màn hình:
**Chờ → Đang nghe… → Đang xử lý… → Đang phát… → Chờ**, hoặc **Có lỗi cần xử lý** khi một
bước cần bạn xử lý. Trong lúc đang xử lý hoặc đang phát, nút giữ không bắt đầu lượt mới được.
Lượt không thu được âm thanh, hoặc mic thu được nhưng không nhận diện được lời nói, sẽ không
gọi các bước phía sau mà mời bạn nói lại; mỗi lỗi (mic bị từ chối/không khả dụng, thiếu hoặc
hỏng một model, thiết bị phát không khả dụng) đều nêu đúng bước xử lý của khâu đó, và sau khi
khắc phục xong bạn giữ nút để thử một lượt mới ngay — câu hỏi cũ không bao giờ được phát lại.

## Nhật ký chẩn đoán theo lượt

Mỗi lượt giữ nút ghi đúng một dòng JSON vào nhật ký chẩn đoán, cùng một lượt xuyên suốt từ thu âm
đến phát xong (hoặc đến bước lỗi). Nhật ký chỉ chứa mã lượt, khâu và loại lỗi (nếu có), thời gian
từng bước và độ dài nội dung — không bao giờ chứa lời bạn nói hay lời đáp. Đây là công cụ để đối
chiếu khi đo và xử lý sự cố, không phải lịch sử học tập; bạn xóa file bất cứ lúc nào.

- **File nhật ký:** nếu đặt biến môi trường `PERLINGUAL_DIAGNOSTIC_LOG` (đường dẫn tuyệt đối, hoặc
  tương đối so với thư mục làm việc khi mở ứng dụng) thì ghi vào file đó; ngược lại ghi ở
  `%LOCALAPPDATA%\com.perlingual.app\logs\perlingual-diagnostic.jsonl`. Khi chạy phát triển
  (`npm run tauri dev`), cùng dòng nhật ký cũng hiện trên terminal.
- **Cách đọc một dòng:** `turn_id` là mã lượt; `attempt` là số lượt kể từ lúc mở ứng dụng;
  `outcome` là `finished` (đã đọc xong), `stopped` (bạn bấm dừng phát) hoặc `failed`;
  khi `failed`, `failed_stage` + `error_kind` nêu khâu và loại lỗi, còn các khâu đã chạy xong vẫn
  giữ thời gian trong `timings_ms`. `lengths` chỉ gồm độ dài: `audio_ms` (đoạn thu),
  `transcript_chars`, `reply_chars`, `reply_audio_ms`.
- **Ý nghĩa các mốc (`timings_ms`, đơn vị mili giây):** `capture_ms` là thời gian giữ nút
  (từ lúc ấn đến lúc thả); `stt_ms`/`llm_ms`/`tts_ms` là thời gian bước nhận diện/sinh lời đáp/
  tổng hợp giọng chạy (riêng `tts_ms` gồm cả lúc mở thiết bị phát ở cuối bước); `playback_ms` là
  từ lúc lời đáp bắt đầu phát đến khi phát xong, dừng hoặc lỗi; `release_to_first_audio_ms` đo từ
  lúc thả nút đến lúc lời đáp bắt đầu phát; `release_to_finished_ms` đo từ lúc thả nút đến lúc
  phát xong.
- **Lượt đầu tiên sau khi mở ứng dụng** (`attempt` = 1) gồm thời gian nạp model lần đầu nằm trong
  chính bước nạp nó, nên thường lâu hơn các lượt sau đã có sẵn model trong bộ nhớ — không so trực
  tiếp lượt đầu với lượt sau.

### Mốc đối chiếu đã ghi

Số liệu dưới đây chỉ là mốc đối chiếu để các lần đo sau so sánh trong cùng điều kiện, không phải
ngưỡng đạt/không đạt theo tốc độ. Điều kiện đo: Windows 10.0.26300, CPU Intel Core i5-11320H,
RAM 16 GB, bản dựng debug, model local ggml-small.en.bin (nhận diện), qwen2.5-1.5b-instruct-q4_k_m.gguf
(sinh lời đáp), model_q8f16.onnx + giọng af_bella.bin (đọc lời đáp); câu nói mẫu phát qua loa vào mic
trong lúc giữ nút, đoạn thu dài 18.660 ms, transcript 13 ký tự, lời đáp 25 ký tự (âm đọc 2.275 ms).
Một lượt thành công trọn vẹn (lượt đầu sau khi mở ứng dụng) ghi:

```json
{"attempt":1,"turn_id":1,"outcome":"finished","failed_stage":null,"error_kind":null,"timings_ms":{"capture_ms":19366,"stt_ms":16235,"llm_ms":5926,"tts_ms":8985,"release_to_first_audio_ms":31212,"playback_ms":2265,"release_to_finished_ms":33476},"lengths":{"audio_ms":18660,"transcript_chars":13,"reply_chars":25,"reply_audio_ms":2275}}
```

Một lượt lỗi do thiếu model nhận diện ghi khâu và loại lỗi cùng thời gian khâu đã xong:
`failed_stage` = `stt`, `error_kind` = `model_missing`, `capture_ms` = 19395 (đã thu xong),
`stt_ms` = 11 (dừng ngay khi phát hiện thiếu model), độ dài đoạn thu 18.660 ms. Bản debug chạy
chậm hơn bản phát hành, nên chỉ đối chiếu trong cùng loại bản dựng và cùng điều kiện máy.

## Cấu trúc thư mục

- `src/` — giao diện React/TypeScript (màn hình luyện nói)
- `src-tauri/` — khung desktop Tauri và backend Rust
- `docs/` — tài liệu sản phẩm và kế hoạch
