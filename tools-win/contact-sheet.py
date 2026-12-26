"""Hoja de contactos: python contact-sheet.py salida.png ancho_celda archivo..."""
import sys
from PIL import Image, ImageDraw
out, w, fs = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
cols = max(1, 1600 // w); h = w * 3 // 4 + 14
im = Image.new("RGB", (cols * w, h * -(-len(fs) // cols)), (70, 30, 90)); d = ImageDraw.Draw(im)
for i, f in enumerate(fs):
    a = Image.open(f).convert("RGBA"); a.thumbnail((w - 4, h - 16))
    x, y = i % cols * w, i // cols * h
    im.paste(a, (x + 2, y + 14), a)
    d.text((x + 2, y + 1), f.replace("\\", "/").split("/")[-1].replace("tex1_", "")[:w // 6], fill=(0, 255, 0))
im.save(out)
