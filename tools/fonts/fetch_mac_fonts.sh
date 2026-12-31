#!/bin/sh
# Fetch Apple's fonts from a macOS installer into a private folder, for measuring only.
#
# FOR YOUR OWN USE. The fonts are Apple's and are licensed with macOS for use on Apple
# hardware; this project does not ship them and gives you no licence to them. Whether you
# may use them on your machine is for you to decide. Do not redistribute them and do not
# commit them anywhere. See docs/measuring-fonts.md.
#
# Usage: tools/fonts/fetch_mac_fonts.sh [-u URL] [-o OUTDIR] [-w WORKDIR] [NAME...]
#   URL      an InstallESDDmg.pkg on Apple's software update server (default: the one below)
#   OUTDIR   where the fonts go (default ./fonts-private, made readable by you only)
#   WORKDIR  scratch space, about 20 GB, removed at the end (default ./fonts-src)
#   NAME     font file names to take (default: the list below)
# Needs: curl, 7z, python3, fontconfig (fc-cache).
set -eu

url="http://swcdn.apple.com/content/downloads/08/44/041-90855-A_452WLVQACP/mzfvoi59bljh3w4w4lvwenfk0r1a2f7212/InstallESDDmg.pkg"
out=fonts-private
work=fonts-src
while getopts u:o:w: flag; do
  case "$flag" in
    u) url=$OPTARG ;;
    o) out=$OPTARG ;;
    w) work=$OPTARG ;;
    *) sed -n '2,14p' "$0"; exit 2 ;;
  esac
done
shift $((OPTIND - 1))

here=$(cd "$(dirname "$0")" && pwd)
for tool in curl 7z python3 fc-cache; do
  command -v "$tool" >/dev/null || { echo "missing: $tool" >&2; exit 1; }
done

echo "Apple's fonts, for your own use only: not redistributable, not part of this project."
echo "Reading: $url"

mkdir -p "$work" "$out"
chmod 700 "$out"
[ -f "$work/esd.pkg" ] || curl -fL --retry 3 -o "$work/esd.pkg" "$url"
7z x -y -o"$work/a" "$work/esd.pkg" >/dev/null
dmg=$(find "$work/a" -name '*.dmg' | head -1)
[ -n "$dmg" ] || { echo "no disk image inside the package" >&2; exit 1; }
7z x -y -o"$work/b" "$dmg" InstallESD/Packages/Core.pkg >/dev/null
core=$(find "$work/b" -name Core.pkg | head -1)
[ -n "$core" ] || { echo "no Core.pkg inside the disk image" >&2; exit 1; }
offset=$(python3 "$here/xar_payload.py" "$core" | cut -d' ' -f1)

if [ $# -eq 0 ]; then
  set -- HelveticaNeue.ttc Helvetica.ttc GillSans.ttc Avenir.ttc "Avenir Next.ttc" Menlo.ttc \
    Courier.ttc Times.ttc Arial.ttf "Arial Bold.ttf" "Arial Italic.ttf" "Arial Narrow.ttf" \
    "Courier New.ttf" "Courier New Bold.ttf" "Courier New Italic.ttf" "Times New Roman.ttf" \
    "Times New Roman Bold.ttf" "Times New Roman Italic.ttf" "Apple Color Emoji.ttc"
fi
python3 "$here/pbzx_fonts.py" "$core" "$out" "$offset" "$@"

rm -rf "$work"
mkdir -p "$HOME/.local/share/fonts"
ln -sfn "$(cd "$out" && pwd)" "$HOME/.local/share/fonts/kn-private"
fc-cache -f
echo "Helvetica Neue Medium resolves to: $(fc-match 'Helvetica Neue:medium' file)"
