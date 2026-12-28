"""Draw a small plane badge and emit a WIN32 resource stream. No SDK needed."""
import struct
from pathlib import Path
from PIL import Image,ImageDraw
OUT=Path(__file__).resolve().parent/'src'
pack=struct.pack
def badge(n):
    img=Image.new('RGBA',(32,32))
    d=ImageDraw.Draw(img)
    d.rounded_rectangle((0,0,31,31),radius=7,fill='#092448')
    d.rounded_rectangle((1,1,30,29),radius=6,fill='#12659b')
    d.ellipse((5,4,26,25),fill='#ffbd30')
    d.ellipse((7,6,24,23),fill='#0c365d')
    d.line((6,27,12,21),fill='#68fff0')
    d.line((2,25,7,20),fill='#68fff0')
    d.line((15,29,20,24),fill='#68fff0')
    d.polygon([(24,5),(26,5),(26,9),(22,14),(23,26),(20,29),(16,19),(11,23),(11,27),(9,28),(6,24),(3,22),(5,20),(9,20),(13,15),(3,11),(6,8),(17,10)],fill='#111734')
    d.polygon([(23,5),(26,5),(26,8),(22,13),(22,25),(20,27),(16,17),(10,22),(10,26),(8,26),(7,23),(3,21),(4,19),(9,19),(14,13),(4,10),(6,8),(18,9)],fill='#ff4a2e')
    d.polygon([(7,8),(10,8),(15,11),(14,13),(9,11)],fill='#fffce4')
    d.polygon([(19,16),(22,14),(22,20),(20,23),(18,20)],fill='#fffce4')
    d.polygon([(9,20),(20,8),(24,6),(26,6),(24,10),(12,20)],fill='#fffce4')
    d.polygon([(16,12),(20,9),(22,10),(19,14)],fill='#042858')
    d.line((17,12,19,10),fill='#69e8ef')
    d.polygon([(9,20),(16,14),(16,17),(9,22)],fill='#ff7e2c')
    if n!=32:img=img.resize((n,n),Image.Resampling.NEAREST)
    return img
def ih(n):
    im=badge(n).transpose(Image.Transpose.FLIP_TOP_BOTTOM)
    colors=sorted(set(im.getdata())) if not hasattr(im,'get_flattened_data') else sorted(set(im.get_flattened_data()))
    assert len(colors)<=16
    palette=b''.join(bytes((b,g,r,0)) for r,g,b,a in colors).ljust(64,b'\x00')
    xor=bytearray()
    for y in range(n):
        for x in range(0,n,2):
            xor.append(16*colors.index(im.getpixel((x,y)))+colors.index(im.getpixel((x+1,y))))
    pad=(n+31)//32*4
    andbuf=bytearray(pad*n)
    for y in range(n):
        for x in range(n):
            if not im.getpixel((x,y))[3]:andbuf[y*pad+x//8]|=128>>(x%8)
    return pack('<IiiHHIIiiII',40,n,n*2,1,4,0,len(xor),0,0,16,0)+palette+xor+andbuf
def resource(kind,name,data,lang=0x804):
    header=pack('<IIHHHHIHHII',len(data),32,65535,kind,65535,name,0,0x1030 if kind else 0,lang if kind else 0,0,0)
    return header+data+bytes(-len(data)%4)
n=32
bitmap=ih(n)
group=pack('<HHHBBBBHHIH',0,1,1,n,n,16,0,1,4,len(bitmap),1)
data=resource(0,0,b'')+resource(3,1,bitmap)+resource(14,101,group)
(OUT/'icon.res').write_bytes(data)
print('Icon resource',len(data),'bytes')
if __name__=='__main__':badge(n).resize((128,128),0).save(OUT.parent/'icon.png')
