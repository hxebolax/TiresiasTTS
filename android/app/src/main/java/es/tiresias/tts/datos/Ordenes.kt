// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.datos

/**
 * Órdenes que el motor entiende dentro del texto: ESC{clave=valor}
 * (ver nucleo/include/tiresias.h). Aquí se construyen las de velocidad y tono
 * de cada petición del sistema y se limpia el texto que llega de fuera.
 */
object Ordenes {
	const val ESC = '\u001b'

	/** Valor «normal» de velocidad y tono en Android (TextToSpeech: 100 = 1.0). */
	const val NORMAL = 100

	private const val MINIMO = 10
	private const val MAXIMO = 2000

	/** Quita del texto recibido los caracteres ESC: nadie de fuera puede dar órdenes al motor. */
	fun limpiar(texto: CharSequence?): String {
		if (texto == null) return ""
		val t = texto.toString()
		return if (t.indexOf(ESC) < 0) t else t.replace(ESC.toString(), "")
	}

	/** Tanto por ciento válido para el motor. Los valores sin sentido (cero o negativos) cuentan como «normal». */
	fun porcentaje(valor: Int): Int = if (valor <= 0) NORMAL else valor.coerceIn(MINIMO, MAXIMO)

	/**
	 * Órdenes de velocidad y tono para anteponer al texto.
	 *
	 * [velocidad] y [tono] son los de la petición (100 = normal; TalkBack pide
	 * valores muy por encima). Solo se aplican si el usuario quiere respetar
	 * los del sistema; si no, la voz usa solo sus propios ajustes. Un valor
	 * normal no genera orden.
	 */
	fun prefijo(velocidad: Int, tono: Int, respetarVelocidad: Boolean, respetarTono: Boolean): String {
		val orden = StringBuilder()
		if (respetarVelocidad) {
			val v = porcentaje(velocidad)
			if (v != NORMAL) orden.append(ESC).append("{v=").append(v).append('}')
		}
		if (respetarTono) {
			val t = porcentaje(tono)
			if (t != NORMAL) orden.append(ESC).append("{t=").append(t).append('}')
		}
		return orden.toString()
	}

	// --- Un solo carácter ------------------------------------------------------------

	/**
	 * Si el texto es un único carácter (lo que TalkBack envía al leer letra a
	 * letra o al escribir), devuelve su punto de código; si no, null.
	 *
	 * El motor nombra el carácter («punto», «be», «espacio») también cuando
	 * llega con órdenes de velocidad o de tono. Aquí solo se detecta para no
	 * ponerle marcas de palabra, que no le hacen falta.
	 */
	fun caracterSuelto(texto: String): Int? {
		val total = texto.codePointCount(0, texto.length)
		if (total == 0) return null
		if (total == 1) return texto.codePointAt(0)
		if (total > 3) return null
		var unico = -1
		var i = 0
		while (i < texto.length) {
			val cp = texto.codePointAt(i)
			i += Character.charCount(cp)
			if (Character.isWhitespace(cp)) continue
			if (unico >= 0) return null
			unico = cp
		}
		return if (unico >= 0 && !Character.isLetterOrDigit(unico)) unico else null
	}

	// --- Marcas de palabra -----------------------------------------------------------

	/**
	 * Texto con marcas de índice y, para cada marca N, el tramo
	 * [inicios][N] a [finales][N] (exclusivo) del texto ORIGINAL que empieza a
	 * sonar cuando el motor avisa de esa marca.
	 */
	class Marcado(val texto: String, val inicios: IntArray, val finales: IntArray)

	private const val CIERRES = ",;:!?)»\"”"
	private const val APERTURAS = "¿¡(«\"“"

	/** ¿Se puede poner una marca entre [anterior] y [siguiente] sin estorbar al motor? */
	private fun marcable(anterior: String?, siguiente: String): Boolean {
		val primero = siguiente[0]
		val empiezaBien = primero.isLetter() || (primero in APERTURAS && siguiente.length > 1 && siguiente[1].isLetter())
		if (!empiezaBien) return false
		if (anterior == null) return true
		// El motor mira hacia delante tras un número («5 km», «3 de mayo») y tras una
		// abreviatura con punto («p. ej.»): ahí no se marca
		if (anterior.any { it.isDigit() }) return false
		val ultimo = anterior.last()
		return when {
			ultimo.isLetter() -> true
			ultimo in CIERRES -> true
			ultimo == '.' -> anterior.count { it.isLetter() } >= 4
			else -> false
		}
	}

	/**
	 * Inserta una marca ESC{i=N} delante de las palabras donde es seguro
	 * hacerlo, para poder avisar a las aplicaciones de qué palabra suena
	 * (UtteranceProgressListener.onRangeStart). Quita los ESC que traiga el
	 * texto. Los índices de los tramos se refieren al texto recibido.
	 */
	fun marcar(original: CharSequence): Marcado {
		val salida = StringBuilder(original.length + original.length / 2)
		val inicios = ArrayList<Int>()
		val finales = ArrayList<Int>()
		var anterior: String? = null
		var i = 0
		val n = original.length
		while (i < n) {
			val c = original[i]
			if (c == ESC) {
				i++
				continue
			}
			if (c.isWhitespace()) {
				salida.append(c)
				i++
				continue
			}
			var fin = i
			val palabra = StringBuilder()
			while (fin < n && !original[fin].isWhitespace()) {
				if (original[fin] != ESC) palabra.append(original[fin])
				fin++
			}
			if (palabra.isNotEmpty()) {
				val actual = palabra.toString()
				if (marcable(anterior, actual)) {
					salida.append(ESC).append("{i=").append(inicios.size).append('}')
					inicios += i
					finales += fin
				} else if (finales.isNotEmpty()) {
					// Sin marca propia: el tramo anterior se alarga hasta aquí
					finales[finales.size - 1] = fin
				}
				salida.append(actual)
				anterior = actual
			}
			i = fin
		}
		return Marcado(salida.toString(), inicios.toIntArray(), finales.toIntArray())
	}
}
