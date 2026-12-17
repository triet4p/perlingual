# Changelog

## Unreleased

### Added

- Xóa được dữ liệu đã lưu ngay trong lịch sử: từng buổi xóa riêng sau khi xác nhận sẽ mất
  transcript, kết quả đánh giá và các quan sát của buổi đó (các buổi khác giữ nguyên), hoặc xóa
  toàn bộ dữ liệu học bằng xác nhận hai lần nêu rõ toàn bộ phạm vi xóa. Xóa xong danh sách được
  tải lại, chi tiết của buổi vừa xóa không còn hiện, và bài đề xuất cho buổi tiếp theo được tính
  lại từ dữ liệu còn lại; chưa xóa được thì lịch sử nói rõ chưa xóa được và buổi vẫn còn để thử
  lại. Xóa toàn bộ khi chưa có buổi nào được lưu là thao tác thành công nhưng không có gì thay
  đổi. Xóa là xóa bản ghi khỏi ứng dụng trên máy này, không cam kết xóa tuyệt đối ở cấp tệp.
- Xem lại được các buổi đã lưu ngay trên màn hình luyện: nút mở lịch sử hiện các buổi đã kết thúc
  mới nhất trước, và mở một buổi sẽ hiện lại báo cáo như đã lưu — tình huống, mục tiêu, kết quả
  từng phần, nhận xét kèm trích dẫn và số lượt, transcript từng lượt, quan sát, giới hạn và bước
  luyện tiếp theo. Lượt bị loại vẫn hiện để đối chiếu nhưng được đánh dấu rõ là không dùng làm
  bằng chứng. Lịch sử nói rõ mỗi buổi lưu gồm những gì (không lưu âm thanh đã thu), phân biệt
  “chưa có buổi nào” với “chưa đọc được dữ liệu đã lưu” kèm nút thử lại, và tạm khóa khi đang luyện
  hay khi phản hồi cuối buổi đang hiện; xem lịch sử không đổi bài đang chọn.
- Bài luyện đề xuất cho buổi tiếp theo giờ dựa trên các quan sát đã lưu trên máy: khi mở ứng dụng
  hoặc bắt đầu buổi mới sau khi buổi trước đã lưu xong, ứng dụng chọn một bài luyện cùng kỹ năng
  mục tiêu trong tình huống khác và nói rõ đã quan sát điều gì ở buổi trước, kỹ năng đó đã tự
  làm được, làm được với gợi ý hay đã thử nhưng chưa đạt, và vì sao bài mới cho luyện lại kỹ
  năng ấy. Ưu tiên phần đã thử nhưng chưa đạt, rồi phần làm được với gợi ý, rồi phần tự làm
  được; không có quan sát dùng được, hoặc không đọc được dữ liệu đã lưu, thì ứng dụng hiện bài
  khởi đầu kèm lý do nói rõ đề xuất không dựa trên lịch sử luyện tập. Người học vẫn đổi bài
  trước lượt nói đầu tiên như trước.
- Kết thúc buổi giờ lưu báo cáo của buổi ngay trên máy: khi bấm **Kết thúc buổi**, ứng dụng lưu
  bài và mục tiêu, kết quả đánh giá, transcript từng lượt (kể cả lượt bị loại kèm lý do) và các
  quan sát từ lượt đáng tin vào cơ sở dữ liệu trên máy, nên các buổi đã kết thúc không mất khi
  tắt ứng dụng. Lúc đang lưu, phản hồi chưa báo đã lưu; lưu xong mới hiện đã lưu. Nếu chưa lưu
  được, phản hồi vẫn hiện để đọc kèm nút thử lưu lại — thử lại không tạo bản sao. Buổi chưa kết
  thúc không được lưu, buổi thiếu bằng chứng được lưu cùng giới hạn nhưng không tạo quan sát, và
  ứng dụng không lưu âm thanh đã thu. Thao tác xóa dữ liệu đã lưu sẽ đến ở bản tiếp theo.
- Kết thúc buổi ngay trên màn hình luyện để xem phản hồi cuối buổi: mỗi nhận xét dẫn đúng câu
  người học đã nói trong buổi kèm số lượt để đối chiếu với transcript, nói rõ điều đã làm được,
  điểm ưu tiên luyện thêm và bước luyện tiếp theo; kết thúc khi chưa có lượt nào đáng tin thì
  nêu giới hạn của buổi thay vì nhận xét. Bắt đầu buổi mới xóa dữ liệu buổi cũ khỏi bộ nhớ,
  không lẫn vào buổi mới.
- Phần đánh giá buổi nói chỉ kết luận từ mục tiêu của bài, các lượt nói đáng tin và gợi ý trong
  buổi: nhận xét dẫn đúng câu người học đã nói, giải thích vì sao nên sửa hoặc nói tự nhiên hơn
  và đề xuất bước luyện tiếp theo; phân biệt tự vận dụng được, dùng được với gợi ý, đã thử nhưng
  chưa đạt và chưa có cơ hội; đoạn nhận diện sai, lời của ứng dụng và trích dẫn không có trong
  buổi không được dùng làm bằng chứng, thiếu chứng cứ thì nêu giới hạn thay vì chấm phát âm.
- Sau câu mở đầu của bài luyện, mỗi lượt nói thành công dẫn đến một câu hỏi nối tiếp dùng chi
  tiết người học vừa nói và tạo cơ hội luyện mục tiêu của bài đang chọn; đổi bài trước khi nói
  thì câu mở đầu và các câu hỏi sau cùng theo bài mới. Câu hỏi có thể hỏi sâu hoặc gợi ý mà
  không bắt người học lặp đúng câu mẫu. Lượt trống hoặc lỗi không trở thành câu trả lời và
  không phát lại câu hỏi cũ; người học giữ nút nói lại theo luồng thường.
- Trước khi bắt đầu nói, người học có thể đổi sang bài luyện khác trong danh sách bài đề xuất;
  tình huống, câu mở đầu, mục tiêu và lý do cùng cập nhật theo bài được chọn, bài đã chọn thay
  bài cũ cho buổi luyện. Không đổi bài giữa buổi đã bắt đầu, và lựa chọn không lưu qua khởi
  động lại ứng dụng.
- Trước lượt nói, màn hình luyện hiện bài luyện đề xuất gồm tình huống, câu mở đầu, mục tiêu có
  thể quan sát được trong câu trả lời và lý do ngắn; bài khởi đầu không gán trình độ hay nhắc lỗi
  cũ cho người học.
- Màn hình luyện nói trong vỏ ứng dụng ba vùng (thanh trên, điều hướng bên, nội dung) với
  giao diện sáng và tối tương đương theo hệ thống hoặc lựa chọn của người học; ở cửa sổ hẹp
  điều hướng thu thành cột biểu tượng trước khi co chữ hay nút bấm.
- Thêm nhật ký chẩn đoán theo từng lượt thoại: mỗi lượt ghi một dòng gồm mã lượt, thời gian thu,
  nhận diện, sinh lời đáp, tổng hợp giọng và phát (kèm mốc từ lúc thả nút đến âm đầu tiên và đến
  lúc phát xong), độ dài các nội dung và — khi lỗi — khâu cùng loại lỗi; nhật ký không chứa lời
  nói hay lời đáp, giúp đối chiếu hiệu năng giữa các lần chạy trong cùng điều kiện mà không đặt
  ngưỡng tốc độ nào.
- Một lượt thoại hoàn chỉnh ngay trên máy: giữ nút để nói, thả nút để nghe lời đáp
  được nhận diện, sinh ra và đọc lớn liên tục mà không cần mạng; màn hình luôn cho
  thấy lượt đang ở bước nào (chờ → đang nghe → đang xử lý → đang phát, hoặc lỗi cần
  xử lý), không bắt đầu lượt mới khi lượt cũ chưa xong, và sau khi xử lý xong lỗi ở
  bất kỳ bước nào (mic, model nhận diện/lời đáp/giọng nói, thiết bị phát) đều có thể
  giữ nút thử lại một lượt mới ngay.
- Nền ứng dụng desktop mở được màn hình luyện nói trên Windows, chạy hoàn toàn
  trên máy mà không cần dịch vụ trực tuyến.
- Giữ nút để thu âm qua mic và thả nút để kết thúc lượt, kèm hướng dẫn xử lý khi
  mic bị từ chối quyền hoặc không khả dụng.
- Giữ nút để nói và thả nút để xem transcript tiếng Anh nhận diện ngay trên máy,
  không cần mạng; thiếu hoặc hỏng model nhận diện thì màn hình hướng dẫn kiểm tra
  model local và thử lại, còn chưa nhận diện được lời nói thì mời nói lại rõ ràng hơn.
- Thả nút để xem lời đáp tiếng Anh ngắn sinh ngay trên máy từ câu vừa nói, không
  cần mạng; thiếu hoặc hỏng model sinh lời đáp thì màn hình hướng dẫn kiểm tra
  model local và thử lại, transcript vẫn hiện trên màn hình, và ứng dụng không tự
  chuyển sang dịch vụ trực tuyến.
- Thả nút để nghe lời đáp tiếng Anh được đọc lớn ngay trên máy qua loa/tai nghe, không
  cần mạng; thiếu hoặc hỏng model giọng nói thì màn hình hướng dẫn kiểm tra model local
  và thử lại, lời đáp vẫn hiện trên màn hình, và ứng dụng không tự chuyển sang dịch vụ
  trực tuyến.
- Phát âm kiểm tra qua loa/tai nghe với trạng thái đang phát/đã phát xong phân biệt
  rõ ràng, kèm hướng dẫn kiểm tra và chọn lại thiết bị đầu ra rồi thử lại khi thiết
  bị không khả dụng hoặc mất kết nối.
