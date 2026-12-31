"""Cambios al propio juego, hechos en el C que genera DolRecomp. Uso: game_patches.py CARPETA_GENERADA
Los datos del juego en memoria no cambian, asi que el runtime sigue dando por bueno el codigo nativo."""
import glob, re, sys
# (direccion, instruccion original, constante, constante nueva)
AJUSTES = [
    # El juego situa el puntero en la media de las 8 ultimas muestras del mando, y lo da por perdido con
    # menos de 5. Contra el pulso de la mano va bien, pero con el raton son 60 ms de retraso.
    (0x8000ABAC, 'cmpwi   r5, 8', 8, 1),
    (0x8000ABB4, 'cmpwi   r5, 4', 4, 0),
    # La misma media, al mirar a que distancia esta lo que hay debajo del puntero.
    (0x8000976C, 'cmpwi   r7, 8', 8, 1),
    # El aviso de como quitarse a un enemigo de encima solo salia las 10 primeras veces. Que salga siempre.
    (0x80067500, 'cmpwi   r0, 10', 10, 32767),
    (0x8006FDC8, 'cmpwi   r0, 10', 10, 32767),
]
# (direccion, instruccion original, C original, C nuevo)
# Con mando, el jugador gira con la palanca como en la version de PS2, no con el puntero. El runtime
# deja en 0x80002300 si la palanca manda, cuanto se empuja a los lados y cuanto arriba o abajo; aqui se
# guardan detras lo rapido que se gira y la altura de la vista (StickView en shattered_memories.cpp).
# La opacidad de una pieza de la estatica, quitandole lo que diga 0x8000233C (de 0 a 256).
# Lo que se ve no puede llegar a 0: el juego cuenta antes los vértices que no son 0 y la GPU espera justo esos.
ATENUADA = ' if ((s32){0} > 0) {{ {0} = ({0} * (256 - mem_read32(ctx, 0x8000233Cu)) + 128) >> 8; if (!{0}) {0} = 1; }}'
LEE = 'f64 value = dolrecomp_f32_from_bits(mem_read32(ctx, ea));'
PALANCA = """
#define VISTA(o) ((f64)dolrecomp_f32_from_bits(mem_read32(ctx, 0x80002300u + (o))))
#define PONER(o, v) mem_write32(ctx, 0x80002300u + (o), dolrecomp_f32_to_bits(v))
        %s
        if (mem_read32(ctx, 0x80002300u)) {%s
        }
#undef VISTA
#undef PONER"""
CAPA = """
        {
            const f64 forma = dolrecomp_f32_from_bits(mem_read32(ctx, 0x80528628u));
            if (forma > 0 && forma < 1 && mem_read32(ctx, ctx->gpr[30] + 8) == 0x44050000u &&
                mem_read32(ctx, ctx->gpr[30] + 12) == 0x446A8000u) {
                mem_write32(ctx, ctx->gpr[30] + 52, dolrecomp_f32_to_bits(469 - 469 / forma));
                mem_write32(ctx, ctx->gpr[30] + 60, dolrecomp_f32_to_bits(469 + 469 / forma));
            }
        }"""
# El juego gira a los personajes hacia donde deben mirar poco a poco, y saca lo que les falta de un
# arcocoseno que da por hecho que los vectores miden 1. Al ir girando acaban midiendo algo menos, y entonces
# siempre cree que falta mas de un grado: si en una imagen gira menos que eso, se pasa y vuelve sin parar,
# y con Harry tiemblan la camara y la linterna. Aqui se divide entre lo que miden.
def UNITARIO(a, b):
    return ('ppc_fadds(ctx, 1, 1, 2);', """ppc_fadds(ctx, 1, 1, 2);
        {
#define LADO(r, o) ((f64)dolrecomp_f32_from_bits(mem_read32(ctx, ctx->gpr[r] + (o))))
            const f64 largo = (LADO(%d, 0) * LADO(%d, 0) + LADO(%d, 4) * LADO(%d, 4) + LADO(%d, 8) * LADO(%d, 8)) *
                              (LADO(%d, 0) * LADO(%d, 0) + LADO(%d, 4) * LADO(%d, 4) + LADO(%d, 8) * LADO(%d, 8));
            if (largo > 0) ctx->ps[1].fpr = (f32)(ctx->ps[1].fpr / sqrt(largo));
#undef LADO
        }""" % ((a,) * 6 + (b,) * 6))
def FINO(lado):
    return ('ppc_fsubs(ctx, 0, 0, 4);', """ppc_fsubs(ctx, 0, 0, 4);
        if (mem_read32(ctx, 0x800023E8u)) {
            const u32 fino = ctx->gpr[8] - 8 * ((ctx->gpr[9] - ctx->gpr[0]) / 12) + 16;
            if (mem_read16(ctx, fino + 4)) ctx->ps[0].fpr += (mem_read16(ctx, fino + %d) + 0.5) / 512 - 0.5;
        }""" % lado)
def EXACTO(d, a, b, o):
    resta = 'ppc_fsubs(ctx, %d, %d, %d);' % (d, a, b)
    return (resta, resta + """
        {
            const f64 pixel = ctx->ps[%d].fpr;
            const f64 exacto = dolrecomp_f32_from_bits(mem_read32(ctx, 0x800023F0u + (ctx->gpr[29] - 0x804576A0u) / 100 * 8 + %d));
            if (exacto > pixel && exacto < pixel + 1) ctx->ps[%d].fpr = exacto;
        }""" % (d, o, d))
# Lee y escribe los numeros con decimales de la consola, que van al reves.
def NIEVE(codigo):
    return """{
#define DECIMAL(p) ({ u32 n_; memcpy(&n_, (p), 4); n_ = __builtin_bswap32(n_); float d_; memcpy(&d_, &n_, 4); d_; })
#define PONER(p, v) do { float d_ = (v); u32 n_; memcpy(&n_, &d_, 4); n_ = __builtin_bswap32(n_); memcpy((p), &n_, 4); } while (0)
#pragma clang fp contract(off)""" + codigo + """
#undef DECIMAL
#undef PONER
        }
        """
CAMBIOS = [
    # La mano apunta con la linterna a lo que hay bajo el puntero, y al pasar del borde de un mueble a la
    # pared del fondo esa distancia corre 14 metros por segundo: el haz daba tirones al girar. Aqui la sigue
    # sin saltos (su inversa, que es lo que mueve el haz) y sin cambiar hacia donde se apunta.
    # 0x800023E0: la inversa de la distancia y su velocidad.
    (0x80071718, 'lfs     f0, 44(r1)', LEE, """
#define NUMERO(a) ((f64)dolrecomp_f32_from_bits(mem_read32(ctx, (a))))
        const f64 dx = NUMERO(ea) - NUMERO(ea + 12), dy = NUMERO(ea + 4) - NUMERO(ea + 16), dz = NUMERO(ea + 8) - NUMERO(ea + 20);
        const f64 lejos = sqrt(dx * dx + dy * dy + dz * dz), tiempo = NUMERO(0x80491B40u);
        if (lejos > 0.01 && tiempo >= 0 && tiempo < 1) {
            const f64 meta = 1 / lejos, ritmo = 10, antes = NUMERO(0x800023E0u), rapidez = NUMERO(0x800023E4u);
            f64 ahora = meta, corre = 0;
            if (antes > 0.001 && antes < 100) {
                const f64 falta = antes - meta, paso = (rapidez + ritmo * falta) * tiempo, queda = exp(-ritmo * tiempo);
                ahora = meta + (falta + paso) * queda;
                corre = (rapidez - ritmo * paso) * queda;
                if (!(ahora > 0.001 && ahora < 100)) { ahora = meta; corre = 0; }
            }
            mem_write32(ctx, 0x800023E0u, dolrecomp_f32_to_bits(ahora));
            mem_write32(ctx, 0x800023E4u, dolrecomp_f32_to_bits(corre));
            const f64 parte = meta / ahora;
            mem_write32(ctx, ea, dolrecomp_f32_to_bits(NUMERO(ea + 12) + dx * parte));
            mem_write32(ctx, ea + 4, dolrecomp_f32_to_bits(NUMERO(ea + 16) + dy * parte));
            mem_write32(ctx, ea + 8, dolrecomp_f32_to_bits(NUMERO(ea + 20) + dz * parte));
        }
#undef NUMERO
        """ + LEE),
    # La camara del mando de Wii solo distingue 1024x768 puntos, y apuntando despacio se nota el escalon. El
    # mando simulado deja lo que falta en un tercer punto (GetCameraPoints en Camera.cpp), que no es una luz.
    (0x80279A90, 'lhz     r6, 4(r8)', 'ctx->gpr[6] = mem_read16(ctx, ea);',
     'ctx->gpr[6] = mem_read32(ctx, 0x800023E8u) && ctx->gpr[9] - ctx->gpr[0] >= 24 ? 0 : mem_read16(ctx, ea);'),
    (0x80279AB4, 'fsubs   f0, f0, f4', *FINO(0)),
    (0x80279AD4, 'fsubs   f0, f0, f4', *FINO(2)),
    # El punto que ilumina la linterna lo saca del pixel (de 640 a lo ancho) que hay bajo el puntero. Se guarda
    # al lado donde esta de verdad, para cada una de las 8 medidas, y se usa eso.
    (0x80009870, 'fctiwz    f1, f31', '{ u64 result; if (ppc_fctiw(ctx, ctx->ps[31].fpr, true, &result))', """{
            const u32 sitio = 0x800023F0u + (ctx->gpr[30] - 0x804576A0u) / 100 * 8;
            mem_write32(ctx, sitio, dolrecomp_f32_to_bits(ctx->ps[31].fpr));
            mem_write32(ctx, sitio + 4, dolrecomp_f32_to_bits(ctx->ps[30].fpr));
        }
        { u64 result; if (ppc_fctiw(ctx, ctx->ps[31].fpr, true, &result))"""),
    (0x80009C5C, 'fsubs   f2, f0, f3', *EXACTO(2, 0, 3, 0)),
    (0x80009C8C, 'fsubs   f1, f1, f3', *EXACTO(1, 1, 3, 4)),
    (0x80041110, 'fadds   f1, f1, f2', *UNITARIO(28, 29)),
    (0x8004136C, 'fadds   f1, f1, f2', *UNITARIO(29, 28)),
    (0x8004F57C, 'fadds   f1, f1, f2', *UNITARIO(29, 28)),
    (0x80061780, 'fadds   f1, f1, f2', *UNITARIO(31, 30)),
    (0x80061E64, 'fadds   f1, f1, f2', *UNITARIO(29, 30)),
    # Al abrir una puerta el juego descomprime de una vez lo que hay detras (zlib). Que lo haga el runtime.
    (0x801CA250, 'stwu     r1, -80(r1)', 'u32 ea = ctx->gpr[1] + (u32)(s32)(-80);',
     'if (ppc_native_inflate_fast(ctx, 0x80429750u)) { ctx->pc = ctx->lr & ~3u; return; }'
     ' u32 ea = ctx->gpr[1] + (u32)(s32)(-80);'),
    (0x801C9624, 'stwu     r1, -32(r1)', 'u32 ea = ctx->gpr[1] + (u32)(s32)(-32);',
     'if (ppc_native_adler32(ctx)) { ctx->pc = ctx->lr & ~3u; return; }'
     ' u32 ea = ctx->gpr[1] + (u32)(s32)(-32);'),
    (0x801CC2D0, 'stwu     r1, -160(r1)', 'u32 ea = ctx->gpr[1] + (u32)(s32)(-160);',
     'if (ppc_native_inflate_table(ctx)) { ctx->pc = ctx->lr & ~3u; return; }'
     ' u32 ea = ctx->gpr[1] + (u32)(s32)(-160);'),
    # Antes de cada textura y cada malla el juego apunta cual es, por si la grafica de la consola se cuelga, y
    # manda una marca que vacia la cola de ordenes: hasta 6500 por imagen. Las marcas sirven tambien para saber
    # si algo ya se dibujo y se puede borrar, pero para eso basta con una de cada 64. En 0x80002430, la cuenta.
    (0x802B37B8, 'stwu     r1, -32(r1)', 'u32 ea = ctx->gpr[1] + (u32)(s32)(-32);',
     'const u32 marca = mem_read32(ctx, 0x80002430u) + 1; mem_write32(ctx, 0x80002430u, marca);'
     ' if (marca & 63) { ctx->pc = ctx->lr & ~3u; return; }'
     ' u32 ea = ctx->gpr[1] + (u32)(s32)(-32);'),
    # Para dibujar una malla mira, vertice a vertice, a que lado de la luz cae y si se sale de dos encuadres.
    # Aqui se hacen todos seguidos menos el ultimo, que lo hace el juego y deja los registros como espera.
    (0x800BC918, 'mtctr    r26', 'ctx->ctr = ctx->gpr[26];', """ctx->ctr = ctx->gpr[26];
        if ((s32)ctx->gpr[26] > 1 && ppc_flat_is_ram(ctx->gpr[28]) &&
            ppc_flat_is_ram(ctx->gpr[28] + ctx->gpr[27] * ctx->gpr[26] + 12)) {
            const float plano[4] = {(float)ctx->ps[6].fpr, (float)ctx->ps[4].fpr, (float)ctx->ps[8].fpr, (float)ctx->ps[3].fpr};
            const float cerca = (float)ctx->ps[1].fpr;
            const u8* sitio = ppc_flat_pointer(ctx, ctx->gpr[28]);
            const u32 ancho = ctx->gpr[27], todos = ctx->gpr[26] - 1;
            u32 detras = 0, encima = 0;
            for (u32 i = 0; i < todos; ++i, sitio += ancho) {
                u32 n[3]; float v[3];
                memcpy(n, sitio, 12);
                for (u32 k = 0; k < 3; ++k) n[k] = __builtin_bswap32(n[k]);
                memcpy(v, n, 12);
                const float lejos = plano[3] + (plano[2] * v[2] + (plano[0] * v[0] + plano[1] * v[1]));
                const u32 pegado = lejos * lejos < cerca;
                encima += pegado; detras += !pegado & (lejos <= 0.0f);
            }
            ctx->gpr[6] += encima; ctx->gpr[4] += detras; ctx->gpr[5] += todos - encima - detras;
            ctx->gpr[28] += ancho * todos; ctx->ctr = 1; ctx->downcount -= 10 * (s64)todos;
        }"""),
    (0x800BC9CC, 'or   r4, r28, r28', 'ctx->gpr[4] = ctx->gpr[28] | ctx->gpr[28];', """const s32 faltan = (s32)ctx->gpr[26] - (s32)ctx->gpr[23] - 1;
        if (faltan > 0 && ppc_flat_is_ram(ctx->gpr[28]) && ppc_flat_is_ram(ctx->gpr[28] + ctx->gpr[27] * (faltan + 1) + 12) &&
            ppc_flat_is_ram(ctx->gpr[25]) && ppc_flat_is_ram(ctx->gpr[25] + 4 * (faltan + 1)) &&
            ppc_flat_is_ram(ctx->gpr[29]) && ppc_flat_is_ram(ctx->gpr[30])) {
            typedef float cuatro __attribute__((vector_size(16)));
            cuatro uno[4], otro[4];
            for (u32 i = 0; i < 16; ++i) {
                uno[i / 4][i % 4] = (float)dolrecomp_f32_from_bits(mem_read32(ctx, ctx->gpr[30] + 4 * i));
                otro[i / 4][i % 4] = (float)dolrecomp_f32_from_bits(mem_read32(ctx, ctx->gpr[29] + 4 * i));
            }
            const float cero = (float)ctx->ps[31].fpr;
            const float fondo_uno = (float)dolrecomp_f32_from_bits(mem_read32(ctx, ctx->gpr[13] - 29416u));
            const float fondo_otro = (float)dolrecomp_f32_from_bits(mem_read32(ctx, ctx->gpr[13] - 29412u));
            const u8* sitio = ppc_flat_pointer(ctx, ctx->gpr[28]);
            u8* salida = ppc_flat_pointer(ctx, ctx->gpr[25]);
            const u32 ancho = ctx->gpr[27];
            u32 juntas = 0;
            for (s32 i = 0; i < faltan; ++i, sitio += ancho, salida += 4) {
                u32 n[3]; float v[3];
                memcpy(n, sitio, 12);
                for (u32 k = 0; k < 3; ++k) n[k] = __builtin_bswap32(n[k]);
                memcpy(v, n, 12);
                const cuatro x = {v[0], v[0], v[0], v[0]}, y = {v[1], v[1], v[1], v[1]}, z = {v[2], v[2], v[2], v[2]};
                const cuatro a = uno[2] * z + (uno[1] * y + (uno[0] * x + uno[3]));
                const cuatro b = otro[2] * z + (otro[1] * y + (otro[0] * x + otro[3]));
                const u32 marcas = (u32)(a[2] > fondo_uno) | (u32)(a[0] > cero) << 1 | (u32)(a[1] > cero) << 2 |
                                   (u32)(a[0] < a[2]) << 3 | (u32)(a[1] < a[2]) << 4 | (u32)(b[2] > fondo_otro) << 5 |
                                   (u32)(b[0] > cero) << 6 | (u32)(b[1] > cero) << 7 | (u32)(b[0] < b[2]) << 8 |
                                   (u32)(b[1] < b[2]) << 9;
                const u32 vuelta = __builtin_bswap32(marcas);
                memcpy(salida, &vuelta, 4);
                juntas |= marcas;
            }
            ctx->gpr[24] |= juntas; ctx->gpr[23] += faltan; ctx->gpr[25] += 4 * faltan;
            ctx->gpr[28] += ancho * faltan; ctx->downcount -= 20 * (s64)faltan;
        }
        ctx->gpr[4] = ctx->gpr[28] | ctx->gpr[28];"""),
    # La raiz cuadrada, que el juego calcula bit a bit. El procesador del PC da lo mismo de una vez.
    (0x801A5E94, 'stwu     r1, -32(r1)', 'u32 ea = ctx->gpr[1] + (u32)(s32)(-32);',
     'if (ctx->ps[1].fpr >= 2.2250738585072014e-308 && ctx->ps[1].fpr <= 1.7976931348623157e308) {'
     ' ctx->ps[1].fpr = sqrt(ctx->ps[1].fpr); ctx->downcount -= 20; ctx->pc = ctx->lr & ~3u; return; }'
     ' u32 ea = ctx->gpr[1] + (u32)(s32)(-32);'),
    # La nieve: miles de copos que el juego repasa uno a uno en cada imagen. Aqui van seguidos todos menos el ultimo, que
    # lo hace el juego y deja los registros como espera, y los que necesitan un numero al azar, que son pocos.
    # Primero los mueve, y da la vuelta a los que se salen de la caja que rodea a la camara.
    (0x8008D9A8, 'lhz     r3, 14(r24)', 'u32 ea = ctx->gpr[24] + (u32)(s32)(14);', NIEVE("""
        const s32 ultimo = (s32)mem_read32(ctx, ctx->gpr[18] + 56) - 1;
        const u32 indice = ctx->gpr[23];
        if ((s32)indice < ultimo && ppc_flat_is_ram(ctx->gpr[24]) && ppc_flat_is_ram(ctx->gpr[24] + 16 * (u32)(ultimo - (s32)indice))) {
            float viento[256][3];
            for (u32 i = 0; i < 768; ++i) viento[i / 3][i % 3] = DECIMAL(ppc_flat_pointer(ctx, ctx->gpr[25] + 4 * i));
            const float menos_x = (float)ctx->ps[23].fpr, menos_z = (float)ctx->ps[25].fpr, mas_x = (float)ctx->ps[26].fpr,
                        mas_z = (float)ctx->ps[27].fpr, suelo = (float)ctx->ps[28].fpr, caja = (float)ctx->ps[31].fpr;
            const u32 paso = ctx->gpr[22] & 0xFFFFu;
            u8* copo = ppc_flat_pointer(ctx, ctx->gpr[24]);
            u32 i = indice;
            for (; (s32)i < ultimo; ++i, copo += 16) {
                float x = DECIMAL(copo), y = DECIMAL(copo + 4), z = DECIMAL(copo + 8);
                u32 posado = (u32)copo[14] << 8 | copo[15];
                if (posado == 0) {
                    const float *uno = viento[copo[13]], *otro = viento[i & 0xFFu];
                    x += uno[0]; x += otro[0]; y += uno[1]; y += otro[1]; z += uno[2]; z += otro[2];
                    if (y < suelo) break;
                    if (x < menos_x) x += caja;
                    if (z < menos_z) z += caja;
                    if (x > mas_x) x -= caja;
                    if (z > mas_z) z -= caja;
                    PONER(copo, x); PONER(copo + 4, y); PONER(copo + 8, z);
                } else {
                    posado = (posado + paso) & 0xFFFFu;
                    if (posado >= 0x400u || x < menos_x || z < menos_z || x > mas_x || z > mas_z || y < suelo) break;
                    copo[14] = (u8)(posado >> 8); copo[15] = (u8)posado;
                }
            }
            ctx->gpr[23] = i; ctx->gpr[24] += 16 * (i - indice); ctx->downcount -= 20 * (s64)(i - indice);
        }""") + 'u32 ea = ctx->gpr[24] + (u32)(s32)(14);'),
    (0x8008DEE8, 'lhz     r0, 14(r24)', 'u32 ea = ctx->gpr[24] + (u32)(s32)(14);', NIEVE("""
        const s32 ultimo = (s32)mem_read32(ctx, ctx->gpr[18] + 56) - 1;
        const u32 indice = ctx->gpr[23];
        if ((s32)indice < ultimo && ppc_flat_is_ram(ctx->gpr[24]) && ppc_flat_is_ram(ctx->gpr[24] + 16 * (u32)(ultimo - (s32)indice))) {
            float viento[256][3];
            for (u32 i = 0; i < 768; ++i) viento[i / 3][i % 3] = DECIMAL(ppc_flat_pointer(ctx, ctx->gpr[30] + 4 * i));
            const float suelo = DECIMAL(ppc_flat_pointer(ctx, ctx->gpr[18] + 124)), hunde = (float)ctx->ps[21].fpr;
            const u32 paso = ctx->gpr[22] & 0xFFFFu;
            u8* copo = ppc_flat_pointer(ctx, ctx->gpr[24]);
            u32 i = indice;
            for (; (s32)i < ultimo; ++i, copo += 16) {
                float x = DECIMAL(copo), y = DECIMAL(copo + 4), z = DECIMAL(copo + 8);
                u32 posado = (u32)copo[14] << 8 | copo[15];
                if (posado == 0) {
                    const float *uno = viento[copo[13]], *otro = viento[i & 0xFFu];
                    x += uno[0]; x += otro[0]; y += uno[1]; y += otro[1]; z += uno[2]; z += otro[2];
                    if (y < suelo) { y = suelo; copo[14] = 0; copo[15] = 1; }
                    PONER(copo, x); PONER(copo + 4, y); PONER(copo + 8, z);
                } else if (y <= suelo) {
                    posado = (posado + paso) & 0xFFFFu;
                    if (posado >= 0x400u) break;
                    y -= hunde;
                    PONER(copo + 4, y); copo[14] = (u8)(posado >> 8); copo[15] = (u8)posado;
                }
            }
            ctx->gpr[23] = i; ctx->gpr[24] += 16 * (i - indice); ctx->downcount -= 20 * (s64)(i - indice);
        }""") + 'u32 ea = ctx->gpr[24] + (u32)(s32)(14);'),
    # Despues mira si alguno ha llegado a lo que hay debajo, en un mapa de alturas de 256 x 256.
    (0x800954A8, 'lhz     r0, 14(r7)', 'u32 ea = ctx->gpr[7] + (u32)(s32)(14);', NIEVE("""
        const u32 nieve = ctx->gpr[3];
        const s32 faltan = (s32)mem_read32(ctx, nieve + 56) - 1 - (s32)ctx->gpr[8];
        if (faltan > 0 && ppc_flat_is_ram(ctx->gpr[7]) && ppc_flat_is_ram(ctx->gpr[7] + 16 * (u32)faltan) &&
            ppc_flat_is_ram(ctx->gpr[9]) && ppc_flat_is_ram(ctx->gpr[9] + 0x20000u)) {
            const float centro_x = DECIMAL(ppc_flat_pointer(ctx, ctx->gpr[1] + 44)), centro_y = DECIMAL(ppc_flat_pointer(ctx, ctx->gpr[1] + 48)),
                        centro_z = DECIMAL(ppc_flat_pointer(ctx, ctx->gpr[1] + 52));
            const float escala = (float)ctx->ps[8].fpr, entre = (float)ctx->ps[5].fpr, alto = (float)ctx->ps[4].fpr, margen = (float)ctx->ps[3].fpr,
                        fuera = (float)ctx->ps[0].fpr, encima = (float)ctx->ps[2].fpr * DECIMAL(ppc_flat_pointer(ctx, nieve + 168));
            const u32 sin_fondo = mem_read8(ctx, nieve + 122) == 0;
            const u8* mapa = ppc_flat_pointer(ctx, ctx->gpr[9]);
            u8* copo = ppc_flat_pointer(ctx, ctx->gpr[7]);
            for (s32 i = 0; i < faltan; ++i, copo += 16) {
                if (copo[14] | copo[15]) continue;
                const float lado = escala * (DECIMAL(copo) - centro_x), hondo = escala * (DECIMAL(copo + 8) - centro_z);
                if (!(lado > -1000.0f && lado < 1000.0f && hondo > -1000.0f && hondo < 1000.0f)) continue;
                const s32 a = (s32)lado + 128, b = (s32)hondo + 128;
                if (a < 0 || b < 0 || a >= 256 || b >= 256) continue;
                const u32 sitio = ((u32)a & 3u) | ((u32)b & 3u) << 2 | ((u32)a & ~3u) << 2 | ((u32)b & ~3u) << 8;
                const u32 mide = (u32)mapa[2 * sitio + 1] << 8 | mapa[2 * sitio];
                const float suelo = centro_y - (margen + alto * ((float)mide / entre)), y = DECIMAL(copo + 4);
                if (y < suelo) {
                    const u32 roza = margen + y > suelo;
                    if (roza || !(copo[12] & 2u)) {
                        const float nuevo = suelo + encima;
                        copo[14] = 0; copo[15] = 1;
                        PONER(copo + 4, nuevo);
                        if (!roza) copo[12] |= 4u;
                    }
                } else if (mide == 0xFFFFu && sin_fondo) {
                    copo[14] = 0; copo[15] = 1;
                    PONER(copo + 4, fuera);
                    copo[12] |= 4u;
                }
                copo[12] |= 2u;
            }
            ctx->gpr[8] += (u32)faltan; ctx->gpr[7] += 16 * (u32)faltan; ctx->downcount -= 20 * (s64)faltan;
        }""") + 'u32 ea = ctx->gpr[7] + (u32)(s32)(14);'),
    # Y en cada pasada mira cuales se ven y manda tres vertices por copo a la grafica.
    (0x800965FC, 'or   r4, r27, r27', 'ctx->gpr[4] = ctx->gpr[27] | ctx->gpr[27];', NIEVE("""
        const s32 faltan = (s32)mem_read32(ctx, ctx->gpr[26] + 56) - 1 - (s32)ctx->gpr[29];
        if (faltan > 0 && ppc_flat_is_ram(ctx->gpr[27]) && ppc_flat_is_ram(ctx->gpr[27] + 16 * (u32)faltan) && ppc_flat_is_ram(ctx->gpr[30])) {
            typedef float cuatro __attribute__((vector_size(16)));
            cuatro vista[4];
            for (u32 i = 0; i < 16; ++i) vista[i / 4][i % 4] = i % 4 == 3 ? 0.0f : DECIMAL(ppc_flat_pointer(ctx, ctx->gpr[30] + 4 * i));
            const float cerca = (float)ctx->ps[30].fpr, lejos = (float)ctx->ps[31].fpr, cero = (float)ctx->ps[29].fpr;
            u8* copo = ppc_flat_pointer(ctx, ctx->gpr[27]);
            u32 vistos = 0;
            for (s32 i = 0; i < faltan; ++i, copo += 16) {
                const float x = DECIMAL(copo), y = DECIMAL(copo + 4), z = DECIMAL(copo + 8);
                const cuatro xs = {x, x, x, x}, ys = {y, y, y, y}, zs = {z, z, z, z};
                const cuatro v = vista[2] * zs + (vista[1] * ys + (vista[0] * xs + vista[3]));
                const u32 se_ve = (u32)((copo[12] & 4u) == 0) & (u32)(v[2] > cerca) & (u32)(v[2] < lejos) & (u32)(v[0] > cero) &
                                  (u32)(v[0] < v[2]) & (u32)(v[1] > cero) & (u32)(v[1] < v[2]);
                copo[12] = (u8)((copo[12] & 0xFEu) | se_ve);
                vistos += se_ve;
            }
            ctx->gpr[28] += vistos; ctx->gpr[29] += (u32)faltan; ctx->gpr[27] += 16 * (u32)faltan; ctx->downcount -= 20 * (s64)faltan;
        }""") + 'ctx->gpr[4] = ctx->gpr[27] | ctx->gpr[27];'),
    (0x800966BC, 'lbz     r0, 12(r27)', 'u32 ea = ctx->gpr[27] + (u32)(s32)(12);', NIEVE("""
        const s32 faltan = (s32)mem_read32(ctx, ctx->gpr[26] + 56) - 1 - (s32)ctx->gpr[29];
        if (faltan > 0 && ctx->gather_pipe && ctx->gpr[6] == 0xCC010000u && ppc_flat_is_ram(ctx->gpr[27]) && ppc_flat_is_ram(ctx->gpr[27] + 16 * (u32)faltan)) {
            float punta[3][3];
            for (u32 i = 0; i < 9; ++i) punta[i / 3][i % 3] = DECIMAL(ppc_flat_pointer(ctx, ctx->gpr[1] + 68 - 12 * (i / 3) + 4 * (i % 3)));
            const u32 brillo = ctx->gpr[31];
            const u8* copo = ppc_flat_pointer(ctx, ctx->gpr[27]);
            for (s32 i = 0; i < faltan; ++i, copo += 16) {
                if (!(copo[12] & 1u)) continue;
                const float x = DECIMAL(copo), y = DECIMAL(copo + 4), z = DECIMAL(copo + 8);
                const u8 color = (u8)((63u - (((u32)copo[14] << 8 | copo[15]) >> 4)) * brillo >> 6);
                u8 orden[48];
                for (u32 k = 0; k < 3; ++k) {
                    u8* v = orden + 14 * k;
                    const float vx = x + punta[k][0], vy = y + punta[k][1], vz = z + punta[k][2];
                    PONER(v, vx); PONER(v + 4, vy); PONER(v + 8, vz);
                    v[12] = color; v[13] = (u8)k;
                }
                for (u32 k = 0; k < 40; k += 8) {
                    u64 trozo;
                    memcpy(&trozo, orden + k, 8);
                    ppc_flat_gather(ctx, __builtin_bswap64(trozo), 8);
                }
                ppc_flat_gather(ctx, (u64)orden[40] << 8 | orden[41], 2);
            }
            ctx->gpr[29] += (u32)faltan; ctx->gpr[27] += 16 * (u32)faltan; ctx->downcount -= 20 * (s64)faltan;
        }""") + 'u32 ea = ctx->gpr[27] + (u32)(s32)(12);'),
    # Los personajes: mueve cada vertice con sus huesos, hasta dos, tres o cuatro (cpu_skin.inc).
    (0x802ECCA4, 'stwu     r1, -88(r1)', 'u32 ea = ctx->gpr[1] + (u32)(s32)(-88);',
     'if (ppc_native_skin(ctx, 2u)) { ctx->pc = ctx->lr & ~3u; return; } u32 ea = ctx->gpr[1] + (u32)(s32)(-88);'),
    (0x802ECFE8, 'stwu     r1, -88(r1)', 'u32 ea = ctx->gpr[1] + (u32)(s32)(-88);',
     'if (ppc_native_skin(ctx, 3u)) { ctx->pc = ctx->lr & ~3u; return; } u32 ea = ctx->gpr[1] + (u32)(s32)(-88);'),
    (0x802ED3EC, 'stwu     r1, -80(r1)', 'u32 ea = ctx->gpr[1] + (u32)(s32)(-80);',
     'if (ppc_native_skin(ctx, 4u)) { ctx->pc = ctx->lr & ~3u; return; } u32 ea = ctx->gpr[1] + (u32)(s32)(-80);'),
    # La silla de ruedas mira aqui con que fuerza se ha empujado cada rueda. Se avisa de que se va en ella
    # (0x80002440) y, si se ha pulsado el boton o movido el raton (0x80002444), se empujan las dos (prompts.cpp).
    (0x80158EE8, 'lfs     f7, 96(r3)', 'u32 ea = ctx->gpr[3] + (u32)(s32)(96);',
     """mem_write32(ctx, 0x80002440u, 1);
        if (mem_read32(ctx, 0x80002444u)) {
            mem_write32(ctx, 0x80002444u, 0);
            mem_write32(ctx, ctx->gpr[3] + 92, 0x3F800000u);
            mem_write32(ctx, ctx->gpr[3] + 96, 0x3F800000u);
        }
        u32 ea = ctx->gpr[3] + (u32)(s32)(96);"""),
    # Al nadar mira lo mismo: una brazada con cada brazo. Aqui el empuje dura lo que diga prompts.cpp, porque el
    # juego vuelve a mirarlo en mitad de cada brazada para saber si hay otra.
    (0x80152604, 'lwz     r0, 116(r30)', 'u32 ea = ctx->gpr[30] + (u32)(s32)(116);',
     """if (!mem_read32(ctx, ctx->gpr[30] + 116)) {
            mem_write32(ctx, 0x80002440u, 2);
            if (mem_read32(ctx, 0x80002444u)) {
                mem_write32(ctx, ctx->gpr[3] + 92, 0x3F800000u);
                mem_write32(ctx, ctx->gpr[3] + 96, 0x3F800000u);
            }
        }
        u32 ea = ctx->gpr[30] + (u32)(s32)(116);"""),
    (0x801536E4, 'lfs     f1, 92(r3)', LEE, LEE + ' if (mem_read32(ctx, 0x80002444u)) value = 1;'),
    (0x80153778, 'lfs     f1, 96(r3)', LEE, LEE + ' if (mem_read32(ctx, 0x80002444u)) value = 1;'),
    # La funcion con la que copia memoria.
    (0x80005F34, 'cmplwi  cr1, r5, 0x0000', 'u32 val_a = (u32)(ctx->gpr[5]);',
     'if (ppc_native_memmove(ctx, ctx->gpr[3], ctx->gpr[4], ctx->gpr[5])) { ctx->pc = ctx->lr & ~3u; return; }'
     ' u32 val_a = (u32)(ctx->gpr[5]);'),
    # Cada vez que el juego pide memoria para un objeto pequeno busca un hueco mirando, bit a bit, todo lo
    # que ya esta ocupado. Que se salte de golpe los trozos llenos.
    (0x802A380C, 'lbz     r6, 0(r5)', 'u32 ea = ctx->gpr[5] + (u32)(s32)(0);', """while (ctx->gpr[11] == 0 && ctx->ctr > 1 && ppc_flat_is_ram(ctx->gpr[5])) {
            u64 libres;
            memcpy(&libres, ppc_flat_pointer(ctx, ctx->gpr[5]), 8);
            libres = ~libres;
            u32 llenos = libres ? (u32)__builtin_ctzll(libres) / 8u : 8u;
            if (llenos > ctx->ctr - 1) llenos = ctx->ctr - 1;
            ctx->gpr[26] -= 8 * llenos; ctx->gpr[8] += 8 * llenos;
            ctx->gpr[12] += llenos; ctx->gpr[5] += llenos;
            ctx->ctr -= llenos; ctx->downcount -= 10 * llenos;
            if (llenos < 8) break;
        }
        u32 ea = ctx->gpr[5] + (u32)(s32)(0);"""),
    # El giro tarda un poco en llegar a lo que pide la palanca, pero al soltarla se para en el acto.
    (0x8005DAF8, 'lfs     f3, 12(r3)', LEE, PALANCA % (LEE, """
            if (mem_read32(ctx, 0x80002300u) == 2) PONER(12, VISTA(4));
            const f64 falta = VISTA(4) - VISTA(12), lejos = fabs(falta);
            const f64 paso = 3 * (f64)dolrecomp_f32_from_bits(mem_read32(ctx, 0x80491B40u)) * (lejos < 1 ? 1 : lejos > 2 ? 2 : lejos);
            value = lejos <= paso ? VISTA(4) : VISTA(12) + (falta < 0 ? -paso : paso);
            PONER(12, value);
            if (VISTA(4) == 0 && VISTA(8) == 0) value = 0;""")),
    # Con el raton en modo camara (0x80002300 a 2) no hay velocidad: gira justo lo que se mueve. El runtime suma
    # en 0x80002368 y 0x80002374 lo que lleva movido a los lados y en vertical (2^32 es una vuelta); detras se
    # guarda por donde se iba, y en 0x80002370 lo que toca girar en esta imagen.
    (0x8005DB08, 'lfs     f3, 8(r3)', LEE, PALANCA % (LEE, """
            value = -VISTA(8);
            mem_write32(ctx, 0x80002370u, mem_read32(ctx, 0x80002368u) - mem_read32(ctx, 0x8000236Cu));
            mem_write32(ctx, 0x8000236Cu, mem_read32(ctx, 0x80002368u));""")),
    (0x800615B0, 'lfs     f12, 4528(r3)', LEE, PALANCA % (LEE, """
            const s32 giro = (s32)mem_read32(ctx, 0x80002370u);
            mem_write32(ctx, 0x80002370u, 0);
            if (mem_read32(ctx, 0x80002300u) == 2 && giro) {
                const f64 c = cos(giro * (3.14159265358979323846 / 2147483648.0)), s = sin(giro * (3.14159265358979323846 / 2147483648.0));
                // Hacia donde mira y hacia donde debe mirar.
                for (u32 v = ctx->gpr[3] + 4768; v <= ctx->gpr[3] + 4780; v += 12) {
                    const f64 vx = dolrecomp_f32_from_bits(mem_read32(ctx, v)), vz = dolrecomp_f32_from_bits(mem_read32(ctx, v + 8));
                    mem_write32(ctx, v, dolrecomp_f32_to_bits(vx * c + vz * s));
                    mem_write32(ctx, v + 8, dolrecomp_f32_to_bits(vz * c - vx * s));
                }
                value = 1;
            }""")),
    (0x80061644, 'lfs     f11, 4532(r29)', LEE, PALANCA % (LEE, ' if (mem_read32(ctx, 0x80002300u) == 2) value = 0;')),
    # La altura de la vista se queda donde se deja.
    (0x801192AC, 'lfs     f7, 8(r3)', LEE, PALANCA % (LEE, """
            f64 altura = VISTA(16);
            const u32 modo = mem_read32(ctx, 0x80002300u);
            if (modo == 2) {
                const s32 sube = (s32)(mem_read32(ctx, 0x80002374u) - mem_read32(ctx, 0x80002378u));
                const f64 bajo = dolrecomp_f32_from_bits(mem_read32(ctx, ctx->gpr[29] + 36));
                const f64 alto = dolrecomp_f32_from_bits(mem_read32(ctx, ctx->gpr[29] + 40));
                mem_write32(ctx, 0x80002378u, mem_read32(ctx, 0x80002374u));
                if (bajo > 0 && alto > 0) {
                    const f64 grados = altura * (altura < 0 ? bajo : alto) + sube * (180 / 2147483648.0);
                    altura = grados / (grados < 0 ? bajo : alto);
                }
            } else {
                altura += VISTA(8) * 2 * ctx->ps[30].fpr;
            }
            altura = altura < -1 ? -1 : altura > 1 ? 1 : altura;
            PONER(16, altura);
            mem_write32(ctx, 0x80002314u, modo);
            value = -altura;""")),
    # Y la camara va hasta ella a la velocidad de PS2, sin frenar al llegar.
    (0x801192E4, 'lfs     f7, 44(r29)', LEE, PALANCA % (LEE, ' if (mem_read32(ctx, 0x80002314u)) value = mem_read32(ctx, 0x80002314u) == 2 ? 1e6 : 72;')),
    (0x801192F4, 'lfs     f7, 48(r29)', LEE, PALANCA % (LEE, """
            if (mem_read32(ctx, 0x80002314u)) value = 0;
            mem_write32(ctx, 0x80002314u, 0);""")),
    # Campo de vision, relacion de aspecto y estatica que se eligen en el launcher. El runtime deja en
    # 0x80002330 por cuanto se multiplica la vista, solo con la camara que sigue al jugador (0: nada); detras
    # se guarda por cuanto iba al empezar a pasar de una camara a otra, que el juego hace poco a poco.
    (0x80115D20, 'fmr    f2, f31', 'ctx->ps[2].fpr = ctx->ps[31].fpr;', """ctx->ps[2].fpr = ctx->ps[31].fpr;
    if (mem_read32(ctx, 0x80002330u)) {
        const u32 gestor = ctx->gpr[30], especial = mem_read32(ctx, gestor + 672);
        u32 camara = especial ? mem_read32(ctx, especial) : 0;
        const int cambiando = !camara && mem_read8(ctx, gestor + 32);
        if (!camara) camara = mem_read32(ctx, gestor + 192 + 4 * mem_read32(ctx, gestor + 8));
        f64 escala = camara && mem_read32(ctx, camara + 0x2C) == 0x803F58C8u ? (f64)dolrecomp_f32_from_bits(mem_read32(ctx, 0x80002330u)) : 1;
        if (cambiando) {
            const f64 antes = mem_read32(ctx, 0x80002334u) ? (f64)dolrecomp_f32_from_bits(mem_read32(ctx, 0x80002334u)) : 1;
            escala = antes + (escala - antes) * (f64)dolrecomp_f32_from_bits(mem_read32(ctx, gestor + 28));
        } else {
            mem_write32(ctx, 0x80002334u, dolrecomp_f32_to_bits(escala));
        }
        ctx->ps[1].fpr = (f32)(ctx->ps[1].fpr * escala);
    }
    if (mem_read32(ctx, 0x80002380u)) mem_write32(ctx, 0x80002388u, 1);"""),
    # En 0x80002338, lo mismo para todas las camaras: con 16:10 se ve lo de siempre y mas por arriba y abajo.
    (0x801F7B88, 'stfs     f1, 8(r1)', 'mem_write32(ctx, ea, dolrecomp_f32_to_bits(ctx->ps[1].fpr));',
     """if (mem_read32(ctx, 0x80002338u)) ctx->ps[1].fpr = (f32)(ctx->ps[1].fpr * (f64)dolrecomp_f32_from_bits(mem_read32(ctx, 0x80002338u)));
        mem_write32(ctx, ea, dolrecomp_f32_to_bits(ctx->ps[1].fpr));"""),
    # La altura del puntero no depende de lo ancha que sea la imagen: 1 es 16:9, y lo demas, lo que
    # pone el runtime en 0x80528628.
    (0x8000AC0C, 'fmuls   f1, f0, f1', 'ppc_fmuls(ctx, 1, 0, 1);', """ppc_fmuls(ctx, 1, 0, 1);
    ctx->ps[1].fpr = (f32)(ctx->ps[1].fpr / (f64)dolrecomp_f32_from_bits(mem_read32(ctx, 0x80528628u)));"""),
    # Lo mismo al mirar a que distancia esta lo que hay debajo.
    (0x80009820, 'fmuls   f1, f0, f4', 'ppc_fmuls(ctx, 1, 0, 4);', """ppc_fmuls(ctx, 1, 0, 4);
    ctx->ps[1].fpr = (f32)(ctx->ps[1].fpr / (f64)dolrecomp_f32_from_bits(mem_read32(ctx, 0x80528628u)));"""),
    # Los videos ocupan toda la pantalla, tenga la forma que tenga. Que conserven la suya, 16:9, centrados,
    # y que lo de alrededor sea negro. En 0x80002340 se guarda el rectangulo original; tras pintar el video
    # se pintan dos mas con la ultima etapa de color a cero, y se deja como estaba.
    (0x8009A628, 'li      r3, 128', 'ctx->gpr[3] = (u32)(s32)(128);', """ctx->gpr[3] = (u32)(s32)(128);
    {
        const f64 forma = dolrecomp_f32_from_bits(mem_read32(ctx, 0x80528628u));
        const s32 ancho = (s16)ctx->gpr[28], alto = (s16)ctx->gpr[29];
        if (forma > 0 && fabs(forma - 1) > 0.001 && ancho >= 600) {
            mem_write32(ctx, 0x80002340u, (u32)(((s16)ctx->gpr[24]) << 16) | (u16)ctx->gpr[25]);
            mem_write32(ctx, 0x80002344u, (u32)(ancho << 16) | (u16)alto);
            const s32 w = forma < 1 ? (s32)(ancho * forma + 0.5) : ancho;
            const s32 h = forma > 1 ? (s32)(alto / forma + 0.5) : alto;
            ctx->gpr[24] += (u32)((ancho - w) / 2);
            ctx->gpr[25] += (u32)((alto - h) / 2);
            ctx->gpr[28] = (u32)w;
            ctx->gpr[29] = (u32)h;
        }
    }"""),
    (0x8009A710, 'addi    r11, r1, 160', 'ctx->gpr[11] = ctx->gpr[1] + (u32)(s32)(160);', """ctx->gpr[11] = ctx->gpr[1] + (u32)(s32)(160);
    if (mem_read32(ctx, 0x80002344u)) {
        const u32 etapa = mem_read32(ctx, mem_read32(ctx, ctx->gpr[2] - 18816u) + 384 + 12);
        const u32 lugar = mem_read32(ctx, 0x80002340u), medida = mem_read32(ctx, 0x80002344u);
        const s32 x0 = (s16)(lugar >> 16), y0 = (s16)lugar, x3 = x0 + (s16)(medida >> 16), y3 = y0 + (s16)medida;
        const s32 x1 = (s16)ctx->gpr[24], y1 = (s16)ctx->gpr[25], x2 = x1 + (s16)ctx->gpr[28], y2 = y1 + (s16)ctx->gpr[29];
        const s32 r[2][4] = {{x0, y0, x1 > x0 ? x1 : x3, x1 > x0 ? y3 : y1}, {x1 > x0 ? x2 : x0, x1 > x0 ? y0 : y2, x3, y3}};
        mem_write8(ctx, 0xCC008000u, 0x61);
        mem_write32(ctx, 0xCC008000u, etapa | 0xFFFFu);
        mem_write8(ctx, 0xCC008000u, 0x87);
        mem_write16(ctx, 0xCC008000u, 8);
        for (int i = 0; i < 8; i++) {
            const s32 *q = r[i / 4];
            const int e = i & 3;
            mem_write32(ctx, 0xCC008000u, dolrecomp_f32_to_bits(e == 1 || e == 2 ? q[2] : q[0]));
            mem_write32(ctx, 0xCC008000u, dolrecomp_f32_to_bits(e >= 2 ? q[3] : q[1]));
            mem_write32(ctx, 0xCC008000u, dolrecomp_f32_to_bits(ctx->ps[31].fpr));
            mem_write32(ctx, 0xCC008000u, 0);
        }
        mem_write8(ctx, 0xCC008000u, 0x61);
        mem_write32(ctx, 0xCC008000u, etapa);
        mem_write32(ctx, 0x80002344u, 0);
    }"""),
    # La pausa oscurece la escena con una imagen de 938 x 532, la unica de ese tamano. Que llegue a los lados.
    (0x8010CF04, 'lfs     f0, 44(r30)', LEE, LEE + CAPA),
    (0x8010CF54, 'lfs     f0, 44(r30)', LEE, LEE + CAPA),
    # El paso de cada fotograma (802023DC) no baja de un minimo (SHORTEST_FRAME en shattered_memories.cpp). Los cortos se
    # alargan, y sin descontarlo despues las cinematicas iban hasta un 9 % mas deprisa que sus voces y las cortaban. En 0x80002360
    # queda lo que se ha dado de mas, y se quita de los siguientes.
    (0x8020278C, 'lfs     f1, 4(r31)', LEE, LEE + """
        {
            const f64 minimo = dolrecomp_f32_from_bits(mem_read32(ctx, 0x8052EA54u));
            f64 debe = dolrecomp_f32_from_bits(mem_read32(ctx, 0x80002360u));
            if (!(debe >= 0 && debe <= 0.1)) debe = 0;
            const f64 queda = value - debe;
            value = queda > minimo ? queda : minimo;
            debe = value - queda;
            mem_write32(ctx, 0x80002360u, dolrecomp_f32_to_bits(debe < 0.1 ? debe : 0.1));
        }"""),
    # Y en 0x8000233C, cuanta estatica se quita, de 0 a 256, de la opacidad que pide el juego.
    (0x801E7998, 'lwz     r0, 0(r3)', 'ctx->gpr[0] = mem_read32(ctx, ea);', """ctx->gpr[0] = mem_read32(ctx, ea);
        if (mem_read32(ctx, 0x8000233Cu)) {
            const u32 queda = 256 - mem_read32(ctx, 0x8000233Cu);
            ctx->gpr[0] = (ctx->gpr[0] & 0xFFFFFF00u) | (((ctx->gpr[0] & 0xFFu) * queda + 128) >> 8);
        }"""),
    # Despues de esa capa, 801E8314 pinta las franjas de arriba y abajo, las rayas y el tramo movido de una cinta,
    # cada cosa con su opacidad. A 0 no se dibuja nada de ello; lo demas se atenua igual que la capa.
    (0x801E81C0, 'or   r3, r30, r30', 'ctx->gpr[3] = ctx->gpr[30] | ctx->gpr[30];',
     'ctx->gpr[3] = ctx->gpr[30]; if (mem_read32(ctx, 0x8000233Cu) >= 256) goto label_801E81C8;'),
    (0x801E8564, 'li      r8, 255', 'ctx->gpr[8] = (u32)(s32)(255);', 'ctx->gpr[8] = 255;' + ATENUADA.format('ctx->gpr[8]')),
    *[(a, f'lwz     r{r}, {d}', f'ctx->gpr[{r}] = mem_read32(ctx, ea);', f'ctx->gpr[{r}] = mem_read32(ctx, ea);' + ATENUADA.format(f'ctx->gpr[{r}]'))
      for a, r, d in ((0x801E874C, 19, '4(r21)'), (0x801E88C4, 7, '40(r1)'), (0x801E89E0, 5, '32(r1)'), (0x801E8A9C, 21, '-26316(r13)'), (0x801E8D18, 21, '12(r19)'),
                      (0x801E906C, 3, '24(r1)'), (0x801E9118, 3, '24(r1)'), (0x801E91D0, 6, '24(r1)'), (0x801E9264, 3, '24(r1)'), (0x801E931C, 6, '24(r1)'))],
    # El resplandor de las luces se estira a toda la pantalla desde una esquina de 160 x 132 de una textura de
    # 320 x 264; el resto guarda la imagen sin tratar, y al suavizar asomaba en la ultima columna y la ultima
    # fila como una linea clara. Que lea hasta el centro del ultimo punto bueno (las coordenadas van en 1/16).
    *[(a, 'li      r3, 2560', 'ctx->gpr[3] = (u32)(s32)(2560);', 'ctx->gpr[3] = 2552;') for a in (0x801E51F0, 0x801E5210, 0x801E4A34, 0x801E4A54)],
    *[(a, 'extsh r4, r0', 'ctx->gpr[4] = (u32)(s32)(s16)ctx->gpr[0];', 'ctx->gpr[4] = (u32)(s32)(s16)ctx->gpr[0] - 8;')
      for a in (0x801E51C4, 0x801E5220, 0x801E4A08, 0x801E4A64)],
    # Las pestanas de Opciones prestan al juego una lista de piezas que no es de su memoria (options_pages.cpp).
    # Cuando va a soltarla, que suelte la suya, que esta guardada en 0x93E00010. La pausa con el modo
    # foto (photo_menu.cpp) hace lo mismo con otra, en 0x93F00010.
    (0x801AD0E4, 'stwu     r1, -16(r1)', 'u32 ea = ctx->gpr[1] + (u32)(s32)(-16);',
     """if (ctx->gpr[3] - 0x93F00000u < 0x100000u) {
            ctx->gpr[3] = mem_read32(ctx, 0x93F00010u);
            mem_write32(ctx, 0x93F00010u, 0);
        } else if (ctx->gpr[3] - 0x93E00000u < 0x100000u) {
            ctx->gpr[3] = mem_read32(ctx, 0x93E00010u);
            mem_write32(ctx, 0x93E00010u, 0);
        }
        u32 ea = ctx->gpr[1] + (u32)(s32)(-16);"""),
    # Y la pagina de esa pestana la prepara otro hilo: aqui, antes de que el menu haga nada, el juego se cambia
    # a ella de una vez. En 0x93E00020: si hay una, su pagina, sus piezas, la lista de todas y el boton elegido.
    (0x800E9A94, 'addi    r3, r15, 7588', 'ctx->gpr[3] = ctx->gpr[15] + (u32)(s32)(7588);',
     """if (mem_read32(ctx, 0x93E00020u)) {
            const u32 abierta = mem_read32(ctx, ctx->gpr[15] + 7588), pagina = mem_read32(ctx, 0x93E00024u);
            if (abierta && mem_read32(ctx, abierta + 20) == pagina) {
                mem_write32(ctx, pagina + 88, mem_read32(ctx, 0x93E00028u));
                mem_write32(ctx, abierta + 8, mem_read32(ctx, 0x93E0002Cu));
                mem_write32(ctx, abierta + 12, mem_read32(ctx, 0x93E00030u));
                mem_write32(ctx, abierta + 16, mem_read32(ctx, 0x93E00030u));
                mem_write32(ctx, abierta + 24, mem_read32(ctx, 0x93E00034u));
            }
            mem_write32(ctx, 0x93E00020u, 0);
        }
        ctx->gpr[3] = ctx->gpr[15] + (u32)(s32)(7588);"""),
    # En 0x8000237C, si acaba de sonar una tecla del movil (del 8 al 19: asterisco, numeros y almohadilla).
    # Lo borra el runtime, que con eso ilumina el mando.
    (0x800ED31C, 'addi    r7, r3, 8104', 'ctx->gpr[7] = ctx->gpr[3] + (u32)(s32)(8104);',
     """if (ctx->gpr[4] - 8 < 12) mem_write32(ctx, 0x8000237Cu, 1);
        ctx->gpr[7] = ctx->gpr[3] + (u32)(s32)(8104);"""),
    # Modo foto (photo_camera.cpp). En 0x80002380: si esta abierto, media altura de lo que se ve a un metro (0: la del juego), si
    # la lente que viene es la de la camara, si se esconde la interfaz, y en 0x80002390 donde esta la camara.
    # En 0x800023D0, si la estatica se ve aun asi, y en 0x800023D4 el juego deja cual es la camara.
    (0x80115CF4, 'or   r4, r28, r28', 'ctx->gpr[4] = ctx->gpr[28] | ctx->gpr[28];',
     'ctx->gpr[4] = mem_read32(ctx, 0x80002380u) ? 0x80002390u : ctx->gpr[28];'),
    (0x801F7BE0, 'fcmpo   cr0, f1, f0', 'ppc_fcmp(ctx, 0, ctx->ps[1].fpr, ctx->ps[0].fpr, true);',
     """if (mem_read32(ctx, 0x80002388u)) {
        const f64 alto = dolrecomp_f32_from_bits(mem_read32(ctx, 0x80002384u));
        mem_write32(ctx, 0x80002388u, 0);
        mem_write32(ctx, 0x800023D4u, ctx->gpr[4]);
        if (alto > 0) {
        ctx->ps[1].fpr = (f32)(ctx->ps[1].fpr / ctx->ps[2].fpr * alto);
        ctx->ps[2].fpr = alto;
        mem_write32(ctx, ctx->gpr[1] + 8, dolrecomp_f32_to_bits(ctx->ps[1].fpr));
        mem_write32(ctx, ctx->gpr[1] + 12, dolrecomp_f32_to_bits(alto));
        }
    }
    ppc_fcmp(ctx, 0, ctx->ps[1].fpr, ctx->ps[0].fpr, true);"""),
    (0x800EB250, 'lbz     r0, -28011(r13)', 'ctx->gpr[0] = mem_read8(ctx, ea);',
     'ctx->gpr[0] = mem_read32(ctx, 0x8000238Cu) ? 0 : mem_read8(ctx, ea);'),
    (0x801E74D0, 'lbz     r0, -24286(r13)', 'ctx->gpr[0] = mem_read8(ctx, ea);',
     'ctx->gpr[0] = mem_read32(ctx, 0x8000238Cu) && !mem_read32(ctx, 0x800023D0u) ? 0 : mem_read8(ctx, ea);'),
    (0x800EA4D4, 'lwz     r0, 0(r14)', 'ctx->gpr[0] = mem_read32(ctx, ea);',
     'ctx->gpr[0] = mem_read32(ctx, 0x8000238Cu) ? 0 : mem_read32(ctx, ea);'),
    # La camara de la consulta gira con su propio umbral. Con esto respeta tambien el general, que el
    # runtime sube cuando la vista debe quedarse como esta (TURN_THRESHOLD en shattered_memories.cpp).
    (0x8011BDF4, 'lfs     f2, 216(r31)',
     'f64 value = dolrecomp_f32_from_bits(mem_read32(ctx, ea));',
     'f64 value = dolrecomp_f32_from_bits(mem_read32(ctx, ea));'
     ' const f64 general = dolrecomp_f32_from_bits(mem_read32(ctx, 0x8045A684u));'
     ' if (general > value) value = general;'),
    # Esa camara gira mientras el puntero esta a un lado, pero arriba y abajo mira tan lejos como este
    # el puntero. Si su recorrido horizontal es corto, como en la consulta, que haga lo mismo a los
    # lados: con la curva y la suavidad de la vertical (desde 8011BE0C) y su propia velocidad. El juego
    # pasa despues el angulo por un seno que lo frena cerca de los limites; aqui se compensa.
    (0x8011BE38, 'stfs     f0, 192(r31)',
     'mem_write32(ctx, ea, dolrecomp_f32_to_bits(ctx->ps[0].fpr));',
     """
#define CAMARA(o) ((f64)dolrecomp_f32_from_bits(mem_read32(ctx, ctx->gpr[31] + (o))))
        const f64 der = CAMARA(160), izq = CAMARA(164), todo = der + izq;
        if (der > 0 && izq > 0 && todo <= 90) {
            const f64 pi = 3.14159265358979323846;
            const f64 centro = (1 - cos(pi * der / todo)) / 2 * todo - der;
            const f64 lado = CAMARA(404), minimo = CAMARA(228), maximo = CAMARA(232);
            f64 parte = (fabs(lado) - minimo) / (maximo - minimo);
            parte = parte <= 0 ? 0 : parte >= 1 ? 1 : pow(parte, CAMARA(224));
            const f64 meta = lado > 0 ? centro + parte * (izq - centro) : centro - parte * (der + centro);
            f64 ahora = (1 - cos(pi * (CAMARA(192) + der) / todo)) / 2 * todo - der;
            f64 ritmo = fabs(meta - ahora) / 8;
            if (ritmo > 1) ritmo = 1;
            const f64 paso = ritmo * ritmo * CAMARA(184) * ctx->ps[31].fpr;
            ahora = meta > ahora + paso ? ahora + paso : meta < ahora - paso ? ahora - paso : meta;
            f64 fraccion = (ahora + der) / todo;
            fraccion = fraccion < 0 ? 0 : fraccion > 1 ? 1 : fraccion;
            ctx->ps[0].fpr = (f32)(acos(1 - 2 * fraccion) / pi * todo - der);
        }
#undef CAMARA
        mem_write32(ctx, ea, dolrecomp_f32_to_bits(ctx->ps[0].fpr));"""),
    # Lo que se lleva en la mano (los botes de pastillas, latas) recorre en cada cuadro el 90 % de lo que
    # le falta hasta el puntero, y a mas de 12 m/s se suelta. A 240 cuadros eso era cuatro veces mas
    # rapido que a 60: vibraba, salia disparado o se caia. Ahora recorre lo mismo en el mismo tiempo, y
    # aguanta los mismos tirones: el puntero es la media de los tres ultimos cuadros, asi que con mas
    # cuadros llega antes y lo deja mas atras. El empujon al soltarlo, tambien como a 60.
    (0x8016B584, 'lfs     f11, -23556(r2)', 'f64 value = dolrecomp_f32_from_bits(mem_read32(ctx, ea));',
     """f64 value = dolrecomp_f32_from_bits(mem_read32(ctx, ea));
        if (ctx->ps[31].fpr < 1.0 / 60) {
            const f64 falta = pow(0.1, 60 * ctx->ps[31].fpr);
            const f64 ritmo = (1 - falta) / 0.9 / (60 * ctx->ps[31].fpr);
            const f64 distancia = (1 + falta + falta * falta) / 1.11;
            value *= ritmo * ritmo * distancia * distancia;
        }"""),
    (0x8016B5AC, 'ps_merge00  f2, f31, f31', 'ctx->ps[2].ps1 = ps1;',
     'ctx->ps[2].ps1 = ps1;'
     ' if (ps0 < 1.0 / 60) ctx->ps[2].fpr = ctx->ps[2].ps1 = 0.9 * ps0 / (1 - pow(0.1, 60 * ps0));'),
    (0x8016C29C, 'ps_merge00  f2, f5, f5', 'ctx->ps[2].ps1 = ps1;',
     'ctx->ps[2].ps1 = ps1; if (ps0 < 1.0 / 60) ctx->ps[2].fpr = ctx->ps[2].ps1 = 1.0 / 60;'),
    # Para girar lo que se lleva en la mano corrige en un cuadro un eje y en el siguiente otro. Si no caben
    # los dos (un bote apoyado en otro) iba y venia en cada cuadro, y se veia temblar. Se da la media de
    # los dos ultimos: gira lo mismo, sin el vaiven. Lo del cuadro anterior se guarda en 0x80002450.
    (0x8016BB9C, 'lfs     f11, -23544(r2)', 'f64 value = dolrecomp_f32_from_bits(mem_read32(ctx, ea));',
     """f64 value = dolrecomp_f32_from_bits(mem_read32(ctx, ea));
        for (u32 k = 4; k < 16; k += 4) {
            const u32 giro = ctx->gpr[3] + 12 + k, ultimo = 0x80002450u + k;
            const f64 ahora = dolrecomp_f32_from_bits(mem_read32(ctx, giro));
            const f64 antes = mem_read32(ctx, 0x80002450u) == ctx->gpr[29] ? dolrecomp_f32_from_bits(mem_read32(ctx, ultimo)) : ahora;
            mem_write32(ctx, ultimo, dolrecomp_f32_to_bits(ahora));
            mem_write32(ctx, giro, dolrecomp_f32_to_bits((ahora + antes) / 2));
        }
        mem_write32(ctx, 0x80002450u, ctx->gpr[29]);"""),
]
pendientes = {a[0]: a for a in AJUSTES + CAMBIOS}
for f in glob.glob(sys.argv[1] + '/chunks/*.c'):
    texto = nuevo = open(f, encoding='utf8', newline='').read()
    for pc, orden, de, a in list(pendientes.values()):
        i = nuevo.find(f'// {pc:08X}: {orden}')
        if i < 0: continue
        fin = nuevo.index(f'// {pc + 4:08X}:', i)
        trozo = nuevo[i:fin]
        if isinstance(de, str):
            n = trozo.count(de)
            if a not in trozo: trozo = trozo.replace(de, a)
        else:
            trozo, n = re.subn(rf'val_b = \(s32\)\(({de}|{a})\);', f'val_b = (s32)({a});', trozo)
        assert n == 1, f'{pc:08X}: el codigo generado no es el esperado'
        nuevo = nuevo[:i] + trozo + nuevo[fin:]
        del pendientes[pc]
    if nuevo != texto: open(f, 'w', encoding='utf8', newline='').write(nuevo)
assert not pendientes, 'no encontrados: ' + ', '.join(f'{p:08X}' for p in pendientes)
print(f'ajustes: {len(AJUSTES + CAMBIOS)} aplicados')
