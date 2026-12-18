#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (56, 189, 248)
BG, PANEL, LINE, TXT, MUT = (11,15,23), (22,32,47), (38,52,76), (232,237,245), (159,176,199)
TITLE = 'Rice and Grains Guide'
SUB = 'Water ratios, cooking and resting times for rice and grains.'
STATS = [('Water (ml)', 600), ('Cook (min)', 18), ('Rest (min)', 10), ('Servings', 8)]
MOTIF = 'pot'
N = 1911

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    if MOTIF == "nest":
        for k in range(5):
            rx, ry = (130-k*22)*s, (62-k*10)*s
            pts = []
            for t in range(0, 361, 6):
                r = math.radians(t); wob = 1 + 0.06*math.sin(r*7+k+phase)
                pts.append((cx+rx*wob*math.cos(r), cy+ry*wob*math.sin(r)))
            d.line(pts, fill=ACC, width=max(2, int(5*s)))
    elif MOTIF == "pot":
        for x in (-50, 0, 50):
            pts = [(cx+(x+12*math.sin((yy+phase*30)/14))*s, cy-yy*s) for yy in range(20, 96, 4)]
            d.line(pts, fill=ACC, width=max(2, int(6*s)))
        d.rounded_rectangle([cx-90*s, cy-14*s, cx+90*s, cy], radius=7*s, fill=ACC)
        d.polygon([(cx-80*s, cy), (cx+80*s, cy), (cx+64*s, cy+80*s), (cx-64*s, cy+80*s)], fill=PANEL, outline=LINE, width=3)
        for i, x in enumerate(range(-55, 66, 24)):
            d.ellipse([cx+(x-9)*s, cy+(28+(i%2)*18)*s, cx+(x+9)*s, cy+(38+(i%2)*18)*s], fill=ACC)
    elif MOTIF == "bowls":
        cols = [ACC, (245,158,11), (231,229,228)]
        for i, dx in enumerate((-95, 0, 95)):
            d.pieslice([cx+(dx-52)*s, cy-48*s, cx+(dx+52)*s, cy+52*s], 0, 180, fill=PANEL, outline=cols[i], width=4)
            for j in range(6):
                x, y = cx+(dx-32+j*13)*s, cy-(8+(j%2)*9)*s
                d.ellipse([x-8*s, y-6*s, x+8*s, y+6*s], fill=cols[i])
    elif MOTIF == "tins":
        cols = [ACC, (245,158,11), (74,222,128), (56,189,248), (232,121,249), (250,204,21)]
        for r in range(3):
            for c in range(4):
                x, y = cx+(-118+c*62)*s, cy+(-72+r*52)*s; col = cols[(r*4+c) % 6]
                d.rounded_rectangle([x, y, x+50*s, y+42*s], radius=9*s, fill=PANEL, outline=col, width=3)
                d.ellipse([x+16*s, y+6*s, x+34*s, y+24*s], fill=col)
                d.rounded_rectangle([x+11*s, y+30*s, x+39*s, y+35*s], radius=2, fill=col)
    elif MOTIF == "window":
        d.rounded_rectangle([cx-110*s, cy-86*s, cx+110*s, cy+42*s], radius=12*s, fill=(16,26,42), outline=LINE, width=4)
        d.line([cx, cy-86*s, cx, cy+42*s], fill=LINE, width=4)
        d.line([cx-110*s, cy-22*s, cx+110*s, cy-22*s], fill=LINE, width=4)
        d.ellipse([cx+52*s, cy-72*s, cx+86*s, cy-38*s], fill=ACC)
        for dx in (-72, -26, 22, 68):
            sway = 4*math.sin(phase+dx)
            d.line([cx+dx*s, cy+70*s, cx+(dx+sway)*s, cy+30*s], fill=ACC, width=max(2, int(4*s)))
            d.ellipse([cx+(dx-16+sway)*s, cy+22*s, cx+(dx+sway)*s, cy+34*s], fill=ACC)
            d.ellipse([cx+(dx+sway)*s, cy+16*s, cx+(dx+16+sway)*s, cy+28*s], fill=ACC)
        d.polygon([(cx-100*s, cy+70*s), (cx+100*s, cy+70*s), (cx+88*s, cy+94*s), (cx-88*s, cy+94*s)], fill=(36,26,51), outline=ACC, width=3)

def frame(wpx, hpx, phase=0.0, full=True):
    img = Image.new("RGB", (wpx, hpx), BG)
    d = ImageDraw.Draw(img)
    for i in range(160):
        d.line([(wpx-i*3, 0), (wpx, i*2)], fill=tuple(int(BG[c]+(ACC[c]-BG[c])*0.10*(1-i/160)) for c in range(3)))
    d.text((48, 40), f"ara{N}", font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(44 if full else 34, True), fill=TXT)
    d.text((48, 140 if full else 128), SUB[:74], font=font(21), fill=MUT)
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = wpx-250+i*66
        d.rounded_rectangle([x, 44, x+56, 84], radius=20, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x+14, 54), lab, font=font(19, True), fill=BG if i == 0 else MUT)
    motif(d, wpx//2, int(hpx*0.52), 1.45 if full else 1.05, phase)
    if full:
        cw = (wpx-96-3*16)//4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48+i*(cw+16); y = hpx-168
            d.rounded_rectangle([x, y, x+cw, y+118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x+20, y+18), str(val), font=font(38, True), fill=ACC)
            d.text((x+20, y+72), lab.upper()[:26], font=font(16, True), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1280, 800).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 500, phase=i*0.45, full=False) for i in range(14)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
