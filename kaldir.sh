#!/usr/bin/env bash
# Vantage'ı kaldırır, masaüstlerini ve kilit ekranını önceki duvar kâğıdına döndürür.
#   ./kaldir.sh                kitaplığı sorar
#   ./kaldir.sh --kitapligi-sil   indirilen/eklenen duvar kâğıtlarını da siler
set -euo pipefail
AD=io.github.oktayyavuz.vantage; OYNATICI=$AD.oynatici   # $AD adıyla 1.x sürümü de olabilir
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; AYAR="${XDG_CONFIG_HOME:-$HOME/.config}"; ONB="${XDG_CACHE_HOME:-$HOME/.cache}"
BIN="${VANTAGE_BIN:-$HOME/.local/bin}"; DURUM="${XDG_STATE_HOME:-$HOME/.local/state}/vantage"
sil=0
case "${1:-}" in "") ;; --kitapligi-sil) sil=1 ;; -h|--yardim) sed -n '2,4s/^# \{0,1\}//p' "$0"; exit 0 ;; *) echo "Bilinmeyen seçenek: $1" >&2; exit 2 ;; esac

Q=""; for q in qdbus6 qdbus-qt6 qdbus; do command -v "$q" >/dev/null 2>&1 && { Q=$q; break; }; done
if [ -n "$Q" ] && "$Q" org.kde.plasmashell /PlasmaShell >/dev/null 2>&1; then
  E="{"; if [ -s "$DURUM/onceki" ]; then while read -r no ek; do case "$no$ek" in *[!A-Za-z0-9._-]*|"") continue ;; esac; E="$E'$no':'$ek',"; done < "$DURUM/onceki"; fi; E="$E}"
  "$Q" org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "var e=$E; desktops().forEach(function(d){ if(d.wallpaperPlugin==='$OYNATICI'||d.wallpaperPlugin==='$AD'){ d.wallpaperPlugin=e[String(d.id)]||'org.kde.image'; d.reloadConfig() } })" >/dev/null || true
fi
kilit="$(kreadconfig6 --file kscreenlockerrc --group Greeter --key WallpaperPlugin 2>/dev/null || true)"
if [ "$kilit" = "$OYNATICI" ] || [ "$kilit" = "$AD" ]; then
  eski="$(head -n1 "$DURUM/onceki-kilit" 2>/dev/null || true)"
  kwriteconfig6 --file kscreenlockerrc --group Greeter --key WallpaperPlugin "${eski:-org.kde.image}"
  echo "Kilit ekranı önceki duvar kâğıdına döndü."
fi
for e in "$OYNATICI" "$AD"; do
  if kpackagetool6 -t Plasma/Wallpaper -s "$e" >/dev/null 2>&1; then kpackagetool6 -t Plasma/Wallpaper -r "$e" >/dev/null; fi
done
rm -f "$BIN/vantage" "$VERI/icons/hicolor/scalable/apps/$AD.svg" "$VERI/applications/$AD.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database -q "$VERI/applications" || true
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
rm -rf "$ONB/vantage"
rm -f "$DURUM/onceki" "$DURUM/onceki-kilit"; rmdir "$DURUM" 2>/dev/null || true

if [ -d "$VERI/vantage" ]; then
  if [ "$sil" = 0 ] && [ -t 0 ]; then
    read -r -p "Kitaplığın ($(du -sh "$VERI/vantage" | cut -f1)) da silinsin mi? Geri alınamaz. [e/H] " c || c=""
    case "$c" in e|E|evet|Evet) sil=1 ;; esac
  fi
  if [ "$sil" = 1 ]; then rm -rf "$VERI/vantage" "$AYAR/vantage"; echo "Kitaplık silindi."
  else echo "Kitaplığın duruyor: $VERI/vantage (silmek için: ./kaldir.sh --kitapligi-sil)"; fi
fi
echo "Vantage kaldırıldı."
