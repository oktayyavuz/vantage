# Vantage

[Türkçe](README.tr.md)

A live wallpaper app for KDE Plasma 6. It searches videos and GIFs online, downloads them, keeps them in a library and plays them on your desktop. Your own files work too: GIF, MP4, WebM, MKV, MOV, animated WebP/APNG and still images.

![Library](ekran/kitaplik.png)

The screenshot is from a test session; the videos are local samples. The interface is in Turkish.

## Installation

With the prebuilt package, on an up-to-date Arch or CachyOS:

```sh
curl -L https://github.com/oktayyavuz/vantage/releases/latest/download/vantage-x86_64.tar.gz | tar xz
./vantage/kur.sh
```

From source:

```sh
./kur.sh
```

It needs Qt 6 and `qt6-multimedia`, plus Rust when building from source, and tells you what is missing. With `ffmpeg` installed, GIFs are converted to video, which uses far less CPU. It installs over the old 1.x version: if you were playing your own video, it keeps playing. The drawn scenes no longer exist, so your previous wallpaper comes back in their place.

To uninstall, run `./kaldir.sh`. It restores your previous wallpaper and asks before deleting your library.

## Usage

- **Find (*Bul*):** search or pick a topic, hover to preview. *İndir ve duvar kâğıdı yap* (download and set as wallpaper) does the rest.
- **Add:** drag a file, a folder or a video from the browser onto the window, or paste a link with <kbd>Ctrl</kbd>+<kbd>V</kbd>. Videos that land in your Downloads folder are offered too.
- **Apply:** double-click. Each screen and the lock screen can have its own wallpaper.
- **Adjust:** fill, fit or centre; position, speed, sound, dimming, and a soft blend from the end back to the start.
- **Playlists:** your selection changes at an interval, daily or at every login, shuffled if you like.

Right-clicking the desktop offers *Sonraki duvar kâğıdı* (next wallpaper) and *Duvar kâğıdını durdur* (pause wallpaper). Playback pauses by itself when a window covers the screen, on battery and while the screen is locked.

## Sources

| Source | What it has | Key |
|---|---|---|
| MotionBGS | live: anime, games, cars, Marvel, films | not needed |
| Wallhaven | images | not needed |
| Pixabay | video | free, [from here](https://pixabay.com/api/docs/) |
| Coverr | video | free, by email: team@coverr.co |

Paste the key into *Ayarlar* (settings). It stays on this computer (`~/.config/vantage/anahtarlar.json`, mode 600). Source, author and license are stored with every item.

MotionBGS has no API. Vantage reads its public listing pages, so search will need an update if the site changes. The content belongs to its owners and is for personal use. MoeWalls, DesktopHut, Pexels and GIPHY do not allow or restrict searching from outside, so the buttons at the bottom of the *Bul* page open them in your browser; Vantage then offers to add what you download.

## Resource use

i5-12450HX, 1920×1080 screen, Intel UHD; figures are for the whole of plasmashell. CPU is a percentage of a single core.

| Video | Decoder Qt picks (NVIDIA) | VA-API (Intel) |
|---|---|---|
| 1080p, 60 fps | 23% | 7% |
| 4K, 30 fps | 11% | 5% |
| Paused | under 1% | under 1% |

A 1080p video adds about 300 MB to plasmashell. Memory did not grow over sixteen minutes (a single looping video, then a playlist changing every minute).

On an NVIDIA laptop where Intel draws the desktop, VA-API is lighter. To choose it, put this in `~/.config/plasma-workspace/env/vaapi.sh` and log in again (it affects all Qt programs):

```sh
export QT_FFMPEG_DECODING_HW_DEVICE_TYPES=vaapi
```

## Known limits

- Images on Wallhaven belong to their owners; the site gives no license information.
- Videos embedded in a web page are not extracted. You need the video's own address or file.

## Development

```sh
cargo test -p vantage-cekirdek
node --test test/*.test.mjs
```

`arayuz/` window (QML), `cekirdek/` library, downloads and sources (Rust), `paket/` Plasma player.

License: GPL-3.0-or-later
