// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.datos

import kotlin.math.exp
import kotlin.math.roundToInt

/** Rasgos propios de una voz del motor, de 0 a 100 (trs_voz_rasgo). */
data class Rasgos(val cabeza: Int, val tono: Int, val inflexion: Int, val rugosidad: Int, val soplo: Int) {
	companion object {
		/** Los de una voz masculina normal, por si el motor no dice los de una voz. */
		val NORMALES = Rasgos(cabeza = 50, tono = 65, inflexion = 30, rugosidad = 0, soplo = 0)
	}
}

/**
 * Escala de los ajustes de la app, idéntica a la del complemento IBMTTS
 * (Eloquence) de NVDA y a la del controlador de Tiresias para NVDA
 * (nvda/addon/synthDrivers/tiresias.py): los mismos números suenan igual.
 *
 *  - Velocidad de 0 a 100: recorre de 40 a 156 en la escala del motor (la
 *    clásica de ECI, 50 = ritmo normal). El potenciador la multiplica por 1,6,
 *    con tope en 250.
 *  - Tono, entonación (inflexión), tamaño de cabeza, rugosidad y soplo son
 *    valores ABSOLUTOS de 0 a 100: 65 de tono es una voz masculina normal. El
 *    motor los quiere como diferencia con el rasgo de la voz: tono, entonación
 *    y cabeza, sobre 50; rugosidad y soplo, desde 0.
 *  - Pausas: «no acortar», «acortar solo al final del texto», «acortar todas»
 *    y «personalizadas», con dos duraciones en milisegundos.
 *  - Carácter del sonido, emojis y números: una sola lista de la app fija
 *    varios parámetros del motor.
 *
 * Aquí se traduce lo que guarda la app a lo que entiende el motor. Lógica
 * pura, sin Android.
 */
object Escala {
	const val VELOCIDAD_MINIMA = 40
	const val VELOCIDAD_MAXIMA = 156
	const val MULTIPLICADOR_POTENCIADOR = 1.6
	const val VELOCIDAD_TOPE = 250

	/** Exponente de Ajustes::tempo (nucleo/src/voces.rs): ritmo = e^((v − 50) · 0,0202). */
	private const val EXPONENTE_TEMPO = 0.0202

	/** Por encima de esta velocidad el motor acelera algo menos de lo que dice la exponencial. */
	private const val VELOCIDAD_CORREGIDA = 110.0
	private const val CORRECCION_TEMPO = 0.0013

	/** El motor limita el ritmo final a este intervalo. */
	private const val RITMO_MINIMO = 0.2
	private const val RITMO_MAXIMO = 12.0

	const val PAUSAS_NO_ACORTAR = 0
	const val PAUSAS_ACORTAR_FINAL = 1
	const val PAUSAS_ACORTAR_TODAS = 2
	const val PAUSAS_PERSONALIZADAS = 3

	/** Valores de pausa_frase y pausa_coma del motor en «acortar todas» (los mismos que en NVDA). */
	const val PAUSA_CORTA = 4

	/** Pausas naturales, en ms, tal como se le dicen al usuario: el valor 50 de pausa_frase y pausa_coma. */
	const val PAUSA_FRASE_MS = 400
	const val PAUSA_COMA_MS = 150
	const val PAUSA_FRASE_MAXIMA_MS = 2000
	const val PAUSA_COMA_MAXIMA_MS = 800

	/** Silencio que pone el motor tras cada signo, en ms, con sus ajustes en 50 (Analizador::pausa en nucleo/src/texto.rs). */
	private const val SILENCIO_FRASE_MS = 397.0
	private const val SILENCIO_COMA_MS = 147.0
	private const val SILENCIO_PUNTO_Y_COMA_MS = 247.0
	private const val SILENCIO_DOS_PUNTOS_MS = 397.0

	/** Lectura de números: valor propio de la app que separa en cifras solo los números largos. */
	const val NUMEROS_LARGOS = 3
	const val CIFRAS_DE_UN_NUMERO_LARGO = 5

	/** Carácter del sonido. */
	const val CARACTER_CLASICO = 0
	const val CARACTER_RASPOSO = 1
	const val CARACTER_SUAVE = 2
	const val CARACTER_NITIDO = 3

	/** Lectura de los emojis. */
	const val EMOJIS_NO_LEER = 0
	const val EMOJIS_SIN_TONO = 1
	const val EMOJIS_COMPLETOS = 2

	/** Ajustes absolutos y cómo se leen en la voz: clave del ajuste → rasgo. */
	val ABSOLUTOS: Map<String, (Rasgos) -> Int> = linkedMapOf(
		Claves.TONO to { r -> r.tono },
		Claves.ENTONACION to { r -> r.inflexion },
		Claves.CABEZA to { r -> r.cabeza },
		Claves.ASPEREZA to { r -> r.rugosidad },
		Claves.SOPLO to { r -> r.soplo },
	)

	/** Los que el motor suma desde 0 (no pueden bajar del rasgo de la voz); los demás, sobre 50. */
	private val DESDE_CERO = setOf(Claves.ASPEREZA, Claves.SOPLO)

	/** Velocidad del motor (escala de ECI) para la velocidad de la app, sin redondear. */
	fun velocidadDelMotor(porCiento: Int, potenciador: Boolean): Double {
		var v = VELOCIDAD_MINIMA + porCiento.coerceIn(0, 100) * (VELOCIDAD_MAXIMA - VELOCIDAD_MINIMA) / 100.0
		if (potenciador) v *= MULTIPLICADOR_POTENCIADOR
		return v.coerceIn(0.0, VELOCIDAD_TOPE.toDouble())
	}

	/** Multiplicador de ritmo del motor para una velocidad suya (1 = normal). */
	fun ritmo(velocidadDelMotor: Double): Double {
		val r = exp((velocidadDelMotor - 50.0) * EXPONENTE_TEMPO)
		val exceso = velocidadDelMotor - VELOCIDAD_CORREGIDA
		return if (exceso > 0) r / (1.0 + CORRECCION_TEMPO * exceso) else r
	}

	/** Valor de pausa_frase o pausa_coma del motor para una pausa de [ms] milisegundos cuya duración natural es [natural]. */
	private fun pausaDelMotor(ms: Int, natural: Int): Int = (50.0 * ms / natural).roundToInt()

	/** pausa_frase del motor según el modo de pausas. */
	private fun pausaFrase(lee: (String) -> Int): Int = when (lee(Claves.MODO_PAUSAS)) {
		PAUSAS_ACORTAR_TODAS -> PAUSA_CORTA
		PAUSAS_PERSONALIZADAS -> pausaDelMotor(lee(Claves.PAUSA_FRASE_MS), PAUSA_FRASE_MS)
		else -> 50
	}

	/** pausa_coma del motor según el modo de pausas. */
	private fun pausaComa(lee: (String) -> Int): Int = when (lee(Claves.MODO_PAUSAS)) {
		PAUSAS_ACORTAR_TODAS -> PAUSA_CORTA
		PAUSAS_PERSONALIZADAS -> pausaDelMotor(lee(Claves.PAUSA_COMA_MS), PAUSA_COMA_MS)
		else -> 50
	}

	/** Lo que hay que enviar al motor para que un ajuste absoluto valga [valor] con una voz de rasgo [rasgo]. */
	fun diferencia(clave: String, valor: Int, rasgo: Int): Int =
		(if (clave in DESDE_CERO) valor - rasgo else 50 + valor - rasgo).coerceIn(0, 100)

	/** Los cinco ajustes absolutos con los valores propios de una voz (lo que se pone al cambiar de voz). */
	fun absolutosDe(rasgos: Rasgos): Map<String, Int> = ABSOLUTOS.mapValues { (_, leer) -> leer(rasgos).coerceIn(0, 100) }

	/**
	 * Valor que debe tener en el motor el parámetro [p] (tal como lo declara el
	 * motor). [lee] da el valor guardado de un ajuste de la app y [rasgos] son
	 * los de la voz elegida por el usuario.
	 */
	fun valorDelMotor(p: Parametro, lee: (String) -> Int, rasgos: Rasgos): Int {
		val valor = when (p.clave) {
			Claves.VELOCIDAD -> velocidadDelMotor(lee(Claves.VELOCIDAD), lee(Claves.POTENCIADOR) != 0).roundToInt()
			in ABSOLUTOS.keys -> diferencia(p.clave, lee(p.clave), ABSOLUTOS.getValue(p.clave)(rasgos))
			Claves.PAUSA_FRASE -> pausaFrase(lee)
			Claves.PAUSA_COMA -> pausaComa(lee)
			Claves.NUMEROS -> lee(Claves.NUMEROS).let { if (it == NUMEROS_LARGOS) 0 else it }
			Claves.CIFRAS_DESDE -> if (lee(Claves.NUMEROS) == NUMEROS_LARGOS) lee(Claves.CIFRAS_LARGO) else 0
			Claves.AGUDOS_CLASICOS -> if (lee(Claves.CARACTER) == CARACTER_RASPOSO) 1 else 0
			Claves.TRANSICIONES -> if (lee(Claves.CARACTER) == CARACTER_SUAVE) 1 else 0
			Claves.AGUDOS_EXTENDIDOS -> if (lee(Claves.CARACTER) == CARACTER_NITIDO) 100 else 0
			Claves.EMOJIS -> if (lee(Claves.LECTURA_EMOJIS) == EMOJIS_NO_LEER) 0 else 1
			Claves.TONOS_PIEL -> if (lee(Claves.LECTURA_EMOJIS) == EMOJIS_COMPLETOS) 1 else 0
			// Lo que la app no ofrece se queda en el valor inicial del motor
			in Esquema.SIN_AJUSTE -> p.defecto
			else -> lee(p.clave)
		}
		return valor.coerceIn(p.min, p.max)
	}

	/**
	 * Silencio, en ms, que hay que añadir tras un texto. El motor nunca pone
	 * silencio después de la última cláusula; en los modos «no acortar» y
	 * «personalizadas» lo añade quien lo llama, con la duración que tendría esa
	 * pausa dentro del texto. [ritmoTotal] es el ritmo efectivo (el de la app por el que pida
	 * el sistema).
	 */
	fun pausaFinalMs(texto: CharSequence, lee: (String) -> Int, ritmoTotal: Double): Double {
		if (lee(Claves.MODO_PAUSAS) !in setOf(PAUSAS_NO_ACORTAR, PAUSAS_PERSONALIZADAS)) return 0.0
		val final = texto.trimEnd()
		// Tres puntos seguidos son puntos suspensivos, igual que «…»
		val ultimo = if (final.endsWith("...")) '…' else final.lastOrNull() ?: return 0.0
		val base = when (ultimo) {
			'.', '!', '?' -> SILENCIO_FRASE_MS * pausaFrase(lee)
			',', '…' -> SILENCIO_COMA_MS * pausaComa(lee)
			';' -> SILENCIO_PUNTO_Y_COMA_MS * pausaComa(lee)
			':' -> SILENCIO_DOS_PUNTOS_MS * pausaComa(lee)
			else -> return 0.0
		}
		return base / 50.0 / ritmoTotal.coerceIn(RITMO_MINIMO, RITMO_MAXIMO)
	}
}
