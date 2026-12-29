// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.datos

import kotlin.math.roundToInt

/**
 * Traduce los ajustes guardados con la versión 1.1.0 o una anterior, igual
 * que el complemento de NVDA (poner_al_dia en
 * nvda/addon/synthDrivers/tiresias.py).
 *
 * No hace falta saber de qué versión es lo guardado: los ajustes de ahora
 * tienen claves que antes no existían, así que basta con ver si están las
 * antiguas. Traducir dos veces no cambia nada. Lógica pura, sin Android.
 */
object Migracion {

	private val CARACTER = listOf(Claves.AGUDOS_CLASICOS, Claves.TRANSICIONES, Claves.AGUDOS_EXTENDIDOS)
	private val EMOJIS = listOf(Claves.EMOJIS, Claves.TONOS_PIEL)
	private val PAUSAS = listOf(Claves.PAUSAS, Claves.PAUSA_FRASE, Claves.PAUSA_COMA)

	/** ¿Hay en [claves] algún ajuste que la app ya no guarda? */
	fun haceFalta(claves: Collection<String>): Boolean = claves.any { it in Esquema.SIN_AJUSTE }

	/** Los mismos ajustes con las claves de ahora. Si ya traen un ajuste de ahora, ese manda. */
	fun ponerAlDia(antiguos: Map<String, Int>): Map<String, Int> {
		if (!haceFalta(antiguos.keys)) return antiguos
		val nuevos = LinkedHashMap<String, Int>()
		fun valor(clave: String, defecto: Int) = antiguos[clave] ?: defecto
		fun hay(claves: List<String>) = claves.any { it in antiguos }

		if (hay(CARACTER)) {
			nuevos[Claves.CARACTER] = when {
				valor(Claves.AGUDOS_CLASICOS, 0) != 0 -> Escala.CARACTER_RASPOSO
				valor(Claves.TRANSICIONES, 0) != 0 -> Escala.CARACTER_SUAVE
				valor(Claves.AGUDOS_EXTENDIDOS, 0) >= 50 -> Escala.CARACTER_NITIDO
				else -> Escala.CARACTER_CLASICO
			}
		}
		if (hay(EMOJIS)) {
			nuevos[Claves.LECTURA_EMOJIS] = when {
				valor(Claves.EMOJIS, 1) == 0 -> Escala.EMOJIS_NO_LEER
				valor(Claves.TONOS_PIEL, 1) == 0 -> Escala.EMOJIS_SIN_TONO
				else -> Escala.EMOJIS_COMPLETOS
			}
		}
		val cifras = valor(Claves.CIFRAS_DESDE, 0)
		// Con los números ya cifra a cifra o por pares, el límite no hacía nada que conservar
		val numerosLargos = cifras >= 2 && valor(Claves.NUMEROS, 0) == 0
		if (numerosLargos) nuevos[Claves.CIFRAS_LARGO] = cifras
		var pausasPropias = false
		if (hay(PAUSAS)) {
			// La escala general multiplicaba a las otras dos; en todas, 50 era lo natural
			val escala = valor(Claves.PAUSAS, 50) / 50.0
			val frase = valor(Claves.PAUSA_FRASE, 50) * escala / 50.0
			val coma = valor(Claves.PAUSA_COMA, 50) * escala / 50.0
			nuevos[Claves.PAUSA_FRASE_MS] = (Escala.PAUSA_FRASE_MS * frase).roundToInt()
			nuevos[Claves.PAUSA_COMA_MS] = (Escala.PAUSA_COMA_MS * coma).roundToInt()
			pausasPropias = frase != 1.0 || coma != 1.0
		}
		val resultado = nuevos + antiguos.filterKeys { it !in Esquema.SIN_AJUSTE }
		val cambios = LinkedHashMap<String, Int>()
		if (numerosLargos) cambios[Claves.NUMEROS] = Escala.NUMEROS_LARGOS
		if (pausasPropias && antiguos[Claves.MODO_PAUSAS] == Escala.PAUSAS_NO_ACORTAR) cambios[Claves.MODO_PAUSAS] = Escala.PAUSAS_PERSONALIZADAS
		return resultado + cambios
	}
}
