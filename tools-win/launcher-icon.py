"""Dibuja launcher/assets/launcher.ico (dibujo propio: el boton de hielo del launcher) y lo compila
junto al manifiesto en launcher/assets/launcher.res. Uso: python tools-win/launcher-icon.py"""
import glob, os, subprocess
from PIL import Image, ImageDraw, ImageFilter
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'launcher', 'assets'))
N = 1024
def capa(): return Image.new('RGBA', (N, N), (0, 0, 0, 0))
fondo = capa(); px = fondo.load()
for y in range(N):
    for x in range(N):
        k = (x * .4 + y) / (N * 1.4)
        b = max(0, 1 - ((x - 260) ** 2 + (y - 220) ** 2) ** .5 / 780) ** 1.6
        px[x, y] = tuple(int(a + (z - a) * k + b * q) for a, z, q in zip((12, 40, 64), (5, 16, 28), (50, 96, 112))) + (255,)
molde = Image.new('L', (N, N), 0); ImageDraw.Draw(molde).rounded_rectangle((36, 36, N - 37, N - 37), 200, fill=255)
hielo = capa(); d = ImageDraw.Draw(hielo)
for t, g, a in [([(0, 210), (170, 270), (290, 200), (420, 60), (440, 0)], 15, 190), ([(170, 270), (150, 470), (0, 560)], 12, 150), ([(150, 470), (250, 640), (210, 1024)], 10, 120),
                ([(1024, 700), (850, 650), (760, 800), (560, 890), (520, 1024)], 15, 190), ([(850, 650), (880, 420), (1024, 330)], 12, 150), ([(880, 420), (790, 240), (850, 0)], 10, 120)]:
    d.line(t, fill=(170, 232, 255, a), width=g, joint='curve')
jugar = capa(); d = ImageDraw.Draw(jugar); p = [(380, 292), (760, 512), (380, 732)]
d.polygon(p, fill=(222, 245, 255, 255)); d.line(p + p[:2], fill=(222, 245, 255, 255), width=56, joint='curve')
im = capa()
for c in (fondo, hielo.filter(ImageFilter.GaussianBlur(18)), hielo, jugar.filter(ImageFilter.GaussianBlur(46)), jugar): im = Image.alpha_composite(im, c)
ImageDraw.Draw(im).rounded_rectangle((44, 44, N - 45, N - 45), 192, outline=(118, 198, 240, 210), width=20)
final = capa(); final.paste(im, (0, 0), molde)
t = [256, 128, 64, 48, 40, 32, 24, 20, 16]
final.resize((256, 256), Image.LANCZOS).save('launcher.ico', sizes=[(i, i) for i in t], append_images=[final.resize((i, i), Image.LANCZOS) for i in t[1:]])
rc = glob.glob('../../build/mingw/llvm-mingw-*/bin/llvm-rc.exe')[0]
# El segundo da nombre a la DLL que compila el launcher.
for s, r in (('launcher.res', 'launcher.rc'), ('../../profiles/module.res', 'module.rc')): subprocess.run([rc, '/FO', s, r], check=True)
