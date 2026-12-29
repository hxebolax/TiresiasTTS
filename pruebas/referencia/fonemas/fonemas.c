/* Dice con qué fonemas lee la voz de referencia cada línea de un fichero.
 *
 * Uso: fonemas 0x20000 lineas.txt
 *
 * Una línea de salida por línea de entrada, en la notación de la propia
 * referencia: los signos «.» y las cifras marcan sílaba y acento. El fichero
 * va en la página de códigos 1252. Solo sirve para comparar en qué palabras
 * la lee distinto Tiresias; véase `comparar_fonemas.py`.
 *
 * Se compila contra la biblioteca de la referencia:
 *   gcc -O2 -DECI_STATIC -I openevv/include -I (carpetas de openevv/src) fonemas.c
 *       openevv/lib/eci_api.c openevv/build/libevv-win-*.a -static -o fonemas.exe
 * (lo hace `compilar_fonemas.sh`).
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <eci.h>

/* Arranque de la biblioteca cuando va enlazada dentro del programa. */
void evvRunStaticInitialisers(void);
void evv_port_start(void);
void evv_port_finish(void);

static char trozo[8192];
static char dicho[65536];

static int ECICALL al_llegar(ECIHand h, ECIMessage que, int cuantos, void *dato)
{
    size_t van = strlen(dicho);
    (void)h; (void)dato;
    if (que == eciPhonemeBuffer && van + (size_t)cuantos + 1 < sizeof dicho) {
        memcpy(dicho + van, trozo, (size_t)cuantos);
        dicho[van + (size_t)cuantos] = 0;
    }
    return eciDataProcessed;
}

int main(int argc, char **argv)
{
    static char linea[8192];
    FILE *f;
    int idioma, k;

    if (argc != 3 || (f = fopen(argv[2], "rb")) == 0) {
        fprintf(stderr, "uso: fonemas 0x20000 lineas.txt\n");
        return 2;
    }
    evv_port_start();
    evvRunStaticInitialisers();
    idioma = (int)strtol(argv[1], 0, 0);
    while (fgets(linea, sizeof linea, f) != 0) {
        ECIHand h;
        size_t n = strcspn(linea, "\r\n");
        linea[n] = 0;
        dicho[0] = 0;
        h = eciNewEx(idioma);
        if (h == NULL_ECI_HAND) {
            fprintf(stderr, "sin idioma %s\n", argv[1]);
            return 1;
        }
        if (n > 0) {
            eciRegisterCallback(h, al_llegar, 0);
            eciSetParam(h, eciWantPhonemeIndices, 1);
            eciSetParam(h, eciSynthMode, 1);
            eciAddText(h, linea);
            memset(trozo, 0, sizeof trozo);
            eciGeneratePhonemes(h, sizeof trozo, trozo);
        }
        eciDelete(h);
        /* La referencia separa con retrocesos y espacios, como en un terminal. */
        for (k = 0; dicho[k]; k++)
            if (dicho[k] != '\b' && dicho[k] != '\n' && dicho[k] != '\r') putchar(dicho[k]);
        putchar('\n');
    }
    fclose(f);
    fflush(stdout);
    evv_port_finish();
    return 0;
}
