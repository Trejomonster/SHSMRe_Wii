"""Genera los iconos de botones por dispositivo a partir del atlas original de 256x64.

python buttons.py carpeta_salida
Cada celda conserva su sitio, porque el juego recorta el atlas por coordenadas fijas.
"""
import math
import os
import sys
from PIL import Image, ImageChops, ImageDraw, ImageFont
import illustrations
import silhouettes

E = 4          # escala final: 1024x256
S = E * 4      # se dibuja mas grande y se reduce para suavizar bordes
FUENTE = "C:/Windows/Fonts/seguisb.ttf"
BORDE, CARA, TINTA = (28, 28, 30, 255), (214, 216, 220, 255), (52, 54, 60, 255)
OSCURO, CLARO, AZUL = (44, 46, 52, 255), (240, 241, 244, 255), (8, 54, 146, 255)
CIAN = (0, 200, 220, 255)

# Celda del atlas -> boton de Wii que representa: (x0, y0, x1, y1)
CELDAS = {
    "mando": (0, 0, 36, 24), "stick_lr": (39, 1, 75, 24), "stick_up": (78, 1, 101, 29),
    "cruz_abajo": (102, 0, 126, 24), "cruz": (128, 0, 151, 24), "cruz_arriba": (153, 0, 176, 24),
    "cruz_lr": (178, 0, 201, 24), "C": (202, 0, 230, 20), "A": (231, 0, 253, 22),
    "B": (38, 25, 65, 43), "A_azul": (66, 30, 85, 49), "1": (102, 25, 124, 47),
    "+": (125, 25, 145, 45), "-": (146, 25, 166, 45), "-_azul": (167, 25, 186, 44),
    "Z": (202, 21, 229, 41), "2": (230, 23, 252, 45), "2_azul": (187, 42, 206, 61),
    # Huecos libres del atlas. src/runtime/shattered_memories.cpp los da de alta en la fuente.
    "inicio": (0, 43, 21, 64), "si": (21, 43, 42, 64), "no": (42, 43, 63, 64), "atras": (88, 48, 114, 64),
    "coger": (208, 42, 230, 64), "girar_izq": (116, 48, 134, 64), "girar_dcha": (134, 48, 152, 64),
    # La de accionar, suelta y pulsada, para los avisos (src/runtime/prompts.cpp).
    "avisar": (85, 30, 102, 48), "avisar_pulsado": (231, 46, 248, 64),
}

# Boton de Wii -> boton fisico. Debe coincidir con profiles/WiimoteNew.ini y con Unified.cpp.
# Los del teclado los pinta el launcher (launcher/src/teclado.rs), porque cada cual elige sus teclas.
# "inicio" empieza la partida, "si" y "no" contestan al doctor y "atras" mira hacia atras. "coger" y "girar"
# son de la mano: un boton coge las cosas y los de los hombros las giran.
BOTONES = {
    "ps": {"A": "cruz_ps", "B": "R2", "C": "L1", "Z": "L2", "1": "opciones", "2": "cuadrado",
           "-": "circulo", "+": "triangulo",
           "inicio": "opciones", "si": "cuadrado", "no": "circulo", "atras": "R1", "coger": "cruz_ps", "girar_izq": "L1", "girar_dcha": "R1"},
    "xbox": {"A": "xA", "B": "RT", "C": "LB", "Z": "LT", "1": "menu", "2": "xX",
             "-": "xB", "+": "xY",
             "inicio": "menu", "si": "xX", "no": "xB", "atras": "RB", "coger": "xA", "girar_izq": "LB", "girar_dcha": "RB"},
    "nintendo": {"A": "nB", "B": "ZR", "C": "L", "Z": "ZL", "1": "n+", "2": "nY",
                 "-": "nA", "+": "nX",
                 "inicio": "n+", "si": "nY", "no": "nA", "atras": "R", "coger": "nB", "girar_izq": "L", "girar_dcha": "R"},
}
GATILLOS = ("R2", "L2", "RT", "LT", "ZR", "ZL")
HOMBROS = ("R1", "L1", "RB", "LB", "R", "L")
COLOR_PS = {"cruz_ps": (142, 196, 255), "circulo": (255, 102, 102), "cuadrado": (228, 128, 200),
            "triangulo": (64, 226, 160)}
COLOR_XBOX = {"A": (108, 194, 74), "B": (232, 72, 60), "X": (60, 140, 220), "Y": (248, 196, 40)}


class Lienzo:
    def __init__(self, ancho=256, alto=64):
        self.im = Image.new("RGBA", (int(ancho * S), int(alto * S)), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)

    def texto(self, caja, t, color, alto):
        x0, y0, x1, y1 = caja
        tam = int((y1 - y0) * alto)
        while True:
            f = ImageFont.truetype(FUENTE, tam)
            b = self.d.textbbox((0, 0), t, font=f)
            if b[2] - b[0] <= (x1 - x0) * 0.84 or tam < 8:
                break
            tam -= 2
        self.d.text(((x0 + x1 - b[0] - b[2]) / 2, (y0 + y1 - b[1] - b[3]) / 2), t, font=f, fill=color)

    def disco(self, caja, cara, borde=BORDE):
        # Sobre fondos oscuros, un boton oscuro necesita un aro claro para distinguirse.
        if cara == OSCURO:
            borde = (168, 171, 180, 255)
        x0, y0, x1, y1 = caja
        r = min(x1 - x0, y1 - y0) / 2
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        self.d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=borde)
        q = r * 0.91
        self.d.ellipse((cx - q, cy - q, cx + q, cy + q), fill=cara)
        return cx, cy, r

    def gatillo(self, caja, t):
        x0, y0, x1, y1 = caja
        h = y1 - y0
        for g, c in ((0, BORDE), (h * 0.07, CARA)):
            self.d.rounded_rectangle((x0 + g, y0 + g, x1 - g, y1 - g), h * 0.38 - g / 2, fill=c)
            self.d.rounded_rectangle((x0 + g, y0 + h * 0.45, x1 - g, y1 - g), h * 0.14, fill=c)
        self.texto(caja, t, TINTA, 0.72)

    def raton(self, caja, izquierdo):
        """izquierdo: que boton se resalta; None, ninguno."""
        x0, y0, x1, y1 = caja
        h = y1 - y0
        w = min(h * 0.74, x1 - x0)
        cx = (x0 + x1) / 2
        a, b = cx - w / 2, cx + w / 2
        g = h * 0.06
        self.d.rounded_rectangle((a, y0, b, y1), w * 0.48, fill=BORDE)
        self.d.rounded_rectangle((a + g, y0 + g, b - g, y1 - g), w * 0.48 - g, fill=CARA)
        # El boton que hay que pulsar va en color.
        capa = Image.new("L", self.im.size, 0)
        ImageDraw.Draw(capa).rounded_rectangle((a + g, y0 + g, b - g, y1 - g), w * 0.48 - g, fill=255)
        rec = Image.new("L", self.im.size, 0)
        xs = (a, a) if izquierdo is None else (a, cx) if izquierdo else (cx, b)
        ImageDraw.Draw(rec).rectangle((xs[0], y0, xs[1], y0 + h * 0.46), fill=255)
        self.im.paste(CIAN, (0, 0), ImageChops.multiply(capa, rec))
        t = max(2, int(h * 0.05))
        self.d.line((a + g, y0 + h * 0.46, b - g, y0 + h * 0.46), fill=BORDE, width=t)
        self.d.line((cx, y0 + g, cx, y0 + h * 0.46), fill=BORDE, width=t)

    def simbolo(self, caja, s, azul=False):
        fondo = AZUL if azul else OSCURO
        if s == "nada":
            return
        if s in COLOR_PS:
            cx, cy, r = self.disco(caja, fondo, fondo if azul else BORDE)
            c = CLARO if azul else COLOR_PS[s] + (255,)
            w = max(2, int(r * 0.17)); q = r * 0.42
            if s == "cruz_ps":
                for k in (1, -1):
                    self.d.line((cx - q, cy - q * k, cx + q, cy + q * k), fill=c, width=w)
            elif s == "circulo":
                q = r * 0.5
                self.d.ellipse((cx - q, cy - q, cx + q, cy + q), outline=c, width=w)
            elif s == "cuadrado":
                self.d.rectangle((cx - q, cy - q, cx + q, cy + q), outline=c, width=w)
            else:
                p = [(cx, cy - r * 0.58), (cx + r * 0.52, cy + r * 0.34), (cx - r * 0.52, cy + r * 0.34)]
                self.d.line(p + p[:2], fill=c, width=w, joint="curve")
        elif s[0] == "x":
            self.disco(caja, fondo, fondo if azul else BORDE)
            self.texto(caja, s[1], CLARO if azul else COLOR_XBOX[s[1]] + (255,), 0.8)
        elif s[0] == "n" and len(s) == 2:
            self.disco(caja, fondo, fondo if azul else BORDE)
            self.texto(caja, {"-": "\u2212"}.get(s[1], s[1]), CLARO, 0.8)
        elif s in GATILLOS + HOMBROS:
            self.gatillo(caja, s)
        elif s in ("opciones", "crear", "menu", "vista"):
            cx, cy, r = self.disco(caja, fondo if azul else CARA, fondo if azul else BORDE)
            c = CLARO if azul else TINTA
            w = max(2, int(r * 0.14)); q = r * 0.46
            if s in ("opciones", "menu"):
                for k in (-1, 0, 1):
                    self.d.line((cx - q, cy + k * r * 0.32, cx + q, cy + k * r * 0.32), fill=c, width=w)
            elif s == "crear":
                for k in (-1, 0, 1):
                    self.d.line((cx + k * r * 0.2, cy + r * 0.3, cx + k * r * 0.5, cy - r * 0.42 + abs(k) * r * 0.12), fill=c, width=w)
            else:
                self.d.rectangle((cx - q, cy - q * 0.8, cx + q * 0.4, cy + q * 0.3), outline=c, width=w)
                self.d.rectangle((cx - q * 0.4, cy - q * 0.2, cx + q, cy + q * 0.9), fill=fondo if azul else CARA, outline=c, width=w)

    def stick(self, caja, estilo, dirs):
        x0, y0, x1, y1 = caja
        lr = "l" in dirs
        a = (y1 - y0) if lr else (x1 - x0)
        cx = (x0 + x1) / 2
        cy = (y0 + y1) / 2 if lr else y1 - a / 2
        r = a / 2 * (0.94 if lr else 1)
        self.d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=BORDE)
        self.d.ellipse((cx - r * .9, cy - r * .9, cx + r * .9, cy + r * .9), fill=OSCURO)
        self.d.ellipse((cx - r * .66, cy - r * .66, cx + r * .66, cy + r * .66), fill=CARA)
        self.texto((cx - r, cy - r, cx + r, cy + r), "L", TINTA, 0.5)
        if not dirs:
            return
        g = (cx - r - x0) * 0.86
        if lr:
            for sx, bx in ((-1, x0), (1, x1)):
                self.d.polygon([(bx, cy), (bx - sx * g, cy - g), (bx - sx * g, cy + g)], fill=CIAN)
        else:
            h = cy - r - y0
            self.d.polygon([(cx, y0), (cx - h, y0 + h * .95), (cx + h, y0 + h * .95)], fill=CIAN)

    def stick_libre(self, caja):
        """El stick izquierdo hacia cualquier lado."""
        x0, y0, x1, y1 = caja
        cx, cy, h = (x0 + x1) / 2, (y0 + y1) / 2, y1 - y0
        for r, c in ((.31, BORDE), (.28, OSCURO), (.21, CARA)):
            self.d.ellipse((cx - r * h, cy - r * h, cx + r * h, cy + r * h), fill=c)
        self.texto((cx - .3 * h, cy - .3 * h, cx + .3 * h, cy + .3 * h), "L", TINTA, 0.5)
        for dx, dy in ((0, -1), (0, 1), (-1, 0), (1, 0)):
            self.d.polygon([(cx + (dx * a + dy * b) * h, cy + (dy * a + dx * b) * h) for a, b in ((.5, 0), (.36, -.13), (.36, .13))], fill=CIAN)

    def cruz(self, caja, estilo, dirs):
        x0, y0, x1, y1 = caja
        a = min(x1 - x0, y1 - y0); cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        r, w = a / 2, a * 0.17
        for g, c in ((0, BORDE), (a * 0.045, CARA)):
            self.d.rounded_rectangle((cx - r + g, cy - w + g, cx + r - g, cy + w - g), a * .05, fill=c)
            self.d.rounded_rectangle((cx - w + g, cy - r + g, cx + w - g, cy + r - g), a * .05, fill=c)
        g = a * 0.045
        zona = {"u": (cx - w + g, cy - r + g, cx + w - g, cy - w), "d": (cx - w + g, cy + w, cx + w - g, cy + r - g),
                "l": (cx - r + g, cy - w + g, cx - w, cy + w - g), "r": (cx + w, cy - w + g, cx + r - g, cy + w - g)}
        for k in dirs:
            self.d.rounded_rectangle(zona[k], a * .04, fill=CIAN)


def generar(estilo):
    l = Lienzo()
    for nombre, c in CELDAS.items():
        m = 0.6
        caja = ((c[0] + m) * S, (c[1] + m) * S, (c[2] - m) * S, (c[3] - m) * S)
        base = nombre.replace("_azul", "")
        if nombre == "mando": l.stick_libre(caja)
        elif nombre == "avisar": l.simbolo(caja, BOTONES[estilo]["coger"])
        elif nombre == "avisar_pulsado":
            x0, y0, x1, y1 = caja
            q = min(x1 - x0, y1 - y0) / 2; cx = (x0 + x1) / 2; cy = (y0 + y1) / 2
            l.d.ellipse((cx - q, cy - q, cx + q, cy + q), fill=CIAN)
            l.simbolo((cx - q * .8, cy - q * .8, cx + q * .8, cy + q * .8), BOTONES[estilo]["coger"])
        elif nombre.startswith("stick"): l.stick(caja, estilo, "lr" if nombre.endswith("lr") else "u")
        elif nombre.startswith("cruz"):
            l.cruz(caja, estilo, {"cruz": "", "cruz_abajo": "d", "cruz_arriba": "u", "cruz_lr": "lr"}[nombre])
        else: l.simbolo(caja, BOTONES[estilo][base], nombre.endswith("_azul"))
    return l.im.resize((256 * E, 64 * E), Image.LANCZOS)


# La pagina "Controls" del menu de pausa usa tres dibujos de 64x256 (Nunchuk, Wiimote de frente y de
# lado) y escribe los rotulos alrededor. src/runtime/shattered_memories.cpp agranda el segundo hasta
# ocupar la pagina y quita los rotulos; los otros dos van vacios.
LAMINA = "tex1_64x256_5913e6d094694c4e_$_9"
SOBRAN = ("tex1_64x256_590c8989a73ad25f_$_9", "tex1_64x256_cac3e45bbda3b258_$_9")


def lamina(estilo, idioma="en"):
    return silhouettes.dibujar(estilo, idioma).im


# El movil de Harry lleva pintados los botones A y - del mando de Wii, tumbados, en la textura de la
# carcasa y en la de las partes que brillan. Se parte de las originales, extraidas del propio juego.
ORIGINALES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "profiles", "originals")
MOVIL = {"tex1_256x256_m_0404fe5ada49e31e_14": (24, 24, 26), "tex1_128x128_m_e76869278882aaf9_14": (0, 0, 0)}


def boton_movil(s, fondo):
    """Boton de 256x256, derecho, con el trazo azul del telefono."""
    im = Image.new("RGB", (512, 512), fondo)
    d = ImageDraw.Draw(im)
    c, g = (20, 190, 235), 26
    d.ellipse((14, 14, 498, 498), outline=c, width=g)
    if s == "cruz_ps":
        d.line((160, 160, 352, 352), fill=c, width=g + 6)
        d.line((160, 352, 352, 160), fill=c, width=g + 6)
    elif s == "circulo":
        d.ellipse((142, 142, 370, 370), outline=c, width=g + 4)
    else:
        t = s[1:]
        f = ImageFont.truetype(FUENTE, 170 if len(t) > 1 else 330)
        b = d.textbbox((0, 0), t, font=f)
        d.text((256 - (b[0] + b[2]) / 2, 256 - (b[1] + b[3]) / 2), t, font=f, fill=c)
    return im


def movil(estilo, nombre, fondo):
    k = 2  # se trabaja en 2048 y se guarda en 512
    im = Image.open(f"{ORIGINALES}/{nombre}.png").convert("RGB").resize((1024 * k, 1024 * k), Image.LANCZOS)
    mascara = Image.new("L", (512, 512), 0)
    ImageDraw.Draw(mascara).ellipse((8, 8, 504, 504), fill=255)
    for wii, cy in (("A", 319), ("-", 873)):
        w, h = 144 * k, 130 * k
        b = boton_movil(BOTONES[estilo][wii], fondo).rotate(-90).resize((w, h), Image.LANCZOS)
        im.paste(b, (522 * k - w // 2, cy * k - h // 2), mascara.resize((w, h), Image.LANCZOS))
    return im.resize((512, 512), Image.LANCZOS)


# La flecha de los menus. No se ve mientras se usa la cruceta o el stick izquierdo.
PUNTERO = "tex1_32x32_0e722a53c9ce6281_$_9"


def puntero():
    k = 32  # texel de la original
    im = Image.new("RGBA", (32 * k, 32 * k), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    p = [(4, 3), (24, 8.5), (18.5, 14.5), (27, 23.5), (23, 27.5), (14, 18.5), (8.5, 24)]
    p = [(x * k, y * k) for x, y in p]
    d.line(p + p[:2], fill=(0, 0, 0, 255), width=int(3.2 * k), joint="curve")
    d.polygon(p, fill=(255, 255, 255, 255))
    return im.resize((128, 128), Image.LANCZOS)


# Pregunta de si o no del doctor: las cabezas que asienten y niegan con el mando de Wii y su flecha
# sobran con un mando, porque el texto ya lleva el boton de cada respuesta. Con el raton se contesta igual
# que en Wii, moviendolo, y se quedan.
CABEZAS = [f"tex1_64x64_{h}_$_8" for h in (
    "1cd17c86ce4c743e", "2a7685d388a3dbcc", "334d9a66e9fb238a", "45c7738551f5d9bb", "7e32c2a9eb8a95dc",
    "86af9944c47ee6f7", "8e0304b787282ad7", "dfe85cdd9ad8c2d8", "e4887f05ab02bce9",
    "f9c5b9712d57304e")] + ["tex1_32x64_c9de5615f1b140da_$_8"]


# Cuando un enemigo agarra a Harry, el juego dibuja a alguien empujando con el mando de Wii y una
# flecha hacia el lado bueno. Aqui basta con sacudir, asi que se ve el stick derecho o el raton yendo
# de un lado a otro si el enemigo esta en un costado, y arriba y abajo si esta delante o detras. La
# flecha sobra. Por dibujo: (eje, hacia donde se inclina, cuanto lo ensancha el juego al pintarlo).
EMPUJON = {"128x128_65504def821c8672": ("v", -1, 0.75), "128x128_06d31e7eb210e36b": ("v", -1, 0.8),
           "128x128_b9f332dfd981764c": ("v", 1, 0.8), "128x128_61977241dfbeaec8": ("v", 1, 1.1),
           "128x128_9ca1dd5a9b3e58d1": ("h", 1, 1.7), "128x128_905c3cc6e05ce71c": ("h", -1, 1.7),
           "128x128_fec26efaa040bd20": ("h", -1, 1), "128x128_a717821073304b73": ("h", 1, 1),
           "64x128_9d8113a6de5b4247": ("h", 0, 0.7)}
FLECHAS = ["tex1_" + n + "_$_8" for n in (
    "32x32_234b52ea55cac66a", "64x64_80b01c35ef11f9bc", "64x64_b6d4038da878c9e0", "64x64_8045ae7e5d611993",
    "64x32_9754e6958f65b922", "128x64_da7f5d46d3f549f3", "128x64_e08329d98eecb192", "128x64_4875d95d3f686ae9")]


def sacudir(estilo, eje, lado, ancho):
    l = Lienzo(64, 64)
    dx, dy = (1, 0) if eje == "h" else (0, 1)
    cx, cy = (32 + dx * lado * 6) * S, (32 + dy * lado * 6) * S
    for k in (-1, 1):
        # A lo largo del eje y a lo ancho.
        p = [((32 + dx * k * a + dy * b) * S, (32 + dy * k * a + dx * b) * S) for a, b in ((30, 0), (22, -9), (22, 9))]
        l.d.line(p + p[:2], fill=BORDE, width=int(3 * S), joint="curve")
        l.d.polygon(p, fill=CIAN if k == lado else CLARO)
    if estilo == "teclado":
        l.raton((cx - 11 * S, cy - 15 * S, cx + 11 * S, cy + 15 * S), None)
    else:
        m = 32 * S
        for r, c, x, y in ((19, BORDE, m, m), (17.4, CARA, m, m), (15.4, OSCURO, m, m), (12, BORDE, cx, cy), (10.6, CARA, cx, cy)):
            l.d.ellipse((x - r * S, y - r * S, x + r * S, y + r * S), fill=c)
        if lado:  # El del centro tambien se pinta espejado.
            l.texto((cx - 10 * S, cy - 10 * S, cx + 10 * S, cy + 10 * S), "R", TINTA, 0.72)
    # Mismo tamano en todos los dibujos: 0.75 del alto.
    w, h = round(256 * 0.75 / ancho), round(256 * 0.75)
    im = Image.new("RGBA", (256, 256), (0, 0, 0, 0))
    im.paste(l.im.resize((w, h), Image.LANCZOS), ((256 - w) // 2, (256 - h) // 2))
    return im


# El aviso de la silla de ruedas. Con raton: el raton, que prompts.cpp desliza hacia arriba, y su flecha. Con mando:
# el boton suelto y pulsado, que se turnan.
DESLIZAR = {"raton": "tex1_128x128_e002b78b7204d342_$_8", "flecha": "tex1_128x32_497e290ce19474f0_$_8"}
# El de nadar: con mando, los mismos. Con teclado, la tecla de avanzar: la pinta el launcher (NADAR en teclado.rs).
NADAR = {"raton": "tex1_128x128_c094252068283846_$_8", "flecha": "tex1_128x128_b70bdb5479490501_$_8"}


def deslizar(estilo, que):
    l = Lienzo(64, 64)
    if estilo != "teclado":
        m = 32 * S
        q = 19 * S
        if que == "flecha":
            q = 16 * S
            l.d.ellipse((m - 19.5 * S, m - 19.5 * S, m + 19.5 * S, m + 19.5 * S), fill=CIAN)
            for k in range(8):
                x, y = math.cos(k * math.pi / 4), math.sin(k * math.pi / 4)
                for color, ancho, a, b in ((BORDE, 5, 23, 31), (CIAN, 3, 24, 30)):
                    l.d.line((m + x * a * S, m + y * a * S, m + x * b * S, m + y * b * S), fill=color, width=int(ancho * S))
        l.simbolo((m - q, m - q, m + q, m + q), BOTONES[estilo]["coger"])
        return l.im.resize((256, 256), Image.LANCZOS)
    if que == "raton":
        l.raton((8 * S, 4 * S, 56 * S, 60 * S), None)
        return l.im.resize((256, 256), Image.LANCZOS)
    # La cola se desvanece hacia abajo.
    p = [(x * S, y * S) for x, y in ((32, 3), (47, 21), (38, 21), (38, 61), (26, 61), (26, 21), (17, 21))]
    l.d.line(p + p[:2], fill=BORDE, width=int(3 * S), joint="curve")
    l.d.polygon(p, fill=CIAN)
    im = l.im.resize((256, 256), Image.LANCZOS)
    cola = Image.new("L", (1, 256))
    cola.putdata([255 if y < 90 else max(0, int(255 * (244 - y) / 154)) for y in range(256)])
    im.putalpha(ImageChops.multiply(im.getchannel("A"), cola.resize((256, 256))))
    return im


if __name__ == "__main__":
    salida = sys.argv[1]
    for estilo in BOTONES:
        generar(estilo).save(f"{salida}/tex1_256x64_07e1b7f4228d7eee_$_9@{estilo}.png")
        for idioma in silhouettes.ROTULOS:
            variante = estilo if idioma == "en" else f"{estilo}-{idioma}"
            lamina(estilo, idioma).resize((2048, 1024), Image.LANCZOS).save(f"{salida}/{LAMINA}@{variante}.png")
        for nombre, fondo in MOVIL.items():
            movil(estilo, nombre, fondo).save(f"{salida}/{nombre}@{estilo}.png")
    for estilo in (*BOTONES, "teclado"):
        for nombre, (eje, lado, ancho) in EMPUJON.items():
            sacudir(estilo, eje, lado, ancho).save(f"{salida}/tex1_{nombre}_$_8@{estilo}.png")
    for estilo in (*BOTONES, "teclado"):
        for que, nombre in DESLIZAR.items():
            deslizar(estilo, que).save(f"{salida}/{nombre}@{estilo}.png")
            if estilo != "teclado":
                deslizar(estilo, que).save(f"{salida}/{NADAR[que]}@{estilo}.png")
    vacia = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    vacia.save(f"{salida}/{PUNTERO}@sin-puntero.png")
    for nombre in FLECHAS:
        vacia.save(f"{salida}/{nombre}@agarre.png")
    puntero().save(f"{salida}/{PUNTERO}@puntero.png")
    for nombre in CABEZAS:
        for estilo in BOTONES:
            vacia.save(f"{salida}/{nombre}@{estilo}.png")
    for nombre in SOBRAN:
        vacia.save(f"{salida}/{nombre}.png")
    for nombre, im in illustrations.todas():
        im.save(f"{salida}/{nombre}.png")
