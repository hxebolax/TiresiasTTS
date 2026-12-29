// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.datos

import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject

/** Claves de los ajustes (las de los parámetros del motor son las que da la biblioteca nativa). */
object Claves {
	// Parámetros del motor que la interfaz trata de forma especial
	const val VELOCIDAD = "velocidad"
	const val ACELERAR = "acelerar"
	const val EMOJIS = "emojis"
	const val TONOS_PIEL = "tonos_piel"
	const val AGUDOS_CLASICOS = "agudos_clasicos"
	const val TRANSICIONES = "transiciones"
	const val AGUDOS_EXTENDIDOS = "agudos_extendidos"
	const val CIFRAS_DESDE = "cifras_desde"
	const val VELOCIDAD_DELETREO = "velocidad_deletreo"
	const val NUMEROS = "numeros"
	const val FRECUENCIA = "frecuencia_muestreo"

	// Ajustes propios de la app (no son parámetros del motor)
	const val RESPETAR_VELOCIDAD = "respetar_velocidad"
	const val RESPETAR_TONO = "respetar_tono"
	const val FORZAR_IDIOMA = "forzar_idioma"
	const val MARCAS_PALABRA = "marcas_palabra"
	const val TONO = "tono"
	const val ENTONACION = "entonacion"
	const val CABEZA = "cabeza"
	const val ASPEREZA = "aspereza"
	const val SOPLO = "soplo"
	const val VOLUMEN = "volumen"
	const val PAUSAS = "pausas"
	const val PAUSA_FRASE = "pausa_frase"
	const val PAUSA_COMA = "pausa_coma"

	// Ajustes de voz propios de la app: cada uno mueve uno o varios parámetros del motor (ver Escala)
	const val POTENCIADOR = "potenciador"
	const val MODO_PAUSAS = "modo_pausas"
	const val PAUSA_FRASE_MS = "pausa_frase_ms"
	const val PAUSA_COMA_MS = "pausa_coma_ms"
	const val CARACTER = "caracter_sonido"
	const val LECTURA_EMOJIS = "lectura_emojis"
	const val CIFRAS_LARGO = "cifras_largo"

	// Ajustes de texto
	const val IDIOMA = "idioma"
	const val PERSONAJE = "personaje"

	/** Prefijo del personaje preferido de cada idioma: «personaje.es-MX». Valor vacío = el personaje general. */
	const val PERSONAJE_DE = "personaje."

	fun personajeDe(idioma: String): String = PERSONAJE_DE + idioma
}

/**
 * Un conjunto de ajustes: los numéricos (parámetros del motor e interruptores
 * de la app) y los de texto (idioma, personajes). Es lo que se guarda en un
 * perfil y lo que viaja en la copia de seguridad.
 */
data class Perfil(val numeros: Map<String, Int> = emptyMap(), val textos: Map<String, String> = emptyMap()) {

	fun aJson(): JSONObject {
		val n = JSONObject()
		for ((clave, valor) in numeros.toSortedMap()) n.put(clave, valor)
		val t = JSONObject()
		for ((clave, valor) in textos.toSortedMap()) t.put(clave, valor)
		return JSONObject().put("numeros", n).put("textos", t)
	}

	companion object {
		/** Lectura tolerante: admite números escritos como texto y sí/no como true/false; lo demás se ignora. */
		fun deJson(o: JSONObject?): Perfil {
			val numeros = LinkedHashMap<String, Int>()
			val textos = LinkedHashMap<String, String>()
			o?.optJSONObject("numeros")?.let { n ->
				for (clave in n.keys()) {
					when (val valor = n.opt(clave)) {
						is Boolean -> numeros[clave] = if (valor) 1 else 0
						is Number -> numeros[clave] = valor.toInt()
						is String -> valor.trim().toIntOrNull()?.let { numeros[clave] = it }
					}
				}
			}
			o?.optJSONObject("textos")?.let { t ->
				for (clave in t.keys()) (t.opt(clave) as? String)?.let { textos[clave] = it }
			}
			return Perfil(numeros, textos)
		}
	}
}

/**
 * Qué ajustes existen, con sus rangos y valores iniciales. Los parámetros del
 * motor llegan de la biblioteca nativa ([delMotor]); aquí se les da la escala
 * de la app (la de IBMTTS, ver [Escala]) y se añaden los ajustes propios.
 * Lógica pura.
 */
class Esquema(
	/** Los parámetros tal como los declara el motor: con su rango y su valor inicial propios. */
	val delMotor: List<Parametro>,
	val idiomas: List<String>,
	val personajes: List<String>,
	/** Rasgos propios de cada voz, por su id. */
	val rasgos: Map<String, Rasgos> = emptyMap(),
) {

	/**
	 * Los ajustes de la voz que ve el usuario, en la escala de la app: los
	 * parámetros del motor (con la velocidad de 0 a 100 y los valores iniciales
	 * de la app, y sin los de [SIN_AJUSTE]) más los propios de la app
	 * ([DE_VOZ]).
	 */
	val parametros: List<Parametro> = delMotor.filter { it.clave !in SIN_AJUSTE }.map { p ->
		val inicial = INICIALES[p.clave]
		when {
			p.clave == Claves.VELOCIDAD -> p.copy(min = 0, max = 100, defecto = inicial ?: 50)
			p.clave == Claves.NUMEROS -> p.copy(max = Escala.NUMEROS_LARGOS)
			inicial != null -> p.copy(defecto = inicial.coerceIn(p.min, p.max))
			else -> p
		}
	} + (if (delMotor.any { it.clave == Claves.VELOCIDAD }) DE_VOZ else emptyList())

	/** Todos los ajustes numéricos por clave: los de la voz y los de integración con el sistema. */
	val numericos: Map<String, Parametro> = LinkedHashMap<String, Parametro>().apply {
		for (p in parametros) put(p.clave, p)
		for (p in PROPIOS) put(p.clave, p)
	}

	/** Rasgos de una voz; los de una voz normal si el motor no los da. */
	fun rasgosDe(personaje: String): Rasgos = rasgos[personaje] ?: Rasgos.NORMALES

	/** Idioma de reserva cuando el motor no tiene el del sistema: español de España si existe; si no, el primero. */
	val idiomaDeReserva: String get() = if (IDIOMA_DE_RESERVA in idiomas) IDIOMA_DE_RESERVA else idiomaInicial

	/**
	 * Idioma inicial de la app para un sistema en el idioma dado: el del motor
	 * que le corresponde ([cercano] pregunta al motor por las variantes que no
	 * tiene tal cual) y, si el motor no habla ese idioma, el de reserva.
	 */
	fun idiomaPara(idioma: String?, pais: String?, variante: String? = null, cercano: ((String) -> String?)? = null): String =
		CodigosIdioma.resolver(idioma, pais, idiomas, null, variante, cercano)?.codigo ?: idiomaDeReserva

	val idiomaInicial: String get() = idiomas.firstOrNull().orEmpty()
	val personajeInicial: String get() = personajes.firstOrNull().orEmpty()

	fun esNumerico(clave: String): Boolean = clave in numericos

	fun esTexto(clave: String): Boolean =
		clave == Claves.IDIOMA || clave == Claves.PERSONAJE ||
			(clave.startsWith(Claves.PERSONAJE_DE) && clave.removePrefix(Claves.PERSONAJE_DE) in idiomas)

	/** ¿Es [valor] aceptable para el ajuste de texto [clave]? */
	fun textoValido(clave: String, valor: String): Boolean = when {
		clave == Claves.IDIOMA -> valor in idiomas
		clave == Claves.PERSONAJE -> valor in personajes
		esTexto(clave) -> valor.isEmpty() || valor in personajes
		else -> false
	}

	/** Valor inicial de un ajuste de texto. El idioma inicial lo decide quien conoce el idioma del sistema. */
	fun textoInicial(clave: String): String = when (clave) {
		Claves.IDIOMA -> idiomaInicial
		Claves.PERSONAJE -> personajeInicial
		else -> ""
	}

	/**
	 * Lo que otro ajuste pasa a valer al cambiar [clave]: elegir la duración
	 * de una pausa la hace personalizada, y elegir cuándo es largo un número
	 * activa esa lectura.
	 */
	fun arrastra(clave: String): Pair<String, Int>? = when (clave) {
		Claves.PAUSA_FRASE_MS, Claves.PAUSA_COMA_MS -> Claves.MODO_PAUSAS to Escala.PAUSAS_PERSONALIZADAS
		Claves.CIFRAS_LARGO -> Claves.NUMEROS to Escala.NUMEROS_LARGOS
		else -> null
	}

	/**
	 * Traduce lo de versiones anteriores ([Migracion]), quita lo desconocido o
	 * no válido y recorta cada número a su rango.
	 */
	fun sanear(perfil: Perfil): Perfil {
		val numeros = LinkedHashMap<String, Int>()
		for ((clave, valor) in Migracion.ponerAlDia(perfil.numeros)) {
			val p = numericos[clave] ?: continue
			numeros[clave] = valor.coerceIn(p.min, p.max)
		}
		val textos = LinkedHashMap<String, String>()
		for ((clave, valor) in perfil.textos) {
			if (esTexto(clave) && textoValido(clave, valor)) textos[clave] = valor
		}
		return Perfil(numeros, textos)
	}

	/** Los valores de fábrica de los ajustes numéricos. */
	fun numerosIniciales(): Map<String, Int> = numericos.mapValues { it.value.defecto }

	companion object {
		const val IDIOMA_DE_RESERVA = "es-ES"

		/**
		 * Valores iniciales de la app (instalación nueva y «restablecer»), donde
		 * difieren de los del motor: los del autor en IBMTTS.
		 */
		val INICIALES = mapOf(
			Claves.VELOCIDAD to 55,
			Claves.TONO to 65,
			Claves.ENTONACION to 35,
			Claves.VOLUMEN to 95,
			Claves.CABEZA to 50,
			Claves.ASPEREZA to 0,
			Claves.SOPLO to 0,
			Claves.FRECUENCIA to 22050,
		)

		/** Parámetros del motor que no son un ajuste de la app. */
		val SIN_AJUSTE = setOf(
			// Los fijan los ajustes de DE_VOZ
			Claves.PAUSA_FRASE,
			Claves.PAUSA_COMA,
			Claves.AGUDOS_CLASICOS,
			Claves.TRANSICIONES,
			Claves.AGUDOS_EXTENDIDOS,
			Claves.EMOJIS,
			Claves.TONOS_PIEL,
			Claves.CIFRAS_DESDE,
			// Se quedan en su valor inicial. El potenciador sustituye al acelerador, las pausas
			// personalizadas a la escala general, y de las mayúsculas avisa TalkBack
			Claves.ACELERAR,
			Claves.PAUSAS,
			"temblor",
			"siglas",
			"decir_mayuscula",
			"mayusculas_tono",
		)

		/** Ajustes de voz que no son parámetros del motor (id 0). */
		val DE_VOZ = listOf(
			Parametro(0, Claves.POTENCIADOR, 0, 1, 0),
			Parametro(0, Claves.MODO_PAUSAS, Escala.PAUSAS_NO_ACORTAR, Escala.PAUSAS_PERSONALIZADAS, Escala.PAUSAS_ACORTAR_TODAS),
			Parametro(0, Claves.PAUSA_FRASE_MS, 0, Escala.PAUSA_FRASE_MAXIMA_MS, Escala.PAUSA_FRASE_MS),
			Parametro(0, Claves.PAUSA_COMA_MS, 0, Escala.PAUSA_COMA_MAXIMA_MS, Escala.PAUSA_COMA_MS),
			Parametro(0, Claves.CARACTER, Escala.CARACTER_CLASICO, Escala.CARACTER_NITIDO, Escala.CARACTER_CLASICO),
			Parametro(0, Claves.LECTURA_EMOJIS, Escala.EMOJIS_NO_LEER, Escala.EMOJIS_COMPLETOS, Escala.EMOJIS_COMPLETOS),
			Parametro(0, Claves.CIFRAS_LARGO, 2, 20, Escala.CIFRAS_DE_UN_NUMERO_LARGO),
		)

		/** Ajustes de integración con Android y TalkBack (id 0). */
		val PROPIOS = listOf(
			Parametro(0, Claves.RESPETAR_VELOCIDAD, 0, 1, 1),
			Parametro(0, Claves.RESPETAR_TONO, 0, 1, 1),
			Parametro(0, Claves.FORZAR_IDIOMA, 0, 1, 0),
			Parametro(0, Claves.MARCAS_PALABRA, 0, 1, 1),
		)

		/** Frecuencias de muestreo que admite el motor, en Hz. */
		val FRECUENCIAS = listOf(8000, 11025, 16000, 22050, 24000, 32000, 44100, 48000)
	}
}

/** El fichero JSON con toda la configuración: ajustes, diccionario y perfiles. */
object Copia {
	const val FORMATO = "tiresias-configuracion"
	const val VERSION = 1

	/** Tamaño máximo de un fichero que se importa, en caracteres. */
	const val MAX_FICHERO = 4_000_000

	/** Longitud máxima del nombre de un perfil. */
	const val MAX_NOMBRE = 60

	class FormatoNoValido(mensaje: String, causa: Throwable? = null) : Exception(mensaje, causa)

	data class Contenido(val ajustes: Perfil, val diccionario: List<Entrada>, val perfiles: Map<String, Perfil>)

	fun aTexto(contenido: Contenido): String {
		val diccionario = JSONArray()
		for (e in contenido.diccionario) diccionario.put(JSONObject().put("palabra", e.palabra).put("se_dice", e.seDice))
		val perfiles = JSONObject()
		for ((nombre, perfil) in contenido.perfiles.toSortedMap()) perfiles.put(nombre, perfil.aJson())
		return JSONObject()
			.put("formato", FORMATO)
			.put("version", VERSION)
			.put("ajustes", contenido.ajustes.aJson())
			.put("diccionario", diccionario)
			.put("perfiles", perfiles)
			.toString(2)
	}

	/**
	 * Lee una copia. Lanza [FormatoNoValido] si el texto no es una copia de
	 * Tiresias. Los valores sueltos que no se entienden se ignoran; quien la
	 * recibe debe pasar los perfiles por [Esquema.sanear].
	 */
	fun deTexto(texto: String?): Contenido {
		val raiz = try {
			JSONObject(texto.orEmpty().removePrefix("\uFEFF"))
		} catch (e: JSONException) {
			throw FormatoNoValido("El fichero no es JSON", e)
		}
		if (raiz.optString("formato") != FORMATO) throw FormatoNoValido("Falta la marca de formato «$FORMATO»")
		if (raiz.optInt("version", 0) > VERSION) throw FormatoNoValido("La copia es de una versión más nueva")
		val entradas = ArrayList<Entrada>()
		raiz.optJSONArray("diccionario")?.let { lista ->
			for (i in 0 until lista.length()) {
				val o = lista.optJSONObject(i) ?: continue
				val palabra = Diccionario.normalizarPalabra(o.optString("palabra"))
				val seDice = Diccionario.normalizarTexto(o.optString("se_dice"))
				if (Diccionario.validar(palabra, seDice) == null) entradas += Entrada(palabra, seDice)
			}
		}
		val perfiles = LinkedHashMap<String, Perfil>()
		raiz.optJSONObject("perfiles")?.let { p ->
			for (nombre in p.keys()) {
				val limpio = nombre.trim().take(MAX_NOMBRE)
				if (limpio.isNotEmpty()) perfiles[limpio] = Perfil.deJson(p.optJSONObject(nombre))
			}
		}
		return Contenido(Perfil.deJson(raiz.optJSONObject("ajustes")), Diccionario.fusionar(emptyList(), entradas), perfiles)
	}
}
