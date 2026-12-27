---
title: ARGVUS Files
description: Xem, mở và thay đổi tệp và thư mục, chọn tệp cho ứng dụng, và đặt màu riêng cho thư mục.
---

# ARGVUS Files

ARGVUS Files là trình quản lý tệp của môi trường ARGVUS. Nó cũng cung cấp trình chọn tệp, tức cửa sổ mà các ứng dụng hiển thị khi mở hoặc lưu một tệp. Cả hai chỉ chạy trên máy tính của bạn.

ARGVUS Files là một dự án độc lập. Nó hoạt động mà không cần môi trường ARGVUS. Khi dùng gói `argvus`, nó dùng giao diện và ngôn ngữ của ARGVUS, và `argvus files` sẽ khởi động nó.

Gói này có hai chương trình:

- **Trình quản lý tệp**, `argvus-files`. Mỗi lần khởi động mở một cửa sổ riêng.
- **Trình chọn tệp**, `xdg-desktop-portal-argvus`. Bạn không tự khởi động nó. Một ứng dụng sẽ khởi động nó khi cần chọn tệp.

## Khởi động trình quản lý tệp

Mở **ARGVUS Files** trong trình đơn ứng dụng, hoặc chạy một trong các lệnh sau trong thiết bị đầu cuối:

```bash
argvus-files                      # thư mục cá nhân
argvus files                      # giống vậy, với gói argvus
```

Các tùy chọn khác có trong [Dòng lệnh](#dòng-lệnh).

## Cửa sổ

- **Danh sách bên**: theo thứ tự này, **Gần đây**, **Thư mục cá nhân**, các thư mục phổ biến có sẵn (**Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**), **Thùng rác**, rồi tiêu đề **Yêu thích** và tiêu đề **Thiết bị**. **Hệ thống tệp** là mục đầu tiên dưới **Thiết bị**, theo sau là các ổ đĩa đã gắn. Nhấn `F9` (**Danh sách bên**) để hiện hoặc ẩn danh sách.
- **Yêu thích**: `Ctrl+D` (**Thêm hoặc bỏ khỏi mục yêu thích**) tác động đến thư mục đang chọn hoặc, khi không chọn đúng một thư mục, đến thư mục đang mở. Mục yêu thích được chia sẻ với các ứng dụng GTK.
- **Thanh đường dẫn**: `Alt+Left` và `Alt+Right` quay lại và tiến tới, `Alt+Up` chuyển đến **Thư mục cha**, và `Alt+Home` về thư mục cá nhân.
- **Thẻ**: `Ctrl+T` (**Thẻ mới**), `Ctrl+W` (**Đóng thẻ**), `Ctrl+Shift+T` (**Mở lại thẻ đã đóng**). `Ctrl+Tab` và `Ctrl+Page_Down` chuyển đến thẻ kế tiếp, `Ctrl+Shift+Tab` và `Ctrl+Page_Up` chuyển đến thẻ trước.
- **Hai khung**: `F3` (**Hai khung**) chia đôi cửa sổ, và `F6` (**Khung kia**) chuyển giữa các khung. `Shift+F5` và `Shift+F6` sao chép hoặc chuyển các tệp đã chọn sang khung kia.
- **Dòng trạng thái**: hiển thị **Mục: {count}**, **Đã chọn: {count}** và dung lượng trống của đĩa.

### Danh sách, lưới, sắp xếp và thu phóng

- `Ctrl+G` chuyển giữa danh sách và lưới.
- Danh sách có các cột **Tên**, **Kích thước**, **Loại** và **Đã sửa**. Khi tìm kiếm, cột **Vị trí** được thêm vào. Nhấp vào tiêu đề cột để sắp xếp theo cột đó.
- Chế độ xem có năm cỡ thu phóng. `Ctrl+Plus` (**Lớn hơn**), `Ctrl+Minus` (**Nhỏ hơn**) và `Ctrl+0` (**Kích thước thường**) thay đổi cỡ.
- `Ctrl+H` (**Tệp ẩn**) hiện hoặc ẩn tệp ẩn. **Thư mục trước** là một công tắc trong trình đơn cửa sổ.

### Trình đơn cửa sổ, trình đơn ngữ cảnh và danh sách lệnh

Trình đơn cửa sổ có **Thẻ mới**, **Cửa sổ mới**, **Thư mục mới**, **Tệp mới**, **Hoàn tác**, **Làm lại**, các công tắc chế độ xem, các mục thu phóng, **Màu của mọi thư mục**, **Mở dòng lệnh tại đây**, **Lệnh và phím tắt** và **Giới thiệu**. Ở đó cũng có công tắc **Mở lại các thẻ gần nhất**.

Nhấp chuột phải vào một tệp hoặc thư mục, hoặc nhấn `Menu` hay `Shift+F10`, để mở trình đơn ngữ cảnh. Trình đơn này hiển thị các lệnh phù hợp với lựa chọn. Một thư mục hiển thị **Mở trong thẻ mới**, **Mở trong cửa sổ mới** và **Màu của thư mục này**. Một mục trong thùng rác hiển thị **Khôi phục**, **Xóa vĩnh viễn** và **Thuộc tính**.

Nhấn `F1` hoặc `Ctrl+Shift+P` để mở danh sách lệnh. Gõ để lọc danh sách, `Enter` chạy lệnh đang chọn, còn `Down` chuyển từ ô tìm kiếm xuống danh sách.

## Mở, xem trước và kiểm tra

- **Mở**: `Enter` mở các mục đã chọn. `Ctrl+Enter` mở thư mục trong thẻ mới, và `Shift+Enter` mở trong cửa sổ mới.
- **Mở bằng**: `Ctrl+O`. Chọn một ứng dụng trong danh sách ứng dụng cho loại tệp này.
- **Mở dòng lệnh tại đây**: `F4`. ARGVUS Files dùng thiết bị đầu cuối đầu tiên nó tìm thấy, theo thứ tự này: `argvus terminal`, `xdg-terminal-exec`, `kitty`, `foot`, `alacritty`, `ghostty`, `wezterm`, `gnome-terminal`, `konsole` và `xterm`.
- **Xem trước**: chọn một tệp và nhấn `Space`. Tệp văn bản hiển thị 128 KiB đầu tiên. Thư mục hiển thị số tệp, số thư mục và kích thước.
- **Thuộc tính**: nhấn `Alt+Enter`. Trang hiển thị thông tin và ngày của mục. Với tệp, trang còn hiển thị **Chủ sở hữu và nhóm** và **Quyền**, chia thành **Đọc**, **Ghi** và **Thực thi** cho **Chủ sở hữu**, **Nhóm** và **Người khác**. Nhấn **Tính** để lấy tổng kiểm **SHA-256**.

### Tìm kiếm và đường dẫn nhập tay

- `Ctrl+F` tìm trong thư mục đang mở. `Ctrl+Shift+F` tìm trong thư mục và các thư mục con của nó.
- Tìm kiếm hiển thị tối đa 5000 tệp. Hãy nhập thêm tên khi nó báo có quá nhiều kết quả.
- `Ctrl+L` cho phép nhập đường dẫn. Khi danh sách đang có tiêu điểm, `/` hoặc `~` cũng bắt đầu nhập đường dẫn.

## Tạo, đổi tên và sao chép

- **Thư mục mới**: `Ctrl+Shift+N`, rồi **Tên thư mục:**. **Tệp mới**: `Ctrl+Alt+N`, rồi **Tên tệp:**.
- Tên không dùng được sẽ hiển thị **Không thể dùng tên này**. Tên đã có sẽ hiển thị **Tên này đã được dùng**.
- **Đổi tên**: `F2`. Với một tệp, nhập **Tên mới:**.

### Đổi tên nhiều tệp

Chọn nhiều tệp rồi nhấn `F2`. Trang có ba ô:

- **Tìm**: đoạn văn bản cần tìm trong mỗi tên.
- **Thay bằng**: đoạn văn bản thay thế nó.
- **Tên mới**: một mẫu. `{name}` là tên cũ không có phần mở rộng, còn `{n}` là số thứ tự của tệp, bắt đầu từ 1. Lặp lại ký tự `n` để thêm số 0 đệm: `{nnn}` cho `001`.

Phần mở rộng được giữ nguyên. Trang hiển thị tên mới của từng tệp trước khi áp dụng. Tên không dùng được, hoặc tên mà hai tệp sẽ trùng nhau, sẽ bị từ chối và không được áp dụng.

### Sao chép, cắt, dán và liên kết

- **Sao chép** `Ctrl+C`, **Cắt** `Ctrl+X`, **Dán** `Ctrl+V`.
- **Dán dưới dạng liên kết**: `Ctrl+Shift+V`. **Nhân đôi**: `Ctrl+Shift+D`. **Sao chép đường dẫn**: `Ctrl+Shift+C`.
- Bảng nhớ tạm dùng các định dạng của trình quản lý tệp GNOME và KDE.

### Xung đột tên

Khi thư mục đích đã có tệp cùng tên, trang **“{name}” đã tồn tại trong thư mục này** đưa ra các lựa chọn **Thay thế**, **Bỏ qua**, **Giữ cả hai** (tệp mới được đặt tên như `name (1)`) và **Hủy**. Khi thư mục đã có cùng tên, lựa chọn là **Gộp**, tức là hợp nhất hai thư mục. Đánh dấu **Làm như vậy với các mục sau** để dùng cùng câu trả lời cho các mục còn lại.

## Thao tác, lỗi và hàng đợi

Sao chép, di chuyển, xóa và các thao tác tương tự chạy lần lượt trong một hàng đợi. Mỗi thao tác có một dòng hiển thị tiến độ và một nút để hủy.

Khi đóng cửa sổ còn thao tác chưa xong, trước tiên sẽ hỏi **Thao tác chưa xong: {count}. Dừng và đóng cửa sổ?**.

Khi một tệp bị lỗi, một thông báo ngắn nêu lý do sẽ hiển thị, ví dụ **Không đủ dung lượng** hoặc **Bạn không có quyền**. Khi nhiều tệp bị lỗi, trang **Tệp có vấn đề** sẽ mở ra, liệt kê từng tệp và lý do.

## Thùng rác

- **Chuyển vào thùng rác**: `Delete`. Các tệp vẫn nằm trong thùng rác cho đến khi bạn dọn sạch nó.
- **Thùng rác** trong danh sách bên hiển thị thùng rác. Chọn một mục và chọn **Khôi phục** để đưa nó về đúng chỗ cũ.
- **Dọn sạch thùng rác** hỏi trước: **Xóa vĩnh viễn các mục trong thùng rác ({count})? Không thể hoàn tác.**
- **Xóa vĩnh viễn**: `Shift+Delete`. Trước tiên hỏi **Xóa vĩnh viễn “{name}”? Không thể hoàn tác.**.

## Hoàn tác và làm lại

- `Ctrl+Z` (**Hoàn tác**) và `Ctrl+Shift+Z` hoặc `Ctrl+Y` (**Làm lại**). Lịch sử giữ 100 bước khi cửa sổ đang mở.
- Hoàn tác một lần di chuyển hoặc đổi tên sẽ đưa các tệp trở về chỗ cũ. Hoàn tác một lần sao chép, liên kết, nén hoặc giải nén sẽ chuyển các tệp mới vào thùng rác. Hoàn tác một lần chuyển vào thùng rác sẽ khôi phục chúng.
- Xóa vĩnh viễn và **Dọn sạch thùng rác** không thể hoàn tác.

## Nén và giải nén

- **Nén**: `Ctrl+Alt+C`, cho các tệp trong cùng một thư mục. Nhập **Tên tệp nén:**. Tên phải kết thúc bằng `zip`, `tar.zst`, `tar.gz`, `tar.xz` hoặc `7z`. Lệnh này không dùng được khi tìm kiếm trong các thư mục con.
- **Giải nén tại đây**: `Ctrl+Alt+E`. Lệnh này khả dụng khi mọi tệp đã chọn đều là tệp nén. ARGVUS Files đọc tệp nén bằng `bsdtar` (từ `libarchive`). Tệp nén chỉ có một mục sẽ đặt mục đó vào thư mục. Các tệp nén khác được giải nén vào một thư mục có tên theo tệp nén. Tên đã có sẽ được thêm số, ví dụ `name (1)`.

## Biểu tượng

ARGVUS Files có các hình vẽ riêng, được lưu trong `/usr/share/argvus/files/icons/` thành ba bộ:

- Các hình vẽ **tối** và **sáng** có màu. Nền giao diện sáng dùng bộ sáng, còn nền giao diện tối dùng bộ tối.
- Các hình vẽ **biểu tượng** cho danh sách bên và các nút. Danh sách bên vẽ chúng bằng màu nhấn của giao diện, còn các nút dùng màu chữ. Cả hai đều theo giao diện.

Thư mục nhận hình vẽ theo tên của nó:

- Thư mục cá nhân của bạn có hình vẽ riêng, cũng như **Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**, **Templates** và **Public**, theo ngôn ngữ hệ thống của bạn.
- Các tên phổ biến có hình vẽ riêng. `Projects` hiển thị `folder-projects`, `.git` hiển thị `folder-git`, `Scripts` hoặc `bin` hiển thị `folder-scripts`, `Notes` hiển thị `folder-notes`, và `Backups` hiển thị `folder-backup`.
- Thư mục không đọc được sẽ hiện ổ khóa. Liên kết mềm trỏ tới thư mục và thư mục ẩn có hình vẽ riêng. Mọi thư mục khác hiển thị hình vẽ thư mục thường.

Tệp nhận hình vẽ theo loại của nó. PDF, tệp nén, tệp mã nguồn hoặc phông chữ đều có hình vẽ riêng, cũng như liên kết mềm bị hỏng.

Khi thiếu hình vẽ, ARGVUS Files dùng biểu tượng của chủ đề biểu tượng hệ thống. Ảnh hiển thị ảnh thu nhỏ.

## Màu thư mục

Màu thư mục chỉ thay đổi hình vẽ của thư mục đó. Các chương trình khác không thấy nó.

### Đặt màu cho một hoặc nhiều thư mục

1. Chọn các thư mục. Nhấp chuột phải vào chúng, hoặc nhấn `F1` và tìm lệnh. Chọn **Màu của thư mục này**.
2. Trên trang màu, màu hiện tại được chọn. Chọn một màu và các thư mục sẽ đổi ngay.

### Đặt màu cho tất cả thư mục

Mở trình đơn cửa sổ và chọn **Màu của mọi thư mục**, hoặc tìm bằng `F1`. Trang này giống nhau. Nó áp dụng cho mọi thư mục chưa có màu riêng.

### Trang màu

Trang có **Mặc định**, **Màu của giao diện** (màu nhấn của giao diện ARGVUS của bạn), **Xanh dương**, **Xanh lơ**, **Xanh lá**, **Vàng**, **Cam**, **Đỏ**, **Hồng**, **Tím**, **Nâu** và **Xám**. **Mặc định** bỏ lựa chọn.

Di chuyển giữa các màu bằng phím mũi tên và nhấn `Enter`, hoặc nhấp vào một màu. Trang đóng lại khi bạn chọn.

Gợi ý của **Màu của thư mục này** là **Chỉ cho các thư mục đã chọn. Mặc định theo màu của mọi thư mục.** Gợi ý của **Màu của mọi thư mục** là **Cho mọi thư mục không có màu riêng. Mặc định cho mỗi loại thư mục màu của nó.**

### Màu nào có hiệu lực

Một thư mục hiển thị màu đầu tiên trong các màu sau đây được đặt:

1. Màu riêng của nó.
2. Màu của tất cả thư mục.
3. Màu được vẽ sẵn của nó.

### Điều gì xảy ra với màu

- **Đổi tên hoặc di chuyển** trong ARGVUS Files: màu đi theo thư mục và các thư mục bên trong nó.
- **Hoàn tác** một lần đổi tên hoặc di chuyển: màu cũng được trả lại.
- **Chuyển vào thùng rác**: màu được giữ lại và quay lại khi thư mục được khôi phục.
- **Xóa vĩnh viễn**: màu bị xóa.
- **Sao chép**: bản sao không nhận màu.
- **Chương trình khác** di chuyển hoặc đổi tên thư mục: màu vẫn gắn với đường dẫn cũ, nên thư mục hiển thị màu của mọi thư mục hoặc màu được vẽ sẵn.

Màu được lưu trong `$XDG_STATE_HOME/argvus/files/folder-colors.toml` (mặc định là `~/.local/state/argvus/files/folder-colors.toml`). Các cửa sổ đang mở khác sẽ thấy thay đổi khi mở lại. Trình chọn tệp dùng cùng các màu này.

## Trình chọn tệp

Các ứng dụng mở trình chọn khi chúng yêu cầu một tệp qua cổng portal. Bạn không tự khởi động nó.

- **Mở** một hoặc nhiều tệp hoặc một thư mục, hoặc **lưu** một tệp với **Tên:**, hoặc lưu nhiều tệp cùng lúc.
- Danh sách **Hiển thị:** chứa các bộ lọc theo mẫu hoặc theo loại. Ứng dụng có thể thêm hộp kiểm và trình đơn bên dưới danh sách.
- **Mở chỉ để đọc** xuất hiện khi mở tệp.
- Lưu đè lên một tên đã có sẽ hỏi **“{name}” đã tồn tại. Thay thế?** với **Thay thế** và **Hủy**. Khi lưu nhiều tệp, tên đã có sẽ được thêm số, ví dụ `name (1)`.
- Trình chọn hiển thị các vị trí của trình quản lý tệp, trừ **Thùng rác** và các ổ đĩa chưa gắn. Nó có cùng tìm kiếm, chế độ xem, tệp ẩn, sắp xếp, biểu tượng và màu thư mục.

| Phím | Hành động |
|---|---|
| `Ctrl+Enter` | Chọn các tệp đã chọn |
| `Escape` | Đóng câu hỏi hoặc đường dẫn trước, sau đó xóa tìm kiếm, rồi đóng trình chọn |
| `Ctrl+L` | Nhập đường dẫn |
| `Ctrl+F` | Tìm trong thư mục |
| `Ctrl+H` | Hiện hoặc ẩn tệp ẩn |
| `Ctrl+G` | Chuyển giữa danh sách và lưới |
| `Ctrl+Shift+N` | Thư mục mới |
| `Alt+Up`, `Alt+Left`, `Alt+Right`, `Alt+Home` | Thư mục cha, quay lại, tiến tới, thư mục cá nhân |
| `Backspace` | Thư mục cha, khi danh sách đang có tiêu điểm |
| `/`, `~` | Nhập đường dẫn, khi danh sách đang có tiêu điểm |
| `F5` | Đọc lại thư mục |
| `Down` | Rời ô tìm kiếm để sang danh sách tệp |

### Dùng trình chọn ARGVUS cho các ứng dụng

Môi trường ARGVUS ưu tiên trình chọn này, với GTK là phương án dự phòng:

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

Để quay lại trình chọn GTK, hãy tạo `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Tệp này thay thế tệp hệ thống, vì vậy nó phải chứa toàn bộ cấu hình:

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Sau đó chạy `systemctl --user restart xdg-desktop-portal`.

## Trình quản lý tệp mặc định

1. Mở **Trung tâm điều khiển**, rồi **Ứng dụng mặc định**.
2. Chọn danh mục **Trình quản lý tệp**.
3. Chọn **ARGVUS Files**.

Danh mục liệt kê **superfile** đầu tiên. ARGVUS Files không đăng ký `org.freedesktop.FileManager1`, nên các ứng dụng không thể yêu cầu nó hiển thị một tệp. Để làm việc đó, dùng `argvus-files --select FILE`.

## Dòng lệnh

```bash
argvus-files [PATH]...
argvus-files --select FILE
argvus-files --split DIR1 DIR2
argvus-files --completions zsh
```

| Tùy chọn | Hành động |
|---|---|
| `PATH` | Một thư mục, một tệp hoặc một địa chỉ như `trash:///` hoặc `sftp://host/`. Mỗi đường dẫn mở trong một thẻ |
| `-s`, `--select` | Mở thư mục của mỗi đường dẫn với tệp được chọn |
| `--split` | Mở hai thư mục đầu tiên cạnh nhau |
| `--completions SHELL` | In ra tập lệnh tự hoàn thành của một shell |
| `-h`, `--help` | Hiển thị trợ giúp |
| `-V`, `--version` | Hiển thị phiên bản |

Khi không có đường dẫn, thư mục cá nhân được mở. Hoặc, nếu **Mở lại các thẻ gần nhất** đang bật, các thư mục của cửa sổ cuối cùng vẫn còn tồn tại sẽ được mở. Đường dẫn không phải là một tệp có sẵn sẽ được mở như một thư mục.

Chương trình trình chọn chỉ chấp nhận `-h` và `-V`: `/usr/lib/xdg-desktop-portal-argvus --help`.

## Phím tắt

Phím đầu tiên của mỗi dòng là phím mà các trình đơn hiển thị. Các phím tác động lên tệp sẽ không làm gì khi một ô nhập văn bản đang nhận bàn phím.

### Mở và xem

| Phím | Hành động |
|---|---|
| `Enter` | Mở các mục đã chọn |
| `Ctrl+Enter` | Mở trong thẻ mới |
| `Shift+Enter` | Mở trong cửa sổ mới |
| `Ctrl+O` | Mở bằng |
| `Space` | Xem trước |
| `Alt+Enter` | Thuộc tính |
| `F4` | Mở dòng lệnh tại đây |
| `F1`, `Ctrl+Shift+P` | Lệnh và phím tắt |
| `Ctrl+H` | Tệp ẩn |
| `Ctrl+G` | Danh sách hoặc lưới |
| `Ctrl+Plus`, `Ctrl+=`, `Ctrl+KP_Add` | Lớn hơn |
| `Ctrl+Minus`, `Ctrl+KP_Subtract` | Nhỏ hơn |
| `Ctrl+0`, `Ctrl+KP_0` | Kích thước thường |
| `F9` | Danh sách bên |
| `F5`, `Ctrl+R` | Làm mới |

### Di chuyển

| Phím | Hành động |
|---|---|
| `Alt+Left`, `Alt+Right` | Quay lại, tiến tới |
| `Alt+Up` | Thư mục cha |
| `Alt+Home` | Thư mục cá nhân |
| `Ctrl+L` | Nhập đường dẫn |
| `Ctrl+F` | Tìm trong thư mục |
| `Ctrl+Shift+F` | Tìm trong các thư mục con |
| `Backspace` | Thư mục cha, khi danh sách đang có tiêu điểm |
| `/`, `~` | Bắt đầu nhập đường dẫn, khi danh sách đang có tiêu điểm |

### Thẻ, cửa sổ và khung

| Phím | Hành động |
|---|---|
| `Ctrl+T` | Thẻ mới |
| `Ctrl+W` | Đóng thẻ |
| `Ctrl+Shift+T` | Mở lại thẻ đã đóng |
| `Ctrl+Tab`, `Ctrl+Page_Down` | Thẻ kế tiếp |
| `Ctrl+Shift+Tab`, `Ctrl+Page_Up` | Thẻ trước |
| `Ctrl+N` | Cửa sổ mới |
| `F3` | Hai khung |
| `F6` | Khung kia |
| `Shift+F5` | Sao chép sang khung kia |
| `Shift+F6` | Chuyển sang khung kia |
| `Ctrl+Q` | Đóng cửa sổ |

### Tạo và thay đổi tệp

| Phím | Hành động |
|---|---|
| `Ctrl+Shift+N` | Thư mục mới |
| `Ctrl+Alt+N` | Tệp mới |
| `F2` | Đổi tên |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V` | Cắt, sao chép, dán |
| `Ctrl+Shift+V` | Dán dưới dạng liên kết |
| `Ctrl+Shift+D` | Nhân đôi |
| `Ctrl+Shift+C` | Sao chép đường dẫn |
| `Ctrl+D` | Thêm hoặc bỏ khỏi mục yêu thích |
| `Delete`, `KP_Delete` | Chuyển vào thùng rác |
| `Shift+Delete`, `Shift+KP_Delete` | Xóa vĩnh viễn |
| `Ctrl+Alt+C` | Nén |
| `Ctrl+Alt+E` | Giải nén tại đây |
| `Ctrl+Z` | Hoàn tác |
| `Ctrl+Shift+Z`, `Ctrl+Y` | Làm lại |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Chọn tất cả, bỏ chọn, đảo ngược lựa chọn |
| `Menu`, `Shift+F10` | Trình đơn ngữ cảnh |

`Escape` đóng thứ đang mở theo thứ tự này: một câu hỏi, một trang, đường dẫn hoặc tìm kiếm, thông báo, rồi đến lựa chọn. Nó không bao giờ đóng cửa sổ.

## Nơi lưu dữ liệu

```text
$XDG_STATE_HOME/argvus/files/manager.toml        (mặc định: ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml        (mặc định: ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml  (mặc định: ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks               (mặc định: ~/.config/gtk-3.0/bookmarks)
```

- `manager.toml` lưu chế độ xem, tệp ẩn, thư mục trước, thu phóng, danh sách bên, sắp xếp, các thư mục của những thẻ gần nhất và **Mở lại các thẻ gần nhất**.
- `chooser.toml` lưu chế độ xem của trình chọn, tệp ẩn, sắp xếp và thư mục cuối cùng.
- `folder-colors.toml` lưu màu thư mục.
- `gtk-3.0/bookmarks` lưu mục yêu thích.

Kích thước cửa sổ không được lưu, vì trình kết hợp (compositor) quyết định kích thước đó.

## Phụ thuộc

Bắt buộc: `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` và `xdg-desktop-portal`.

Tùy chọn: `argvus` (giao diện và ngôn ngữ ARGVUS, và `argvus files`) và `gvfs` (thùng rác, thiết bị và các vị trí mạng).

## Giới hạn

- Lịch sử hoàn tác có 100 bước và chỉ được giữ khi cửa sổ đang mở.
- Tìm kiếm hiển thị tối đa 5000 tệp. Xem trước văn bản hiển thị 128 KiB đầu tiên.
- Xóa vĩnh viễn không thể hoàn tác.
- Các ứng dụng không dùng portal giữ hộp thoại tệp riêng của chúng.

## Xử lý sự cố

- **Thiếu thùng rác, thiết bị hoặc vị trí mạng**: cài `gvfs`. Nếu không có nó, thùng rác hiển thị **Không thể đọc thùng rác**, còn các vị trí này hiển thị **Không thể dùng tệp ở vị trí này nếu thiếu thư mục GVfs**.
- **Chuyển vào thùng rác hiển thị "Vị trí này không có thùng rác. Không có gì bị xóa."**: cài `gvfs`.
- **Mở dòng lệnh tại đây hiển thị "Không thể mở dòng lệnh"**: không có thiết bị đầu cuối nào trong danh sách được cài. Hãy cài một cái, chẳng hạn `kitty` hoặc `foot`.
- **Mở hiển thị "Không có ứng dụng nào mở: {name}"**: chưa đặt ứng dụng cho loại tệp này. Dùng **Mở bằng**.
- **Một thư mục hiển thị "Thư mục của tệp này không tồn tại"**: tệp đã bị di chuyển hoặc xóa.
- **Một thay đổi hiển thị "Bạn không thể ghi vào đây" hoặc "Đĩa chỉ cho phép đọc"**: kiểm tra quyền của thư mục, hoặc của đĩa.
- **Một ứng dụng hiển thị hộp thoại riêng của nó**: ứng dụng đó không dùng portal nên không dùng trình chọn ARGVUS. Kiểm tra xem `xdg-desktop-portal` có đang chạy không.
- **GTK mở thay vì trình chọn ARGVUS**: kiểm tra `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Khi tệp này tồn tại, nó thay thế cài đặt hệ thống.
- **Một thư mục mất màu sau khi chương trình khác di chuyển nó**: màu vẫn gắn với đường dẫn cũ. Hãy chọn lại màu.
