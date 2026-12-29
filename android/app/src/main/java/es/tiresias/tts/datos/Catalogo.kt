// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.datos

/** Un parámetro numérico del motor, tal como lo describe la biblioteca nativa. */
data class Parametro(val id: Int, val clave: String, val min: Int, val max: Int, val defecto: Int)

/** Un idioma del motor: código «ll-RR» y nombre en español y en inglés. */
data class IdiomaMotor(val codigo: String, val nombreEs: String, val nombreEn: String) {
	fun nombre(enEspanol: Boolean): String = if (enEspanol) nombreEs else nombreEn
}

/** Un personaje (voz) del motor. */
data class Personaje(val id: String, val nombre: String, val descripcionEs: String, val descripcionEn: String) {
	fun descripcion(enEspanol: Boolean): String = if (enEspanol) descripcionEs else descripcionEn
}

/**
 * Lee las listas que entrega la biblioteca nativa como texto (una línea por
 * elemento, campos separados por tabuladores). Lógica pura: las líneas mal
 * formadas se ignoran en vez de fallar.
 */
object Catalogo {

	private fun lineas(texto: String?): List<List<String>> =
		texto.orEmpty().lines().filter { it.isNotBlank() }.map { linea -> linea.split('\t').map { it.trim() } }

	/** «id TAB clave TAB mínimo TAB máximo TAB inicial». */
	fun parametros(texto: String?): List<Parametro> = lineas(texto).mapNotNull { c ->
		if (c.size < 5 || c[1].isEmpty()) return@mapNotNull null
		val id = c[0].toIntOrNull() ?: return@mapNotNull null
		val min = c[2].toIntOrNull() ?: return@mapNotNull null
		val max = c[3].toIntOrNull() ?: return@mapNotNull null
		val defecto = c[4].toIntOrNull() ?: return@mapNotNull null
		if (max < min) null else Parametro(id, c[1], min, max, defecto.coerceIn(min, max))
	}

	/** «código TAB nombre en español TAB nombre en inglés». */
	fun idiomas(texto: String?): List<IdiomaMotor> = lineas(texto).mapNotNull { c ->
		if (c.size < 3 || c[0].isEmpty()) null else IdiomaMotor(c[0], c[1], c[2])
	}

	/** «id TAB nombre TAB descripción en español TAB descripción en inglés». */
	fun personajes(texto: String?): List<Personaje> = lineas(texto).mapNotNull { c ->
		if (c.size < 4 || c[0].isEmpty()) null else Personaje(c[0], c[1], c[2], c[3])
	}
}

/** Nombres estables de las voces del sistema: «es-ES-mateo» = idioma «es-ES» + personaje «mateo». */
object NombreVoz {
	fun componer(idioma: String, personaje: String): String = "$idioma-$personaje"

	/** Devuelve (idioma, personaje) o null si el nombre no tiene esa forma. */
	fun separar(nombre: String?): Pair<String, String>? {
		val n = nombre?.trim().orEmpty()
		val corte = n.lastIndexOf('-')
		if (corte <= 0 || corte == n.length - 1) return null
		return n.substring(0, corte) to n.substring(corte + 1)
	}
}
