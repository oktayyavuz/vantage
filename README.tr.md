# Vantage

[English](README.md)

KDE Plasma 6 için canlı duvar kâğıdı programı. İnternetteki videoları ve GIF'leri arar, indirir, kitaplığında tutar ve masaüstünde oynatır. Kendi dosyaların da olur: GIF, MP4, WebM, MKV, MOV, hareketli WebP/APNG ve resim.

![Kitaplık](ekran/kitaplik.png)

Görüntü deneme oturumundan; videolar yerel örneklerdir.

## Kurulum

Güncel Arch ya da CachyOS'ta derlenmiş paketle:

```sh
curl -L https://github.com/oktayyavuz/vantage/releases/latest/download/vantage-x86_64.tar.gz | tar xz
./vantage/kur.sh
```

Kaynaktan:

```sh
./kur.sh
```

Qt 6 ve `qt6-multimedia` ister, kaynaktan derlerken Rust da; eksik olanı söyler. `ffmpeg` varsa GIF'ler videoya çevrilir, işlemciyi çok daha az kullanır. Eski 1.x sürümünün üstüne kurulur: kendi videonu oynatıyorsan sürer, çizili sahneler artık olmadığı için onların yerine önceki duvar kâğıdın gelir.

Kaldırmak için `./kaldir.sh`. Önceki duvar kâğıdına döner; kitaplığını silmeden önce sorar.

## Kullanım

- **Bul:** ara ya da bir konu seç, üzerine gelince oynar. *İndir ve duvar kâğıdı yap* gerisini halleder.
- **Ekle:** dosyayı, klasörü ya da tarayıcıdaki videoyu pencereye sürükle; bağlantıyı <kbd>Ctrl</kbd>+<kbd>V</kbd> ile yapıştır. İndirilenler klasörüne düşen videoyu da eklemeyi önerir.
- **Uygula:** çift tıkla. Her ekrana ve kilit ekranına ayrı seçilir.
- **Ayarla:** doldur, sığdır, ortala; konum, hız, ses, karartma, sonu başa yumuşak bağlama.
- **Listele:** seçtiklerin belli aralıkla, her gün ya da her açılışta değişir; istersen karışık.

Masaüstüne sağ tıklayınca *Sonraki duvar kâğıdı* ve *Duvar kâğıdını durdur* çıkar. Pencere ekranı kaplayınca, pilde ve ekran kilitliyken masaüstü kendiliğinden durur.

## Kaynaklar

| Kaynak | Ne var | Anahtar |
|---|---|---|
| MotionBGS | canlı: anime, oyun, araba, Marvel, film | gerekmez |
| Wallhaven | resim | gerekmez |
| Pixabay | video | ücretsiz, [buradan](https://pixabay.com/api/docs/) |
| Coverr | video | ücretsiz, e-postayla: team@coverr.co |

Anahtar *Ayarlar*'a yapıştırılır, yalnız bu bilgisayarda durur (`~/.config/vantage/anahtarlar.json`, 600 izinli). Kaynak, yapan ve lisans her kayıtta saklanır.

MotionBGS'in API'si yok; Vantage onun herkese açık liste sayfalarını okur, site değişirse arama güncelleme ister. İçeriklerin hakkı sahiplerindedir, kişisel kullanım içindir. MoeWalls, DesktopHut, Pexels ve GIPHY dışarıdan aramaya izin vermediği ya da kısıtladığı için *Bul* sayfasının altındaki düğmelerle tarayıcıda açılır; indirdiğini Vantage kendisi eklemeyi önerir.

## Ne kadar yer?

i5-12450HX, 1920×1080 ekran, Intel UHD; plasmashell'in tamamı. İşlemci, tek çekirdeğin yüzdesidir.

| Video | Qt'nin seçtiği çözücü (NVIDIA) | VA-API (Intel) |
|---|---|---|
| 1080p, 60 kare | %23 | %7 |
| 4K, 30 kare | %11 | %5 |
| Durmuşken | %1'in altı | %1'in altı |

1080p video plasmashell'e yaklaşık 300 MB ekler. On altı dakikada (tek video döngüsü, sonra dakikada bir değişen liste) bellek artmadı.

NVIDIA'lı dizüstünde görüntüyü Intel çiziyorsa VA-API daha hafiftir. Seçmek için `~/.config/plasma-workspace/env/vaapi.sh` dosyasına şunu yazıp oturumu yeniden aç (bütün Qt programlarını etkiler):

```sh
export QT_FFMPEG_DECODING_HW_DEVICE_TYPES=vaapi
```

## Bilinen sınırlar

- Wallhaven'daki resimlerin hakkı sahibindedir; site lisans bilgisi vermez.
- Bir web sayfasının içindeki video ayıklanmaz; videonun kendi adresi ya da dosyası gerekir.

## Geliştirme

```sh
cargo test -p vantage-cekirdek
node --test test/*.test.mjs
```

`arayuz/` pencere (QML), `cekirdek/` kitaplık, indirme ve kaynaklar (Rust), `paket/` Plasma oynatıcısı.

Lisans: GPL-3.0-or-later
