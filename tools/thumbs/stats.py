"""Aggregate image statistics for thumbnail comparison (numbers only, no pictures kept).

For each slide pair: blurred difference (layout vs fine detail), signed mean per channel
(ours minus Keynote's), and the difference per third of the slide (top, middle, bottom).
"""

import io

from PIL import ImageChops, ImageCms, ImageFilter, ImageStat


def to_srgb(image):
    """`image` as sRGB: newer Keynote writes thumbnails with a Display P3 profile, Keynote 1
    untagged gamma 1.8 TIFFs."""
    profile = image.info.get("icc_profile")
    if not profile:
        rgb = image.convert("RGB")
        if image.format == "TIFF":
            # Keynote 1's thumbnails: untagged TIFFs holding the Mac's gamma 1.8 values (its
            # untagged small copies of Apple RGB pictures hold the originals' raw values).
            table = [round(255 * (v / 255) ** (1.8 / 2.2)) for v in range(256)]
            return rgb.point(table * 3)
        return rgb
    source = ImageCms.ImageCmsProfile(io.BytesIO(profile))
    return ImageCms.profileToProfile(image.convert("RGB"), source, ImageCms.createProfile("sRGB"), outputMode="RGB")


def blurred(ours, theirs):
    """The mean difference after blurring both: edge noise (anti-aliasing, a pixel of shift,
    JPEG softness) mostly cancels, a missing or moved or recoloured block survives."""
    soft = ImageFilter.GaussianBlur(3)
    diff = ImageChops.difference(ours.filter(soft), theirs.filter(soft))
    return sum(ImageStat.Stat(diff).mean) / 3 / 255 * 100


def pair_stats(ours, theirs):
    """Numbers describing how `ours` (already resized to `theirs`) differs."""
    blur = ImageChops.difference(ours.filter(ImageFilter.GaussianBlur(3)), theirs.filter(ImageFilter.GaussianBlur(3)))
    signed = [(a - b) / 255 * 100 for a, b in zip(ImageStat.Stat(ours).mean, ImageStat.Stat(theirs).mean, strict=True)]
    thirds = []
    height = theirs.height
    for i in range(3):
        box = (0, i * height // 3, theirs.width, (i + 1) * height // 3)
        diff = ImageChops.difference(ours.crop(box), theirs.crop(box))
        thirds.append(sum(ImageStat.Stat(diff).mean) / 3 / 255 * 100)
    gray = ImageChops.difference(ours.convert("L"), theirs.convert("L"))
    return {
        "blurred": sum(ImageStat.Stat(blur).mean) / 3 / 255 * 100,
        "signed_rgb": signed,
        "thirds": thirds,
        "gray": ImageStat.Stat(gray).mean[0] / 255 * 100,
        "ours_dark": sum(1 for v in ours.convert("L").getdata() if v < 40) / (theirs.width * theirs.height) * 100,
        "theirs_dark": sum(1 for v in theirs.convert("L").getdata() if v < 40) / (theirs.width * theirs.height) * 100,
    }


def summary(rows):
    """Averages of `pair_stats` rows, as text."""
    if not rows:
        return "no slides"
    n = len(rows)

    def avg(key):
        return sum(r[key] for r in rows) / n

    rgb = [sum(r["signed_rgb"][i] for r in rows) / n for i in range(3)]
    thirds = [sum(r["thirds"][i] for r in rows) / n for i in range(3)]
    return (
        f"slides {n}: blurred {avg('blurred'):.2f}%, gray {avg('gray'):.2f}%, "
        f"signed rgb {rgb[0]:+.2f} {rgb[1]:+.2f} {rgb[2]:+.2f}, "
        f"thirds {thirds[0]:.2f} {thirds[1]:.2f} {thirds[2]:.2f}, "
        f"dark pixels ours {avg('ours_dark'):.1f}% theirs {avg('theirs_dark'):.1f}%"
    )


__all__ = ["blurred", "pair_stats", "summary", "to_srgb"]
