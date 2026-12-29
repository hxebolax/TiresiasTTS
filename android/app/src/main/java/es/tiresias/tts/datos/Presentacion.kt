// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.datos

/**
 * Cómo se presentan los parámetros en las pantallas de ajustes. Los
 * parámetros (clave, rango y valor inicial) los enumera la biblioteca nativa;
 * aquí solo se decide en qué grupo se muestra cada uno y con qué control.
 * Un parámetro que el motor añada en el futuro aparece solo, en el grupo
 * «otros», con un control acorde a su rango. Lógica pura, sin Android.
 *
 * Los textos salen de los recursos por nombre: «ajuste_<clave>» (nombre),
 * «resumen_<clave>» (explicación), «opciones_<clave>» (nombre de cada valor
 * de una lista) y «categoria_<grupo>» (título del grupo). Si falta el nombre,
 * se muestra la clave del motor.
 */
object Presentacion {

	enum class Control { INTERRUPTOR, LISTA, DESLIZADOR }

	/** En qué se mide el valor de un deslizador (TalkBack lo dice con su unidad). */
	enum class Unidad { NINGUNA, POR_CIENTO, MILISEGUNDOS, CIFRAS }

	const val OTROS = "otros"

	/** Los grupos de la pantalla de lectura de símbolos, números y deletreo. */
	val LECTURA = listOf("simbolos", "numeros_palabras", "deletreo")

	/** Orden de los grupos y de los parámetros conocidos dentro de cada uno. */
	private val GRUPOS: Map<String, List<String>> = linkedMapOf(
		"ritmo" to listOf("velocidad", "potenciador"),
		"tono" to listOf("tono", "entonacion", "preguntas", "enfasis"),
		"timbre" to listOf("volumen", "cabeza", "aspereza", "soplo"),
		"pausas" to listOf("modo_pausas", "pausa_frase_ms", "pausa_coma_ms"),
		"simbolos" to listOf("puntuacion", "lectura_emojis", "repeticiones"),
		"numeros_palabras" to listOf("abreviaturas", "numeros", "cifras_largo", "extranjerismos"),
		"deletreo" to listOf("velocidad_deletreo", "deletreo_fonetico"),
		"sonido" to listOf("caracter_sonido", "brillo", "graves", "claridad", "tension", "frecuencia_muestreo"),
	)

	/**
	 * Reparte TODOS los [parametros] en grupos, en orden de presentación. Con
	 * [soloGrupos] se devuelven solo esos grupos. Los grupos vacíos no salen.
	 */
	fun agrupar(parametros: List<Parametro>, soloGrupos: List<String>? = null): List<Pair<String, List<Parametro>>> {
		val porClave = parametros.associateBy { it.clave }
		val colocados = HashSet<String>()
		val resultado = ArrayList<Pair<String, List<Parametro>>>()
		for ((grupo, claves) in GRUPOS) {
			val suyos = claves.mapNotNull { porClave[it] }
			colocados += suyos.map { it.clave }
			if (suyos.isNotEmpty()) resultado += grupo to suyos
		}
		val resto = parametros.filter { it.clave !in colocados }
		if (resto.isNotEmpty()) resultado += OTROS to resto
		return if (soloGrupos == null) resultado else resultado.filter { it.first in soloGrupos }
	}

	/** El control adecuado para el rango de un parámetro. */
	fun control(p: Parametro): Control = when {
		p.clave == Claves.FRECUENCIA -> Control.LISTA
		p.min == 0 && p.max == 1 -> Control.INTERRUPTOR
		p.max - p.min <= 10 -> Control.LISTA
		else -> Control.DESLIZADOR
	}

	/** La unidad del valor: la escala de 0 a 100 y la velocidad del deletreo van en tanto por ciento. */
	fun unidad(p: Parametro): Unidad = when {
		p.clave == Claves.PAUSA_FRASE_MS || p.clave == Claves.PAUSA_COMA_MS -> Unidad.MILISEGUNDOS
		p.clave == Claves.CIFRAS_LARGO -> Unidad.CIFRAS
		p.clave == Claves.VELOCIDAD_DELETREO || (p.min == 0 && p.max == 100) -> Unidad.POR_CIENTO
		else -> Unidad.NINGUNA
	}

	/** Paso del deslizador: 5 por ciento, 50 milisegundos, 1 cifra y, en otras escalas, la vigésima parte del recorrido. */
	fun paso(p: Parametro): Int = when (unidad(p)) {
		Unidad.POR_CIENTO -> 5
		Unidad.MILISEGUNDOS -> 50
		Unidad.CIFRAS -> 1
		Unidad.NINGUNA -> ((p.max - p.min) / 20).coerceAtLeast(1)
	}

	/** La clave del motor en forma legible, por si un parámetro nuevo aún no tiene nombre traducido. */
	fun nombreDeRespaldo(clave: String): String =
		clave.replace('_', ' ').replaceFirstChar { it.uppercaseChar() }
}
