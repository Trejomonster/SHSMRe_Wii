"""Ilustraciones de los avisos del juego que llevan un mando de Wii, redibujadas para cada dispositivo.

python illustrations.py carpeta_salida
COGER es la del aviso de como agarrar cosas (A y B juntos) y SONAR la del altavoz del mando.
"""
import math
import sys
from PIL import Image, ImageDraw, ImageFont
import silhouettes as si

COGER = "tex1_128x128_28fc746934e615d7_6"
SONAR = "tex1_128x128_d649797d31644357_6"
K, LADO = 16, 128
FONDO, NEGRO, ROJO = "#78cdeb", "#080808", "#d01208"
CONTORNO = 1.5
CLARO, MEDIO, SOMBRA = "#eceef1", "#c6c9cf", "#a4a8b0"


class Lamina(si.Dibujo):
    """Un dibujo de silhouettes en un cuadrado de 128, con giro, escala y los tonos del original."""
    solo_mando = True

    def __init__(self, tonos=None):
        self.svg, self.rotulos = [], {}
        self.im = Image.new("RGBA", (LADO * K, LADO * K), FONDO)
        self.d = ImageDraw.Draw(self.im)
        self.tonos, self.rojos = tonos or {}, ()
        self.mover()

    def mover(self, cx=0, cy=0, escala=1, giro=0, ox=0, oy=0):
        """El punto (ox, oy) del dibujo queda en (cx, cy)."""
        self.m = cx, cy, escala, math.radians(giro), ox, oy

    def punto(self, x, y):
        cx, cy, e, a, ox, oy = self.m
        x, y = (x - ox) * e, (y - oy) * e
        return (cx + x * math.cos(a) - y * math.sin(a)) * K, (cy + x * math.sin(a) + y * math.cos(a)) * K

    def _pintar(self, p, cerrado, relleno, trazo, grosor):
        q = [self.punto(x, y) for x, y in p]
        relleno, trazo = self.tonos.get(relleno, relleno), self.tonos.get(trazo, trazo)
        if relleno:
            self.d.polygon(q, fill=relleno)
        if trazo:
            self.linea(q + (q[:2] if cerrado else []), trazo, grosor * self.m[2])

    def linea(self, q, color, grosor):
        w = grosor * K
        self.d.line(q, fill=color, width=max(1, round(w)), joint="curve")
        for x, y in (q[0], q[-1]):
            self.d.ellipse((x - w / 2, y - w / 2, x + w / 2, y + w / 2), fill=color)

    def texto(self, x, y, t, tam, color, ancla="m", hueco=0):
        f = si.fuente(round(tam * self.m[2] * K))
        self.d.text(self.punto(x, y), t, font=f, fill=self.tonos.get(color, color), anchor="mm")

    def ondas(self, x, y, giro, radios=(15, 24, 33, 42), abre=36):
        for r in radios:
            for color, g, mas in ((NEGRO, 7, 0), (ROJO, 4.6, 1.2 / r)):
                w = g * K / 2
                a0, a1 = math.radians(giro - abre) + mas, math.radians(giro + abre) - mas
                t = [a0 + (a1 - a0) * i / 60 for i in range(61)]
                p = [((x + math.sin(k) * r) * K + math.sin(k) * w, (y - math.cos(k) * r) * K - math.cos(k) * w) for k in t]
                p += [((x + math.sin(k) * r) * K - math.sin(k) * w, (y - math.cos(k) * r) * K + math.cos(k) * w) for k in reversed(t)]
                self.d.polygon(p, fill=color)

    def lista(self):
        return self.im.convert("RGB").resize((512, 512), Image.LANCZOS)


def tonos(estilo):
    t = {si.CUERPO: CLARO, si.PIEZA: CLARO, si.RAYA: NEGRO, si.BORDE: NEGRO, "#565a64": SOMBRA, si.CLARO: MEDIO,
         "#1b1c20": MEDIO, "#8d9098": "#5a5d64", "#a9acb4": "#74777f", "#70747e": "#5a5d64"}
    if estilo == "ps":
        t["#17181b"] = "#ffffff"
    return t


def mando(v, estilo):
    """El mando visto de frente, sin rotulos ni gatillos."""
    v.tonos = tonos(estilo)
    si.dibujar_en(v, estilo)


def coger(estilo):
    v = Lamina()
    if estilo == "teclado":
        raton(v, True)
        return v.lista()
    bx, by = (361, 178) if estilo == "ps" else (357, 175)
    sitio = dict(cx=68, cy=64, escala=0.80, ox=bx, oy=by)
    v.mover(**sitio)
    mando(v, estilo)
    v.mover(**sitio)
    v.circulo(bx, by, 9.8, ROJO, NEGRO, 1.8)
    if estilo == "ps":
        for s in (1, -1):
            v.trazado(f"M{bx - 4},{by - 4 * s} L{bx + 4},{by + 4 * s}", None, "#ffffff", 1.9)
    else:
        v.texto(bx, by, "A" if estilo == "xbox" else "B", 13, "#ffffff")
    return v.lista()


def sonar(estilo):
    v = Lamina()
    if estilo == "teclado":
        altavoz(v)
        v.ondas(60, 74, 90, (16, 26, 36), 40)
        return v.lista()
    v.ondas(64, 60, 0)
    v.mover(cx=64, cy=84, escala=0.42, ox=285, oy=199)
    mando(v, estilo)
    return v.lista()


def raton(v, rojo):
    v.mover(cx=64, cy=70, escala=1.12, giro=-8)
    v.trazado("M0,-39 C3,-50 -4,-56 -1,-70", None, NEGRO, 4.6)
    v.trazado("M0,-39 C3,-50 -4,-56 -1,-70", None, SOMBRA, 2.2)
    v.trazado("M0,-39 C17,-39 25,-28 25,-8 L25,14 C25,32 15,42 0,42 C-15,42 -25,32 -25,14 L-25,-8 C-25,-28 -17,-39 0,-39 Z", CLARO, NEGRO, 1.6)
    v.trazado("M-1.6,-38.2 C-16.5,-38 -24.2,-27.5 -24.2,-8 L-24.2,-3 Q-12,1 -1.6,1 Z", ROJO if rojo else CLARO, NEGRO, 1.2)
    v.trazado("M1.6,-38.2 C16.5,-38 24.2,-27.5 24.2,-8 L24.2,-3 Q12,1 1.6,1 Z", CLARO, NEGRO, 1.2)
    v.caja(-3.6, -29, 3.6, -13, 3.4, "#5a5d64", NEGRO, 1.2)


def altavoz(v):
    v.mover()
    v.trazado("M14,54 L34,54 L62,30 L62,118 L34,94 L14,94 Z", CLARO, NEGRO, 2.4)
    v.trazado("M34,54 L34,94", None, NEGRO, 1.6)
    v.trazado("M62,30 Q72,74 62,118 Q52,74 62,30 Z", MEDIO, NEGRO, 2.4)


def todas():
    for estilo in ("ps", "xbox", "nintendo", "teclado"):
        yield f"{COGER}@{estilo}", coger(estilo)
        yield f"{SONAR}@{estilo}", sonar(estilo)


if __name__ == "__main__":
    for nombre, im in todas():
        im.save(f"{sys.argv[1]}/{nombre}.png")
