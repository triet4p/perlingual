# Lộ trình Perlingual

Perlingual là ứng dụng desktop giúp người tự học luyện nói tiếng Anh theo mục tiêu: hội thoại tạo cơ hội luyện, phản hồi chỉ ra bằng chứng cụ thể, và kết quả buổi trước giúp chọn cách luyện ở buổi sau. Vòng luyện cốt lõi chạy trên máy người dùng. Xem [tầm nhìn sản phẩm](IDEA.md).

**Mục tiêu kế tiếp: v0.1.0 — Vòng luyện đầu tiên.** Chưa bắt đầu. Các mốc dưới đây mô tả kết quả cần đạt, không phải tính năng đã triển khai hay phiên bản đã phát hành.

**Chính sách SemVer:** `0.y.z` là giai đoạn trước ổn định; mốc tính năng tăng số minor, bản sửa lỗi tăng số patch trong cùng dòng `0.y`. Các bản `0.x` không cam kết tương thích. `v1.0.0` tuyên bố bản ổn định trong phạm vi Windows và tiếng Anh, với hợp đồng tương thích công khai được tài liệu hóa: dữ liệu người dùng được hỗ trợ và những giao diện công khai mà người dùng hay tích hợp có thể dựa vào. Sau `v1.0.0`, patch sửa lỗi tương thích ngược, minor bổ sung tính năng tương thích ngược, còn major dành cho thay đổi phá vỡ hợp đồng công khai.

## Các mốc phát hành

### v0.1.0 — Vòng luyện đầu tiên

**Giá trị:** Người học nói được với ứng dụng khi không có mạng và thấy buổi sau tiếp nối điều đã luyện ở buổi trước.

- Trên Windows, với model tiếng Anh cần thiết đã cài sẵn, người học dùng giao diện tối thiểu để bấm giữ nói qua micro (push-to-talk, PTT), thấy trạng thái nghe/xử lý/phát và nghe lại lời đáp qua chuỗi STT → LLM → TTS → phát âm thanh chạy local. Không tự chuyển sang cloud nếu model local gặp lỗi.
- Chỉ có một chế độ, **Guided Learning**: ứng dụng đề xuất một mục tiêu có thể quan sát kèm lý do ngắn; người học có thể đổi bài. Ứng dụng hỏi tiếp theo ngữ cảnh và góp ý về ngữ pháp, cách diễn đạt dựa trên ví dụ đáng tin từ buổi nói. Chủ đề kỹ thuật hoặc phỏng vấn thử có thể dùng trong chế độ này; chưa phải chế độ riêng.
- SQLite lưu hồ sơ và lịch sử kèm báo cáo để mở lại sau khi thoát ứng dụng. Chạy hai buổi hoàn toàn offline, khởi động lại ứng dụng giữa hai buổi: bài luyện được đề xuất ở buổi sau dùng một tình huống khác, và cả bài lẫn lý do đề xuất đều dựa trên một quan sát hợp lệ từ buổi đầu. Báo cáo phân biệt người học tự vận dụng với vận dụng sau gợi ý, và ghi rõ khi chưa có cơ hội thay vì xem đó là chưa đạt.

### v0.2.0 — Desktop tự phục vụ

**Giá trị:** Người mới có thể tự cài, tự bắt đầu luyện và quản lý việc học mà không cần người phát triển hỗ trợ.

- Cài và mở được ứng dụng Windows độc lập. Người mới có thể thiết lập, quản lý model, xem model nào sẵn sàng và xử lý lỗi cấu hình theo hướng dẫn trong ứng dụng; sau khi có model, vòng luyện vẫn dùng được offline. Người dùng không cần trình chạy kỹ thuật, môi trường phát triển hay lệnh dòng lệnh để dùng bản phát hành.
- Người học tự bắt đầu hoặc đổi buổi, mở lại phiên đã lưu và báo cáo, sửa hồ sơ, xem từ vựng và tiến độ, cũng như kiểm soát việc lưu và xóa dữ liệu của mình. Màn hình tiến độ phân biệt thiếu bằng chứng với không tiến bộ; dữ liệu đã xóa không còn được dùng làm bằng chứng cho nhận định mới.

### v0.3.0 — Chế độ luyện và ôn tập

**Giá trị:** Người học chọn cách luyện phù hợp với tình huống thực tế và có dịp dùng lại điều đã học.

- Ngoài Guided Learning, người học có thể chọn **Free Talk**, **Role-play**, **Technical Discussion**, **Mock Interview**, **Presentation** và **Review**. Các chế độ có hành vi riêng: nói tự do không ép giáo án, nhập vai theo tình huống, đào sâu chủ đề kỹ thuật, phỏng vấn có câu hỏi nối tiếp, thuyết trình có phần hỏi đáp, hoặc ôn lại trong ngữ cảnh mới.
- Review lên lịch ôn cách quãng theo lịch sử và tạo cơ hội dùng lại từ/cụm từ trước khi gợi ý. Kết quả cho biết người học tự dùng được, cần gợi ý hay chưa có cơ hội dùng.

### v0.4.0 — Nội dung và công cụ

**Giá trị:** Người học có thể luyện nói dựa trên tài liệu hoặc tin tức thật, thay vì chỉ dựa vào chủ đề do ứng dụng đưa ra.

- Tra được từ/cụm từ theo ngữ cảnh bằng từ điển và dùng được tài liệu, bài nghiên cứu người học chọn. **Academic Discussion** hỗ trợ tóm tắt và phản biện, phân biệt nội dung có nguồn với suy luận của AI và ý kiến của người học.
- Khi người học bật truy cập online, **News Discussion** dùng tin từ web có nguồn để luyện trình bày và bảo vệ quan điểm. Người học có thể nhận bài luyện ngắn theo mục tiêu, lỗi đã ghi nhận hoặc từ/cụm từ đã học. Công cụ tùy chỉnh và tích hợp MCP chỉ hoạt động trong phạm vi đã cho phép.
- Định tuyến model theo tác vụ chỉ được bổ sung nếu có bằng chứng hữu ích cho trải nghiệm học; đây không phải điều kiện phát hành. Nếu có, việc chọn model tuân theo cấu hình được phép và không tự chuyển sang cloud khi local lỗi.
- Người học biết công cụ hoặc nhà cung cấp online nào được dùng và loại dữ liệu nào sẽ gửi ra ngoài. Khi tắt các phần mở rộng hoặc mất mạng, vòng luyện cốt lõi vẫn hoạt động với model local đã cài.

### v0.5.0 — Hội thoại tự nhiên và phát âm

**Giá trị:** Người học có thể trao đổi bằng giọng nói liền mạch hơn và luyện phát âm dựa trên điều thực sự nghe được.

- Hội thoại xử lý và phát lời đáp theo luồng. VAD phát hiện đoạn có tiếng nói; cơ chế xác định lượt nói xét cả khoảng dừng để suy nghĩ trước khi kết luận người học đã nói xong. Khi người học ngắt lời (barge-in), ứng dụng dừng và không phát tiếp lời đáp cũ. PTT vẫn là lựa chọn chủ động, không chỉ là cách xử lý sự cố.
- Người học điều chỉnh được tốc độ đọc và chọn giọng đọc trong phạm vi model hỗ trợ.
- Có số đo mốc đối chiếu với PTT và kết quả đo luồng mới trên phần cứng mục tiêu, ghi rõ cấu hình và điều kiện đo. Thời gian tới âm thanh đầu tiên được tính từ khi xác nhận kết thúc lượt nói đến khi bắt đầu phát lời đáp; tách chỉ số này khỏi thời gian hoàn thành toàn bộ lượt.
- **Pronunciation Drill** dùng bằng chứng âm thanh để chỉ ra âm, trọng âm hoặc từ ảnh hưởng đến khả năng nghe hiểu và cho người học thử lại. Không trừ điểm chỉ vì khác giọng mẫu.

### v1.0.0 — Perlingual hoàn chỉnh cho Windows/tiếng Anh

**Giá trị:** Người tự học có một ứng dụng Windows hoàn chỉnh để luyện nói tiếng Anh lâu dài, có thể cập nhật mà vẫn dùng được dữ liệu thuộc phạm vi hỗ trợ.

- Các chế độ, quản lý việc học, hội thoại giọng nói, luyện phát âm và công cụ nội dung của các mốc trước hoạt động trong cùng ứng dụng. Lộ trình học thích ứng chọn mục tiêu và cơ hội ôn tiếp theo dựa trên hồ sơ và bằng chứng xem lại được; báo cáo phân biệt mức độ vận dụng và không suy ra tiến bộ khi thiếu dữ liệu.
- Có bộ cài và đường cập nhật được kiểm chứng cho phạm vi Windows hỗ trợ. Dữ liệu trong phạm vi tương thích vẫn dùng được sau cập nhật, có chuyển đổi khi cần. Tài liệu công khai nêu cách cài, dùng, cập nhật, quản lý dữ liệu và ranh giới tương thích của bản ổn định.
- Vòng luyện local-first, quyền kiểm soát dữ liệu và ranh giới giữa offline với tính năng online tự chọn vẫn được giữ xuyên suốt. Hệ điều hành khác và ngôn ngữ ngoài tiếng Anh là hướng dài hạn, ngoài phạm vi `v1.0.0` và chưa gắn với phiên bản nào.

## Thứ tự các sprint dự kiến

Sprint 01 là bước kế tiếp và đã có tài liệu chi tiết; các sprint còn lại để đến khi chuẩn bị từng sprint.

### v0.1.0

- **[Sprint 01 — Lượt thoại local](sprint-plans/sprint-1.md):** Giao diện tối thiểu có PTT và trạng thái, cho phép nói và nghe lời đáp offline với model đã cài.
- **Sprint 02 — Vòng Guided Learning:** Người học thấy mục tiêu và lý do đề xuất, có thể đổi bài, rồi luyện qua câu hỏi nối tiếp và nhận phản hồi có bằng chứng.
- **Sprint 03 — Bộ nhớ qua hai buổi:** Sau khi khởi động lại ứng dụng trong bài kiểm chứng offline, hồ sơ và báo cáo SQLite cung cấp quan sát để chọn bài ở tình huống mới và giải thích đề xuất.

### v0.2.0

- **Sprint 04 — Ứng dụng Windows độc lập:** Người học cài, mở và vào màn hình luyện mà không cần trình chạy kỹ thuật.
- **Sprint 05 — Thiết lập và model tự phục vụ:** Người mới tự chuẩn bị model và biết khi nào máy sẵn sàng luyện offline.
- **Sprint 06 — Không gian học cá nhân:** Người học quản lý buổi luyện, hồ sơ, lịch sử, từ vựng, tiến độ và dữ liệu đã lưu.

### v0.3.0

- **Sprint 07 — Hội thoại theo cách người học chọn:** Free Talk và Role-play cho phép nói tự do hoặc luyện một tình huống nhập vai.
- **Sprint 08 — Luyện giao tiếp chuyên sâu:** Technical Discussion, Mock Interview và Presentation cho phép tập trao đổi chuyên môn, trả lời phỏng vấn và hỏi đáp sau bài nói.
- **Sprint 09 — Ôn và dùng lại:** Review lên lịch ôn cách quãng và tạo cơ hội dùng lại từ/cụm từ trong tình huống mới.

### v0.4.0

- **Sprint 10 — Từ điển và tài liệu:** Người học tra cứu theo ngữ cảnh và dùng tài liệu, bài nghiên cứu trong Academic Discussion.
- **Sprint 11 — Web và thời sự:** News Discussion dùng nguồn tin web khi truy cập online được bật rõ ràng.
- **Sprint 12 — Công cụ hỗ trợ mục tiêu học:** Công cụ tùy chỉnh/MCP trong phạm vi cho phép và bài luyện ngắn theo mục tiêu, lỗi hoặc từ đã học; chỉ thêm định tuyến model nếu có bằng chứng hữu ích.

### v0.5.0

- **Sprint 13 — Phản hồi giọng nói theo luồng:** Người học nghe lời đáp khi phản hồi còn đang tạo, chỉnh tốc độ và giọng đọc trong phạm vi model hỗ trợ; độ trễ được đo đối chiếu trên phần cứng mục tiêu.
- **Sprint 14 — Lượt nói tự nhiên:** VAD phát hiện tiếng nói, cơ chế đổi lượt xét khoảng dừng để suy nghĩ, và ngắt lời không phát tiếp phản hồi cũ; vẫn có PTT.
- **Sprint 15 — Luyện phát âm:** Pronunciation Drill cho người học nghe lại bằng chứng và thử cách nói dễ hiểu hơn.

### v1.0.0

- **Sprint 16 — Lộ trình học thích ứng:** Hồ sơ và bằng chứng từ các chế độ luyện dẫn đến mục tiêu, bài và lượt ôn tiếp theo.
- **Sprint 17 — Trải nghiệm Windows tích hợp:** Người học chuyển giữa các khả năng trong cùng ứng dụng mà vẫn biết phần nào chạy local và phần nào cần mạng.
- **Sprint 18 — Phát hành ổn định:** Bộ cài, đường cập nhật, tương thích dữ liệu và tài liệu sẵn sàng cho phạm vi công bố của `v1.0.0`.

## Điểm cần kiểm chứng và chuyển đổi

- Kiểm chứng sai lệch giữa lời nói và transcript trước khi đưa nhận xét vào hồ sơ. Mẫu đánh giá cần tách chất lượng phản hồi khỏi khả năng người học vận dụng ở buổi sau; khi không có cơ hội tương đương, không kết luận là tiến bộ hay thụt lùi.
- Lựa chọn model, thuật toán ôn tập, VAD, cách đánh giá phát âm và ngưỡng hiệu năng là hướng nghiên cứu, không phải cam kết. Đo mốc đối chiếu trên phần cứng mục tiêu, ghi điều kiện đo và kiểm chứng với mẫu giọng người học trước khi đề xuất ngưỡng.
- Khi chuyển sang desktop độc lập, nếu có trình chạy kỹ thuật dùng trong phát triển, chỉ cân nhắc bỏ nó sau khi đường thay thế đáp ứng cả nhu cầu người dùng và nhu cầu phát triển còn lại. Khi bổ sung streaming và VAD, không loại bỏ PTT. Trước khi công bố ổn định, kiểm chứng định dạng dữ liệu nào được hỗ trợ và dữ liệu nào cần chuyển đổi qua đường cập nhật.
