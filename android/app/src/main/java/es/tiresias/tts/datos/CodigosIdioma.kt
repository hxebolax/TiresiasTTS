// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.datos

import android.util.Log
import java.util.Locale
import java.util.MissingResourceException

/**
 * Conversión entre los códigos de idioma que usa Android en el servicio de
 * texto a voz (ISO 639-2 e ISO 3166 alfa-3: «spa», «ESP», «MEX») y los del
 * motor («es-ES», «es-MX»). Acepta también los de dos letras («es», «ES») y
 * etiquetas completas («es-MX», «es_MX») en el campo del idioma.
 */
object CodigosIdioma {
	private const val ETIQUETA = "TiresiasIdiomas"

	// Los mismos valores que TextToSpeech.LANG_*
	const val NO_ADMITIDO = -2
	const val DISPONIBLE = 0
	const val CON_PAIS = 1
	const val CON_VARIANTE = 2

	/** Idioma del motor que atenderá una petición y hasta dónde coincide con lo pedido. */
	data class Resuelto(val codigo: String, val nivel: Int)

	/**
	 * Códigos ISO 639-2 de tres letras más habituales, incluidos los
	 * bibliográficos («fre», «ger», «baq»), que la tabla del sistema no trae.
	 * No es la lista de idiomas del motor (esa la da la biblioteca nativa):
	 * solo traduce códigos, y los que falten se buscan en la tabla del sistema.
	 */
	private val idiomasConocidos = mapOf(
		"spa" to "es", "eng" to "en", "por" to "pt", "fra" to "fr", "fre" to "fr", "ita" to "it",
		"deu" to "de", "ger" to "de", "cat" to "ca", "glg" to "gl", "eus" to "eu", "baq" to "eu",
		"oci" to "oc", "ast" to "ast", "arg" to "an", "nld" to "nl", "dut" to "nl", "ron" to "ro",
		"rum" to "ro", "ell" to "el", "gre" to "el", "lat" to "la", "epo" to "eo", "cym" to "cy",
		"wel" to "cy", "gle" to "ga", "pol" to "pl", "ces" to "cs", "cze" to "cs", "swe" to "sv",
		"dan" to "da", "nor" to "no", "nob" to "nb", "fin" to "fi", "hun" to "hu", "tur" to "tr",
		"rus" to "ru", "ukr" to "uk",
	)

	/** Países más habituales, por si la tabla del sistema no estuviera completa. */
	private val paisesConocidos = mapOf(
		"ESP" to "ES", "MEX" to "MX", "USA" to "US", "GBR" to "GB", "BRA" to "BR", "PRT" to "PT",
		"FRA" to "FR", "ITA" to "IT", "DEU" to "DE", "ARG" to "AR", "COL" to "CO", "CHL" to "CL",
		"PER" to "PE", "VEN" to "VE", "AND" to "AD", "URY" to "UY", "PRY" to "PY", "BOL" to "BO",
		"ECU" to "EC", "CUB" to "CU", "DOM" to "DO", "PRI" to "PR", "CRI" to "CR", "PAN" to "PA",
		"GTM" to "GT", "HND" to "HN", "SLV" to "SV", "NIC" to "NI", "GNQ" to "GQ", "CAN" to "CA",
		"AUS" to "AU", "IRL" to "IE", "NZL" to "NZ", "ZAF" to "ZA", "IND" to "IN", "BEL" to "BE",
		"CHE" to "CH", "AUT" to "AT", "AGO" to "AO", "MOZ" to "MZ", "FIN" to "FI",
	)

	private val idiomasDelSistema: Map<String, String> by lazy {
		val tabla = HashMap<String, String>()
		for (dos in Locale.getISOLanguages()) {
			try {
				tabla[crearLocal(dos).isO3Language.lowercase(Locale.ROOT)] = dos
			} catch (e: MissingResourceException) {
				Log.e(ETIQUETA, "El sistema no conoce el código de tres letras del idioma $dos", e)
			}
		}
		tabla
	}

	private val paisesDelSistema: Map<String, String> by lazy {
		val tabla = HashMap<String, String>()
		for (dos in Locale.getISOCountries()) {
			try {
				tabla[crearLocal("", dos).isO3Country.uppercase(Locale.ROOT)] = dos
			} catch (e: MissingResourceException) {
				Log.e(ETIQUETA, "El sistema no conoce el código de tres letras del país $dos", e)
			}
		}
		tabla
	}

	/** Idioma en dos letras minúsculas: «spa» → «es», «ES» → «es», «es_MX» → «es». Vacío si no se dio ninguno. */
	fun idioma2(idioma: String?): String {
		val i = idioma.orEmpty().trim().replace('_', '-').substringBefore('-').lowercase(Locale.ROOT)
		if (i.length != 3) return i
		return idiomasConocidos[i] ?: idiomasDelSistema[i] ?: i
	}

	/** País en dos letras mayúsculas: «ESP» → «ES», «mx» → «MX». Vacío si no se dio ninguno. */
	fun pais2(pais: String?): String {
		val p = pais.orEmpty().trim().uppercase(Locale.ROOT)
		if (p.length != 3) return p
		return paisesConocidos[p] ?: paisesDelSistema[p] ?: p
	}

	private fun partes(codigo: String): List<String> = codigo.trim().replace('_', '-').split('-').filter { it.isNotEmpty() }

	private fun esPais(parte: String): Boolean =
		(parte.length == 2 && parte.all { it.isLetter() }) || (parte.length == 3 && parte.all { it.isDigit() })

	/** Parte del idioma de un código del motor: «es-MX» → «es». */
	fun base(codigo: String): String = partes(codigo).firstOrNull().orEmpty().lowercase(Locale.ROOT)

	/** Parte del país de un código del motor: «es-MX» → «MX»; «ca-valencia» → «». */
	fun pais(codigo: String): String =
		partes(codigo).getOrNull(1)?.takeIf { esPais(it) }?.uppercase(Locale.ROOT).orEmpty()

	/** Variante de un código del motor: «ca-ES-valencia» → «valencia»; «es-MX» → «». */
	fun variante(codigo: String): String {
		val p = partes(codigo)
		val desde = if (p.size > 1 && esPais(p[1])) 2 else 1
		return p.drop(desde).joinToString("-").lowercase(Locale.ROOT)
	}

	/**
	 * Crea un [Locale] sin validar sus partes. El constructor está marcado como obsoleto, pero su
	 * sustituto (Locale.Builder) rechaza variantes y regiones que el motor sí usa («andaluz», «IC»).
	 */
	@Suppress("DEPRECATION")
	private fun crearLocal(idioma: String, pais: String = "", variante: String = ""): Locale = Locale(idioma, pais, variante)

	/** El [Locale] de Android de un código del motor. */
	fun local(codigo: String): Locale = crearLocal(base(codigo), pais(codigo), variante(codigo))

	/**
	 * La variante que se dice cuando se pide [pedido] y el usuario ha elegido
	 * [elegido] en la app (null: no ha elegido). Dentro de su idioma manda la
	 * elegida: TalkBack pide siempre la del teléfono («es-MX»). Otro idioma se
	 * dice como se pide.
	 */
	fun conElegido(pedido: String, elegido: String?): String =
		if (elegido != null && base(elegido) == base(pedido)) elegido else pedido

	/**
	 * Busca el idioma del motor para lo que pide Android.
	 *
	 * [admitidos] son los códigos del motor («es-ES», «es-MX», «ca-ES-valencia»...). [preferido]
	 * es el idioma predeterminado del usuario: se elige cuando solo se pide el
	 * idioma («es») y el preferido es de ese idioma. Si el idioma viene como
	 * etiqueta completa («es-MX») y no se da país, se usa el de la etiqueta.
	 * [variante] es el dialecto pedido («valencia»). [cercano] pregunta al motor
	 * qué idioma suyo atendería una etiqueta que no tiene tal cual.
	 * Devuelve null si el idioma no está entre los admitidos.
	 */
	fun resolver(
		idioma: String?,
		pais: String?,
		admitidos: List<String>,
		preferido: String? = null,
		variante: String? = null,
		cercano: ((String) -> String?)? = null,
	): Resuelto? {
		val base = idioma2(idioma)
		if (base.isEmpty()) return null
		val candidatos = admitidos.filter { base(it) == base }
		if (candidatos.isEmpty()) return null
		val etiqueta = partes(idioma.orEmpty())
		var region = pais2(pais)
		if (region.isEmpty() && etiqueta.size > 1 && esPais(etiqueta[1])) region = pais2(etiqueta[1])
		var dialecto = variante.orEmpty().trim().lowercase(Locale.ROOT)
		if (dialecto.isEmpty() && etiqueta.size > 1) {
			dialecto = etiqueta.drop(if (esPais(etiqueta[1])) 2 else 1).joinToString("-").lowercase(Locale.ROOT)
		}
		val general = candidatos.firstOrNull { it == preferido } ?: candidatos.firstOrNull { variante(it).isEmpty() } ?: candidatos.first()
		if (region.isEmpty()) {
			// Solo idioma y, quizá, dialecto («ca» + «valencia»)
			if (dialecto.isNotEmpty()) {
				candidatos.firstOrNull { pais(it).isEmpty() && variante(it) == dialecto }?.let { return Resuelto(it, DISPONIBLE) }
				candidatos.firstOrNull { variante(it) == dialecto }?.let { return Resuelto(it, DISPONIBLE) }
			}
			return Resuelto(general, DISPONIBLE)
		}
		val delPais = candidatos.filter { pais(it) == region }
		if (delPais.isNotEmpty()) {
			if (dialecto.isNotEmpty()) delPais.firstOrNull { variante(it) == dialecto }?.let { return Resuelto(it, CON_VARIANTE) }
			val elegido = delPais.firstOrNull { it == preferido } ?: delPais.firstOrNull { variante(it).isEmpty() } ?: delPais.first()
			return Resuelto(elegido, CON_PAIS)
		}
		// Sin coincidencia exacta: decide el motor cuál es su variante más cercana («es-VE» → la del Caribe).
		// Cuenta como «con país»: si se devolviera solo «disponible», Android descartaría el país y
		// pediría la voz general del idioma (español de España para Venezuela)
		if (cercano != null) {
			val pedido = if (dialecto.isEmpty()) "$base-$region" else "$base-$region-$dialecto"
			val suyo = cercano(pedido)
			if (suyo != null && suyo in candidatos && suyo != cercano(base)) return Resuelto(suyo, CON_PAIS)
		}
		return Resuelto(general, DISPONIBLE)
	}

	/** Códigos de tres letras de un idioma del motor, como los espera Android: «es-ES» → [«spa», «ESP», «»]. */
	fun iso3(codigo: String): Array<String> {
		val local = local(codigo)
		val idioma = try {
			local.isO3Language
		} catch (e: MissingResourceException) {
			Log.e(ETIQUETA, "Sin código de tres letras para el idioma de $codigo", e)
			base(codigo)
		}
		val pais = try {
			local.isO3Country
		} catch (e: MissingResourceException) {
			Log.e(ETIQUETA, "Sin código de tres letras para el país de $codigo", e)
			""
		}.ifEmpty { pais(codigo) } // regiones sin código de tres letras («419», «IC»)
		return arrayOf(idioma, pais, variante(codigo))
	}

	/** «spa-ESP» o «spa-ESP-andaluz», la forma que usa Android en la comprobación de datos de voz. */
	fun etiquetaIso3(codigo: String): String = iso3(codigo).filter { it.isNotEmpty() }.joinToString("-")
}
