// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.datos

import java.util.Locale

/** Una entrada del diccionario de pronunciación: la palabra escrita y cómo debe decirse. */
data class Entrada(val palabra: String, val seDice: String)

/**
 * Diccionario de pronunciación del usuario. Formato de texto (el que espera
 * el motor): una entrada por línea, «palabra=texto». Las líneas vacías y las
 * que empiezan por «#» se ignoran. Lógica pura, sin Android.
 */
object Diccionario {
	// Los mismos límites que aplica el motor (nucleo/src/motor.rs, cargar_diccionario)
	const val MAX_PALABRA = 64
	const val MAX_TEXTO = 256

	/** Tamaño máximo de un fichero que se importa, en caracteres. */
	const val MAX_FICHERO = 2_000_000

	enum class Fallo { PALABRA_VACIA, PALABRA_LARGA, PALABRA_NO_VALIDA, TEXTO_VACIO, TEXTO_LARGO }

	/** La palabra como la guarda el motor: sin espacios sobrantes y en minúsculas. */
	fun normalizarPalabra(palabra: String): String = palabra.trim().lowercase(Locale.ROOT)

	/** El texto que se dice, en una sola línea y sin caracteres de orden. */
	fun normalizarTexto(texto: String): String =
		Ordenes.limpiar(texto).replace('\r', ' ').replace('\n', ' ').trim()

	private fun longitud(texto: String): Int = texto.codePointCount(0, texto.length)

	/** Comprueba una entrada ya normalizada. Devuelve null si es válida. */
	fun validar(palabra: String, seDice: String): Fallo? = when {
		palabra.isEmpty() -> Fallo.PALABRA_VACIA
		longitud(palabra) > MAX_PALABRA -> Fallo.PALABRA_LARGA
		'=' in palabra || '\n' in palabra || '\r' in palabra || palabra.startsWith("#") || Ordenes.ESC in palabra -> Fallo.PALABRA_NO_VALIDA
		seDice.isEmpty() -> Fallo.TEXTO_VACIO
		longitud(seDice) > MAX_TEXTO -> Fallo.TEXTO_LARGO
		else -> null
	}

	private fun ordenar(entradas: Collection<Entrada>): List<Entrada> = entradas.sortedBy { it.palabra }

	/**
	 * Lee el texto de un fichero de diccionario. Tolerante: se salta lo que
	 * no es una entrada válida. Si una palabra se repite, vale la última.
	 * El resultado va ordenado por palabra.
	 */
	fun analizar(contenido: String?): List<Entrada> {
		val entradas = LinkedHashMap<String, Entrada>()
		for (cruda in contenido.orEmpty().removePrefix("\uFEFF").lines()) {
			val linea = cruda.trim()
			if (linea.isEmpty() || linea.startsWith("#")) continue
			val corte = linea.indexOf('=')
			if (corte <= 0) continue
			val palabra = normalizarPalabra(linea.substring(0, corte))
			val seDice = normalizarTexto(linea.substring(corte + 1))
			if (validar(palabra, seDice) == null) entradas[palabra] = Entrada(palabra, seDice)
		}
		return ordenar(entradas.values)
	}

	/** El diccionario como texto, una línea «palabra=texto» por entrada. */
	fun formatear(entradas: List<Entrada>): String =
		entradas.joinToString(separator = "") { "${it.palabra}=${it.seDice}\n" }

	fun buscar(entradas: List<Entrada>, palabra: String): Entrada? {
		val p = normalizarPalabra(palabra)
		return entradas.firstOrNull { it.palabra == p }
	}

	/**
	 * Añade [nueva] o sustituye la que tenga la misma palabra. Si se está
	 * editando una entrada y ha cambiado de palabra, [original] es la palabra
	 * anterior, que se quita.
	 */
	fun poner(entradas: List<Entrada>, nueva: Entrada, original: String? = null): List<Entrada> {
		val anterior = original?.let { normalizarPalabra(it) }
		return ordenar(entradas.filter { it.palabra != nueva.palabra && it.palabra != anterior } + nueva)
	}

	fun quitar(entradas: List<Entrada>, palabra: String): List<Entrada> {
		val p = normalizarPalabra(palabra)
		return entradas.filter { it.palabra != p }
	}

	/** Une dos diccionarios; en las palabras repetidas ganan las de [nuevas]. */
	fun fusionar(actuales: List<Entrada>, nuevas: List<Entrada>): List<Entrada> {
		val todas = LinkedHashMap<String, Entrada>()
		for (e in actuales) todas[e.palabra] = e
		for (e in nuevas) todas[e.palabra] = e
		return ordenar(todas.values)
	}
}
