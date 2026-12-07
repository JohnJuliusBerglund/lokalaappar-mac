# Ritar LokalaAppars ikon (tre lappar på en grön tavla) till app-ikon.png, 1024 × 1024.
# Körs av GitHub-bygget när app-ikon.png saknas. Vill du ha en egen ikon:
# lägg en egen app-ikon.png (1024 × 1024) i repots översta mapp.
from PIL import Image, ImageDraw, ImageFilter

S = 1024
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
m, r = 100, 185
bg = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(bg).rounded_rectangle([m, m, S - m, S - m], r, fill=(61, 107, 69, 255))
sh = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(sh).rounded_rectangle([m, m + 14, S - m, S - m + 14], r, fill=(0, 0, 0, 90))
sh = sh.filter(ImageFilter.GaussianBlur(18))
img = Image.alpha_composite(img, sh)
img = Image.alpha_composite(img, bg)


def lapp(cx, cy, w, h, vinkel, farg, nal):
    L = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(L)
    d.rounded_rectangle([cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2], 14, fill=farg)
    for i in range(3):
        y = cy - h / 2 + h * 0.42 + i * h * 0.15
        d.rounded_rectangle([cx - w * 0.32, y, cx + w * (0.32 if i < 2 else 0.1), y + h * 0.045], 6, fill=(0, 0, 0, 40))
    L = L.rotate(vinkel, center=(cx, cy), resample=Image.BICUBIC)
    alfa = L.split()[3].point(lambda a: a * 0.35)
    skugga = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    skugga.putalpha(alfa)
    skugga = skugga.transform((S, S), Image.AFFINE, (1, 0, -6, 0, 1, -12)).filter(ImageFilter.GaussianBlur(10))
    ut = Image.alpha_composite(skugga, L)
    dp = ImageDraw.Draw(ut)
    dp.ellipse([cx - 26, cy - h / 2 + 10, cx + 26, cy - h / 2 + 62], fill=nal)
    dp.ellipse([cx - 12, cy - h / 2 + 22, cx + 2, cy - h / 2 + 36], fill=(255, 255, 255, 140))
    return ut


img = Image.alpha_composite(img, lapp(380, 430, 300, 300, 7, (250, 244, 226, 255), (200, 60, 50, 255)))
img = Image.alpha_composite(img, lapp(650, 470, 270, 270, -6, (255, 226, 140, 255), (40, 90, 160, 255)))
img = Image.alpha_composite(img, lapp(520, 690, 330, 250, -2, (236, 246, 236, 255), (220, 150, 40, 255)))
img.save("app-ikon.png")
print("app-ikon.png klar")
