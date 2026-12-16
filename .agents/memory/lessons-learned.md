# Bài học Perlingual

## [2026-12-16] Fixture "corrupt model" ghi đè lên model thật qua hardlink

**Symptom:** Harness kiểm thử tạo file model hỏng đã copy garbage đè lên chính file model whisper + LLM thật (còn 24 byte mỗi file), thay vì chỉ hỏng bản copy thử nghiệm.
**Root cause:** Setup corrupt-model ghi trực tiếp lên target path mà target là hardlink tới model thật; không unlink target và không kiểm tra kích thước file thật trước khi ghi.
**Fix / workaround:** Kill batch ngay khi phát hiện; tải lại model từ URL chính thức trong README và đối chiếu SHA256 (whisper `c6138d6d…`, LLM `6a1a2eb6…`); sửa harness unlink target trước khi ghi file hỏng + thêm size guard cho model thật; vô hiệu evidence thu được trên model đã hỏng, chạy lại.
**Watch out for:** Mọi harness tạo file corrupt/missing model phải thao tác trên bản copy trong thư mục tạm, không bao giờ chạm `models/` thật; kiểm tra hardlink/size trước khi ghi đè trong test setup.
