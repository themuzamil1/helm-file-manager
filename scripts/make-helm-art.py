"""Draws Helm's own replacements for Atlas artwork that is not under the AGPL.

Usage: python scripts/make-helm-art.py   (needs Pillow)
Writes:
  crates/atlas-ui/assets/icons/atlas-app-icon.png          (the Helm wheel icon, 500 px)
  crates/atlas-ui/assets/illustrations/vault-folder-lock.png (folder + padlock, 1254 px)
  extensions/{cloud,media-thumbs,icon-manager}/icon.svg      (Phosphor icons, MIT)
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
S = 1254


def vertical(size, top, bottom):
    w, h = size
    grad = Image.new("RGBA", (1, h))
    for y in range(h):
        t = y / max(h - 1, 1)
        grad.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    return grad.resize((w, h))


def rounded(size, radius, fill_img):
    mask = Image.new("L", size, 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, size[0] - 1, size[1] - 1], radius=radius, fill=255)
    out = Image.new("RGBA", size, (0, 0, 0, 0))
    out.paste(fill_img, (0, 0), mask)
    return out


def lock_folder():
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    # soft shadow
    shadow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(shadow).rounded_rectangle([140, 300, 1120, 1000], radius=90, fill=(0, 0, 0, 110))
    img.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(40)))
    # back sheet with tab
    back = vertical((900, 640), (236, 238, 242, 255), (214, 217, 223, 255))
    back_layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    tab = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(tab)
    d.rounded_rectangle([150, 170, 560, 380], radius=70, fill=255)
    d.rounded_rectangle([150, 280, 1060, 860], radius=80, fill=255)
    back_full = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    back_full.paste(back.resize((S, S)), (0, 0))
    back_layer.paste(back_full, (0, 0), tab)
    img.alpha_composite(back_layer)
    # front panel
    front = rounded((1000, 560), 80, vertical((1000, 560), (168, 172, 180, 255), (120, 124, 132, 255)))
    img.alpha_composite(front, (120, 410))
    ImageDraw.Draw(img).rounded_rectangle([120, 410, 1119, 969], radius=80, outline=(205, 208, 214, 255), width=6)
    # badge
    cx, cy, r = 920, 830, 215
    badge = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    bd = ImageDraw.Draw(badge)
    bd.ellipse([cx - r - 8, cy - r - 8, cx + r + 8, cy + r + 8], fill=(190, 192, 198, 255))
    bd.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(28, 28, 30, 255))
    # padlock shackle
    bd.rounded_rectangle([cx - 78, cy - 140, cx + 78, cy + 20], radius=78, outline=(200, 202, 208, 255), width=30)
    # padlock body
    body = rounded((210, 160), 34, vertical((210, 160), (255, 112, 64, 255), (226, 52, 26, 255)))
    badge.alpha_composite(body, (cx - 105, cy - 40))
    bd.ellipse([cx - 18, cy + 4, cx + 18, cy + 40], fill=(255, 255, 255, 255))
    bd.rounded_rectangle([cx - 9, cy + 30, cx + 9, cy + 80], radius=9, fill=(255, 255, 255, 255))
    img.alpha_composite(badge)
    return img


def main():
    icon = Image.open(ROOT / "packaging/icons/helm.png").convert("RGBA").resize((500, 500), Image.LANCZOS)
    icon.save(ROOT / "crates/atlas-ui/assets/icons/atlas-app-icon.png")
    lock_folder().save(ROOT / "crates/atlas-ui/assets/illustrations/vault-folder-lock.png")
    ph = ROOT / "crates/atlas-ui/assets/icons/ph"
    for ext, name, color in [("cloud", "cloud", "#38BDF8"), ("media-thumbs", "image", "#A78BFA"), ("icon-manager", "palette", "#F59E0B")]:
        svg = (ph / f"{name}.svg").read_text(encoding="utf-8").replace('fill="currentColor"', f'fill="{color}"')
        (ROOT / "extensions" / ext / "icon.svg").write_text(svg, encoding="utf-8")


if __name__ == "__main__":
    main()
