/*
 * Tiresias - sintetizador de voz por formantes.
 * Interfaz en C de la biblioteca (tiresias.dll, libtiresias.so, libtiresias.a).
 *
 * Normas generales:
 *  - Todas las cadenas son UTF-8 terminadas en cero.
 *  - Las cadenas que devuelve la biblioteca le pertenecen y siguen siendo
 *    válidas hasta que el proceso termina: no hay que liberarlas.
 *  - trs_detener y las funciones de configuración pueden llamarse desde
 *    cualquier hilo, también mientras otro hilo está dentro de
 *    trs_sintetizar. Los cambios de configuración se aplican a la siguiente
 *    llamada a trs_sintetizar.
 *  - Solo puede haber una llamada a trs_sintetizar en curso por motor.
 */
#ifndef TIRESIAS_H
#define TIRESIAS_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct TrsMotor TrsMotor;

/* Tipos de aviso que recibe la función de retorno. */
#define TRS_AUDIO 0 /* muestras: PCM de 16 bits con signo, mono */
#define TRS_MARCA 1 /* se ha alcanzado la marca de índice «marca» */
#define TRS_FIN 2   /* la síntesis ha terminado sin cancelarse */

/* Identificadores de los parámetros numéricos. */
#define TRS_VELOCIDAD 1            /* 0-250; 50 = ritmo normal */
#define TRS_TONO 2                 /* 0-100 */
#define TRS_ENTONACION 3           /* 0-100; 0 = voz monótona */
#define TRS_VOLUMEN 4              /* 0-100 */
#define TRS_CABEZA 5               /* 0-100; tamaño de cabeza, 50 = el de la voz */
#define TRS_ASPEREZA 6             /* 0-100 */
#define TRS_SOPLO 7                /* 0-100; 100 = susurro */
#define TRS_BRILLO 8               /* 0-100 */
#define TRS_PAUSAS 9               /* 0-100; escala de todas las pausas */
#define TRS_CLARIDAD 10            /* 0-100; refuerzo de las consonantes */
#define TRS_TEMBLOR 11             /* 0-100; microvariación natural del tono */
#define TRS_ACELERAR 12            /* 0-1; multiplica la velocidad */
#define TRS_PUNTUACION 13          /* 0 ninguna, 1 alguna, 2 la mayoría, 3 toda */
#define TRS_EMOJIS 14              /* 0-1; decir los emojis */
#define TRS_NUMEROS 15             /* 0 cantidades, 1 cifra a cifra, 2 por pares */
#define TRS_MAYUSCULAS_TONO 16     /* 0-100; subida de tono al deletrear mayúsculas */
#define TRS_FRECUENCIA_MUESTREO 17 /* Hz: 8000 a 48000 */
#define TRS_ABREVIATURAS 18        /* 0 tal como está escrito, 1 (inicial) como la voz clásica, 2 todo desarrollado */
#define TRS_DELETREO_FONETICO 19   /* 0-1; «alfa, bravo» al deletrear */
#define TRS_TONOS_PIEL 20          /* 0-1; decir el tono de piel de los emojis */
#define TRS_PAUSA_FRASE 21         /* 0-300; pausa de fin de frase: 50 = 397 ms a ritmo normal */
#define TRS_PAUSA_COMA 22          /* 0-300; pausa tras coma: 50 = 147 ms a ritmo normal */
#define TRS_REPETICIONES 23        /* 0-1; «guion 5 veces» en vez de repetir */
#define TRS_ENFASIS 24             /* 0-100; realce de las sílabas tónicas */
#define TRS_DECIR_MAYUSCULA 26     /* 0-1; decir «mayúscula» al deletrear */
#define TRS_SIGLAS 27              /* 0-1; deletrear las siglas */
#define TRS_TENSION 28             /* 0-100; tensión de la voz */
#define TRS_AGUDOS_CLASICOS 29     /* 0-1; sobremuestreo «de época», con más brillo */
#define TRS_EXTRANJERISMOS 30      /* 0-1; leer «YouTube» o «software» como se dicen en cada idioma */
#define TRS_AGUDOS_EXTENDIDOS 31   /* 0-100; agudos que la voz clásica no tiene */
#define TRS_GRAVES 32              /* 0-100; 50 = neutro */
#define TRS_PREGUNTAS 33           /* 0 la entonación propia del idioma, 1 el final de toda pregunta sube, 2 (inicial) suben todas en inglés de Estados Unidos y en alemán y en lo demás como 0 */
#define TRS_CIFRAS_DESDE 34        /* 0-20; decir cifra a cifra los números con tantas cifras o más, 0 = nunca */
#define TRS_TRANSICIONES 35        /* 0 por pasos, como las voces clásicas; 1 suaves, sin saltos */
#define TRS_VELOCIDAD_DELETREO 36   /* 25-200; velocidad de las letras sueltas y del deletreo, en % de la de lectura */

/*
 * Función de retorno. Devuelva 0 para continuar o cualquier otro valor para
 * interrumpir la síntesis. El puntero de muestras solo es válido durante la
 * llamada.
 */
typedef int (*TrsRetorno)(void *usuario, int tipo, const int16_t *muestras, int cantidad, int marca);

TrsMotor *trs_crear(void);
void trs_destruir(TrsMotor *motor);
const char *trs_version(void);

/* Parámetros. */
int trs_fijar_parametro(TrsMotor *motor, int id, int valor); /* 1 si existe */
int trs_leer_parametro(TrsMotor *motor, int id);             /* -1 si no existe */
int trs_num_parametros(void);
int trs_info_parametro(int indice, int *id, int *minimo, int *maximo, int *defecto, const char **clave);

/* Voces (personajes). */
int trs_num_voces(void);
const char *trs_voz_id(int indice);
const char *trs_voz_nombre(int indice);
const char *trs_voz_descripcion(int indice, int ingles);
/* Rasgo de una voz en la escala 0-100 de los ajustes: 0 género (0 hombre,
 * 1 mujer, 2 niño), 1 cabeza, 2 tono, 3 inflexión, 4 rugosidad, 5 soplo.
 * Los ajustes «tono», «entonacion» y «cabeza» valen 50 para dejar el rasgo
 * propio de la voz y se suman a él: tono efectivo = tono de la voz +
 * (ajuste - 50). «aspereza» y «soplo» se suman desde 0. */
int trs_voz_rasgo(int indice, int rasgo);
int trs_fijar_voz(TrsMotor *motor, const char *id);
const char *trs_voz_actual(TrsMotor *motor);

/* Idiomas. */
int trs_num_idiomas(void);
const char *trs_idioma_codigo(int indice);
const char *trs_idioma_nombre(int indice, int ingles);
int trs_fijar_idioma(TrsMotor *motor, const char *codigo);
const char *trs_idioma_actual(TrsMotor *motor);
int trs_idioma_disponible(const char *codigo);
const char *trs_muestra(TrsMotor *motor);

/* Síntesis. */
int trs_frecuencia(TrsMotor *motor);
int trs_modo_caracter(TrsMotor *motor, int activo);
int trs_diccionario(TrsMotor *motor, const char *contenido);
void trs_detener(TrsMotor *motor);
/* Devuelve 0 si terminó, 1 si se canceló y un número negativo si hubo error. */
int trs_sintetizar(TrsMotor *motor, const char *utf8, TrsRetorno retorno, void *usuario);

/*
 * Órdenes dentro del texto. Se escriben como ESC { clave = valor }, donde ESC
 * es el carácter 0x1B. Quien llama debe quitar del texto del usuario los
 * caracteres ESC que pudiera traer.
 *
 *   ESC{i=N}   marca de índice N (se avisa con TRS_MARCA al llegar a ella)
 *   ESC{t=N}   tono relativo en tanto por ciento (100 = el configurado)
 *   ESC{v=N}   velocidad relativa en tanto por ciento (100 = la configurada)
 *   ESC{g=N}   volumen relativo en tanto por ciento
 *   ESC{l=xx}  cambio de idioma («en», «es-MX»; vacío = idioma configurado)
 *   ESC{p=N}   pausa de N milisegundos
 *   ESC{c=1}   activa el deletreo; ESC{c=0} lo desactiva
 */

#ifdef __cplusplus
}
#endif

#endif /* TIRESIAS_H */
