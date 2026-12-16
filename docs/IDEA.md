# Perlingual — Trợ lý luyện nói biết bạn cần luyện gì tiếp theo

> Mỗi buổi nói có một mục tiêu. Mỗi buổi sau tiếp nối những gì bạn đã luyện.

Tài liệu này mô tả ý tưởng sản phẩm, kỳ vọng đối với từng phần và cách kiểm chứng chúng. Lộ trình, stack và model là đề xuất; các tình huống, chỉ số minh họa và mục tiêu trong ví dụ không phải kết quả thử nghiệm hay cam kết đã triển khai.

## 1. Định hướng sản phẩm

**Perlingual** là ứng dụng desktop giúp người tự học luyện nói tiếng Anh hằng ngày mà không cần hẹn bạn luyện nói hay trả phí thuê bao bắt buộc cho vòng luyện cốt lõi. Ứng dụng ưu tiên model mở chạy trên máy người dùng, bắt đầu với Windows và tiếng Anh; về lâu dài có thể mở rộng sang nền tảng và ngôn ngữ khác.

Một trợ lý thoại đa dụng có thể duy trì cuộc trò chuyện, nhưng người học vẫn phải tự chọn nội dung, tự nhớ mình từng mắc lỗi gì và tự quyết định nên luyện gì tiếp. Perlingual đảm nhận phần đó: biến mục tiêu thực tế và những gì người học đã thể hiện thành một buổi luyện phù hợp, rồi dùng kết quả của buổi đó để chuẩn bị cho lần sau.

- **Cá nhân hóa:** biết người học muốn làm được gì, thích nói về gì và đang vướng ở đâu, dựa trên bằng chứng có thể xem lại.
- **Hội thoại có chủ đích:** tạo cơ hội sử dụng kỹ năng mục tiêu trong một cuộc trò chuyện, không biến nó thành chuỗi câu hỏi kiểm tra máy móc.
- **Phản hồi liên tục:** chỉ ra điều người học đã làm được, việc đáng sửa nhất và bước tiếp theo, thay vì chỉ đưa một điểm tổng.
- **Local-first:** dữ liệu và vòng luyện cốt lõi ở trên máy; khả năng chọn model, runtime và công cụ là nền tảng kỹ thuật phục vụ trải nghiệm học.

Đối tượng rộng là người tự học tiếng Anh có nhu cầu luyện nói. Nhóm khởi đầu đề xuất là người cần tiếng Anh cho công việc, đặc biệt là phỏng vấn và trình bày dự án kỹ thuật. Hai bối cảnh này cho phép kiểm tra người học có vận dụng được kỹ năng thật hay không, nhưng không định nghĩa toàn bộ sản phẩm. Perlingual không phải ứng dụng gamified, công cụ chấm thi chuẩn hóa hay trợ lý thoại đa dụng.

## 2. Vòng học cốt lõi

```mermaid
flowchart LR
    A[Chọn mục tiêu] --> B[Luyện qua hội thoại]
    B --> C[Phản hồi có ví dụ]
    C --> D[Cập nhật hồ sơ người học]
    D --> A
```

| Bước | Kỳ vọng đối với người học |
| --- | --- |
| Trước buổi | Khi chưa có lịch sử, dùng mục tiêu tự khai, chủ đề quan tâm và thời lượng mong muốn; không giả định đã biết trình độ. Khi có lịch sử, đề xuất một mục tiêu chính và giải thích ngắn gọn vì sao chọn. Người học có thể đổi chủ đề hoặc mục tiêu. |
| Trong buổi | AI đặt câu hỏi theo nội dung người học vừa nói, đồng thời tạo cơ hội để họ luyện kỹ năng mục tiêu. Điều chỉnh độ khó bằng câu hỏi, ngữ cảnh hoặc mức gợi ý; không liên tục kéo cuộc nói chuyện về một kịch bản định sẵn. |
| Cuối buổi | Nêu điều đã làm được, vài điểm ưu tiên sửa và một việc nên luyện tiếp. Dẫn câu hoặc tình huống cụ thể, phân biệt chưa có cơ hội luyện với đã luyện nhưng chưa đạt. |
| Giữa hai buổi | Giữ tín hiệu hữu ích cho lần sau: mục tiêu đã thử, lỗi có bằng chứng, từ đã dùng và mức độ cần gợi ý. Cho người học sửa nhận định sai; lần sau không tiếp tục cá nhân hóa dựa trên nhận định đã bị bác bỏ. |
| Buổi tiếp theo | Ôn lại kỹ năng trong tình huống khác nếu phù hợp. Kiểm tra khả năng tự vận dụng thay vì chỉ yêu cầu lặp lại câu mẫu. |

### Ví dụ: Giải thích một dự án machine learning

Người học chuẩn bị phỏng vấn AI Engineer. Các buổi trước cho thấy họ hay nói *good* hoặc *very important* mà không nêu kết quả cụ thể, đôi lúc dùng sai thì khi kể việc đã kết thúc, và thường nêu giải pháp mà bỏ qua phương án thay thế.

**Buổi gợi ý:** *Explaining Your Machine Learning Project* · 15–20 phút · tiếng Anh kỹ thuật. Mục tiêu chính là giải thích một quyết định theo ba ý: **chọn gì, vì sao, đánh đổi gì**. Tín hiệu phụ, nếu hội thoại có cơ hội: mô tả việc đã hoàn thành bằng thì phù hợp; dùng tự nhiên các cụm như *evaluate a model*, *identify a bottleneck*, *reduce inference latency* hoặc *trade off accuracy for speed*; trả lời một câu hỏi đào sâu. Đây không phải danh sách từ bắt buộc phải nói đủ.

> “Could you walk me through a machine learning project you worked on recently? What problem were you trying to solve?”

Nếu người học nói mô hình cho kết quả *good*, AI có thể hỏi: *“What improved, and what did you give up in return?”* Nếu transcript đáng tin cậy ghi nhận *“I have trained it yesterday”*, báo cáo có thể đề xuất *“I trained it yesterday”* và giải thích rằng *yesterday* đặt hành động vào một thời điểm đã kết thúc. Khi người học đã kể rõ lựa chọn và lý do nhưng chưa nêu cái giá phải trả, báo cáo chỉ thiếu đúng phần đó, không kết luận cả mục tiêu thất bại.

Buổi sau có thể chuyển sang một tình huống mới, chẳng hạn lựa chọn giữa hai cách triển khai, để xem người học có tự nêu đánh đổi mà không cần nhắc hay không.

## 3. Kỳ vọng theo tính năng

### 3.1. Cá nhân hóa và hồ sơ người học

| Thành phần | Kỳ vọng |
| --- | --- |
| Mục tiêu | Phân biệt mục tiêu ngắn hạn, như phỏng vấn sắp tới, với mục tiêu dài hạn, như diễn đạt rõ khi thảo luận kỹ thuật. Người học đặt ưu tiên; ứng dụng không tự suy ra mục tiêu chỉ từ chủ đề từng nói. |
| Trình độ và kỹ năng | Trình độ tổng quát như CEFR chỉ là ước lượng, có thể chưa xác định; không hiển thị như chứng chỉ. Giữ riêng bằng chứng về ngữ pháp, diễn đạt, lưu loát và phát âm để không làm phẳng khác biệt giữa các kỹ năng. |
| Điểm mạnh và lỗi lặp lại | Ghi cả điều người học làm tốt lẫn điểm cần luyện. Gom các quan sát tương tự; một lỗi đơn lẻ không tự động thành điểm yếu lâu dài. Ưu tiên lỗi tái diễn, làm sai nghĩa hoặc cản trở mục tiêu hiện tại. |
| Sở thích và bối cảnh | Dùng sở thích, chuyên môn và tình huống thực tế để làm bài luyện dễ tham gia hơn. Tách thông tin người dùng khai báo khỏi suy luận của hệ thống. |
| Từ vựng | Phân biệt từ/cụm từ đang luyện, đã gặp hoặc nhận ra, và đã chủ động dùng đúng ngữ cảnh. Việc một từ xuất hiện trong transcript không tự chứng minh người học dùng được nó độc lập. |
| Tùy chọn học | Cho phép đặt thời lượng, tốc độ giọng AI, biến thể giọng đọc và thời điểm nhận sửa lỗi khi các lựa chọn đó được hỗ trợ. Giọng đọc mong muốn không phải tiêu chuẩn để chấm giọng của người học. |
| Quyền kiểm soát | Người học xem và chỉnh thông tin tự khai, xem ví dụ đằng sau nhận định và bác bỏ nhận định sai. Bằng chứng không còn hợp lệ không được tiếp tục ảnh hưởng tới đề xuất. |

### 3.2. Guided Learning và điều phối hội thoại

- Mỗi buổi có một mục tiêu chính đủ cụ thể để quan sát qua câu trả lời; có thể thêm mục tiêu phụ nếu không làm buổi luyện phân tán.
- Kế hoạch buổi gồm tình huống, câu mở đầu, kỹ năng hoặc cụm từ mục tiêu và dấu hiệu nhận biết đã vận dụng được. Gợi ý chỉ đưa ra khi người học cần; nếu đã làm tốt, hỏi sâu hơn thay vì chuyển sang bài quá dễ.
- Tận dụng lỗi cũ và từ từng học bằng câu hỏi phù hợp với diễn biến cuộc trò chuyện. Không ép người học dùng một từ khi từ khác diễn đạt tự nhiên hơn.
- Nếu cuộc trò chuyện rẽ hướng, ưu tiên tiếp nối hợp lý rồi tìm cơ hội quay lại kỹ năng mục tiêu. Nếu không có cơ hội, ghi nhận điều đó thay vì đánh trượt.
- Báo cáo phân biệt *chưa có cơ hội*, *đã thử*, *làm được khi có gợi ý*, và *tự làm được*, kèm ví dụ khi có. Cách gọi trong giao diện có thể thay đổi, nhưng phải giữ được khác biệt này.

### 3.3. Tương tác bằng giọng nói

| Khả năng | Kỳ vọng |
| --- | --- |
| Push-to-talk | Bản đầu cho phép người học tự quyết định lúc kết thúc lượt. Trạng thái thu âm, xử lý và phát phản hồi phải rõ ràng; không gửi lượt rỗng khi không thu được lời nói. |
| Transcript | Hiển thị nội dung được nhận diện để người học phát hiện lỗi nghe nhầm. Khi hệ thống không nghe rõ, xin nói lại hoặc bỏ qua lượt; không biến lỗi nhận diện thành lỗi tiếng Anh. Transcript trực tiếp là phần nâng cấp khi hỗ trợ streaming. |
| Thu và phát audio | Chọn được thiết bị phù hợp; khi không có quyền mic, thiết bị mất kết nối hoặc model chưa sẵn sàng, báo rõ bước xử lý thay vì im lặng. Không tự gửi âm thanh lên dịch vụ online để bù cho lỗi local. |
| Streaming | Ưu tiên rút ngắn thời gian đến đoạn audio phản hồi đầu tiên. Khi triển khai, đo riêng STT, sinh văn bản và TTS để biết điểm nghẽn; tránh phát lời phản hồi khi nội dung vẫn chưa ổn định. |
| VAD và nhận diện lượt nói | VAD dùng để phát hiện đoạn có tiếng nói; nhận diện kết thúc lượt phải tính tới khoảng ngừng khi người học đang nghĩ. Không coi im lặng ngắn là kết thúc câu một cách máy móc. |
| Ngắt lời AI (*barge-in*) | Khi hỗ trợ hội thoại rảnh tay, người học có thể cắt lời; ứng dụng dừng phát và không tiếp tục phát phản hồi cũ sau khi đã chuyển sang lượt mới. |
| Tốc độ và giọng đọc | Chọn trong phạm vi model hỗ trợ. Ưu tiên giọng rõ, dễ nghe; người học vẫn có thể chọn mức thử thách phù hợp. |

### 3.4. Đánh giá và phản hồi học tập

| Khía cạnh | Kỳ vọng |
| --- | --- |
| Ngữ pháp | Phân biệt lỗi làm sai nghĩa, lỗi cấu trúc và biến thể vẫn chấp nhận được. Khi sửa, dẫn câu gốc, đề xuất cách nói và giải thích ngắn gọn. |
| Từ vựng và độ tự nhiên | Đề xuất từ hoặc cụm phù hợp với ngữ cảnh, sắc thái và mục đích giao tiếp. Phân biệt câu sai với câu đúng nhưng có thể rõ hoặc tự nhiên hơn; không sửa chỉ để giống văn viết. |
| Mạch lạc và lưu loát | Nhận xét cách sắp xếp ý, nối ý và trả lời đúng trọng tâm. Tốc độ nói, khoảng ngừng và ngập ngừng chỉ là tín hiệu theo ngữ cảnh, không phải tiêu chuẩn càng nhanh càng tốt. |
| Phát âm | Làm sau khi có tín hiệu âm thanh phù hợp để đánh giá. Không suy ra lỗi phát âm chỉ từ transcript; ưu tiên mức dễ hiểu, không coi khác biệt giọng vùng miền là lỗi. |
| Thời điểm phản hồi | Mặc định không cắt ngang giữa câu. Dồn phản hồi chi tiết về cuối buổi; có thể hỗ trợ sửa sau lượt theo lựa chọn của người học. |
| Báo cáo và tiến bộ | Báo cáo ngắn, ưu tiên ít điểm có tác động và hành động tiếp theo. Theo dõi xu hướng trên nhiều buổi tương đương; không dùng một điểm số do LLM sinh làm thước đo duy nhất. |

### 3.5. Công cụ và mở rộng nội dung

Các công cụ sau này phục vụ một mục tiêu học cụ thể, không phải lý do để Perlingual trở thành trợ lý đa dụng:

- **Từ điển:** tra nghĩa, cách dùng và kết hợp từ trong tình huống đang luyện. Dùng nguồn offline nếu có; chỉ gọi dịch vụ online khi người dùng đã bật.
- **Web search và tin tức:** tìm nội dung làm đề tài thảo luận; cho biết nguồn và tách nội dung trích dẫn khỏi nhận định của AI.
- **Tài liệu và bài nghiên cứu:** dùng tài liệu người học chọn để đặt câu hỏi, luyện tóm tắt hoặc bảo vệ một lập luận. Việc chọn tài liệu không đồng nghĩa đồng ý gửi nội dung ra ngoài.
- **Sinh bài luyện:** tạo bài ngắn từ mục tiêu, lỗi hoặc từ đã học; có cơ hội áp dụng lại trong hội thoại thay vì chỉ hoàn thành bài trên giấy.
- **Công cụ tùy chỉnh và MCP:** cho phép mở rộng nguồn nội dung và công cụ. Lỗi công cụ hoặc thiếu kết nối không được làm mất khả năng luyện nói cốt lõi; phân biệt rõ công cụ chạy local và công cụ gửi dữ liệu ra ngoài.

## 4. Chế độ hội thoại

| Chế độ | Kỳ vọng |
| --- | --- |
| **Guided Learning** | Chế độ mặc định và trọng tâm của bản đầu. Đề xuất một mục tiêu dựa trên hồ sơ; kết thúc bằng bằng chứng và bước luyện tiếp. |
| Free Talk | Người học chọn chủ đề và dẫn dắt cuộc nói chuyện. Không ép theo giáo án; có thể nhận bản tổng hợp sau buổi nếu muốn. |
| Role-play | Mô phỏng tình huống có vai trò và mục đích rõ, chẳng hạn báo cáo sự cố hoặc thương lượng thời hạn. Phản hồi theo kết quả giao tiếp, không chỉ ngữ pháp. |
| Technical Discussion | Luyện giải thích khái niệm, kiến trúc và đánh đổi kỹ thuật. Phân biệt góp ý về tiếng Anh với góp ý về độ chính xác chuyên môn. |
| Mock Interview | Có câu hỏi nối tiếp và mức độ khó phù hợp. Đánh giá sự rõ ràng, tính cụ thể và cách triển khai câu trả lời. |
| Academic Discussion | Dùng bài nghiên cứu để luyện tóm tắt, đặt câu hỏi và phản biện. Phân biệt kết luận trong bài, suy luận của AI và ý kiến của người học. |
| Presentation | Luyện bài nói có cấu trúc rồi trả lời Q&A. Góp ý mở bài, chuyển ý, kết luận và xử lý câu hỏi, không ngắt mỗi khi phát hiện lỗi nhỏ. |
| News Discussion | Chọn tin có nguồn làm điểm bắt đầu; tập trình bày và bảo vệ quan điểm. Tin mới là tính năng online, không bắt buộc để luyện offline. |
| Pronunciation Drill | Luyện âm, trọng âm hoặc từ gây khó hiểu dựa trên bằng chứng âm thanh; ưu tiên khả năng truyền đạt rõ. |
| Review Session | Ôn lỗi hoặc từ vựng trong ngữ cảnh mới. Kiểm tra khả năng nhớ và dùng lại trước khi đưa gợi ý. |

Phỏng vấn và thảo luận kỹ thuật có thể xuất hiện dưới dạng **chủ đề Guided Learning** trước khi trở thành các chế độ riêng.

## 5. Trải nghiệm desktop

Giao diện ưu tiên việc nói: mục tiêu hiện tại, trạng thái micro và câu hỏi của AI quan trọng hơn transcript, bảng từ vựng hay thông số runtime. Khi ứng dụng đang nghe, đang xử lý hoặc đang phát lời đáp, người học phải nhận ra trạng thái ngay. Phản hồi học tập không che luồng hội thoại; chỉ số kỹ thuật thuộc màn hình chẩn đoán hoặc quản lý model.

| Màn hình | Kỳ vọng |
| --- | --- |
| Home | Hiện buổi đề xuất, lý do chọn, mục tiêu, thời lượng và nút bắt đầu hoặc đổi bài. Bản đầu không cần trình lập giáo án hoàn chỉnh. |
| Conversation | Hiện mục tiêu, trạng thái lượt nói, nút thu âm/phát, transcript và câu hỏi hiện tại. Nếu hiển thị tiến độ, dựa trên cơ hội luyện đã quan sát, không dựa trên số lượt đã nói. |
| Learner Profile | Xem và sửa mục tiêu, sở thích, tùy chọn, kỹ năng ước lượng và các nhận định có ví dụ đi kèm. |
| Vocabulary | Xem từ/cụm từ theo ngữ cảnh và trạng thái học. Về sau, lên lịch ôn và theo dõi khả năng dùng độc lập. |
| Progress | Hiện xu hướng qua nhiều buổi, nhóm theo kỹ năng hoặc mục tiêu; phân biệt thiếu dữ liệu với không tiến bộ. |
| Session History | Mở lại mục tiêu, transcript đã lưu, ví dụ phản hồi và bước tiếp theo; cho phép xóa dữ liệu đã lưu. |
| Model Management | Kiểm tra model đã cài, mức độ sẵn sàng, runtime local/online và lỗi cấu hình; quyền riêng tư và trạng thái chạy phải rõ hơn thông số chuyên sâu. |

## 6. Kiến trúc đề xuất

Luồng thoại cơ bản là **microphone → STT → model hội thoại → TTS → phát audio**. Bộ lập kế hoạch lấy phần liên quan của hồ sơ để chuẩn bị mục tiêu và ngữ cảnh. Bộ đánh giá nhận transcript, ví dụ và tín hiệu âm thanh phù hợp; xử lý ngoài đường phản hồi trực tiếp khi có thể để không làm chậm mỗi lượt nói.

| Vai trò logic | Trách nhiệm và kỳ vọng |
| --- | --- |
| Planner | Chọn mục tiêu phù hợp với thời lượng, hồ sơ và ưu tiên hiện tại. Tạo kế hoạch có thể quan sát qua hội thoại, không tự đặt chuẩn vượt quá bằng chứng đang có. |
| Conversation | Giữ ngữ cảnh và phản hồi nhanh, hỏi theo nội dung người học vừa nói và tìm cơ hội luyện đúng lúc. Không cần chờ toàn bộ đánh giá hoàn tất để trả lời. |
| Evaluator | Phân tích theo tiêu chí của buổi luyện; trả phản hồi có cấu trúc, ví dụ và giới hạn của bằng chứng. Không dùng chính nhận định trước đó làm bằng chứng mới. |
| Memory Manager | Chuẩn hóa, hợp nhất và cập nhật dữ liệu có nguồn; giữ được liên kết giữa nhận định và quan sát. Tôn trọng chỉnh sửa và xóa dữ liệu của người học. |
| Tool Agent | Gọi công cụ hoặc lấy ngữ cảnh khi mục tiêu cần đến. Tách lỗi công cụ khỏi luồng luyện cốt lõi và tuân theo lựa chọn local/online. |

Đây là **vai trò logic**, không phải yêu cầu mở năm tiến trình hay chạy năm LLM. Bản đầu có thể dùng chung một model; thêm định tuyến model khi có bằng chứng rằng một vai trò cần chất lượng, tốc độ hoặc tài nguyên khác biệt.

### 6.1. Dữ liệu và bộ nhớ học tập

| Loại bộ nhớ | Nội dung và kỳ vọng |
| --- | --- |
| Working memory | Ngữ cảnh buổi đang chạy: mục tiêu, các lượt liên quan và cơ hội luyện đã xuất hiện. Không cần đưa toàn bộ lịch sử vào mỗi lượt. |
| Episodic memory | Lịch sử từng buổi: tình huống, thời điểm, mục tiêu, báo cáo và transcript nếu được lưu. Giữ nguồn gốc của các ví dụ được dùng lại. |
| Semantic memory | Thông tin tổng hợp về sở thích, chuyên môn, thói quen và ưu tiên; phân biệt dữ liệu người dùng khai báo với suy luận của hệ thống. |
| Error memory | Mẫu lỗi, tần suất quan sát, tác động, ví dụ gốc, ngữ cảnh và mức độ chắc chắn. Nếu transcript có vấn đề hoặc nhận định bị bác bỏ, không dùng nó như bằng chứng hợp lệ. |
| Vocabulary memory | Từ/cụm từ, ngữ cảnh đã gặp, lần dùng gần nhất, mức hỗ trợ và bằng chứng dùng chủ động; không coi số lần xuất hiện là mức độ thành thạo. |
| Goal memory | Mục tiêu ngắn hạn và dài hạn, ưu tiên, các lần thử và kết quả; dùng để chọn buổi luyện tiếp theo. |

Bản đầu dùng hồ sơ có cấu trúc và quy tắc đơn giản để chọn ngữ cảnh, ưu tiên lỗi và đề xuất buổi sau. Bayesian Knowledge Tracing, ước lượng mức thành thạo, ôn cách quãng, truy xuất và nén ngữ cảnh, sinh giáo trình thích ứng là hướng nghiên cứu sau khi có dữ liệu đáng tin cậy.

### 6.2. Local-first và quyền riêng tư

- Sau khi đã cài model cần thiết, thu âm, nhận diện, hội thoại, phát phản hồi và lưu kết quả phải dùng được khi ngắt mạng. Tải model lần đầu và dùng công cụ online là các hoạt động riêng.
- Âm thanh, transcript, hồ sơ và tài liệu luyện tập không được gửi ra ngoài mặc định. Đề xuất không lưu audio thô mặc định; việc giữ transcript và lịch sử phải minh bạch, có thể điều chỉnh và xóa.
- Khi bật một nhà cung cấp hoặc công cụ online, cho người học biết loại dữ liệu cần gửi. Không tự chuyển từ local sang cloud khi model local lỗi hoặc không đủ tài nguyên.
- Log kỹ thuật ưu tiên thời gian xử lý, lỗi và mức tài nguyên; không ghi nội dung hội thoại theo mặc định. Khi một bằng chứng bị xóa, không tiếp tục dùng chính bằng chứng đó để duy trì một nhận định.

### 6.3. Stack

| Lớp | Quyết định và tiêu chí chọn |
| --- | --- |
| Desktop, UI và backend | Đã chốt: Tauri + React/TypeScript + Rust. Windows trước; Rust giữ audio native, lifecycle và điều phối, React giữ UI. Chỉ đóng gói Python sidecar khi một model/runtime thực sự cần Python, không mặc định thành phụ thuộc triển khai. |
| LLM local | `llama.cpp` với model kích thước nhỏ, có thể lượng tử hóa; đo khả năng duy trì hội thoại, bám mục tiêu và tạo phản hồi có cấu trúc trên phần cứng mục tiêu. |
| STT | Whisper hoặc Parakeet; so sánh trên giọng người học, tiếng nói tự nhiên và từ vựng chuyên môn, không chỉ audio đọc rõ. |
| TTS | Kokoro hoặc Phonon là ứng viên cần kiểm tra về chất lượng giọng, độ trễ, giấy phép phân phối và mức hỗ trợ Windows. |
| VAD và speech runtime | Silero VAD, ONNX Runtime khi tương thích và có lợi trên máy mục tiêu; VAD không thay thế logic kết thúc lượt. |
| Lưu trữ | SQLite cho hồ sơ, phiên học và bằng chứng. Bắt đầu với truy vấn dữ liệu có cấu trúc trước khi cân nhắc lưu trữ phụ trợ. |
| IPC và streaming | Tauri IPC ở ranh giới giao diện; async channels trong tiến trình; chỉ cân nhắc WebSocket khi thực sự cần nối qua ranh giới tiến trình hoặc runtime. |
| Cấu hình, công cụ, quan sát | Cấu hình bằng TOML hoặc YAML nếu cần; function calling và MCP cho công cụ ở giai đoạn phù hợp; structured logs và metrics để đo hiệu năng và chẩn đoán. |

Thiết kế theo ranh giới rõ giữa ứng dụng, runtime và model, để thay model hoặc nhà cung cấp mà không phải viết lại quy trình học. Ưu tiên ít phụ thuộc, không tạo tầng trừu tượng cho nhu cầu chưa xuất hiện. Chọn model sau khi đo độ trễ, bộ nhớ, chất lượng và yêu cầu phân phối; không cố định theo tên model trong tài liệu ý tưởng. Định hướng phát hành mã nguồn mở; cần xem riêng giấy phép của mã ứng dụng, model, dữ liệu và tài sản phân phối kèm.

## 7. Ranh giới bản đầu

**Windows trước, tiếng Anh trước, một vòng học hoàn chỉnh trước.** Bản `v0.1.0` có giao diện đủ để luyện nói bằng push-to-talk và hoàn thành một buổi Guided Learning. Sau khi cài model, người học có thể tập offline, nhận góp ý có ví dụ và lưu kết quả trên máy. Lỗi mic hoặc model cần có chỉ dẫn rõ; ứng dụng không tự chuyển sang cloud.

**Mốc kiểm chứng sản phẩm:** người học hoàn thành hai buổi khi ngắt mạng và khởi động lại ứng dụng giữa hai buổi. Buổi thứ hai dùng một quan sát hợp lệ từ buổi trước để đề xuất mục tiêu và tạo cơ hội vận dụng lại trong tình huống mới. Báo cáo dẫn ví dụ cụ thể để phân biệt người học tự làm được, làm được khi có gợi ý hay chưa có đủ cơ hội để đánh giá.

Bản này **không** cần giao diện desktop đầy đủ, hội thoại full-duplex, dashboard nâng cao, chấm phát âm, nhiều chế độ riêng, tìm kiếm web, MCP hay giáo trình tự sinh. Các mốc phiên bản, tiêu chí hoàn thành và thứ tự sprint được duy trì tại [lộ trình phát triển](PLAN.md).

## 8. Đánh giá và tiêu chí đo

### 8.1. Hệ thống

| Chỉ số | Cách hiểu và kỳ vọng |
| --- | --- |
| STT WER | Tỷ lệ lỗi từ trên transcript tham chiếu. Tách theo bối cảnh, giọng người học và từ chuyên môn; ghi nhận loại lỗi có thể làm sai phản hồi học tập. |
| Time to First Audio | Từ lúc lượt nói được xác nhận kết thúc đến khi đoạn audio trả lời đầu tiên phát ra. Với push-to-talk, mốc bắt đầu là lúc người học kết thúc lượt. |
| Độ trễ đầu cuối | Đo riêng thời gian hoàn tất cả lượt phản hồi và thời gian tới audio đầu tiên. Ghi độ dài câu trả lời và thời gian từng khâu để đọc số liệu đúng. |
| Real-time factor | Thời gian xử lý chia cho thời lượng audio ở tác vụ tương ứng. Dùng để so sánh các lựa chọn STT/TTS trong điều kiện tương đương. |
| RAM/VRAM | Ghi mức sử dụng thông thường và đỉnh trên phần cứng, model và cấu hình đã nêu; phân biệt lúc nạp model với lúc chạy ổn định. |
| Tool calling accuracy | Khi có công cụ, đo tỷ lệ chọn đúng công cụ, đúng đầu vào và xử lý đúng trường hợp không cần gọi hoặc công cụ không sẵn sàng. |

Chốt cấu hình thử nghiệm và lấy baseline trước khi đặt ngưỡng hiệu năng. Báo cáo điều kiện đo và phân bố độ trễ, không dùng một con số đẹp làm đại diện cho mọi thiết bị.

### 8.2. Học tập

| Chỉ số | Cách hiểu và kỳ vọng |
| --- | --- |
| Lỗi tái diễn | Tính trên các cơ hội tương đương để dùng cấu trúc liên quan, không chỉ đếm tổng lỗi qua các buổi có độ dài khác nhau. |
| Ghi nhớ từ vựng | Kiểm tra sau một khoảng thời gian trong ngữ cảnh mới; ghi rõ người học tự nhớ hay được gợi ý. |
| Tăng từ vựng chủ động | Theo dõi từ/cụm từ được tự dùng đúng ngữ cảnh; không tính việc chỉ đọc lại câu mẫu hoặc được AI nói thay. |
| Hoàn thành mục tiêu | Dựa trên tiêu chí quan sát đặt trước buổi; tách mục tiêu chưa có cơ hội thực hiện khỏi mục tiêu đã thử nhưng chưa đạt. |
| Tốc độ nói và khoảng ngừng | Chỉ so các buổi có dạng bài tương tự. Dùng để mô tả xu hướng, không mặc định nói nhanh hơn hoặc ít ngừng hơn là tốt hơn. |
| Tần suất lỗi ngữ pháp | Chuẩn hóa theo độ dài mẫu nói hoặc số cơ hội dùng cấu trúc cần đo; tách lỗi người học khỏi lỗi nhận diện. |
| Chất lượng phản hồi | Kiểm tra mẫu báo cáo bằng người xem lại: ví dụ có đúng không, nhận xét có căn cứ không, gợi ý có thực tế không. Theo dõi phản hồi sửa sai để cải thiện bộ đánh giá. |

Đánh giá có hai câu hỏi riêng: **phản hồi của hệ thống có đáng tin không**, và **người học có vận dụng tốt hơn ở lần sau không**. Trả lời được câu đầu không tự động chứng minh câu thứ hai. Khi buổi luyện hoặc dữ liệu chưa đủ để so sánh, hiển thị giới hạn thay vì suy ra tiến bộ.

## 9. Rủi ro cần kiểm chứng sớm

| Rủi ro | Cách giảm rủi ro |
| --- | --- |
| STT nghe nhầm rồi hệ thống sửa sai tiếng Anh | Kiểm tra phản hồi với mẫu giọng người học; cho xem transcript; loại quan sát không đáng tin khỏi hồ sơ. |
| LLM đưa nhận định sai và hồ sơ tích lũy sai | Gắn nhận định với nguồn, kiểm tra các trường hợp lặp lại, cho phép bác bỏ và không dùng tiếp dữ liệu đã bị bác bỏ. |
| AI bám giáo án làm hội thoại gượng | Giới hạn mục tiêu chính, cho phép đổi hướng và chỉ chấm khi đã tạo được cơ hội luyện hợp lý. Kiểm chứng bằng buổi luyện thực tế, không chỉ đọc kế hoạch sinh ra. |
| Chạy local quá chậm hoặc tốn bộ nhớ | Đo trên phần cứng mục tiêu, tách các khâu, dùng push-to-talk làm mốc đầu và chọn model theo chất lượng thực tế, không chỉ theo kích thước. |
| Tối ưu nhiều tính năng nhưng không cải thiện việc học | Đặt mốc hai buổi tiếp nối trước các hạng mục như dashboard, MCP và full-duplex. Đánh giá cả việc người học muốn quay lại và khả năng áp dụng góp ý, không chỉ số tính năng. |

## 10. Hướng phát triển và giá trị kỹ thuật

Perlingual có thể phát triển thành nền tảng luyện nói cá nhân hóa cho nhiều ngôn ngữ. Hạ tầng audio, quản lý phiên và phần lưu trữ có thể dùng lại; tiêu chí phản hồi, cách giải thích lỗi, tài nguyên từ vựng, model thoại và đánh giá phát âm phải được kiểm chứng riêng cho từng ngôn ngữ. Không suy ra rằng thêm một STT/TTS là đã hỗ trợ dạy một ngôn ngữ mới.

Với tư cách dự án AI Engineering, Perlingual kết hợp kỹ năng xử lý audio và speech AI; suy luận local và lượng tử hóa; điều phối vai trò, công cụ và định tuyến model; concurrency, streaming và IPC; đánh giá ML và phân tích lỗi; cũng như cá nhân hóa, bộ nhớ và học thích ứng. Bằng chứng thuyết phục cho dự án không chỉ là sơ đồ kiến trúc hay demo gọi được model, mà là buổi luyện có thể dùng hằng ngày, phép đo có điều kiện rõ và ví dụ cho thấy bài sau tiếp nối được bài trước.

**Tiêu chí ưu tiên xuyên suốt:** làm cho buổi sau hữu ích hơn nhờ buổi trước, trước khi làm cho AI nói giống người hơn.
