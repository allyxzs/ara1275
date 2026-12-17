#!/usr/bin/env python3
"""Generate assets/print.png, assets/demo.gif and assets/logo.svg (PIL)."""
from PIL import Image, ImageDraw, ImageFont
import os
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#4ade80"; ACCENT2="#16a34a"; BG="#07130c"; INK="#ecfdf5"; MUTED="#a7c4b5"
TITLE="ARA 1275 — Internal Training Manager"
SUB="Training tracks per team, completion and deadlines — organized on your machine only."
METRICS=['Tracks', 'Overall completion %', 'Planned hours', 'Tracks at risk']
ITEMS=[('Support — Customer Care Basics', '21/24 completed · due in 12d', 87.5), ('Sales — Product Playbook', '9/18 completed · due in 4d', 50.0), ('Operations — Workplace Safety', '30/32 completed · due in 20d', 93.8), ('Engineering — Secure Coding', '6/15 completed · due in 3d', 40.0), ('People — Inclusive Hiring', '10/10 completed · due in 30d', 100.0)]
LAYOUT="lanes"
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def font(sz,bold=False):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",):
        try: return ImageFont.truetype(p,sz)
        except Exception: pass
    return ImageFont.load_default()
def frame(w,h,frac):
    im=Image.new("RGB",(w,h),hx(BG)); d=ImageDraw.Draw(im,"RGBA")
    for i in range(90):
        r=int(w*0.55*(1-i/90)); d.ellipse([-r//2,-r//2,r,r//2],fill=hx(ACCENT2)+(3,))
    d.rounded_rectangle([36,30,250,74],22,fill=(255,255,255,22),outline=(255,255,255,60))
    d.text((58,42),"ARA 1275",font=font(22,True),fill=hx(ACCENT))
    d.rounded_rectangle([w-250,30,w-36,74],22,fill=(255,255,255,22),outline=(255,255,255,60))
    d.text((w-228,42),"EN  PT  ES",font=font(20,True),fill=hx(INK))
    d.text((36,96),TITLE,font=font(40,True),fill=hx(INK))
    # wrap subtitle
    words=SUB.split(); lines=[]; cur=""
    for wd in words:
        if len(cur+" "+wd)>78: lines.append(cur); cur=wd
        else: cur=(cur+" "+wd).strip()
    lines.append(cur)
    for i,l in enumerate(lines[:2]): d.text((36,150+i*28),l,font=font(21),fill=hx(MUTED))
    cw=(w-72-3*16)//4
    for i,(label,val) in enumerate(zip(METRICS,[str(x[2]) for x in ITEMS[:4]])):
        x=36+i*(cw+16); y=225
        d.rounded_rectangle([x,y,x+cw,y+118],24,fill=(255,255,255,18),outline=(255,255,255,55))
        d.text((x+18,y+16),label[:24],font=font(17),fill=hx(MUTED))
        d.text((x+18,y+48),val,font=font(42,True),fill=hx(ACCENT))
    y=375
    for name,detail,score in ITEMS:
        bh=64 if LAYOUT!="panel" else 58
        d.rounded_rectangle([36,y,w-36,y+bh],20,fill=(255,255,255,16),outline=(255,255,255,45))
        d.text((58,y+10),name[:52],font=font(20,True),fill=hx(INK))
        d.text((58,y+36),detail[:80],font=font(16),fill=hx(MUTED))
        bw=int((w-260)*min(100,score)/100*frac)
        d.rounded_rectangle([w-300,y+16,w-70,y+30],7,fill=(255,255,255,40))
        if bw>4: d.rounded_rectangle([w-300,y+16,w-300+bw,y+30],7,fill=hx(ACCENT))
        d.text((w-62,y+12),str(score),font=font(18,True),fill=hx(ACCENT))
        y+=bh+14
        if y>h-80: break
    return im
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1200,800,1.0).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(960,640,f) for f in (0.15,0.4,0.65,0.85,1.0,1.0)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=450,loop=0)
    logo=f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240"><rect width="240" height="240" rx="52" fill="#07130c"/><circle cx="120" cy="104" r="58" fill="none" stroke="#4ade80" stroke-width="14"/><path d="M62 176 Q120 140 178 176" fill="none" stroke="#16a34a" stroke-width="14" stroke-linecap="round"/><text x="120" y="122" text-anchor="middle" font-family="sans-serif" font-size="42" font-weight="bold" fill="#ecfdf5">1275</text></svg>\n'''
    open(os.path.join(ROOT,"assets","logo.svg"),"w").write(logo)
if __name__=="__main__": main()
