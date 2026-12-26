"""Saca los botones del movil de Harry sin la textura del juego: solo los dibujos propios, con fondo
transparente. El launcher los pone sobre la textura que lee del disco de cada cual.
Uso: phone-overlays.py   (escribe profiles/phone/)"""
import os, sys
import numpy as np
from PIL import Image
aqui = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, aqui); sys.argv = sys.argv[:1]
import buttons
if not os.path.isdir(f'{aqui}/../profiles/originals'):
    print('sin las texturas del juego en profiles/originals: se quedan los dibujos que hay'); sys.exit(0)
salida = f'{aqui}/../profiles/phone'; os.makedirs(salida, exist_ok=True)
abrir = Image.open
for nombre, fondo in buttons.MOVIL.items():
    lado = int(nombre.split('_')[1].split('x')[0])
    for estilo in ('ps', 'xbox', 'nintendo'):
        caras = []
        for v in (0, 255):   # el mismo dibujo sobre negro y sobre blanco: la diferencia es lo transparente
            buttons.Image.open = lambda *_a, v=v: Image.new('RGB', (lado, lado), (v, v, v))
            caras.append(np.asarray(buttons.movil(estilo, nombre, fondo)).astype(float))
        buttons.Image.open = abrir
        negro, blanco = caras
        a = np.clip(1 - (blanco - negro).mean(axis=2) / 255, 0, 1)
        color = np.where(a[..., None] > 1 / 255, negro / np.maximum(a[..., None], 1 / 255), 0)
        im = np.dstack([np.clip(color, 0, 255), a * 255]).round().astype('uint8')
        Image.fromarray(im, 'RGBA').save(f'{salida}/{nombre}@{estilo}.png', optimize=True)
        # Comprobacion: capa sobre la original = la textura de siempre.
        base = np.asarray(abrir(f'{aqui}/../profiles/originals/{nombre}.png').convert('RGB').resize((512, 512), Image.LANCZOS)).astype(float)
        hecha = base * (1 - a[..., None]) + im[..., :3] * a[..., None]
        buena = np.asarray(abrir(f'{aqui}/../profiles/textures/R5WEA4/{nombre}@{estilo}.png').convert('RGB')).astype(float)
        print(nombre, estilo, 'diferencia media', round(abs(hecha - buena).mean(), 2), 'maxima', round(abs(hecha - buena).max()))
