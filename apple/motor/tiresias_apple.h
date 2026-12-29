// El motor de Tiresias para la app y la extensión de voz de macOS.
// Las cadenas devueltas se liberan con tap_liberar. Véase src/lib.rs.
#ifndef TIRESIAS_APPLE_H
#define TIRESIAS_APPLE_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

void tap_liberar(char *cadena);
char *tap_voces(bool ingles);
char *tap_opciones(const char *carpeta, bool ingles);
bool tap_poner(const char *carpeta, int32_t pestana, int32_t opcion, int32_t valor);
char *tap_frase(const char *idioma);

// Recibe sonido (22050 Hz, mono) o, con n igual a 0, una marca. false: callar.
typedef bool (*tap_recibe)(void *dato, const int16_t *muestras, size_t n, const char *marca);
bool tap_hablar(const char *texto, const char *voz, const char *idioma, const char *carpeta, tap_recibe recibe, void *dato);

#endif
