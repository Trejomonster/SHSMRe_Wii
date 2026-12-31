"""Prepara las capturas que lleva el launcher de fondo: python launcher-backgrounds.py CARPETA

Las reduce y les baja solo lo mas claro (letreros, pantallas), para que no compita con los textos. El orden es el de
los nombres de los archivos, y NOMBRES dice como se llama cada una en launcher/assets/backgrounds."""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

NOMBRES = ["office", "diner_sign", "cybil", "patrol_car", "night_club", "bar", "frozen_corridor", "frozen_hospital",
           "frozen_street", "theater", "frozen_pool", "television", "dahlia", "diner", "electronics_store",
           "raw_shocks", "apartment", "car", "singer", "planetarium", "frozen_room", "frozen_lake"]
TAMANO = (2560, 1440)
# Desde aqui, de 0 a 1, lo claro se aprieta.
CODO, PENDIENTE = 0.5, 0.45

destino = Path(__file__).resolve().parent.parent / "launcher/assets/backgrounds"
destino.mkdir(exist_ok=True)
fotos = sorted(Path(sys.argv[1]).glob("*.png"))
assert len(fotos) == len(NOMBRES), f"hay {len(fotos)} capturas y {len(NOMBRES)} nombres"
for foto, nombre in zip(fotos, NOMBRES):
    a = np.asarray(Image.open(foto).convert("RGB").resize(TAMANO, Image.Resampling.LANCZOS), np.float32) / 255
    claro = a.max(axis=2, keepdims=True)
    # Todo el color por igual, para que no cambie de tono.
    a = a * np.where(claro > CODO, (CODO + (claro - CODO) * PENDIENTE) / np.maximum(claro, 1e-6), 1)
    sale = destino / f"{nombre}.jpg"
    Image.fromarray((a * 255 + 0.5).astype(np.uint8)).save(sale, quality=82, subsampling=0, optimize=True, progressive=False)
    print(f"{sale.name}: {sale.stat().st_size // 1024} KB")
