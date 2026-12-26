"""Ajustes que necesita el juego, en un solo sitio: de aqui salen los del proyecto (translate.ps1 e
install-profile.ps1) y los del launcher (export-patches.py). Uso: game_settings.py [yield]"""
import json, sys
# Bucles en los que el juego solo espera: 8021A8E0 al refresco de pantalla y el resto a la grafica.
# DolRecomp los marca al traducir y el runtime los salta.
ESPERAS = '8021A8E0,802AFA30,802B090C,802DC6D8,802DD84C,802DD8DC,802EB2DC,802EB3EC'
# (archivo, seccion, claves). Se ponen siempre.
SIEMPRE = [
    # Las llamadas de telefono suenan por el altavoz del mando de Wii.
    # El juego y los graficos van cada uno en su hilo, siempre en el mismo orden.
    ('Dolphin.ini', 'Core', {'StaticRecompIdlePC': ESPERAS, 'WiimoteEnableSpeaker': 'True',
                             'CPUThread': 'True', 'GPUDeterminismMode': 'fake-completion',
                             # Sin las esperas del lector de discos de la consola.
                             'FastDiscSpeed': 'True'}),
    ('GFX.ini', 'Settings', {'HiresTextures': 'True', 'CacheHiresTextures': 'True'}),
]
# Solo si no estan: quien juega puede haberlas cambiado.
SI_FALTAN = [
    ('GFX.ini', 'Settings', {'ShaderCompilationMode': '2', 'WaitForShadersBeforeStarting': 'True'}),
    # Filtro de texturas anisotropico 16x (4 es el exponente; con -1 manda el juego).
    ('GFX.ini', 'Enhancements', {'MaxAnisotropy': '4'}),
]
if __name__ == '__main__':
    print(ESPERAS if 'yield' in sys.argv else json.dumps({'siempre': SIEMPRE, 'si_faltan': SI_FALTAN}))
