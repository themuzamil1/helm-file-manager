"""Draws the Helm icon (ship's wheel on a black rounded square) and the in-app white logo.

Usage: python scripts/make-helm-icon.py   (needs Pillow)
"""
import math
from pathlib import Path
from PIL import Image, ImageDraw

S = 2048  # drawing size, scaled down afterwards


def wheel(draw, color, scale=1.0, bold=False):
    c = S / 2
    r = S * 0.262 * scale                      # rim radius
    rim = S * (0.072 if bold else 0.056) * scale
    spoke = S * (0.058 if bold else 0.040) * scale
    tip = S * 0.405 * scale                    # handle end
    knob = S * (0.050 if bold else 0.038) * scale
    for k in range(4 if bold else 8):
        a = math.radians(k * (90 if bold else 45))
        dx, dy = math.cos(a), math.sin(a)
        px, py = -dy * spoke / 2, dx * spoke / 2
        ex, ey = c + dx * tip, c + dy * tip
        draw.polygon([(c + px, c + py), (c - px, c - py), (ex - px, ey - py), (ex + px, ey + py)], fill=color)
        draw.ellipse([ex - knob, ey - knob, ex + knob, ey + knob], fill=color)
    draw.ellipse([c - r - rim / 2, c - r - rim / 2, c + r + rim / 2, c + r + rim / 2], outline=color, width=int(rim))
    hub = S * (0.085 if bold else 0.075) * scale
    draw.ellipse([c - hub, c - hub, c + hub, c + hub], fill=color)


def app_icon(bold=False):
    top, bottom = (30, 30, 32), (0, 0, 0)
    grad = Image.new("RGB", (1, S))
    for y in range(S):
        t = y / (S - 1)
        grad.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    mask = Image.new("L", (S, S), 0)
    m = int(S * 0.03)
    ImageDraw.Draw(mask).rounded_rectangle([m, m, S - m, S - m], radius=int(S * 0.22), fill=255)
    icon = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    icon.paste(grad.resize((S, S)), (0, 0), mask)
    draw = ImageDraw.Draw(icon)
    # A thin grey edge keeps the black square visible on a dark taskbar.
    draw.rounded_rectangle([m, m, S - m, S - m], radius=int(S * 0.22), outline=(92, 92, 98, 255), width=int(S * (0.045 if bold else 0.016)))
    wheel(draw, (255, 255, 255, 255), bold=bold)
    return icon


src = Path(__file__).resolve().parent.parent
full, small = app_icon(), app_icon(bold=True)
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
frames = [(small if s <= 20 else full).resize((s, s), Image.LANCZOS) for s in sizes]
icons = src / "packaging/icons"
frames[-1].save(icons / "helm.ico", sizes=[(s, s) for s in sizes], append_images=frames[:-1])
full.resize((512, 512), Image.LANCZOS).save(icons / "helm.png")
logo = Image.new("RGBA", (S, S), (255, 255, 255, 0))
wheel(ImageDraw.Draw(logo), (255, 255, 255, 255), scale=1.1)
logo.resize((500, 500), Image.LANCZOS).save(src / "crates/atlas-ui/assets/icons/helm-logo.png")
