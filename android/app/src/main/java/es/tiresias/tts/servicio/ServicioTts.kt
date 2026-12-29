// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.servicio

import android.media.AudioFormat
import android.os.Build
import android.speech.tts.SynthesisCallback
import android.speech.tts.SynthesisRequest
import android.speech.tts.TextToSpeech
import android.speech.tts.TextToSpeechService
import android.speech.tts.Voice
import android.util.Log
import es.tiresias.tts.datos.Almacen
import es.tiresias.tts.datos.Claves
import es.tiresias.tts.datos.CodigosIdioma
import es.tiresias.tts.datos.Escala
import es.tiresias.tts.datos.NombreVoz
import es.tiresias.tts.datos.Ordenes
import es.tiresias.tts.motor.Motor
import es.tiresias.tts.motor.Receptor
import java.util.Locale
import kotlin.math.min

/**
 * Servicio de texto a voz del sistema: es lo que usan TalkBack y cualquier
 * app que hable con la voz predeterminada de Android.
 *
 * Contrato de Android que aquí se respeta:
 *  - onSynthesizeText llega siempre por un único hilo de síntesis y es
 *    síncrona: el callback no se usa después de volver.
 *  - onStop llega por otro hilo y debe cortar la síntesis en el acto
 *    (TalkBack interrumpe constantemente).
 *  - El sonido se entrega según se produce (streaming): start() inmediato y
 *    bloques de, como mucho, getMaxBufferSize() octetos.
 *  - La frecuencia de muestreo es la misma durante toda la frase (la que el
 *    motor tiene configurada al empezarla).
 *  - Un texto vacío termina bien: start() y done(), sin sonido.
 *
 * Es compatible con el arranque directo: no toca nada del almacenamiento
 * protegido por credenciales (ver [Almacen]).
 */
class ServicioTts : TextToSpeechService() {

	/** Último idioma cargado (código del motor); solo lo consulta onGetLanguage. */
	@Volatile
	private var idiomaCargado: String? = null

	override fun onCreate() {
		// Antes de super.onCreate(): la clase base ya llama a onLoadLanguage dentro
		Almacen.iniciar(this)
		super.onCreate()
		// Fuera del hilo principal: crea el motor y carga sus tablas para que la primera frase no espere
		Thread({
			try {
				val idioma = Almacen.idiomaPredeterminado()
				Motor.servicio.calentar(idioma, Almacen.personajePara(idioma))
			} catch (e: RuntimeException) {
				Log.e(ETIQUETA, "No se pudo preparar el motor al arrancar el servicio", e)
			} catch (e: LinkageError) {
				Log.e(ETIQUETA, "La biblioteca nativa no corresponde a esta versión de la app", e)
			}
		}, "TiresiasPreparar").start()
	}

	// --- Idiomas -------------------------------------------------------------------

	private fun idiomas(): List<String> = Almacen.esquema.idiomas

	private fun personajes(): List<String> = Almacen.esquema.personajes

	/** Acepta códigos de dos y de tres letras («es», «spa», «ES», «ESP») y etiquetas completas («es-MX»). */
	private fun resolver(idioma: String?, pais: String?, variante: String? = null): CodigosIdioma.Resuelto? =
		CodigosIdioma.resolver(idioma, pais, idiomas(), Almacen.idiomaPredeterminado(), variante, Motor::resolverIdioma)

	private fun esPersonaje(variante: String?): Boolean =
		!variante.isNullOrEmpty() && variante.lowercase(Locale.ROOT) in personajes()

	/** La variante que cuenta como dialecto del idioma («valencia»); un personaje («atlas») no lo es. */
	private fun dialecto(variante: String?): String? = if (esPersonaje(variante)) null else variante

	override fun onIsLanguageAvailable(lang: String?, country: String?, variant: String?): Int {
		val resuelto = resolver(lang, country, dialecto(variant)) ?: return TextToSpeech.LANG_NOT_SUPPORTED
		return if (resuelto.nivel == CodigosIdioma.CON_PAIS && esPersonaje(variant)) TextToSpeech.LANG_COUNTRY_VAR_AVAILABLE else resuelto.nivel
	}

	override fun onLoadLanguage(lang: String?, country: String?, variant: String?): Int {
		val nivel = onIsLanguageAvailable(lang, country, variant)
		if (nivel != TextToSpeech.LANG_NOT_SUPPORTED) idiomaCargado = resolver(lang, country, dialecto(variant))?.codigo
		return nivel
	}

	override fun onGetLanguage(): Array<String> = CodigosIdioma.iso3(idiomaCargado ?: Almacen.idiomaPredeterminado())

	override fun onGetFeaturesForLanguage(lang: String?, country: String?, variant: String?): Set<String> = emptySet()

	// --- Voces ---------------------------------------------------------------------

	/**
	 * Por cada idioma del motor, una voz con el nombre del idioma («es-ES»),
	 * que habla con el personaje que el usuario tenga elegido en la app, y una
	 * por cada personaje («es-ES-atlas»). La general sigue también a la variante
	 * elegida en la app (véase [general]). Todas locales (sin red) y de
	 * respuesta inmediata. Sale de lo que enumera la biblioteca nativa.
	 */
	private val voces: List<Voice> by lazy {
		idiomas().flatMap { idioma ->
			val local = CodigosIdioma.local(idioma)
			listOf(Voice(idioma, local, Voice.QUALITY_NORMAL, Voice.LATENCY_VERY_LOW, false, emptySet())) +
				personajes().map { personaje ->
					Voice(NombreVoz.componer(idioma, personaje), local, Voice.QUALITY_NORMAL, Voice.LATENCY_VERY_LOW, false, emptySet())
				}
		}
	}

	/** (idioma, personaje) de un nombre de voz, o null si no es una voz de este motor. */
	private fun vozValida(nombre: String?): Pair<String, String>? {
		val limpio = nombre?.trim().orEmpty()
		if (limpio.isEmpty()) return null
		// La voz general del idioma: el personaje se decide en cada frase, así un cambio en la app se oye al momento
		if (limpio in idiomas()) return limpio to Almacen.personajePara(limpio)
		val (idioma, personaje) = NombreVoz.separar(limpio) ?: return null
		return if (idioma in idiomas() && personaje in personajes()) idioma to personaje else null
	}

	override fun onGetVoices(): List<Voice> = voces

	override fun onIsValidVoiceName(voiceName: String?): Int =
		if (vozValida(voiceName) != null) TextToSpeech.SUCCESS else TextToSpeech.ERROR

	override fun onLoadVoice(voiceName: String?): Int {
		val (idioma, _) = vozValida(voiceName) ?: return TextToSpeech.ERROR
		idiomaCargado = idioma
		return TextToSpeech.SUCCESS
	}

	override fun onGetDefaultVoiceNameFor(lang: String?, country: String?, variant: String?): String? {
		val resuelto = resolver(lang, country, dialecto(variant)) ?: return null
		val personaje = variant?.lowercase(Locale.ROOT)?.takeIf { esPersonaje(it) }
		return if (personaje != null) NombreVoz.componer(resuelto.codigo, personaje) else resuelto.codigo
	}

	// --- Síntesis ------------------------------------------------------------------

	/** Idioma y personaje con los que se dirá una petición. */
	private fun vozDe(peticion: SynthesisRequest): Pair<String, String> {
		val predeterminado = Almacen.idiomaPredeterminado()
		if (Almacen.activo(Claves.FORZAR_IDIOMA)) return predeterminado to Almacen.personajePara(predeterminado)
		// La voz general de un idioma sigue a la app; la de un personaje se ha pedido a propósito.
		// Android da siempre un nombre de voz: el de la variante del teléfono si nadie ha elegido otra
		val nombre: String? = peticion.voiceName
		if (nombre?.trim() in idiomas()) return general(nombre!!.trim())
		vozValida(nombre)?.let { return it }
		// Si piden un idioma que el motor no tiene, se habla en el predeterminado: mejor que quedarse mudo
		val variante: String? = peticion.variant
		val idioma = resolver(peticion.language, peticion.country, dialecto(variante))?.codigo ?: predeterminado
		val personaje = variante?.lowercase(Locale.ROOT)?.takeIf { esPersonaje(it) } ?: return general(idioma)
		return idioma to personaje
	}

	/** Lo que se dice con la voz general de [idioma]: la variante y el personaje elegidos en la app. */
	private fun general(idioma: String): Pair<String, String> {
		val suyo = CodigosIdioma.conElegido(idioma, Almacen.idiomaElegido())
		return suyo to Almacen.personajePara(suyo)
	}

	override fun onSynthesizeText(request: SynthesisRequest?, callback: SynthesisCallback?) {
		if (callback == null) return
		if (request == null) {
			callback.error(TextToSpeech.ERROR_INVALID_REQUEST)
			callback.done()
			return
		}
		try {
			val motor = Motor.servicio
			if (!motor.valido) {
				Log.e(ETIQUETA, "No hay motor nativo: no se puede hablar")
				callback.error(TextToSpeech.ERROR_SERVICE)
				callback.done()
				return
			}
			@Suppress("DEPRECATION") // getText() solo como respaldo si no hay CharSequence
			val crudo: CharSequence = request.charSequenceText ?: request.text ?: ""
			val (idioma, personaje) = vozDe(request)
			// 100 = normal. TalkBack pide valores muy altos: aquí no se recortan
			val velocidad = if (Almacen.activo(Claves.RESPETAR_VELOCIDAD)) Ordenes.porcentaje(request.speechRate) else Ordenes.NORMAL
			val tono = if (Almacen.activo(Claves.RESPETAR_TONO)) Ordenes.porcentaje(request.pitch) else Ordenes.NORMAL

			// La velocidad y el tono del sistema multiplican los de la app: con 100 no se añade ninguna
			// orden y suena exactamente con los valores de la app
			val ordenes = Ordenes.prefijo(velocidad, tono, respetarVelocidad = true, respetarTono = true)
			var texto = Ordenes.limpiar(crudo)
			var tramos: Ordenes.Marcado? = null
			// Un carácter suelto (lectura letra a letra) no necesita marcas: el motor lo nombra tal cual
			if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && Almacen.activo(Claves.MARCAS_PALABRA) && Ordenes.caracterSuelto(texto) == null) {
				val marcado = Ordenes.marcar(crudo)
				if (marcado.inicios.isNotEmpty()) {
					tramos = marcado
					texto = marcado.texto
				}
			}
			// El motor no pone silencio tras la última cláusula. En «no acortar» y «personalizadas» se añade aquí
			val pausaFinalMs = Escala.pausaFinalMs(crudo, Almacen::numero, Almacen.ritmo() * velocidad / 100.0)

			val marcas = tramos
			var iniciada = false
			var frecuenciaDeSalida = 0
			var falloDeSalida = false
			var tramas = 0
			// Siempre un número par de octetos: una muestra de 16 bits no se parte
			val maximo = callback.maxBufferSize.coerceAtLeast(2) and 1.inv()
			val receptor = object : Receptor {
				override fun audio(datos: ByteArray, cantidad: Int): Boolean {
					var hecho = 0
					while (hecho < cantidad) {
						val trozo = min(maximo, cantidad - hecho)
						// Cualquier cosa distinta de SUCCESS (parada o error de salida) corta la síntesis en el acto
						if (callback.audioAvailable(datos, hecho, trozo) != TextToSpeech.SUCCESS) {
							falloDeSalida = true
							return false
						}
						hecho += trozo
						tramas += trozo / 2
					}
					return true
				}

				override fun marca(indice: Int) {
					if (marcas == null || indice !in marcas.inicios.indices) return
					// Avisa a la aplicación de qué palabra empieza a sonar (onRangeStart)
					if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
						callback.rangeStart(tramas, marcas.inicios[indice], marcas.finales[indice])
					}
				}
			}
			val resultado = motor.hablar(idioma, personaje, texto, ordenes, { frecuencia ->
				iniciada = true
				frecuenciaDeSalida = frecuencia
				callback.start(frecuencia, AudioFormat.ENCODING_PCM_16BIT, 1) == TextToSpeech.SUCCESS
			}, receptor)
			if (resultado == Motor.COMPLETO && pausaFinalMs > 0 && texto.isNotEmpty()) silencio(callback, pausaFinalMs, frecuenciaDeSalida, maximo)
			if (resultado < 0 && !falloDeSalida) {
				Log.e(ETIQUETA, "El motor devolvió el error $resultado al sintetizar")
				callback.error(TextToSpeech.ERROR_SYNTHESIS)
			} else if (!iniciada) {
				callback.error(TextToSpeech.ERROR_SERVICE)
			}
			// done() siempre: tras start(), tras error() y también si se canceló
			callback.done()
		} catch (e: RuntimeException) {
			Log.e(ETIQUETA, "Fallo inesperado al sintetizar", e)
			callback.error(TextToSpeech.ERROR_SYNTHESIS)
			callback.done()
		} catch (e: LinkageError) {
			// Biblioteca nativa de otra versión: se avisa del error en vez de tumbar el servicio que usa TalkBack
			Log.e(ETIQUETA, "La biblioteca nativa no corresponde a esta versión de la app", e)
			callback.error(TextToSpeech.ERROR_SERVICE)
			callback.done()
		}
	}

	/** Entrega [ms] de silencio en trozos pequeños, para que una parada lo corte al momento. */
	private fun silencio(callback: SynthesisCallback, ms: Double, frecuencia: Int, maximo: Int) {
		var resto = (ms * frecuencia / 1000.0).toInt() * 2
		if (resto <= 0) return
		// Trozos de unos 10 ms
		val ceros = ByteArray(min(maximo, (frecuencia / 100).coerceAtLeast(1) * 2))
		while (resto > 0) {
			val trozo = min(ceros.size, resto)
			if (callback.audioAvailable(ceros, 0, trozo) != TextToSpeech.SUCCESS) return
			resto -= trozo
		}
	}

	override fun onStop() {
		// Sin crear el motor si aún no existe, y sin esperar a nada: solo levanta la señal de parada.
		// Si la síntesis aún no ha entrado en el motor, la corta el propio callback: tras una parada,
		// start() y audioAvailable() devuelven error y el receptor aborta en el primer bloque.
		Motor.servicioSiExiste?.detener()
	}

	private companion object {
		const val ETIQUETA = "TiresiasServicio"
	}
}
