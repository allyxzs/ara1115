#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic).

Mirrors the real dark UI: palette, hero element and demo numbers.
"""
import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
CFG = {'kind': 'breath', 'badge': 'ARA 1115', 'title': 'Mental Health Companion', 'subtitle': 'Routines · check-ins · guided breathing', 'hero_label': 'Guided breathing 4-4-4', 'hero_big': 'Breathe in', 'hero_small': '', 'hero_w': 470, 'bg': (6, 21, 18), 'panel': (12, 36, 32), 'line': (30, 80, 72), 'accent': (45, 212, 191), 'accent2': (249, 168, 212), 'accent3': (153, 246, 228), 'text': (236, 253, 245), 'muted': (159, 196, 184), 'tiles': [('7', 'CHECK-INS'), ('6.6', 'AVG SLEEP (H)'), ('3.0', 'AVG MOOD (1-5)'), ('25', 'BREATHING CYCLES')], 'rows': [('Sleep pattern', '6.6h'), ('Care habits logged', '17'), ('Day streak', '7')]}

def font(size, bold=False):
    name = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    try:
        return ImageFont.truetype(name, size)
    except Exception:
        return ImageFont.load_default()

def rr(d, box, r, fill=None, outline=None, width=1):
    d.rounded_rectangle(box, radius=r, fill=fill, outline=outline, width=width)

def hero(d, x, y, w, h, t):
    kind = CFG["kind"]; acc = tuple(CFG["accent"]); acc2 = tuple(CFG["accent2"])
    panel = tuple(CFG["panel"]); line = tuple(CFG["line"]); muted = tuple(CFG["muted"]); text = tuple(CFG["text"])
    rr(d, (x, y, x+w, y+h), 24, fill=panel, outline=line, width=2)
    d.text((x+26, y+20), CFG["hero_label"], font=font(21, True), fill=text)
    if kind == "ring":
        cx, cy, r = x+w//2, y+h//2+16, min(w, h)//2-52
        d.ellipse((cx-r, cy-r, cx+r, cy+r), outline=line, width=16)
        d.arc((cx-r, cy-r, cx+r, cy+r), start=-90, end=-90+int(360*t), fill=acc, width=16)
        d.text((cx, cy-24), CFG["hero_big"], font=font(52, True), fill=text, anchor="ma")
        d.text((cx, cy+36), CFG["hero_small"], font=font(19), fill=muted, anchor="ma")
    elif kind == "stairs":
        bars = CFG["bars"]; n = len(bars); bw = (w-70)//n
        base = y+h-46; top = y+70
        for i, v in enumerate(bars):
            bh = int((base-top) * (v/max(bars)) * min(1.0, t*1.4))
            bx = x+35+i*bw
            col = acc if i % 4 != 3 else acc2
            rr(d, (bx+4, base-bh, bx+bw-8, base), 8, fill=col)
            d.text((bx+bw//2, base+8), str(i+1), font=font(16), fill=muted, anchor="ma")
            d.text((bx+bw//2, base-bh-24), str(v), font=font(16, True), fill=text, anchor="ma")
    elif kind == "breath":
        cx, cy = x+w//2, y+h//2+18
        scale = 0.72 + 0.28*math.sin(t*math.pi*2)
        for i, col in enumerate([acc2, acc, tuple(CFG["accent3"])]):
            r = int((min(w, h)//2-40-i*30)*scale)
            d.ellipse((cx-r, cy-r, cx+r, cy+r), outline=col, width=5)
        d.text((cx, cy-16), CFG["hero_big"], font=font(30, True), fill=text, anchor="ma")
        for i in range(7):
            gx = x+40+i*((w-80)//6)
            d.ellipse((gx-7, y+h-34, gx+7, y+h-20), fill=acc if i % 2 == 0 else acc2)
    elif kind == "lighthouse":
        cx = x+w//2
        ang = -0.6 + 1.2*t
        bx, by = cx+int(math.sin(ang)*(w//2-30)), y+90+int(abs(math.cos(ang))*40)
        d.polygon([(cx, y+96), (bx, by-34), (bx, by+34)], fill=tuple(CFG["beam"]))
        d.polygon([(cx-34, y+h-40), (cx+34, y+h-40), (cx+18, y+120), (cx-18, y+120)], fill=panel, outline=acc, width=3)
        for i in range(3):
            yy = y+150+i*52
            d.line((cx-24+i*3, yy, cx+24-i*3, yy), fill=acc2, width=7)
        d.ellipse((cx-17, y+82, cx+17, y+116), fill=acc)
        d.text((cx, y+h-34), CFG["hero_small"], font=font(18), fill=muted, anchor="ma")

def frame(w, h, t):
    img = Image.new("RGB", (w, h), tuple(CFG["bg"]))
    d = ImageDraw.Draw(img)
    acc = tuple(CFG["accent"]); acc2 = tuple(CFG["accent2"]); text = tuple(CFG["text"])
    muted = tuple(CFG["muted"]); panel = tuple(CFG["panel"]); line = tuple(CFG["line"])
    rr(d, (28, 24, 168, 78), 16, fill=acc)
    d.text((98, 36), CFG["badge"], font=font(24, True), fill=(8, 17, 13), anchor="ma")
    d.text((188, 28), CFG["title"], font=font(33, True), fill=text)
    d.text((190, 68), CFG["subtitle"], font=font(19), fill=muted)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        bx = w-238+i*70
        rr(d, (bx, 28, bx+60, 72), 22, fill=acc if i == 0 else panel, outline=line)
        d.text((bx+30, 38), lab, font=font(19, True), fill=(8, 17, 13) if i == 0 else muted, anchor="ma")
    hero(d, 28, 104, CFG["hero_w"], h-140, t)
    cx = 28+CFG["hero_w"]+20; cw = w-cx-28
    tiles = CFG["tiles"]
    tw = (cw-12)//2
    for i, (v, k) in enumerate(tiles):
        tx = cx+(i % 2)*(tw+12); ty = 104+(i//2)*118
        rr(d, (tx, ty, tx+tw, ty+104), 18, fill=panel, outline=line, width=2)
        d.text((tx+18, ty+14), v, font=font(38, True), fill=acc if i % 2 == 0 else acc2)
        d.text((tx+18, ty+64), k, font=font(16), fill=muted)
    ly = 104+((len(tiles)+1)//2)*118+6
    for label, val in CFG["rows"]:
        if ly+52 > h-24: break
        rr(d, (cx, ly, cx+cw, ly+46), 14, fill=panel, outline=line)
        d.text((cx+16, ly+12), label, font=font(18), fill=text)
        d.text((cx+cw-16, ly+12), val, font=font(18, True), fill=acc, anchor="ra")
        ly += 56
    return img

def main():
    ASSETS.mkdir(exist_ok=True)
    frame(1200, 750, 0.25).save(ASSETS/"print.png")
    frames = [frame(960, 600, i/13) for i in range(14)]
    frames[0].save(ASSETS/"demo.gif", save_all=True, append_images=frames[1:], duration=110, loop=0)
    print("assets/print.png + assets/demo.gif")

if __name__ == "__main__":
    main()
