# Kế hoạch Sprint 01 — Lượt thoại local

## Mục tiêu sprint

Trên Windows với các model tiếng Anh cần thiết đã cài sẵn, người học có thể giữ nút để nói, thả nút để nghe lời đáp tạo trên máy, đồng thời thấy trạng thái lượt và lời mình vừa được nhận diện, ngay cả khi ngắt mạng.

Nguồn: [lộ trình v0.1.0 và thứ tự sprint](../PLAN.md) · [kỳ vọng về giọng nói, quyền riêng tư, stack ứng viên và cách đo](../IDEA.md).

## Phạm vi và nghiệm thu

**Yêu cầu đã thống nhất**

- Ngắt mạng trước khi mở ứng dụng trên Windows và giữ ngắt mạng suốt bài kiểm chứng. Với các model tiếng Anh đã cài sẵn, giữ PTT để thu qua mic, thả để kết thúc lượt và nghe lời đáp qua chuỗi STT → LLM → TTS → loa/tai nghe, toàn bộ chạy trên máy. Không tự chuyển sang cloud, kể cả khi khâu local lỗi.
- Giao diện tối thiểu hiển thị đúng trạng thái **chờ → đang nghe → đang xử lý → đang phát → chờ**, có trạng thái **lỗi** khi cần, và hiển thị transcript nhận diện được sau khi thả nút. Không gửi lượt không có dữ liệu thu tới STT; nếu STT không nhận diện được lời nói hoặc trả về transcript trống, không gọi LLM/TTS và mời người học nói lại.
- Khi mic không dùng được hoặc model thiếu/không nạp được, giao diện chỉ rõ vấn đề và bước xử lý tương ứng. Sau khi khôi phục điều kiện, người học có thể thực hiện lượt mới; không phát lại lời đáp cũ hoặc mắc kẹt ở trạng thái nghe/xử lý/phát.
- Có thể quan sát thời gian từng khâu để chẩn đoán. Log kỹ thuật không chứa audio, transcript hay nội dung lời đáp; không lưu hồ sơ, lịch sử hoặc báo cáo luyện tập.

**Đo và nghiên cứu đề xuất — không phải ngưỡng nghiệm thu.** Ghi mốc đối chiếu trên Windows mục tiêu khi ngắt mạng; nêu phần cứng, phiên bản Windows, cấu hình runtime/model, lượt đầu khi nạp model so với lượt đã nạp, và độ dài câu nói/câu đáp. Tách thời gian thu, STT, LLM, TTS và phát; đo *Time to First Audio* từ lúc thả PTT đến lúc bắt đầu phát lời đáp, và độ trễ đầu cuối từ lúc thả đến lúc phát xong. Khi so sánh ứng viên, dùng mẫu nói tiếng Anh đại diện (gồm giọng người học, từ chuyên môn), đối chiếu lỗi từ của STT với transcript tham chiếu, độ phù hợp của lời đáp, độ rõ của giọng, thời gian xử lý theo thời lượng audio của STT/TTS và RAM/VRAM nếu có; ghi phân bố độ trễ và kiểm tra khả năng chạy/phân phối trên Windows. Stack, runtime, model và schema trao đổi/chẩn đoán chỉ là ứng viên có thể thay; khi cần chốt lựa chọn, dựa trên kết quả đo và khả năng tương thích, không gắn cứng tên model vào luồng lượt thoại hay đặt ngưỡng số trong sprint này.

**Không làm trong sprint này:** logic mục tiêu/chọn bài/phản hồi học tập của Guided Learning (Sprint 02); SQLite, hồ sơ, lịch sử và tiếp nối qua khởi động lại (Sprint 03); bộ cài desktop độc lập (Sprint 04), thiết lập tự phục vụ và tải/quản lý model (Sprint 05); streaming, VAD, ngắt lời khi đang phát và chấm phát âm (v0.5.0).

## Công việc nguyên tử

**Trạng thái:** `[ ]` chờ thực hiện / `[~]` đang thực hiện / `[x]` hoàn tất.

**Quy trình:** Light cho S01-T01–T06 và S01-T08: xác minh theo tiêu chí của từng việc; không mặc định review độc lập hay checkpoint, chỉ commit nếu được ủy quyền riêng. Full cho S01-T07 vì đây là điểm tích hợp hành vi người dùng, trạng thái lỗi và cam kết offline; review bằng chứng độc lập, sau PASS mới thực hiện checkpoint riêng trên đúng snapshot đã duyệt tại ranh giới kết thúc S01-T07, theo ủy quyền của Main. Không đặt thêm deep review. Main chỉ đánh dấu hoàn tất khi có bằng chứng nghiệm thu, cập nhật tài liệu liên quan và đủ các cổng đã giao.

**Tiếp tục review:** Khi có review được giao, mặc định tối đa hai vòng đánh giá. Main chỉ được duyệt vòng ba nếu có bằng chứng tiến triển và phần còn lại có cách sửa, cách kiểm tra cụ thể trong phạm vi đã giao. Nếu không đủ điều kiện sau vòng hai, hoặc vòng ba vẫn chưa PASS, giữ `[~]` với `blocked: owner_decision_required` và chuyển chủ dự án quyết định. Nếu sau này có ngưỡng định lượng được duyệt mà bằng chứng cho thấy cần xem lại, báo Main sớm; chỉ đổi tiêu chí khi chủ dự án chấp thuận và ghi rõ yêu cầu cũ, yêu cầu mới và lý do.

Ranh giới bên dưới chỉ nhóm tệp theo trách nhiệm, không ấn định đường dẫn khi repo chưa có mã. Stack UI đã chốt Tauri + React/TypeScript + Rust; runtime/model STT/LLM/TTS vẫn là ứng viên thay thế được. Quy ước áp dụng: `~/.agents/rules/coding-conventions.md`.

- [x] **S01-T01 — Tạo nền ứng dụng Windows đủ để mở màn hình luyện.** (Evidence: `artifacts/sprint-1/s01-t01-practice-screen.png`, exe debug chạy độc lập khi dev server tắt.)
  - **Ranh giới:** Cấu hình dự án, điểm khởi chạy, khung màn hình luyện và hướng dẫn chạy phục vụ phát triển; chưa có thiết bị âm thanh hay suy luận.
  - **Nghiệm thu:** Từ hướng dẫn trong repo, mở được màn hình luyện trên Windows; ứng dụng mở được khi ngắt mạng mà không cần khởi động dịch vụ online.
- [x] **S01-T02 — Thu âm qua mic theo thao tác giữ/thả PTT** (sau T01). (Evidence: `cargo test` 9 pass + live mic hold delivers turn; live denied/disconnected cases chưa tái hiện do session khóa — chuyển sang kiểm chứng ở T07.)
  - **Ranh giới:** Điều khiển PTT và đường thu mic; không điều phối suy luận hay phát lại.
  - **Nghiệm thu:** Giữ nút bắt đầu thu, thả nút kết thúc thu và giao audio của lần giữ đó; không có dữ liệu thu thì không giao lượt. Mic bị từ chối quyền, không có hoặc mất kết nối trong lúc thu thì dừng thu và chỉ rõ cách cấp quyền, kết nối/chọn lại thiết bị khả dụng rồi thử lại.
- [x] **S01-T03 — Phát audio trên thiết bị đầu ra Windows** (sau T01). (Evidence: live test tone 880 Hz/2 s consumed toàn bộ samples, UI cycle idle → playing → finished; rút/thiếu output device live chưa tái hiện — chuyển sang kiểm chứng ở T07.)
  - **Ranh giới:** Đường phát, tín hiệu bắt đầu/kết thúc thực tế và lỗi đầu ra; chưa tổng hợp giọng.
  - **Nghiệm thu:** Mẫu audio kiểm tra nghe được qua loa/tai nghe; ứng dụng phân biệt đang phát và phát xong. Đầu ra không khả dụng hoặc ngắt kết nối trả lỗi có chỉ dẫn kiểm tra thiết bị; phát lại được sau khi khôi phục đầu ra.
- [x] **S01-T04 — Nhận diện tiếng Anh local và hiển thị transcript** (sau T02). (Evidence: whisper.cpp small.en, mock WER 0.0 câu thường / 0.105 câu kỹ thuật do chuẩn hóa số, silence→empty, missing/corrupt model có chỉ dẫn; live human-voice chưa demo được — môi trường không nói được.)
  - **Ranh giới:** Đầu nối STT, cấu hình model STT đã cài và vùng hiển thị transcript/kết quả nhận diện; không gọi LLM.
  - **Nghiệm thu:** Khi ngắt mạng, một đoạn nói tiếng Anh thu được cho transcript nhìn thấy trên màn hình sau khi thả PTT. Kết quả trống/không nhận diện được được phân biệt với lỗi thiếu hoặc không nạp được model; ứng dụng tương ứng mời nói lại hoặc hướng dẫn kiểm tra model local rồi thử lại.
- [x] **S01-T05 — Sinh lời đáp bằng LLM local** (sau T04). (Evidence: llama.cpp Qwen1.5B Q4, mock general first-token ~1.5–2 s/decode ~2.6–3.4 s, mock technical first-token ~2.7 s/decode ~7.2 s debug build, UI chain hiện lời đáp 1 lượt; missing/corrupt chỉ unit-tested do acoustic loop flaky.)
  - **Ranh giới:** Đầu nối LLM và cấu hình model LLM đã cài; một transcript hợp lệ vào, lời đáp văn bản ra; không tạo mục tiêu học hay lưu hội thoại.
  - **Nghiệm thu:** Khi ngắt mạng, một transcript tiếng Anh hợp lệ cho lời đáp tiếng Anh có nội dung liên quan đến lượt nói. Thiếu hoặc không nạp được model trả lỗi có bước xử lý local, không tạo lời đáp thay thế từ cloud.
- [x] **S01-T06 — Đọc lời đáp bằng TTS local qua đường phát đã có** (sau T03 và T05). (Evidence: Kokoro q8f16 + af_bella, 48 unit tests, mock short/technical/long đạt, live playback first-audio 4330 ms debug build; UI screenshot thiếu — chuyển sang T07.)
  - **Ranh giới:** Đầu nối TTS, cấu hình model TTS đã cài và bàn giao audio tổng hợp cho đường phát T03; không tạo đường phát thứ hai.
  - **Nghiệm thu:** Khi ngắt mạng, lời đáp văn bản tiếng Anh từ T05 được chuyển thành giọng nghe được qua thiết bị đầu ra. Thiếu hoặc không nạp được model TTS cho lỗi với chỉ dẫn kiểm tra model local rồi thử lại, không gọi dịch vụ online.
- [x] **S01-T07 — Điều phối một lượt PTT hoàn chỉnh offline** (sau T02–T06). (Evidence: RV1 PASS vòng 2 — full turn live, ma trận lỗi STT/LLM/TTS PASS, offline 0 TCP; App.tsx f2d59084; mic-denied/output-removal live là substitution có tài liệu.)
  - **Ranh giới:** Điều phối một lượt, nối các khâu sẵn có và hiển thị trạng thái/lỗi của lượt; không thay runtime hay thêm chế độ học.
  - **Nghiệm thu:** Bài kiểm chứng lượt thoại trên Windows đáp ứng các yêu cầu đã thống nhất về chuỗi xử lý, transcript, trạng thái và vận hành offline. Không khởi động lượt thứ hai khi đang xử lý/phát; lượt không có audio hoặc transcript dùng được không gọi các khâu phía sau tương ứng. Thử từ chối quyền mic hoặc rút thiết bị và lần lượt làm thiếu model STT/LLM/TTS: thấy chỉ dẫn đúng khâu, không phát lời đáp cũ, không có nhánh cloud, và lượt mới chạy được sau khi xử lý lỗi.
- [x] **S01-T08 — Ghi log có cấu trúc và mốc thời gian chẩn đoán** (sau T07). (Evidence: JSONL mỗi lượt có đủ timing success/failure, schema verified không lộ nội dung, baseline debug build ghi trong README.)
  - **Ranh giới:** Quan sát vòng thoại và hướng dẫn đọc mốc đo; không lưu dữ liệu học hay đặt cổng tốc độ.
  - **Nghiệm thu:** Với một lượt thành công offline, xác định được cùng một lượt trong log và đọc được thời gian thu, STT, LLM, TTS, phát, từ lúc thả đến audio đầu tiên và đến lúc phát xong. Với lượt lỗi, xác định được khâu và loại lỗi, cùng thời gian các khâu đã chạy; không có nội dung lời nói/lời đáp trong log. Ghi mốc đối chiếu kèm điều kiện đo nêu trên, không đánh PASS/FAIL theo tốc độ.

## Bàn giao và chuyển tiếp

- **Sprint 02:** Dùng lượt thoại offline và ranh giới transcript → lời đáp để thay hành vi trả lời chung bằng điều phối Guided Learning: mục tiêu, lý do, đổi bài, câu hỏi nối tiếp và phản hồi có bằng chứng. Giữ đường thoại và các kiểm tra offline/khôi phục lỗi; không xây luồng âm thanh song song.
- **Sprint 03:** Bổ sung SQLite cho hồ sơ, lịch sử và báo cáo; dùng quan sát hợp lệ từ buổi trước để kiểm chứng tiếp nối qua khởi động lại. Không dùng log chẩn đoán Sprint 01 làm kho dữ liệu học.
- **Đường chạy và kiểm tra:** T07 là đường luyện tích hợp duy nhất của sprint; nếu có đường chạy trình diễn tạm cho từng khâu thì bỏ khi luồng tích hợp thay thế được nó, giữ kiểm tra thành phần hữu ích. Chỉ cân nhắc bỏ trình chạy kỹ thuật khi đường desktop độc lập ở Sprint 04 đáp ứng cả nhu cầu người dùng lẫn nhu cầu phát triển còn lại; các nâng cấp streaming/VAD không loại bỏ PTT.

## Quyết định / Trở ngại

- Quyết định phạm vi: chỉ dùng model tiếng Anh cài sẵn để chạy offline, không tự dự phòng bằng cloud; stack UI đã chốt Tauri + React/TypeScript + Rust, còn lựa chọn runtime/model và ngưỡng hiệu năng chưa được chốt.
- Quyết định engine/model (2026-12-16, chủ dự án chốt theo C01): whisper.cpp + Whisper small.en (T04), llama.cpp + Qwen2.5-1.5B-Instruct Q4_K_M (T05), ONNX Runtime + Kokoro-82M `model_q8f16.onnx` (T06); chỉ tải đúng file đã chọn, fallback là ORT cho STT+TTS nếu đóng gói gặp khó.
- Chưa ghi nhận trở ngại.
