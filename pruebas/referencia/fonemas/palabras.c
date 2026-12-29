/* Dice cómo analiza la voz de referencia cada línea de un fichero: sus frases
 * y, de cada palabra, la categoría, el acento y el sitio en el grupo.
 *
 * Uso: palabras 0x30000 lineas.txt
 *
 * Por cada línea de entrada, una línea «F» por frase con los campos de
 * `inton_phr` y una «W» por palabra con sus letras y los campos de `word`,
 * en números y en el orden en que los declara el idioma (`<idioma>.statements`).
 * Una línea en blanco cierra cada entrada. El fichero va en la página de
 * códigos 1252. Solo sirve para medir; véase `analisis.py`.
 *
 * Se compila con `compilar_fonemas.sh`, que añade al intérprete de reglas de la
 * referencia un aviso al salir de cada regla (`evv_al_salir`).
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <eci.h>
#include "delta.h"

void evvRunStaticInitialisers(void);
void evv_port_start(void);
void evv_port_finish(void);
extern void (*evv_al_salir)(delta_state *d, const char *regla, int32_t que);

static int tipo(const char *nombre)
{
    int k;
    for (k = 0; k < 16 && vstmtbl[k].name; k++)
        if (strcmp(vstmtbl[k].name, nombre) == 0) return k;
    return -1;
}

/* Siguiente nodo hacia la derecha por la fila `f`: un corte o una pieza. */
static int32_t sigue(delta_state *d, int32_t p, int f)
{
    return *(int32_t *)(EVV_AT(char *, p) + (EVV_AT(delta_vars *, d->vars)->fence_base + f) * 4) & ~3;
}

static int es_corte(int32_t p) { return (*EVV_AT(int32_t *, p) & 2) != 0; }
static int32_t derecha(int32_t p) { return *(EVV_AT(int32_t *, p) + 1) & ~3; }
static int32_t izquierda(int32_t p) { return *EVV_AT(int32_t *, p) & ~3; }

static int valor(int st, int f, int32_t p)
{
    void *q = vstmtbl[st].get[f](TFLDS(EVV_AT(void *, p)));
    return vstmtbl[st].fields[f].kind == DK_UBYTE ? *(uint8_t *)q : *(int16_t *)q;
}

static void campos(int st, int32_t p, int desde)
{
    int k;
    for (k = desde; k < vstmtbl[st].nfields; k++) printf(" %d", valor(st, k, p));
}

static void letras(delta_state *d, int32_t ini, int32_t fin)
{
    int st = tipo("inp"), n = 0;
    int32_t p = ini, t;
    const char *const *nom = (const char *const *)vstmtbl[st].fields[0].values;
    while (p && p != fin && n++ < 200) {
        t = sigue(d, p, st);
        if (!t) break;
        if (es_corte(t)) { p = t; continue; }
        { int v = valor(st, 0, t); if (v >= 0 && v < vstmtbl[st].fields[0].nvalues && nom[v] && nom[v][0] != ' ') fputs(nom[v], stdout); }
        p = derecha(t);
    }
}

static void volcar(delta_state *d, const char *regla, int32_t que)
{
    int sf, sw, n = 0;
    int32_t p, t, q, w;
    if (strcmp(regla, "build_phrases") != 0) return;
    sf = tipo("inton_phr"); sw = tipo("word");
    p = EVV_AT(delta_stack *, d->stack)->spine_l;
    while (p && n++ < 5000) {
        t = sigue(d, p, sf);
        if (!t) break;
        if (es_corte(t)) { p = t; continue; }
        printf("F"); campos(sf, t, 1); putchar('\n');
        for (q = izquierda(t); q && q != derecha(t) && n++ < 5000;) {
            w = sigue(d, q, sw);
            if (!w) break;
            if (es_corte(w)) { q = w; continue; }
            printf("W "); letras(d, izquierda(w), derecha(w)); campos(sw, w, 1); putchar('\n');
            q = derecha(w);
        }
        p = derecha(t);
    }
}

/* Los fonemas no hacen falta, pero sin quien los reciba no se generan. */
static int ECICALL al_llegar(ECIHand h, ECIMessage que, int cuantos, void *dato)
{
    (void)h; (void)que; (void)cuantos; (void)dato;
    return eciDataProcessed;
}

int main(int argc, char **argv)
{
    static char linea[8192], trozo[8192];
    FILE *f;
    int idioma;

    if (argc != 3 || (f = fopen(argv[2], "rb")) == 0) {
        fprintf(stderr, "uso: palabras 0x30000 lineas.txt\n");
        return 2;
    }
    evv_port_start();
    evvRunStaticInitialisers();
    evv_al_salir = volcar;
    idioma = (int)strtol(argv[1], 0, 0);
    while (fgets(linea, sizeof linea, f) != 0) {
        ECIHand h;
        size_t n = strcspn(linea, "\r\n");
        linea[n] = 0;
        h = eciNewEx(idioma);
        if (h == NULL_ECI_HAND) return 1;
        if (n > 0) {
            eciRegisterCallback(h, al_llegar, 0);
            eciSetParam(h, eciWantPhonemeIndices, 1);
            eciSetParam(h, eciSynthMode, 1);
            eciAddText(h, linea);
            memset(trozo, 0, sizeof trozo);
            eciGeneratePhonemes(h, sizeof trozo, trozo);
        }
        eciDelete(h);
        putchar('\n');
    }
    fclose(f);
    fflush(stdout);
    evv_port_finish();
    return 0;
}
