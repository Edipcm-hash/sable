#!/usr/bin/env python3
"""Build the README demo GIF from a short, illustrative Sable v2.3.0 terminal flow.

The CLI messages are Turkish because the binary's human-readable output is Turkish.
Command lines use the real v2.3.0 flags; paths are shortened to bare file names so
the demo stays within one 960x540 terminal frame.
"""

from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "assets" / "why-sable-demo.gif"
W, H = 960, 540
BG = "#0b1220"
FG = "#e6edf3"
MUTED = "#8b98a9"
GREEN = "#7ee787"
CYAN = "#79c0ff"
YELLOW = "#f2cc60"
RED = "#ff7b72"

# (seconds, [(style, text), ...]); the whole 14-line scene fits above the footer.
SCENE = [
    (0.0, [("title", "Sable v2.3.0 — şifrele · imzala · doğrula · çöz")]),
    (1.4, [("prompt", "$ sable keygen --out alice.sdrk")]),
    (2.3, [("out", "  kimlik oluşturuldu: alice.sdrk + açık anahtarlar")]),
    (3.4, [("prompt", "$ sable encrypt report.pdf --to bob.sdrpub --sign alice.sdrk --armor \\")]),
    (3.9, [("prompt", "      -o report.pdf.sdr.asc")]),
    (5.0, [("out", "  şifrelendi · Ed25519 + ML-DSA-65 · ASCII armor")]),
    (6.0, [("prompt", "$ sable verify report.pdf.sdr.asc --from alice.sigpub")]),
    (7.0, [("ok", "  gönderen imzası doğrulandı")]),
    (7.9, [("prompt", "$ sable decrypt report.pdf.sdr.asc --key bob.sdrk \\")]),
    (8.4, [("prompt", "      --from alice.sigpub -o report.pdf")]),
    (9.6, [("ok", "  çözüldü · imza doğrulandı")]),
    (10.6, [("prompt", "$ head -n 1 report.pdf.sdr.asc")]),
    (11.5, [("armor", "-----BEGIN SABLE MESSAGE-----")]),
    (12.4, [("final", "tek dosya · hibrit şifreleme · hibrit imza")]),
]


def pick_font(bold: bool, size: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    names = (
        [r"C:\Windows\Fonts\consolab.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"]
        if bold
        else [r"C:\Windows\Fonts\consola.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"]
    )
    for name in names:
        path = Path(name)
        if path.is_file():
            return ImageFont.truetype(str(path), size)
    try:
        return ImageFont.load_default(size=size)
    except TypeError:  # Pillow without the size argument
        return ImageFont.load_default()


FONT = pick_font(False, 18)
FONT_BOLD = pick_font(True, 18)
FONT_TITLE = pick_font(True, 22)
FONT_SMALL = pick_font(False, 14)


def draw_frame(elapsed: float) -> Image.Image:
    image = Image.new("RGB", (W, H), "#0a0f18")
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle((22, 22, W - 22, H - 22), radius=16, fill=BG, outline="#263244", width=2)
    draw.ellipse((46, 42, 60, 56), fill=RED)
    draw.ellipse((70, 42, 84, 56), fill=YELLOW)
    draw.ellipse((94, 42, 108, 56), fill=GREEN)
    draw.text((130, 40), "sable — bash", font=FONT_SMALL, fill=MUTED)

    colors = {
        "title": CYAN,
        "prompt": GREEN,
        "out": FG,
        "ok": GREEN,
        "armor": CYAN,
        "final": GREEN,
    }
    y = 78
    for start, lines in SCENE:
        if elapsed < start:
            break
        reveal = min(1.0, (elapsed - start) / 0.35)
        for style, text in lines:
            font = FONT_TITLE if style == "title" else FONT_BOLD if style == "ok" else FONT
            color = colors[style]
            if reveal < 1.0:
                shown = text[: max(1, int(len(text) * reveal))]
                draw.text((52, y), shown, font=font, fill=color)
                if style == "prompt":
                    end = 52 + draw.textlength(shown, font=font)
                    draw.rectangle((end + 3, y + 2, end + 13, y + 21), fill=color)
            else:
                draw.text((52, y), text, font=font, fill=color)
            width = draw.textlength(text, font=font)
            if 52 + width > W - 30:
                raise ValueError(f"text overflows frame: {text!r} ({width:.0f}px)")
            y += 32 if style == "title" else 27

    footer_y = H - 40
    draw.text((52, footer_y), "github.com/Edipcm-hash/sable", font=FONT_SMALL, fill=MUTED)
    warning = "Beta / Experimental · bağımsız denetim yok · üretim için değil"
    draw.text(
        (W - 52 - draw.textlength(warning, font=FONT_SMALL), footer_y),
        warning,
        font=FONT_SMALL,
        fill=MUTED,
    )
    return image


def main() -> None:
    total = 15.2
    fps = 8
    frames = []
    elapsed = 0.0
    while elapsed <= total:
        frames.append(draw_frame(elapsed).convert("P", palette=Image.Palette.ADAPTIVE))
        elapsed += 1.0 / fps
    frames[0].save(
        OUT,
        save_all=True,
        append_images=frames[1:],
        duration=1000 // fps,
        loop=0,
        optimize=True,
    )
    print(f"wrote {OUT} ({OUT.stat().st_size} bytes, {len(frames)} frames)")


if __name__ == "__main__":
    main()
