---
title: ARGVUS Files
description: Dosya ve klasörlere göz atın, açın ve değiştirin, uygulamalar için dosya seçin ve klasörlere kendi renklerini verin.
---

# ARGVUS Files

ARGVUS Files, ARGVUS masaüstünün dosya yöneticisidir. Ayrıca dosya seçiciyi de sağlar. Uygulamalar bir dosyayı açmak veya kaydetmek istediğinde gösterdikleri pencere budur. İkisi de yalnızca bilgisayarınızda çalışır.

ARGVUS Files bağımsız bir projedir. ARGVUS masaüstü olmadan da çalışır. `argvus` paketiyle birlikte ARGVUS temasını ve dilini kullanır, `argvus files` komutu ise onu başlatır.

Paketin iki programı vardır:

- **Dosya yöneticisi**, `argvus-files`. Her başlatmada kendi penceresini açar.
- **Dosya seçici**, `xdg-desktop-portal-argvus`. Onu siz başlatmazsınız. Bir uygulama dosya istediğinde o başlatır.

## Dosya yöneticisini başlatma

Uygulama menüsünden **ARGVUS Files** seçeneğini açın veya bir terminalde bunlardan birini çalıştırın:

```bash
argvus-files                      # ev klasörü
argvus files                      # aynısı, argvus paketiyle
```

Diğer seçenekler [Komut satırı](#komut-satırı) bölümünde yer alır.

## Pencere

- **Yan liste**: sırasıyla **Son kullanılanlar**, **Ev klasörü**, var olan yaygın klasörler (**Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**), **Çöp kutusu**, ardından **Sık kullanılanlar** başlığı ve **Aygıtlar** başlığı. **Dosya sistemi**, **Aygıtlar** altındaki ilk girdidir, bunu bağlı birimler izler. Yan listeyi göstermek veya gizlemek için `F9` (**Yan liste**) tuşuna basın.
- **Sık kullanılanlar**: `Ctrl+D` (**Sık kullanılanlara ekle veya çıkar**), seçili klasör üzerinde işlem yapar. Tek bir klasör seçili değilse açık klasör üzerinde işlem yapar. Sık kullanılanlar GTK uygulamalarıyla paylaşılır.
- **Yol çubuğu**: `Alt+Left` ve `Alt+Right` geri ve ileri gider, `Alt+Up` **Üst klasör**e çıkar, `Alt+Home` ev klasörüne döner.
- **Sekmeler**: `Ctrl+T` (**Yeni sekme**), `Ctrl+W` (**Sekmeyi kapat**), `Ctrl+Shift+T` (**Kapatılan sekmeyi yeniden aç**). `Ctrl+Tab` ve `Ctrl+Page_Down` sonraki sekmeye, `Ctrl+Shift+Tab` ve `Ctrl+Page_Up` önceki sekmeye geçer.
- **İki bölme**: `F3` (**İki bölme**) pencereyi böler, `F6` (**Diğer bölme**) bölmeler arasında geçiş yapar. `Shift+F5` ve `Shift+F6`, seçili dosyaları diğer bölmeye kopyalar veya taşır.
- **Durum satırı**: **Öğe: {count}**, **Seçili: {count}** ve diskin boş alanını gösterir.

### Liste, ızgara, sıralama ve yakınlaştırma

- `Ctrl+G` listeyle ızgara arasında geçiş yapar.
- Liste **Ad**, **Boyut**, **Tür** ve **Değiştirilme** sütunlarına sahiptir. Arama **Konum** sütunu ekler. Sıralamak için bir sütun başlığına tıklayın.
- Görünümün beş yakınlaştırma boyutu vardır. `Ctrl+Plus` (**Daha büyük**), `Ctrl+Minus` (**Daha küçük**) ve `Ctrl+0` (**Normal boyut**) bunu değiştirir.
- `Ctrl+H` (**Gizli dosyalar**) gizli dosyaları gösterir veya gizler. **Önce klasörler**, pencere menüsündeki bir anahtardır.

### Pencere menüsü, bağlam menüsü ve komut listesi

Pencere menüsünde **Yeni sekme**, **Yeni pencere**, **Yeni klasör**, **Yeni dosya**, **Geri al**, **Yinele**, görünüm değiştirme seçenekleri, yakınlaştırma öğeleri, **Tüm klasörlerin rengi**, **Burada terminal aç**, **Komutlar ve kısayollar** ve **Hakkında** bulunur. Orada **Son sekmeleri yeniden aç** anahtarı da vardır.

Bağlam menüsünü açmak için bir dosyaya veya klasöre sağ tıklayın ya da `Menu` veya `Shift+F10` tuşuna basın. Bu menü seçime uygun komutları gösterir. Bir klasör için **Yeni sekmede aç**, **Yeni pencerede aç** ve **Bu klasörün rengi** görünür. Çöp kutusundaki bir öğe için **Geri yükle**, **Kalıcı olarak sil** ve **Özellikler** görünür.

Komut listesi için `F1` veya `Ctrl+Shift+P` tuşuna basın. Listeyi filtrelemek için yazın, `Enter` seçili komutu çalıştırır, `Down` ise aramadan listeye geçer.

## Açma, önizleme ve inceleme

- **Açma**: `Enter` seçili öğeleri açar. `Ctrl+Enter` bir klasörü yeni sekmede, `Shift+Enter` yeni pencerede açar.
- **Birlikte aç**: `Ctrl+O`. Bu dosya türü için uygulamalar listesinden bir uygulama seçin.
- **Burada terminal aç**: `F4`. ARGVUS Files, bulduğu ilk terminali şu sırayla kullanır: `argvus terminal`, `xdg-terminal-exec`, `kitty`, `foot`, `alacritty`, `ghostty`, `wezterm`, `gnome-terminal`, `konsole` ve `xterm`.
- **Önizleme**: Bir dosya seçin ve `Space` tuşuna basın. Bir metin dosyası ilk 128 KiB'ını gösterir. Bir klasör dosya sayısını, klasör sayısını ve boyutunu gösterir.
- **Özellikler**: `Alt+Enter` tuşuna basın. Sayfa öğenin bilgilerini ve tarihlerini gösterir. Bir dosya için ayrıca **Sahip ve grup** ile **İzinler** de gösterilir. İzinler **Sahip**, **Grup** ve **Diğerleri** için **Okuma**, **Yazma** ve **Çalıştırma** olarak ayrılır. **SHA-256** toplamını almak için **Hesapla** düğmesine basın.

### Arama ve yazılan yol

- `Ctrl+F` açık klasörde arar. `Ctrl+Shift+F` klasörde ve alt klasörlerinde arar.
- Bir arama en fazla 5000 dosya gösterir. Arama çok fazla sonuç bildirdiğinde adın daha fazlasını yazın.
- `Ctrl+L` bir yol yazmanızı sağlar. Liste odaktayken `/` veya `~` de bir yol başlatır.

## Oluşturma, yeniden adlandırma ve kopyalama

- **Yeni klasör**: `Ctrl+Shift+N`, ardından **Klasör adı:**. **Yeni dosya**: `Ctrl+Alt+N`, ardından **Dosya adı:**.
- Kullanılamayan bir ad **Bu ad kullanılamaz** uyarısını gösterir. Alınmış bir ad **Bu ad zaten kullanılıyor** uyarısını gösterir.
- **Yeniden adlandır**: `F2`. Tek bir dosya için **Yeni ad:** alanına yazın.

### Birden çok dosyayı yeniden adlandırma

Birkaç dosya seçin ve `F2` tuşuna basın. Sayfada üç alan vardır:

- **Bul**: her adda aranacak metin.
- **Şununla değiştir**: bulunan metnin yerine geçecek metin.
- **Yeni ad**: bir şablon. `{name}` uzantısız eski addır, `{n}` ise 1'den başlayan dosya numarasıdır. Numarayı sıfırla doldurmak için `n` harfini tekrarlayın: `{nnn}` değeri `001` yapar.

Uzantı korunur. Sayfa uygulamadan önce her dosyanın yeni adını gösterir. Kullanılamayan bir ad veya iki dosyanın paylaşacağı bir ad reddedilir ve uygulanmaz.

### Kopyalama, kesme, yapıştırma ve bağlantılar

- **Kopyala** `Ctrl+C`, **Kes** `Ctrl+X`, **Yapıştır** `Ctrl+V`.
- **Bağlantı olarak yapıştır**: `Ctrl+Shift+V`. **Çoğalt**: `Ctrl+Shift+D`. **Yolu kopyala**: `Ctrl+Shift+C`.
- Pano, GNOME ve KDE dosya yöneticilerinin biçimlerini kullanır.

### Ad çakışmaları

Hedef klasörde aynı adlı bir dosya varsa **“{name}” bu klasörde zaten var** sayfası **Değiştir**, **Atla**, **İkisini de tut** (yeni dosya `name (1)` gibi bir ad alır) ve **İptal** seçeneklerini sunar. Aynı adlı bir klasör varsa seçenek **Birleştir** olur ve iki klasörün içeriğini birleştirir. Yanıtı kalanlar için kullanmak üzere **Sonrakiler için de aynısını yap** kutusunu işaretleyin.

## İşlemler, hatalar ve kuyruk

Kopyalama, taşıma, silme ve benzeri işlemler bir kuyrukta sırayla çalışır. Her işlemin ilerlemesini gösteren bir satırı ve iptal düğmesi vardır.

Tamamlanmamış işlemleri olan bir pencereyi kapatmak önce **Bitmemiş işlemler: {count}. Durdurulup pencere kapatılsın mı?** sorusunu sorar.

Bir dosya başarısız olduğunda nedenini kısaca belirten bir ileti gösterilir, örneğin **Yeterli alan yok** veya **İzniniz yok**. Birden çok dosya başarısız olursa her dosyayı ve nedenini listeleyen **Sorunlu dosyalar** sayfası açılır.

## Çöp kutusu

- **Çöp kutusuna taşı**: `Delete`. Dosyalar, çöp kutusunu boşaltana kadar orada kalır.
- Yan listedeki **Çöp kutusu**, çöp kutusunu gösterir. Bir öğe seçin ve yerine geri koymak için **Geri yükle** seçeneğini belirleyin.
- **Çöp kutusunu boşalt** önce sorar: **Çöp kutusundaki öğeler ({count}) kalıcı olarak silinsin mi? Bu geri alınamaz.**
- **Kalıcı olarak sil**: `Shift+Delete`. Önce **“{name}” kalıcı olarak silinsin mi? Bu geri alınamaz.** diye sorar.

## Geri alma ve yineleme

- `Ctrl+Z` (**Geri al**) ve `Ctrl+Shift+Z` veya `Ctrl+Y` (**Yinele**). Pencere açık olduğu sürece geçmişte 100 adım tutulur.
- Bir taşıma veya yeniden adlandırmanın geri alınması dosyaları eski yerine koyar. Bir kopyalama, bağlantı, sıkıştırma veya açmanın geri alınması yeni dosyaları çöp kutusuna taşır. Çöp kutusuna taşımanın geri alınması ise dosyaları geri yükler.
- Kalıcı silme ve **Çöp kutusunu boşalt** geri alınamaz.

## Sıkıştırma ve açma

- **Sıkıştır**: `Ctrl+Alt+C`, bir klasördeki dosyalar içindir. **Arşiv adı:** alanına yazın. Ad `zip`, `tar.zst`, `tar.gz`, `tar.xz` veya `7z` ile bitmelidir. Alt klasörlerde yapılan bir aramada kullanılamaz.
- **Buraya çıkar**: `Ctrl+Alt+E`. Seçili her dosya bir arşiv olduğunda kullanılabilir. ARGVUS Files arşivleri `bsdtar` (`libarchive` paketinden) ile okur. Tek öğeli bir arşivin öğesi klasöre yerleştirilir. Diğer arşivler, arşivin adını taşıyan bir klasöre açılır. Alınmış bir ad `name (1)` gibi bir numara alır.

## Simgeler

ARGVUS Files kendi çizimlerine sahiptir. Bunlar `/usr/share/argvus/files/icons/` içinde üç küme halinde tutulur:

- **Koyu** ve **açık** renkli çizimler. Açık bir tema arka planı açık kümeyi, koyu bir tema arka planı koyu kümeyi kullanır.
- **Sembolik** çizimler, yan liste ve düğmeler içindir. Yan liste bunları temanın vurgu renginde, düğmeler ise metin renginde çizer. İkisi de temayı izler.

Klasörler adlarına göre bir çizim alır:

- Ev klasörünüzün kendi çizimi vardır. **Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**, **Templates** ve **Public** klasörlerinin de sistem dilinizdeki kendi çizimleri vardır.
- Yaygın adların kendi çizimleri vardır. `Projects` `folder-projects` simgesini, `.git` `folder-git` simgesini, `Scripts` veya `bin` `folder-scripts` simgesini, `Notes` `folder-notes` simgesini, `Backups` ise `folder-backup` simgesini gösterir.
- Okunamayan bir klasör kilit gösterir. Bir klasöre sembolik bağlantının ve gizli bir klasörün kendi çizimleri vardır. Diğer her klasör düz klasör çizimini gösterir.

Dosyalar türlerinin çizimini alır. Bir PDF, arşiv, kaynak dosya veya yazı tipinin kendi çizimi vardır. Kırık bir sembolik bağlantının da kendi çizimi vardır.

Bir çizim eksikse ARGVUS Files sistem simge temasındaki simgeyi kullanır. Resimler küçük resim gösterir.

## Klasör renkleri

Bir klasör rengi yalnızca o klasörün çizimini değiştirir. Diğer programlar bunu görmez.

### Bir veya birden çok klasöre renk verme

1. Klasörleri seçin. Onlara sağ tıklayın veya `F1` tuşuna basıp komutu arayın. **Bu klasörün rengi** seçeneğini belirleyin.
2. Renk sayfasında geçerli renk seçilidir. Bir renk seçin, klasörler hemen değişir.

### Tüm klasörlere renk verme

Pencere menüsünü açın ve **Tüm klasörlerin rengi** seçeneğini belirleyin veya `F1` ile arayın. Sayfa aynıdır. Kendi rengi olmayan her klasöre uygulanır.

### Renk sayfası

Sayfada **Varsayılan**, **Tema rengi** (ARGVUS temanızın vurgu rengi), **Mavi**, **Camgöbeği**, **Yeşil**, **Sarı**, **Turuncu**, **Kırmızı**, **Pembe**, **Mor**, **Kahverengi** ve **Gri** seçenekleri vardır. **Varsayılan** seçimi kaldırır.

Renkler arasında ok tuşlarıyla geçin ve `Enter` tuşuna basın veya bir renge tıklayın. Seçtiğinizde sayfa kapanır.

**Bu klasörün rengi** ipucu şöyledir: **Yalnızca seçilen klasörler için. Varsayılan, tüm klasörlerin rengini izler.** **Tüm klasörlerin rengi** ipucu şöyledir: **Kendi rengi olmayan tüm klasörler için. Varsayılan, her klasör türüne kendi rengini verir.**

### Hangi renk geçerli olur

Bir klasör, ayarlanmış olan ilk şu renkleri gösterir:

1. Kendi rengi.
2. Tüm klasörlerin rengi.
3. Çizimindeki renk.

### Bir renge ne olur

- ARGVUS Files içinde **Yeniden adlandırma veya taşıma**: Renk klasörle ve içindeki klasörlerle birlikte gider.
- Bir yeniden adlandırma veya taşımanın **geri alınması**: Renk de geri döner.
- **Çöp kutusuna taşıma**: Renk korunur ve klasör geri yüklendiğinde geri gelir.
- **Kalıcı olarak silme**: Renk kaldırılır.
- **Kopyalama**: Kopya rengi almaz.
- **Başka bir program** klasörü taşır veya yeniden adlandırırsa: Renk eski yola bağlı kalır, bu yüzden klasör tüm klasörlerin rengini veya çizimindeki rengi gösterir.

Renkler `$XDG_STATE_HOME/argvus/files/folder-colors.toml` dosyasına kaydedilir (varsayılan olarak `~/.local/state/argvus/files/folder-colors.toml`). Açık olan diğer pencereler, yeniden açıldıklarında değişikliği gösterir. Dosya seçici aynı renkleri kullanır.

## Dosya seçici

Uygulamalar, portal üzerinden dosya istediklerinde seçiciyi açar. Onu elle başlatmazsınız.

- Bir veya birden çok dosyayı ya da bir klasörü **açmak**, **Ad:** alanıyla tek bir dosyayı **kaydetmek** ya da aynı anda birden çok dosyayı kaydetmek.
- **Göster:** listesinde desenle veya türle filtreler bulunur. Uygulama listenin altına onay kutuları ve menüler ekleyebilir.
- Dosya açarken **Salt okunur aç** görünür.
- Alınmış bir adın üzerine kaydetmek **“{name}” zaten var. Değiştirilsin mi?** sorusunu **Değiştir** ve **İptal** seçenekleriyle sorar. Birden çok dosya kaydederken alınmış bir ad `name (1)` gibi bir numara alır.
- Dosya seçici, dosya yöneticisinin yerlerini gösterir. **Çöp kutusu** ile bağlı olmayan birimler hariçtir. Aynı arama, görünümler, gizli dosyalar, sıralama, simgeler ve klasör renklerine sahiptir.

| Tuş | İşlem |
|---|---|
| `Ctrl+Enter` | Seçili dosyaları seç |
| `Escape` | Önce soruyu veya yolu kapat, sonra aramayı temizle, sonra seçiciyi kapat |
| `Ctrl+L` | Bir yol yaz |
| `Ctrl+F` | Klasörde ara |
| `Ctrl+H` | Gizli dosyaları göster veya gizle |
| `Ctrl+G` | Liste ile ızgara arasında geçiş yap |
| `Ctrl+Shift+N` | Yeni klasör |
| `Alt+Up`, `Alt+Left`, `Alt+Right`, `Alt+Home` | Üst klasör, geri, ileri, ev klasörü |
| `Backspace` | Liste odaktayken üst klasör |
| `/`, `~` | Liste odaktayken bir yol yaz |
| `F5` | Klasörü yeniden oku |
| `Down` | Aramadan dosya listesine geç |

### ARGVUS seçicisini uygulamaların kullandığı seçici yapma

ARGVUS masaüstü bu seçiciyi tercih eder, GTK ise yedek olarak kullanılır:

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

GTK seçicisine dönmek için `~/.config/xdg-desktop-portal/hyprland-portals.conf` dosyasını oluşturun. Bu dosya sistem dosyasının yerine geçer, bu yüzden tüm yapılandırmayı içermelidir:

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Ardından `systemctl --user restart xdg-desktop-portal` komutunu çalıştırın.

## Varsayılan dosya yöneticisi

1. **Kontrol Merkezi**'ni, ardından **Varsayılan Uygulamalar**'ı açın.
2. **Dosya Yöneticisi** kategorisini seçin.
3. **ARGVUS Files** seçeneğini belirleyin.

Kategori önce **superfile** uygulamasını listeler. ARGVUS Files, `org.freedesktop.FileManager1` arayüzünü kaydetmez, bu yüzden uygulamalar ondan bir dosyayı göstermesini isteyemez. Bunun için `argvus-files --select FILE` kullanın.

## Komut satırı

```bash
argvus-files [PATH]...
argvus-files --select FILE
argvus-files --split DIR1 DIR2
argvus-files --completions zsh
```

| Seçenek | İşlem |
|---|---|
| `PATH` | Bir klasör, bir dosya veya `trash:///` ya da `sftp://host/` gibi bir adres. Her biri bir sekmede açılır |
| `-s`, `--select` | Her yolun klasörünü seçili dosyayla birlikte açar |
| `--split` | İlk iki klasörü yan yana açar |
| `--completions SHELL` | Bir kabuğun tamamlama betiğini yazdırır |
| `-h`, `--help` | Yardımı gösterir |
| `-V`, `--version` | Sürümü gösterir |

Yol verilmezse ev klasörü açılır. **Son sekmeleri yeniden aç** açıksa, hâlâ var olan son pencerenin klasörleri açılır. Var olan bir dosya olmayan yol klasör olarak açılır.

Seçici programı yalnızca `-h` ve `-V` seçeneklerini kabul eder: `/usr/lib/xdg-desktop-portal-argvus --help`.

## Klavye kısayolları

Her satırın ilk tuşu, menülerin gösterdiği tuştur. Dosyalar üzerinde işlem yapan tuşlar, bir metin alanı klavyeyi kullanırken bir şey yapmaz.

### Açma ve görüntüleme

| Tuş | İşlem |
|---|---|
| `Enter` | Seçili öğeleri aç |
| `Ctrl+Enter` | Yeni sekmede aç |
| `Shift+Enter` | Yeni pencerede aç |
| `Ctrl+O` | Birlikte aç |
| `Space` | Önizleme |
| `Alt+Enter` | Özellikler |
| `F4` | Burada terminal aç |
| `F1`, `Ctrl+Shift+P` | Komutlar ve kısayollar |
| `Ctrl+H` | Gizli dosyalar |
| `Ctrl+G` | Liste veya ızgara |
| `Ctrl+Plus`, `Ctrl+=`, `Ctrl+KP_Add` | Daha büyük |
| `Ctrl+Minus`, `Ctrl+KP_Subtract` | Daha küçük |
| `Ctrl+0`, `Ctrl+KP_0` | Normal boyut |
| `F9` | Yan liste |
| `F5`, `Ctrl+R` | Yenile |

### Gezinme

| Tuş | İşlem |
|---|---|
| `Alt+Left`, `Alt+Right` | Geri, ileri |
| `Alt+Up` | Üst klasör |
| `Alt+Home` | Ev klasörü |
| `Ctrl+L` | Yolu yaz |
| `Ctrl+F` | Klasörde ara |
| `Ctrl+Shift+F` | Alt klasörlerde ara |
| `Backspace` | Liste odaktayken üst klasör |
| `/`, `~` | Liste odaktayken bir yol başlat |

### Sekmeler, pencereler ve bölmeler

| Tuş | İşlem |
|---|---|
| `Ctrl+T` | Yeni sekme |
| `Ctrl+W` | Sekmeyi kapat |
| `Ctrl+Shift+T` | Kapatılan sekmeyi yeniden aç |
| `Ctrl+Tab`, `Ctrl+Page_Down` | Sonraki sekme |
| `Ctrl+Shift+Tab`, `Ctrl+Page_Up` | Önceki sekme |
| `Ctrl+N` | Yeni pencere |
| `F3` | İki bölme |
| `F6` | Diğer bölme |
| `Shift+F5` | Diğer bölmeye kopyala |
| `Shift+F6` | Diğer bölmeye taşı |
| `Ctrl+Q` | Pencereyi kapat |

### Dosya oluşturma ve değiştirme

| Tuş | İşlem |
|---|---|
| `Ctrl+Shift+N` | Yeni klasör |
| `Ctrl+Alt+N` | Yeni dosya |
| `F2` | Yeniden adlandır |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V` | Kes, kopyala, yapıştır |
| `Ctrl+Shift+V` | Bağlantı olarak yapıştır |
| `Ctrl+Shift+D` | Çoğalt |
| `Ctrl+Shift+C` | Yolu kopyala |
| `Ctrl+D` | Sık kullanılanlara ekle veya çıkar |
| `Delete`, `KP_Delete` | Çöp kutusuna taşı |
| `Shift+Delete`, `Shift+KP_Delete` | Kalıcı olarak sil |
| `Ctrl+Alt+C` | Sıkıştır |
| `Ctrl+Alt+E` | Buraya çıkar |
| `Ctrl+Z` | Geri al |
| `Ctrl+Shift+Z`, `Ctrl+Y` | Yinele |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Tümünü seç, seçimi temizle, seçimi ters çevir |
| `Menu`, `Shift+F10` | Bağlam menüsü |

`Escape` açık olan şeyi şu sırayla kapatır: bir soru, bir sayfa, yol veya arama, ileti ve son olarak seçim. Pencereyi hiçbir zaman kapatmaz.

## Verilerin kaydedildiği yer

```text
$XDG_STATE_HOME/argvus/files/manager.toml        (varsayılan: ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml        (varsayılan: ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml  (varsayılan: ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks               (varsayılan: ~/.config/gtk-3.0/bookmarks)
```

- `manager.toml`, görünümü, gizli dosyaları, önce klasörleri, yakınlaştırmayı, yan listeyi, sıralamayı, son sekmelerin klasörlerini ve **Son sekmeleri yeniden aç** seçeneğini tutar.
- `chooser.toml`, seçicinin görünümünü, gizli dosyaları, sıralamayı ve son klasörü tutar.
- `folder-colors.toml`, klasör renklerini tutar.
- `gtk-3.0/bookmarks`, sık kullanılanları tutar.

Pencere boyutu kaydedilmez, çünkü boyutu birleştirici belirler.

## Bağımlılıklar

Gerekli: `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` ve `xdg-desktop-portal`.

İsteğe bağlı: `argvus` (ARGVUS teması ve dili ile `argvus files`) ve `gvfs` (çöp kutusu, aygıtlar ve ağ yerleri).

## Sınırlar

- Geri alma geçmişi 100 adımdır ve yalnızca pencere açık olduğu sürece tutulur.
- Bir arama en fazla 5000 dosya gösterir. Metin önizlemesi ilk 128 KiB'ı gösterir.
- Kalıcı silme geri alınamaz.
- Portalı kullanmayan uygulamalar kendi dosya iletişim kutularını korur.

## Sorun giderme

- **Çöp kutusu, aygıtlar veya ağ yerleri yok**: `gvfs` paketini kurun. Bu olmadan çöp kutusu **Çöp kutusu okunamıyor** uyarısını gösterir ve bu yerler **Bu yerin dosyaları GVfs klasörü olmadan kullanılamaz** uyarısını gösterir.
- **Çöp kutusuna taşımada "Bu yerin çöp kutusu yok. Hiçbir şey silinmedi." uyarısı çıkıyor**: `gvfs` paketini kurun.
- **Burada terminal aç "Terminal açılamadı" uyarısı veriyor**: Listedeki terminallerden hiçbiri kurulu değil. `kitty` veya `foot` gibi birini kurun.
- **Aç "Bunu açan uygulama yok: {name}" uyarısı veriyor**: Bu dosya türü için bir uygulama ayarlanmamış. **Birlikte aç** seçeneğini kullanın.
- **Bir klasör "Bu dosyanın klasörü yok" uyarısı gösteriyor**: Dosya taşınmış veya silinmiş.
- **Bir değişiklik "Buraya yazamazsınız" veya "Disk salt okunur" uyarısı veriyor**: Klasörün veya diskin izinlerini kontrol edin.
- **Bir uygulama kendi iletişim kutusunu gösteriyor**: Portalı kullanmıyor, bu yüzden ARGVUS seçicisini de kullanmıyor. `xdg-desktop-portal` çalışıyor mu kontrol edin.
- **ARGVUS seçicisi yerine GTK açılıyor**: `~/.config/xdg-desktop-portal/hyprland-portals.conf` dosyasını kontrol edin. Varsa sistem ayarının yerine geçer.
- **Başka bir program taşıdıktan sonra bir klasör rengini kaybetti**: Renk eski yola bağlı kalır. Rengi yeniden seçin.
