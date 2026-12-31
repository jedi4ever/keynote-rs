# Measuring with the real Mac fonts

Keynote decks name Apple's fonts: Helvetica Neue in many weights, Gill Sans, Avenir, Menlo,
Apple Color Emoji. The comparison against Keynote's thumbnails (`make thumbs`) is only fair
when the measuring machine has them. Without them it measures font substitution: on a
private set of 14,449 slides, installing the fonts moved "close" from 48 % to 73 % with no
change to the renderer.

**The fonts are not in this repository and never will be.** They are Apple's, and Apple
licenses them for use on Apple hardware. This page documents how we put them on a Linux
measuring box, as a private measuring aid; whether that suits you is your call. On a Mac
you already have them and need none of this.

`kn` itself needs no Apple font: it names the deck's fonts and falls back to free
look-alikes ([fonts](format/fonts.md), [ADR 0022](adrs/0022-font-fallbacks.md)).

## Where the fonts come from

A macOS installer from Apple's own software update server (`swcdn.apple.com`), which Apple
serves to anyone; the software update catalog lists the packages of each release. The
installer part that holds the system fonts is `InstallESDDmg.pkg` (several GB).

## Steps

The short way, run explicitly and never by `make check`:

```sh
make fonts                      # into ./fonts-private (git-ignored); FONTS_DIR=... to change
```

It runs `tools/fonts/fetch_mac_fonts.sh` (`-u URL` for another macOS release, font file
names as arguments to take others), which does the steps below. It needs `curl`, `7z`,
`python3` and fontconfig, and about 20 GB of scratch space that it removes at the end.

By hand:

1. Download `InstallESDDmg.pkg` of a macOS release from the catalog.
2. Unpack it with `7z` (no network needed from here on):

   ```sh
   7z x -oa InstallESDDmg.pkg
   7z x -ob "$(find a -name '*.dmg' | head -1)" InstallESD/Packages/Core.pkg
   ```

3. `Core.pkg` is a xar archive; its `Payload` is a pbzx-wrapped cpio stream. Find the
   payload and pull the fonts out of it by file name:

   ```sh
   core=$(find b -name Core.pkg)
   offset=$(python3 tools/fonts/xar_payload.py "$core" | cut -d' ' -f1)
   mkdir -p fonts-private
   python3 tools/fonts/pbzx_fonts.py "$core" fonts-private "$offset" \
     HelveticaNeue.ttc Helvetica.ttc GillSans.ttc Avenir.ttc "Avenir Next.ttc" Menlo.ttc \
     Courier.ttc Times.ttc "Apple Color Emoji.ttc"
   ```

   Add the file names your decks need: the fonts a deck names are the `font-family` values in
   the page `kn html` writes.
4. Make the folder visible to fontconfig, readable by you only:

   ```sh
   chmod 700 fonts-private
   mkdir -p ~/.local/share/fonts && ln -s "$PWD/fonts-private" ~/.local/share/fonts/kn-private
   fc-cache -f
   fc-match "Helvetica Neue:medium"      # expect HelveticaNeue.ttc
   fc-match "Apple Color Emoji" family
   ```

5. Remove the download and the unpacked folders.

## What we installed

19 files: Helvetica Neue, Helvetica, Gill Sans, Avenir, Avenir Next, Menlo, Courier, Times
(collections), Arial, Arial Narrow, Courier New and Times New Roman (regular, bold, italic),
and Apple Color Emoji.

## Known limits

- The emoji font is as old as the installer it came from: newer emoji draw as empty boxes
  and score as "different" (36 slides of the private set). Use a newer macOS release for
  the emoji font.
- Check the ruler's fonts before chasing a placement gap: with substitute fonts, correct
  layouts score as misplaced.
