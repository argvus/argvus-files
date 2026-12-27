---
title: ARGVUS Files
description: Menjelajah, membuka dan mengubah berkas dan folder, memilih berkas untuk aplikasi, serta memberi warna pada folder.
---

# ARGVUS Files

ARGVUS Files adalah pengelola berkas dari desktop ARGVUS. Aplikasi ini juga menyediakan pemilih berkas, yaitu jendela yang ditampilkan aplikasi saat membuka atau menyimpan berkas. Keduanya hanya berjalan di komputer Anda.

ARGVUS Files adalah proyek mandiri. Aplikasi ini bekerja tanpa desktop ARGVUS. Dengan paket `argvus`, aplikasi ini memakai tema dan bahasa ARGVUS, dan `argvus files` menjalankannya.

Paket ini memiliki dua program:

- **Pengelola berkas**, `argvus-files`. Setiap kali dijalankan, membuka jendelanya sendiri.
- **Pemilih berkas**, `xdg-desktop-portal-argvus`. Anda tidak perlu menjalankannya. Aplikasi akan menjalankannya saat meminta berkas.

## Menjalankan pengelola berkas

Buka **ARGVUS Files** dari menu aplikasi, atau jalankan salah satu perintah berikut di terminal:

```bash
argvus-files                      # folder rumah
argvus files                      # sama, dengan paket argvus
```

Opsi lainnya ada di [Baris perintah](#baris-perintah).

## Jendela

- **Daftar samping**: berurutan, **Terkini**, **Folder rumah**, folder umum yang ada (**Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**), **Tempat sampah**, lalu judul **Favorit** dan judul **Perangkat**. **Sistem berkas** adalah entri pertama di bawah **Perangkat**, diikuti volume yang terpasang. Tekan `F9` (**Daftar samping**) untuk menampilkan atau menyembunyikannya.
- **Favorit**: `Ctrl+D` (**Tambahkan atau hapus dari favorit**) berlaku untuk folder yang dipilih, atau untuk folder yang terbuka jika tidak ada satu folder pun yang dipilih. Favorit dibagikan dengan aplikasi GTK.
- **Bilah lokasi**: `Alt+Left` dan `Alt+Right` untuk mundur dan maju, `Alt+Up` untuk ke **Folder di atas**, dan `Alt+Home` untuk ke folder rumah.
- **Tab**: `Ctrl+T` (**Tab baru**), `Ctrl+W` (**Tutup tab**), `Ctrl+Shift+T` (**Buka lagi tab yang ditutup**). `Ctrl+Tab` dan `Ctrl+Page_Down` ke tab berikutnya, `Ctrl+Shift+Tab` dan `Ctrl+Page_Up` ke tab sebelumnya.
- **Dua panel**: `F3` (**Dua panel**) membagi jendela, dan `F6` (**Panel lain**) berpindah di antara panel. `Shift+F5` dan `Shift+F6` menyalin atau memindahkan berkas yang dipilih ke panel lain.
- **Baris status**: menampilkan **Item: {count}**, **Dipilih: {count}**, dan ruang kosong pada disk.

### Daftar, kisi, pengurutan dan perbesaran

- `Ctrl+G` berpindah antara daftar dan kisi.
- Daftar memiliki kolom **Nama**, **Ukuran**, **Jenis** dan **Diubah**. Pencarian menambahkan **Lokasi**. Klik judul kolom untuk mengurutkan berdasarkan kolom itu.
- Tampilan memiliki lima ukuran perbesaran. `Ctrl+Plus` (**Lebih besar**), `Ctrl+Minus` (**Lebih kecil**) dan `Ctrl+0` (**Ukuran normal**) mengubahnya.
- `Ctrl+H` (**Berkas tersembunyi**) menampilkan atau menyembunyikan berkas tersembunyi. **Folder lebih dulu** adalah sakelar di menu jendela.

### Menu jendela, menu konteks dan daftar perintah

Menu jendela memiliki **Tab baru**, **Jendela baru**, **Folder baru**, **Berkas baru**, **Urungkan**, **Ulangi**, sakelar tampilan, item perbesaran, **Warna semua folder**, **Buka terminal di sini**, **Perintah dan pintasan**, dan **Tentang**. Sakelar **Buka lagi tab terakhir** juga ada di sana.

Klik kanan pada berkas atau folder, atau tekan `Menu` atau `Shift+F10`, untuk membuka menu konteks. Menu ini menampilkan perintah yang sesuai dengan pilihan Anda. Folder menampilkan **Buka di tab baru**, **Buka di jendela baru**, dan **Warna folder ini**. Item di tempat sampah menampilkan **Pulihkan**, **Hapus permanen**, dan **Properti**.

Tekan `F1` atau `Ctrl+Shift+P` untuk daftar perintah. Ketik untuk menyaring daftar, `Enter` menjalankan perintah yang dipilih, dan `Down` berpindah dari pencarian ke daftar.

## Membuka, pratinjau dan memeriksa

- **Buka**: `Enter` membuka item yang dipilih. `Ctrl+Enter` membuka folder di tab baru, dan `Shift+Enter` di jendela baru.
- **Buka dengan**: `Ctrl+O`. Pilih aplikasi dari daftar aplikasi untuk jenis berkas ini.
- **Buka terminal di sini**: `F4`. ARGVUS Files memakai terminal pertama yang ditemukan, dengan urutan: `argvus terminal`, `xdg-terminal-exec`, `kitty`, `foot`, `alacritty`, `ghostty`, `wezterm`, `gnome-terminal`, `konsole`, dan `xterm`.
- **Pratinjau**: pilih berkas lalu tekan `Space`. Berkas teks menampilkan 128 KiB pertamanya. Folder menampilkan jumlah berkas, jumlah folder, dan ukurannya.
- **Properti**: tekan `Alt+Enter`. Halaman ini menampilkan fakta dan tanggal item. Untuk berkas, halaman ini juga menampilkan **Pemilik dan grup** dan **Izin**, yang dibagi menjadi **Baca**, **Tulis** dan **Jalankan** untuk **Pemilik**, **Grup** dan **Lainnya**. Tekan **Hitung** untuk mendapatkan checksum **SHA-256**.

### Pencarian dan jalur yang diketik

- `Ctrl+F` mencari di folder yang terbuka. `Ctrl+Shift+F` mencari di folder dan subfoldernya.
- Pencarian menampilkan paling banyak 5000 berkas. Ketik lebih banyak bagian nama jika muncul pesan hasil terlalu banyak.
- `Ctrl+L` mengetik jalur. Saat daftar memiliki fokus, `/` atau `~` juga memulai pengetikan jalur.

## Membuat, mengganti nama dan menyalin

- **Folder baru**: `Ctrl+Shift+N`, lalu **Nama folder:**. **Berkas baru**: `Ctrl+Alt+N`, lalu **Nama berkas:**.
- Nama yang tidak bisa dipakai menampilkan **Nama ini tidak dapat dipakai**. Nama yang sudah dipakai menampilkan **Nama ini sudah dipakai**.
- **Ganti nama**: `F2`. Untuk satu berkas, ketik **Nama baru:**.

### Mengganti nama beberapa berkas

Pilih beberapa berkas lalu tekan `F2`. Halaman ini memiliki tiga kolom:

- **Cari**: teks yang dicari di setiap nama.
- **Ganti dengan**: teks yang menggantikannya.
- **Nama baru**: templat. `{name}` adalah nama lama tanpa ekstensi, dan `{n}` adalah nomor berkas, mulai dari 1. Ulangi `n` untuk memberi angka nol di depan: `{nnn}` menghasilkan `001`.

Ekstensi tetap. Halaman ini menampilkan nama baru setiap berkas sebelum Anda menerapkannya. Nama yang tidak bisa dipakai, atau yang akan dipakai bersama oleh dua berkas, ditolak dan tidak diterapkan.

### Salin, potong, tempel dan tautan

- **Salin** `Ctrl+C`, **Potong** `Ctrl+X`, **Tempel** `Ctrl+V`.
- **Tempel sebagai tautan**: `Ctrl+Shift+V`. **Gandakan**: `Ctrl+Shift+D`. **Salin lokasi**: `Ctrl+Shift+C`.
- Papan klip memakai format pengelola berkas GNOME dan KDE.

### Konflik nama

Saat folder tujuan sudah memiliki berkas dengan nama yang sama, halaman **“{name}” sudah ada di folder ini** menawarkan **Ganti**, **Lewati**, **Simpan keduanya** (berkas baru mendapat nama seperti `name (1)`), dan **Batal**. Jika nama folder sama, pilihannya adalah **Gabungkan**, yang menggabungkan keduanya. Centang **Lakukan hal yang sama untuk berikutnya** untuk memakai jawaban ini untuk sisanya.

## Operasi, galat dan antrean

Salinan, pemindahan, penghapusan, dan pekerjaan serupa berjalan satu per satu dalam antrean. Setiap operasi memiliki baris dengan kemajuannya dan tombol untuk membatalkannya.

Menutup jendela yang masih memiliki pekerjaan belum selesai akan menanyakan terlebih dahulu **Operasi belum selesai: {count}. Hentikan dan tutup jendela?**

Jika satu berkas gagal, muncul pesan singkat dengan alasannya, seperti **Ruang tidak cukup** atau **Anda tidak memiliki izin**. Jika beberapa berkas gagal, halaman **Berkas bermasalah** terbuka dan mencantumkan setiap berkas beserta alasannya.

## Tempat sampah

- **Pindahkan ke tempat sampah**: `Delete`. Berkas tetap berada di tempat sampah sampai Anda mengosongkannya.
- **Tempat sampah** di daftar samping menampilkan tempat sampah. Pilih item lalu pilih **Pulihkan** untuk mengembalikannya ke tempatnya.
- **Kosongkan tempat sampah** menanyakan terlebih dahulu: **Hapus permanen item di tempat sampah ({count})? Ini tidak dapat diurungkan.**
- **Hapus permanen**: `Shift+Delete`. Pertama-tama menanyakan **Hapus “{name}” secara permanen? Ini tidak dapat diurungkan.**

## Mengurungkan dan mengulangi

- `Ctrl+Z` (**Urungkan**) dan `Ctrl+Shift+Z` atau `Ctrl+Y` (**Ulangi**). Riwayat menyimpan 100 langkah selama jendela terbuka.
- Mengurungkan pemindahan atau penggantian nama akan mengembalikan berkas. Mengurungkan salinan, tautan, kompresi, atau ekstraksi akan memindahkan berkas baru ke tempat sampah. Mengurungkan pemindahan ke tempat sampah akan memulihkannya.
- Penghapusan permanen dan **Kosongkan tempat sampah** tidak dapat dikurungkan.

## Kompres dan ekstrak

- **Kompres**: `Ctrl+Alt+C`, untuk berkas dalam satu folder. Ketik **Nama arsip:**. Nama harus berakhir dengan `zip`, `tar.zst`, `tar.gz`, `tar.xz`, atau `7z`. Fitur ini tidak tersedia dalam pencarian di subfolder.
- **Ekstrak di sini**: `Ctrl+Alt+E`. Fitur ini tersedia saat setiap berkas yang dipilih adalah arsip. ARGVUS Files membaca arsip dengan `bsdtar` (dari `libarchive`). Arsip yang hanya berisi satu item akan menempatkan item itu di folder. Arsip lain diekstrak ke folder yang dinamai sesuai nama arsip. Nama yang sudah dipakai mendapat nomor, seperti `name (1)`.

## Ikon

ARGVUS Files memiliki gambarnya sendiri, disimpan di `/usr/share/argvus/files/icons/` dalam tiga set:

- Gambar berwarna **dark** dan **light**. Latar tema terang memakai set light, dan latar tema gelap memakai set dark.
- Gambar **symbolic** untuk daftar samping dan tombol. Daftar samping menggambarnya dengan warna aksen tema, dan tombol dengan warna teks. Keduanya mengikuti tema.

Folder mendapatkan gambar dari namanya:

- Folder rumah Anda memiliki gambar sendiri, begitu juga **Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**, **Templates**, dan **Public**, dengan bahasa sistem Anda.
- Nama yang umum memiliki gambar sendiri. `Projects` menampilkan `folder-projects`, `.git` menampilkan `folder-git`, `Scripts` atau `bin` menampilkan `folder-scripts`, `Notes` menampilkan `folder-notes`, dan `Backups` menampilkan `folder-backup`.
- Folder yang tidak bisa dibaca menampilkan gembok. Tautan simbolik ke folder dan folder tersembunyi juga memiliki gambar sendiri. Folder lain menampilkan gambar folder biasa.

Berkas mendapatkan gambar sesuai jenisnya. PDF, arsip, berkas sumber, atau font memiliki gambar sendiri, begitu juga tautan simbolik yang rusak.

Jika gambar tidak ada, ARGVUS Files memakai ikon dari tema ikon sistem. Gambar menampilkan pratinjau kecil.

## Warna folder

Warna folder hanya mengubah gambar folder itu. Program lain tidak melihatnya.

### Memberi warna pada satu atau beberapa folder

1. Pilih folder. Klik kanan padanya, atau tekan `F1` lalu cari perintahnya. Pilih **Warna folder ini**.
2. Pada halaman warna, warna saat ini dipilih. Pilih warna, dan folder akan langsung berubah.

### Memberi warna pada semua folder

Buka menu jendela dan pilih **Warna semua folder**, atau cari dengan `F1`. Halamannya sama. Warna ini berlaku untuk setiap folder yang tidak memiliki warnanya sendiri.

### Halaman warna

Halaman ini menawarkan **Bawaan**, **Warna tema** (aksen tema ARGVUS), **Biru**, **Sian**, **Hijau**, **Kuning**, **Oranye**, **Merah**, **Merah muda**, **Ungu**, **Cokelat**, dan **Abu-abu**. **Bawaan** menghapus pilihan.

Pindah di antara warna dengan tombol panah lalu tekan `Enter`, atau klik warna. Halaman ditutup setelah Anda memilih.

Petunjuk **Warna folder ini** berbunyi **Hanya untuk folder yang dipilih. Bawaan mengikuti warna semua folder.** Petunjuk **Warna semua folder** berbunyi **Untuk semua folder tanpa warna sendiri. Bawaan memberi setiap jenis folder warnanya.**

### Warna mana yang berlaku

Folder menampilkan warna pertama yang diatur dari daftar berikut:

1. Warna folder itu sendiri.
2. Warna semua folder.
3. Warna gambarnya.

### Apa yang terjadi pada warna

- **Ganti nama atau pindahkan** di ARGVUS Files: warna ikut dengan folder dan folder di dalamnya.
- **Urungkan** penggantian nama atau pemindahan: warna juga kembali.
- **Pindahkan ke tempat sampah**: warna tetap disimpan, dan kembali saat folder dipulihkan.
- **Hapus permanen**: warna dihapus.
- **Salin**: salinannya tidak mendapat warna.
- **Program lain** memindahkan atau mengganti nama folder: warna tetap pada jalur lama, sehingga folder menampilkan warna semua folder atau warna gambarnya.

Warna disimpan di `$XDG_STATE_HOME/argvus/files/folder-colors.toml` (secara default `~/.local/state/argvus/files/folder-colors.toml`). Jendela lain yang terbuka menampilkan perubahan saat dibuka kembali. Pemilih berkas juga memakai warna yang sama.

## Pemilih berkas

Aplikasi membuka pemilih saat meminta berkas melalui portal. Anda tidak perlu menjalankannya secara manual.

- **Buka** satu atau beberapa berkas atau folder, atau **simpan** satu berkas dengan **Nama:**, atau beberapa berkas sekaligus.
- Daftar **Tampilkan:** berisi filter, berdasarkan pola atau jenis. Aplikasi mungkin menambahkan kotak centang dan menu di bawah daftar.
- **Buka hanya-baca** muncul saat Anda membuka berkas.
- Menyimpan di atas nama yang sudah dipakai akan menanyakan **“{name}” sudah ada. Ganti?** dengan **Ganti** dan **Batal**. Menyimpan beberapa berkas memberi nomor pada nama yang sudah dipakai, seperti `name (1)`.
- Pemilih menampilkan lokasi pengelola berkas, kecuali **Tempat sampah** dan volume yang tidak terpasang. Pemilih memiliki pencarian, tampilan, berkas tersembunyi, pengurutan, gambar, dan warna folder yang sama.

| Tombol | Aksi |
|---|---|
| `Ctrl+Enter` | Pilih berkas yang dipilih |
| `Escape` | Tutup pertanyaan atau jalur dulu, lalu hapus pencarian, lalu tutup pemilih |
| `Ctrl+L` | Ketik jalur |
| `Ctrl+F` | Cari di folder |
| `Ctrl+H` | Tampilkan atau sembunyikan berkas tersembunyi |
| `Ctrl+G` | Pindah antara daftar dan kisi |
| `Ctrl+Shift+N` | Folder baru |
| `Alt+Up`, `Alt+Left`, `Alt+Right`, `Alt+Home` | Folder di atas, mundur, maju, folder rumah |
| `Backspace` | Folder di atas, saat daftar memiliki fokus |
| `/`, `~` | Ketik jalur, saat daftar memiliki fokus |
| `F5` | Baca ulang folder |
| `Down` | Keluar dari pencarian ke daftar berkas |

### Membuat pemilih ARGVUS menjadi pilihan aplikasi

Desktop ARGVUS memilih pemilih ini terlebih dahulu, dengan GTK sebagai cadangan:

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

Untuk kembali ke pemilih GTK, buat `~/.config/xdg-desktop-portal/hyprland-portals.conf`. File ini menggantikan file sistem, jadi harus berisi seluruh konfigurasi:

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Lalu jalankan `systemctl --user restart xdg-desktop-portal`.

## Pengelola berkas bawaan

1. Buka **Pusat Kendali**, lalu **Aplikasi Bawaan**.
2. Pilih kategori **Pengelola Berkas**.
3. Pilih **ARGVUS Files**.

Kategori ini menampilkan **superfile** di urutan pertama. ARGVUS Files tidak mendaftarkan `org.freedesktop.FileManager1`, sehingga aplikasi tidak dapat memintanya menampilkan berkas. Untuk itu, gunakan `argvus-files --select FILE`.

## Baris perintah

```bash
argvus-files [PATH]...
argvus-files --select FILE
argvus-files --split DIR1 DIR2
argvus-files --completions zsh
```

| Opsi | Aksi |
|---|---|
| `PATH` | Folder, berkas, atau alamat seperti `trash:///` atau `sftp://host/`. Setiap item dibuka di tab |
| `-s`, `--select` | Membuka folder dari setiap jalur dengan berkas yang dipilih |
| `--split` | Membuka dua folder pertama berdampingan |
| `--completions SHELL` | Mencetak skrip pelengkapan untuk shell |
| `-h`, `--help` | Menampilkan bantuan |
| `-V`, `--version` | Menampilkan versi |

Tanpa jalur, folder rumah dibuka, atau, saat **Buka lagi tab terakhir** aktif, folder dari jendela terakhir yang masih ada. Jalur yang bukan berkas yang ada dibuka sebagai folder.

Program pemilih hanya menerima `-h` dan `-V`: `/usr/lib/xdg-desktop-portal-argvus --help`.

## Pintasan keyboard

Tombol pertama di setiap baris adalah tombol yang ditampilkan di menu. Tombol yang bekerja pada berkas tidak melakukan apa-apa saat kolom teks memakai keyboard.

### Buka dan tampilan

| Tombol | Aksi |
|---|---|
| `Enter` | Buka item yang dipilih |
| `Ctrl+Enter` | Buka di tab baru |
| `Shift+Enter` | Buka di jendela baru |
| `Ctrl+O` | Buka dengan |
| `Space` | Pratinjau |
| `Alt+Enter` | Properti |
| `F4` | Buka terminal di sini |
| `F1`, `Ctrl+Shift+P` | Perintah dan pintasan |
| `Ctrl+H` | Berkas tersembunyi |
| `Ctrl+G` | Daftar atau kisi |
| `Ctrl+Plus`, `Ctrl+=`, `Ctrl+KP_Add` | Lebih besar |
| `Ctrl+Minus`, `Ctrl+KP_Subtract` | Lebih kecil |
| `Ctrl+0`, `Ctrl+KP_0` | Ukuran normal |
| `F9` | Daftar samping |
| `F5`, `Ctrl+R` | Segarkan |

### Berpindah

| Tombol | Aksi |
|---|---|
| `Alt+Left`, `Alt+Right` | Mundur, maju |
| `Alt+Up` | Folder di atas |
| `Alt+Home` | Folder rumah |
| `Ctrl+L` | Tulis jalur |
| `Ctrl+F` | Cari di folder |
| `Ctrl+Shift+F` | Cari di subfolder |
| `Backspace` | Folder di atas, saat daftar memiliki fokus |
| `/`, `~` | Mulai jalur, saat daftar memiliki fokus |

### Tab, jendela dan panel

| Tombol | Aksi |
|---|---|
| `Ctrl+T` | Tab baru |
| `Ctrl+W` | Tutup tab |
| `Ctrl+Shift+T` | Buka lagi tab yang ditutup |
| `Ctrl+Tab`, `Ctrl+Page_Down` | Tab berikutnya |
| `Ctrl+Shift+Tab`, `Ctrl+Page_Up` | Tab sebelumnya |
| `Ctrl+N` | Jendela baru |
| `F3` | Dua panel |
| `F6` | Panel lain |
| `Shift+F5` | Salin ke panel lain |
| `Shift+F6` | Pindahkan ke panel lain |
| `Ctrl+Q` | Tutup jendela |

### Membuat dan mengubah berkas

| Tombol | Aksi |
|---|---|
| `Ctrl+Shift+N` | Folder baru |
| `Ctrl+Alt+N` | Berkas baru |
| `F2` | Ganti nama |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V` | Potong, salin, tempel |
| `Ctrl+Shift+V` | Tempel sebagai tautan |
| `Ctrl+Shift+D` | Gandakan |
| `Ctrl+Shift+C` | Salin lokasi |
| `Ctrl+D` | Tambahkan atau hapus dari favorit |
| `Delete`, `KP_Delete` | Pindahkan ke tempat sampah |
| `Shift+Delete`, `Shift+KP_Delete` | Hapus permanen |
| `Ctrl+Alt+C` | Kompres |
| `Ctrl+Alt+E` | Ekstrak di sini |
| `Ctrl+Z` | Urungkan |
| `Ctrl+Shift+Z`, `Ctrl+Y` | Ulangi |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Pilih semua, hapus pilihan, balikkan pilihan |
| `Menu`, `Shift+F10` | Menu konteks |

`Escape` menutup apa yang sedang terbuka, dengan urutan: pertanyaan, halaman, jalur atau pencarian, pesan, lalu pilihan. Tombol ini tidak pernah menutup jendela.

## Lokasi penyimpanan data

```text
$XDG_STATE_HOME/argvus/files/manager.toml        (bawaan: ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml        (bawaan: ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml  (bawaan: ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks               (bawaan: ~/.config/gtk-3.0/bookmarks)
```

- `manager.toml` menyimpan tampilan, berkas tersembunyi, folder lebih dulu, perbesaran, daftar samping, pengurutan, folder dari tab terakhir, dan **Buka lagi tab terakhir**.
- `chooser.toml` menyimpan tampilan pemilih, berkas tersembunyi, pengurutan, dan folder terakhir.
- `folder-colors.toml` menyimpan warna folder.
- `gtk-3.0/bookmarks` menyimpan favorit.

Ukuran jendela tidak disimpan, karena compositor yang menentukannya.

## Dependensi

Wajib: `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango`, dan `xdg-desktop-portal`.

Opsional: `argvus` (tema dan bahasa ARGVUS, serta `argvus files`) dan `gvfs` (tempat sampah, perangkat, dan lokasi jaringan).

## Batasan

- Riwayat pengurungan memiliki 100 langkah dan hanya disimpan selama jendela terbuka.
- Pencarian menampilkan paling banyak 5000 berkas. Pratinjau teks menampilkan 128 KiB pertama.
- Penghapusan permanen tidak dapat dikurungkan.
- Aplikasi yang tidak memakai portal tetap memakai dialog berkasnya sendiri.

## Pemecahan masalah

- **Tempat sampah, perangkat, atau lokasi jaringan tidak ada**: pasang `gvfs`. Tanpa itu, tempat sampah menampilkan **Tempat sampah tidak dapat dibaca**, dan lokasi ini menampilkan **Berkas di tempat ini tidak tersedia tanpa folder GVfs**.
- **Memindahkan ke tempat sampah menampilkan "Tempat ini tidak memiliki tempat sampah. Tidak ada yang dihapus."**: pasang `gvfs`.
- **Buka terminal di sini menampilkan "Terminal tidak dapat dibuka"**: tidak ada terminal dalam daftar yang terpasang. Pasang salah satu, seperti `kitty` atau `foot`.
- **Buka menampilkan "Tidak ada aplikasi yang membuka: {name}"**: tidak ada aplikasi yang diatur untuk jenis berkas ini. Gunakan **Buka dengan**.
- **Folder menampilkan "Folder berkas ini tidak ada"**: berkas telah dipindahkan atau dihapus.
- **Perubahan menampilkan "Anda tidak dapat menulis di sini" atau "Diska hanya-baca"**: periksa izin folder, atau diskinya.
- **Aplikasi menampilkan dialognya sendiri**: aplikasi itu tidak memakai portal, sehingga tidak memakai pemilih ARGVUS. Pastikan `xdg-desktop-portal` berjalan.
- **GTK terbuka alih-alih pemilih ARGVUS**: periksa `~/.config/xdg-desktop-portal/hyprland-portals.conf`. Jika file ini ada, file ini menggantikan pengaturan sistem.
- **Folder kehilangan warnanya setelah program lain memindahkannya**: warna tetap pada jalur lama. Pilih warnanya lagi.
