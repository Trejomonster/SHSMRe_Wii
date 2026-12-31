"""Siluetas vectoriales de los mandos con lo que hace cada boton, para Pausa > Controls.

python silhouettes.py carpeta_salida    guarda ps.svg, xbox.svg y nintendo.svg
La misma descripcion se escribe como SVG y se pinta con PIL para la textura (buttons.py).
"""
import math
import re
import sys
from PIL import Image, ImageDraw, ImageFont

ANCHO, ALTO = 570, 290
K = 8  # pixeles por unidad al pintar
FUENTE = "C:/Windows/Fonts/bahnschrift.ttf"
CUERPO, PIEZA, BORDE, RAYA = "#2c2e34", "#3b3e46", "#0d0e11", "#c9ccd4"
CLARO, TINTA, AVISO = "#d6d8dc", "#24262b", "#f6cf6b"
# Los idiomas del juego, con las palabras que el mismo usa. "Shake", "Look / Throw Off" son nuestras.
ROTULOS = {
    "en": {},
    "es": {"Move": "Moverse", "Run": "Correr", "Walk Slowly": "Caminar lento", "Flare": "Bengala", "Dial": "Marcar", "Camera": "Cámara", "Shake": "Sacudirse",
           "Look / Throw Off": "Mirar / Zafarse", "Action": "Accionar", "Glance Back": "Mirar atrás", "Cell Phone": "Teléfono móvil",
           "Flashlight": "Linterna", "Pause": "Pausa", "Skip Cutscene": "Omitir escena"},
    "fr": {"Move": "Se déplacer", "Run": "Courir", "Walk Slowly": "Marcher lentement", "Flare": "Fusée", "Dial": "Composer", "Camera": "Appareil photo", "Shake": "Se débattre",
           "Look / Throw Off": "Regarder / Se dégager", "Glance Back": "Regarder en arrière", "Cell Phone": "Téléphone portable",
           "Flashlight": "Torche", "Skip Cutscene": "Passer la cinématique"},
}


def fuente(tam):
    f = ImageFont.truetype(FUENTE, tam)
    f.set_variation_by_name("SemiBold")
    return f


class Dibujo:
    solo_mando = False  # sin gatillos ni rotulos

    def __init__(self, idioma="en"):
        self.rotulos = ROTULOS[idioma]
        self.svg = []
        self.im = Image.new("RGBA", (ANCHO * K, ALTO * K), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)

    def _pintar(self, p, cerrado, relleno, trazo, grosor):
        q = [(x * K, y * K) for x, y in p]
        if relleno:
            self.d.polygon(q, fill=relleno)
        if trazo:
            w = max(1, round(grosor * K))
            self.d.line(q + (q[:2] if cerrado else []), fill=trazo, width=w, joint="curve")
            if not cerrado:
                for x, y in (q[0], q[-1]):
                    self.d.ellipse((x - w / 2, y - w / 2, x + w / 2, y + w / 2), fill=trazo)

    def trazado(self, d, relleno=None, trazo=None, grosor=1.4, espejo=False):
        """Trazado SVG con M, L, C, Q y Z en coordenadas absolutas. espejo repite el otro lado."""
        for lado in ((1, -1) if espejo else (1,)):
            f = (lambda x: x) if lado == 1 else (lambda x: ANCHO - x)
            puntos, texto, cerrado = [], [], False
            for c, resto in re.findall(r"([MLCQZ])([^MLCQZ]*)", d):
                n = [float(v) for v in re.findall(r"-?[\d.]+", resto)]
                xy = [(f(n[i]), n[i + 1]) for i in range(0, len(n), 2)]
                texto.append(c + " ".join(f"{x:g},{y:g}" for x, y in xy))
                paso = {"M": 1, "L": 1, "Q": 2, "C": 3}.get(c)
                if not paso:
                    cerrado = True
                    continue
                for i in range(0, len(xy), paso):
                    if paso == 1:
                        puntos.append(xy[i])
                        continue
                    b = [puntos[-1]] + xy[i:i + paso]
                    for s in range(1, 25):
                        t, r = s / 24, b
                        while len(r) > 1:
                            r = [(u[0] + (v[0] - u[0]) * t, u[1] + (v[1] - u[1]) * t) for u, v in zip(r, r[1:])]
                        puntos.append(r[0])
            self.svg.append(f'<path d="{" ".join(texto)}" fill="{relleno or "none"}"' + (
                f' stroke="{trazo}" stroke-width="{grosor}" stroke-linejoin="round" stroke-linecap="round"' if trazo else "") + "/>")
            self._pintar(puntos, cerrado, relleno, trazo, grosor)

    def circulo(self, x, y, r, relleno=None, trazo=None, grosor=1.4):
        self.svg.append(f'<circle cx="{x:g}" cy="{y:g}" r="{r:g}" fill="{relleno or "none"}"' + (
            f' stroke="{trazo}" stroke-width="{grosor}"' if trazo else "") + "/>")
        p = [(x + r * math.cos(a * math.pi / 48), y + r * math.sin(a * math.pi / 48)) for a in range(96)]
        self._pintar(p, True, relleno, trazo, grosor)

    def caja(self, x0, y0, x1, y1, r, relleno=None, trazo=None, grosor=1.4):
        self.trazado(f"M{x0 + r},{y0} L{x1 - r},{y0} Q{x1},{y0} {x1},{y0 + r} L{x1},{y1 - r} Q{x1},{y1} {x1 - r},{y1} "
                     f"L{x0 + r},{y1} Q{x0},{y1} {x0},{y1 - r} L{x0},{y0 + r} Q{x0},{y0} {x0 + r},{y0} Z", relleno, trazo, grosor)

    def rotulo(self, x, y, t, tam, ancla, sitio):
        """Texto en el idioma del dibujo, mas pequeno si no cabe."""
        t = self.rotulos.get(t, t)
        while fuente(round(tam * K)).getlength(t) / K + 0.7 * (len(t) - 1) > sitio:
            tam -= 0.25
        self.texto(x, y, t, tam, "#ffffff", ancla, 0.7)

    def texto(self, x, y, t, tam, color, ancla="m", hueco=0):
        """y es el centro de las mayusculas."""
        f = fuente(round(tam * K))
        alto = -f.getbbox("H", anchor="ls")[1]
        base = y * K + alto / 2
        ancho = sum(f.getlength(c) + hueco * K for c in t) - hueco * K
        px = x * K - {"l": 0, "m": ancho / 2, "r": ancho}[ancla]
        self.svg.append(f'<text x="{px / K:g}" y="{base / K:g}" font-size="{tam}" letter-spacing="{hueco}" fill="{color}">{t}</text>')
        for c in t:
            self.d.text((px, base), c, font=f, fill=color, anchor="ls")
            px += f.getlength(c) + hueco * K

    def guardar_svg(self, ruta):
        with open(ruta, "w", encoding="utf-8", newline="\n") as s:
            s.write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {ANCHO} {ALTO}" '
                    'font-family="Bahnschrift, DIN Alternate, sans-serif" font-weight="600">\n' + "\n".join(self.svg) + "\n</svg>\n")


def hombros(v, nombres):
    """El mando visto desde arriba: gatillos y botones superiores. nombres = (L2, L1, R2, R1)."""
    if v.solo_mando:
        return
    v.trazado("M285,34 L238,34 Q232,14 206,12 Q180,10 172,26 L164,62 Q162,84 178,84 L200,84 Q212,72 230,72 L285,72 "
              "L340,72 Q358,72 370,84 L392,84 Q408,84 406,62 L398,26 Q390,10 364,12 Q338,14 332,34 Z", CUERPO, BORDE, 2)
    for x, dos, uno in ((203, nombres[0], nombres[1]), (367, nombres[2], nombres[3])):
        v.trazado(f"M{x - 19},27 Q{x - 19},18 {x - 10},17 L{x + 10},17 Q{x + 19},18 {x + 19},27 L{x + 21},45 Q{x + 21},49 {x + 17},49 "
                  f"L{x - 17},49 Q{x - 21},49 {x - 21},45 Z", CLARO, BORDE, 1.6)
        v.caja(x - 21, 53, x + 21, 69, 4, CLARO, BORDE, 1.6)
        v.texto(x, 34, dos, 12, TINTA)
        v.texto(x, 61.2, uno, 11, TINTA)


def avisos(v, lista):
    """lista de (lado, y del rotulo, texto, trazado de la linea desde el boton)."""
    if v.solo_mando:
        return
    for lado, y, texto, linea in lista:
        fin = 148 if lado == "i" else 422
        v.trazado(f"M{linea} L{fin},{y}", None, "#3a2f10", 3)
        v.trazado(f"M{linea} L{fin},{y}", None, AVISO, 1.6)
        v.rotulo(143 if lado == "i" else 427, y, texto, 13.5, "r" if lado == "i" else "l", 140)


def stick(v, x, y, r):
    v.circulo(x, y, r, "#1b1c20", RAYA, 1.3)
    v.circulo(x, y, r * 0.66, "#8d9098", BORDE, 1.2)
    v.circulo(x, y, r * 0.47, "#a9acb4")


def dualsense(v):
    hombros(v, ("L2", "L1", "R2", "R1"))
    # Pieza central, la oscura: baja por dentro de las empunaduras.
    v.trazado("M285,116 L330,117 L341,150 Q343,166 356,182 Q382,216 388,276 Q382,282 372,281 Q360,232 351,221 Q347,216 339,216 L285,216 "
              "L231,216 Q223,216 219,221 Q210,232 198,281 Q188,282 182,276 Q188,216 214,182 Q227,166 229,150 L240,117 Z", "#1d1e22", BORDE, 2)
    # Empunaduras.
    v.trazado("M230,119 Q216,118 193,126 Q165,165 165,226 Q165,276 183,277 Q190,277 193,264 Q205,214 226,186 Q240,170 240,158 L235,126 Q234,120 230,119 Z",
              CUERPO, RAYA, 1.5, True)
    v.trazado("M285,116.5 L326,118 Q333,119 332,126 L327,155 Q325,166 312,167 L285,167.5 L258,167 Q245,166 243,155 L238,126 Q237,119 244,118 Z",
              PIEZA, RAYA, 1.5)
    # Cruceta de cuatro teclas.
    x, y = 209, 161
    for a in range(4):
        c, s = round(math.cos(a * math.pi / 2)), round(math.sin(a * math.pi / 2))
        p = [(-2.6, 0), ]
        t = [(x + u * c - w * s, y + u * s + w * c) for u, w in ((3.2, 0), (9.5, -6.2), (18.5, -6.2), (20.5, -4), (20.5, 4), (18.5, 6.2), (9.5, 6.2))]
        v.trazado("M" + " L".join(f"{i:.2f},{j:.2f}" for i, j in t) + " Z", "#17181b", RAYA, 1.3)
    # Botones con su simbolo.
    x = 361
    for dx, dy, col in ((0, -17, "#40e2a0"), (17, 0, "#ff6666"), (0, 17, "#8ec4ff"), (-17, 0, "#e480c8")):
        v.circulo(x + dx, y + dy, 8.3, "#17181b", RAYA, 1.2)
        i, j = x + dx, y + dy
        if dy < 0: v.trazado(f"M{i},{j - 4.6} L{i + 4.3},{j + 2.9} L{i - 4.3},{j + 2.9} Z", None, col, 1.3)
        elif dx > 0: v.circulo(i, j, 4, None, col, 1.3)
        elif dy > 0:
            v.trazado(f"M{i - 3.3},{j - 3.3} L{i + 3.3},{j + 3.3}", None, col, 1.3)
            v.trazado(f"M{i - 3.3},{j + 3.3} L{i + 3.3},{j - 3.3}", None, col, 1.3)
        else: v.trazado(f"M{i - 3.3},{j - 3.3} L{i + 3.3},{j - 3.3} L{i + 3.3},{j + 3.3} L{i - 3.3},{j + 3.3} Z", None, col, 1.3)
    # Create y Options.
    v.trazado("M229,129 L230.6,137", None, CLARO, 4.2)
    v.trazado("M341,129 L339.4,137", None, CLARO, 4.2)
    for i in range(5): v.circulo(276 + i * 4.5, 173.5, 1.1, RAYA)
    for i in range(4): v.circulo(278.2 + i * 4.5, 177.5, 1.1, RAYA)
    v.circulo(285, 190, 4.2, "#17181b", RAYA, 1)
    v.texto(285, 190, "PS", 4.6, RAYA)
    v.caja(279, 200.5, 291, 203.5, 1.5, RAYA)
    stick(v, 247, 193, 16)
    stick(v, 323, 193, 16)
    avisos(v, [
        ("i", 34, "Run", "188,34"), ("i", 61, "Flare", "188,61"),
        ("i", 104, "Skip Cutscene", "229.5,130 L229.5,104"),
        ("i", 141, "Dial", "209,147 L209,141"), ("i", 161, "GPS", "194,161"),
        ("i", 187, "Camera", "224,163 L224,187"), ("i", 224, "Move", "247,200 L247,224"),
        ("d", 34, "Zoom", "382,34"), ("d", 61, "Glance Back", "382,61"),
        ("d", 104, "Pause", "340.5,130 L340.5,104"),
        ("d", 141, "Flashlight", "367,141"), ("d", 161, "Cell Phone", "384,161"),
        ("d", 181, "Action", "367,181"), ("d", 201, "Shake", "345,167 L345,201"),
        ("d", 224, "Look / Throw Off", "323,200 L323,224")])


def asimetrico(v, nombres, letras, nintendo=False):
    """Mandos con el stick izquierdo arriba. letras = (arriba, derecha, abajo, izquierda) con su color."""
    hombros(v, nombres)
    v.trazado("M285,118 L322,118 Q334,112 356,116 Q374,119 382,134 Q401,176 404,232 Q405,272 388,275 Q376,276 360,252 Q346,230 330,229 L285,229 "
              "L240,229 Q224,230 210,252 Q194,276 182,275 Q165,272 166,232 Q169,176 188,134 Q196,119 214,116 Q236,112 248,118 Z",
              CUERPO, RAYA, 1.6)
    if not nintendo:
        v.trazado("M250,118 Q262,142 285,142 Q308,142 320,118 Z", "#1d1e22", RAYA, 1.1)
        v.circulo(285, 129, 7, CLARO, BORDE, 1.2)
        v.trazado("M281.4,125.8 Q285,127.4 288.6,132.2", None, TINTA, 1.4)
        v.trazado("M288.6,125.8 Q285,127.4 281.4,132.2", None, TINTA, 1.4)
    # Empunaduras.
    v.trazado("M187,140 Q180,170 178,205 Q178,240 188,268", None, "#565a64", 1.2, True)
    stick(v, 214, 158, 17)
    stick(v, 319, 203, 16)
    x, y, a, b = 250, 203, 14.5, 4.9
    if not nintendo:
        v.circulo(x, y, 18, "#1b1c20", RAYA, 1.2)
    v.trazado("M" + " L".join(f"{x + i:g},{y + j:g}" for i, j in (
        (-b, -a), (b, -a), (b, -b), (a, -b), (a, b), (b, b), (b, a), (-b, a), (-b, b), (-a, b), (-a, -b), (-b, -b))) + " Z",
        "#70747e", RAYA, 1.1)
    for (dx, dy), (letra, color) in zip(((0, -17), (17, 0), (0, 17), (-17, 0)), letras):
        v.circulo(357 + dx, 158 + dy, 8.3, "#17181b", RAYA, 1.2)
        v.texto(357 + dx, 158 + dy, letra, 11, color)
    izq, der, my = (262, 308, 141) if nintendo else (267, 303, 158)
    for i in (izq, der):
        v.circulo(i, my, 5.6, CLARO, BORDE, 1.2)
    if nintendo:
        v.trazado(f"M{izq - 2.6},{my} L{izq + 2.6},{my}", None, TINTA, 1.4)
        v.trazado(f"M{der - 2.6},{my} L{der + 2.6},{my}", None, TINTA, 1.4)
        v.trazado(f"M{der},{my - 2.6} L{der},{my + 2.6}", None, TINTA, 1.4)
        v.circulo(299, 158, 4.6, CLARO, BORDE, 1.2)
        v.caja(267, 154, 275, 162, 2, CLARO, BORDE, 1.2)
    else:
        v.caja(izq - 3, my - 2.8, izq + 1, my + 0.8, 0.5, None, TINTA, 0.9)
        v.caja(izq - 1, my - 0.8, izq + 3, my + 2.8, 0.5, CLARO, TINTA, 0.9)
        for k in (-2, 0, 2):
            v.trazado(f"M{der - 2.6},{my + k} L{der + 2.6},{my + k}", None, TINTA, 0.9)
        v.caja(279, 169, 291, 176, 3, CLARO, BORDE, 1)
        v.trazado("M285,174 L285,170.8", None, TINTA, 0.9)
        v.trazado("M283.4,172 L285,170.4 L286.6,172", None, TINTA, 0.9)
    avisos(v, [
        ("i", 34, "Run", "188,34"), ("i", 61, "Flare", "188,61"),
        ("i", 104, "Skip Cutscene", f"{izq},{my - 4} L{izq},104"),
        ("i", 158, "Move", "206,158"), ("i", 183, "Dial", "250,191 L250,183"),
        ("i", 203, "GPS", "239,203"), ("i", 226, "Camera", "261,204 L261,226"),
        ("d", 34, "Zoom", "382,34"), ("d", 61, "Glance Back", "382,61"),
        ("d", 104, "Pause", f"{der},{my - 4} L{der},104"),
        ("d", 138, "Flashlight", "363,138"), ("d", 158, "Cell Phone", "380,158"),
        ("d", 178, "Action", "363,178"), ("d", 201, "Shake", "340,164 L340,201"),
        ("d", 226, "Look / Throw Off", "319,210 L319,226")])


def dibujar_en(v, estilo):
    if estilo == "ps":
        dualsense(v)
    elif estilo == "xbox":
        asimetrico(v, ("LT", "LB", "RT", "RB"),
                   (("Y", "#f8c428"), ("B", "#f0503c"), ("A", "#6cc24a"), ("X", "#4a9ce8")))
    else:
        asimetrico(v, ("ZL", "L", "ZR", "R"), [(c, "#f0f1f4") for c in "XABY"], True)


def dibujar(estilo, idioma="en"):
    v = Dibujo(idioma)
    dibujar_en(v, estilo)
    return v


if __name__ == "__main__":
    for estilo in ("ps", "xbox", "nintendo"):
        dibujar(estilo).guardar_svg(f"{sys.argv[1]}/{estilo}.svg")
