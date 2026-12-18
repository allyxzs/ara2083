#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import os, math
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#e879f9"; ACCENT2 = "#a855f7"
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750
    img=Image.new("RGB",(W,H),hx("#160a1c")); d=ImageDraw.Draw(img,"RGBA")
    d.ellipse([-180,-220,420,320],fill=hx(ACCENT)+(55,))
    d.ellipse([820,420,1360,900],fill=hx(ACCENT2)+(45,))
    d.rounded_rectangle([48,36,700,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,50),"ARA 2083 · Claims Evidence Lab",font=font(26,True),fill=(248,250,252))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72
        d.rounded_rectangle([x,36,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+16,52),lab,font=font(20,True),fill=(17,24,39) if i==0 else (226,232,240))
    d.text((52,118),"Claims Evidence Lab",font=font(34,True),fill=(248,250,252))
    d.rounded_rectangle([48,180,700,690],32,fill=(255,255,255,16),outline=(255,255,255,50),width=2)
    hero="thermometer"
    if hero=="thermometer":
        x0,y0,x1,y1=330,230,410,590
        d.rounded_rectangle([x0,y0,x1,y1],40,fill=(255,255,255,28),outline=hx(ACCENT),width=4)
        lvl=0.417+0.08*t; y=y1-(y1-y0)*lvl
        d.rounded_rectangle([x0+12,y,x1-12,y1-8],28,fill=hx(ACCENT))
        d.ellipse([315,575,425,685],fill=hx(ACCENT))
        for i in range(5):
            yy=y1-i*(y1-y0)/4
            d.line([(x1+16,yy),(x1+56,yy)],fill=(255,255,255,170),width=4)
            d.text((x1+66,yy-13),str(i*25),font=font(22,True),fill=(226,232,240))
        d.text((110,300),"EVIDENCE",font=font(26,True),fill=hx(ACCENT))
        d.text((110,340),"41.7",font=font(64,True),fill=(255,255,255))
    elif hero=="veil":
        d.ellipse([540,215,650,325],fill=(253,230,138,255))
        for i,(yy,hh,op) in enumerate([(330,54,190),(400,38,130),(452,26,90)]):
            d.rounded_rectangle([90,yy+int(8*math.sin(t*6+i)),660,yy+hh],20,fill=hx(ACCENT if i%2==0 else ACCENT2)+(op,))
        pts=[(90+i*8,600+34*math.sin(i/9+t*4)) for i in range(72)]
        d.polygon(pts+[(660,690),(90,690)],fill=(20,83,45,235))
        d.text((110,240),"COOLING 1.50 K",font=font(34,True),fill=(255,255,255))
    else:
        vals=[79,83,83,72,85,66]
        for i,v in enumerate(vals):
            x=110+i*94; h=int((v+6*t)*5.2)
            d.rounded_rectangle([x,640-h,x+62,640],16,fill=hx(ACCENT if i%2==0 else ACCENT2))
            d.text((x+10,650),str(v),font=font(22,True),fill=(226,232,240))
        d.text((110,225),"EFFECTIVE 593 Mt/yr",font=font(32,True),fill=(255,255,255))
    cards=[('MEAN EVIDENCE', '41.7'), ('STRONGEST', 'cohort 90'), ('SPECULATIVE', '3')]
    for i,(lab,val) in enumerate(cards):
        y=180+i*132
        d.rounded_rectangle([732,y,1152,y+112],28,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((762,y+18),lab,font=font(19,True),fill=hx(ACCENT))
        d.text((762,y+48),val,font=font(38,True),fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
