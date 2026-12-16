# Changelog

## Unreleased

### Added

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
