#!/usr/bin/env bash
# Vantage'ı bu kullanıcı için kurar ya da günceller (sudo gerekmez).
#   ./kur.sh   derler; uygulamayı menüye, oynatıcıyı Plasma'ya ekler
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

AD=io.github.oktayyavuz.vantage
OYNATICI=$AD.oynatici
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"
BIN="${VANTAGE_BIN:-$HOME/.local/bin}"
DURUM="${XDG_STATE_HOME:-$HOME/.local/state}/vantage"
case "${1:-}" in "") ;; -h|--yardim) sed -n '2,3s/^# \{0,1\}//p' "$0"; exit 0 ;; *) echo "Bilinmeyen seçenek: $1" >&2; exit 2 ;; esac
var() { command -v "$1" >/dev/null 2>&1; }

var kpackagetool6 || { echo "kpackagetool6 yok. Vantage, KDE Plasma 6 ister." >&2; exit 1; }
[ -x hazir/vantage ] || var cargo || { echo "Rust gerekli: sudo pacman -S rust" >&2; exit 1; }
QMAKE=""; for q in qmake6 /usr/lib/qt6/bin/qmake; do var "$q" && { QMAKE="$q"; break; }; done
[ -n "$QMAKE" ] || { echo "Qt 6 geliştirme dosyaları gerekli: sudo pacman -S qt6-base qt6-declarative" >&2; exit 1; }
[ -d "$("$QMAKE" -query QT_INSTALL_QML)/QtMultimedia" ] || { echo "Video oynatmak için gerekli: sudo pacman -S qt6-multimedia qt6-multimedia-ffmpeg" >&2; exit 1; }
var ffmpeg || echo "Not: ffmpeg yok. GIF'ler videoya çevrilemez, işlemciyi daha çok kullanır (sudo pacman -S ffmpeg)."

if [ -n "${VANTAGE_DERLENMIS:-}" ]; then CIKTI="$VANTAGE_DERLENMIS"
elif [ -x hazir/vantage ]; then CIKTI=hazir/vantage   # yayın paketiyle derlenmiş gelir
else
  echo "Derleniyor (ilk seferde birkaç dakika sürer)…"
  # Derleme ~1 GB tutar: geçici klasörde yapılır, betik nasıl biterse bitsin silinir.
  if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    ONBELLEK="${XDG_CACHE_HOME:-$HOME/.cache}"; mkdir -p "$ONBELLEK"
    CARGO_TARGET_DIR="$(mktemp -d "$ONBELLEK/vantage-derleme.XXXXXX")"; export CARGO_TARGET_DIR
    gecici="$CARGO_TARGET_DIR"
    trap 'rm -rf "$gecici"' EXIT; trap 'exit 130' INT; trap 'exit 143' TERM HUP
  fi
  cargo build --release --locked
  CIKTI="$CARGO_TARGET_DIR/release/vantage"
fi

install -Dm755 "$CIKTI" "$BIN/.vantage.yeni"
mv -f "$BIN/.vantage.yeni" "$BIN/vantage"   # açık pencere varken de güncellenebilsin
install -Dm644 "veri/$AD.svg" "$VERI/icons/hicolor/scalable/apps/$AD.svg"
mkdir -p "$VERI/applications"
# Menü, PATH'te ~/.local/bin olmasa da programı bulsun
sed "s|^Exec=vantage|Exec=\"$BIN/vantage\"|; s|^TryExec=vantage|TryExec=$BIN/vantage|" "veri/$AD.desktop" > "$VERI/applications/$AD.desktop"

if kpackagetool6 -t Plasma/Wallpaper -s "$OYNATICI" >/dev/null 2>&1; then kpackagetool6 -t Plasma/Wallpaper -u paket >/dev/null; GUNCEL=1
else kpackagetool6 -t Plasma/Wallpaper -i paket >/dev/null; GUNCEL=0; fi

# 1.x'ten geçiş: kişisel videosu seçili olan aynı videoyla sürer; çizili sahneler artık yok, önceki duvar kâğıdına dönülür.
if kpackagetool6 -t Plasma/Wallpaper -s "$AD" >/dev/null 2>&1; then
  Q=""; for q in qdbus6 qdbus-qt6 qdbus; do var "$q" && { Q=$q; break; }; done
  if [ -n "$Q" ] && "$Q" org.kde.plasmashell /PlasmaShell >/dev/null 2>&1; then
    E="{"; if [ -s "$DURUM/onceki" ]; then while read -r no ek; do case "$no$ek" in *[!A-Za-z0-9._-]*|"") continue ;; esac; E="$E'$no':'$ek',"; done < "$DURUM/onceki"; fi; E="$E}"
    "$Q" org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
var eski=$E, A='$AD', Y='$OYNATICI';
desktops().forEach(function(d){
  if(d.wallpaperPlugin!==A) return;
  d.currentConfigGroup=['Wallpaper',A,'General'];
  var o=function(k,v){return String(d.readConfig(k,v))}, dosya=o('Dosya',''), gif=/\\.(gif|apng|webp)\$/i.test(dosya), resim=/\\.(png|jpe?g|bmp|svgz?|jxl|heic|heif|avif|tiff?)\$/i.test(dosya);
  if(o('Tur','')==='dosya'&&dosya){
    var i=JSON.stringify({s:2,degisim:'yok',ogeler:[{id:'',yol:dosya,tur:gif?'hareketli':resim?'gorsel':'video',doldurma:o('Doldurma','0')==='1'?'sigdir':'doldur',hiz:Number(o('Hiz','100'))||100,karartma:Number(o('Karartma','0'))||0,yumusak:o('YumusakDongu','true')!=='false'}]});
    var k={PencereDurdur:o('PencereDurdur','2'),PilDurdur:o('PilDurdur','true'),HareketUy:o('HareketUy','true')};
    d.wallpaperPlugin=Y; d.currentConfigGroup=['Wallpaper',Y,'General']; d.writeConfig('Oynat',i); for(var x in k) d.writeConfig(x,k[x]);
  } else d.wallpaperPlugin=eski[String(d.id)]||'org.kde.image';
  d.reloadConfig();
})" >/dev/null || true
  fi
  if [ "$(kreadconfig6 --file kscreenlockerrc --group Greeter --key WallpaperPlugin 2>/dev/null || true)" = "$AD" ]; then
    kwriteconfig6 --file kscreenlockerrc --group Greeter --key WallpaperPlugin org.kde.image
  fi
  kpackagetool6 -t Plasma/Wallpaper -r "$AD" >/dev/null || true
  echo "Eski sürümün çizili sahneleri kaldırıldı."
fi

command -v update-desktop-database >/dev/null && update-desktop-database -q "$VERI/applications" || true
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
# Açık Plasma simge listesini bellekte tutar; haber verilmezse yeni logo boş sayfa görünür.
command -v dbus-send >/dev/null && dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true

echo "Kuruldu. Uygulama menüsünden Vantage'ı aç."
[ "$GUNCEL" = 0 ] || echo "Not: Plasma eski oynatıcıyı bellekte tutar; güncelleme oturumu bir kez kapatıp açınca tam geçerli olur."
