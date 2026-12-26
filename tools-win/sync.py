# Copia a DESTINO solo los ficheros que cambian y quita de sus trozos los que ya no se generan.
# Vacia ORIGEN de esos trozos para la siguiente vez. Uso: sync.py ORIGEN DESTINO
import filecmp, os, shutil, sys

origen, destino = sys.argv[1:3]
def lista(raiz):
    return {os.path.relpath(os.path.join(d, f), raiz) for d, _, fs in os.walk(raiz) for f in fs}

nuevos = lista(origen)
cambiados = 0
for f in nuevos:
    a, b = os.path.join(origen, f), os.path.join(destino, f)
    if not os.path.exists(b) or not filecmp.cmp(a, b, shallow=False):
        os.makedirs(os.path.dirname(b), exist_ok=True)
        shutil.copyfile(a, b)
        cambiados += 1
sobran = [f for f in lista(destino) - nuevos if os.path.basename(f).startswith("chunk_") and f.endswith(".c")]
for f in sobran:
    os.remove(os.path.join(destino, f))
for f in nuevos:
    if os.path.basename(f).startswith("chunk_"):
        os.remove(os.path.join(origen, f))
print(f"{len(nuevos)} ficheros, {cambiados} cambiados, {len(sobran)} quitados")
