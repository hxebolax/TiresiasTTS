// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.motor

import android.util.Log
import es.tiresias.tts.datos.Catalogo
import es.tiresias.tts.datos.IdiomaMotor
import es.tiresias.tts.datos.Parametro
import es.tiresias.tts.datos.Personaje
import es.tiresias.tts.datos.Rasgos
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.locks.ReentrantLock

/**
 * Envoltorio seguro del motor nativo.
 *
 * En el proceso hay dos motores, creados una sola vez y nunca destruidos:
 *  - [servicio]: el del servicio de texto a voz del sistema (TalkBack).
 *  - [prueba]: el de la zona de prueba de la app. Va aparte porque el motor
 *    nativo solo admite una síntesis a la vez y un único «detener»: con uno
 *    solo, la prueba dejaría mudo a TalkBack mientras suena y cada
 *    interrupción de TalkBack cortaría la prueba.
 *
 * Los ajustes del usuario se aplican a todos los motores vivos ([vivos]) y a
 * los que se creen después ([configurador]).
 */
class Motor private constructor(private val asa: Long) {

	/** Solo una síntesis a la vez por motor; también protege idioma y voz hasta que la síntesis copia la configuración. */
	private val exclusiva = ReentrantLock()

	val valido: Boolean get() = asa != 0L

	fun fijarParametro(id: Int, valor: Int): Boolean = valido && Nativo.fijarParametro(asa, id, valor)

	fun leerParametro(id: Int): Int = if (valido) Nativo.leerParametro(asa, id) else -1

	/** Sustituye el diccionario de pronunciación. Devuelve las entradas aceptadas. */
	fun fijarDiccionario(contenido: String): Int = if (valido) Nativo.diccionario(asa, contenido) else 0

	/** Interrumpe la síntesis en curso. Inmediato y seguro desde cualquier hilo. */
	fun detener() {
		if (valido) Nativo.detener(asa)
	}

	/**
	 * Sintetiza [texto] con el idioma y el personaje dados. Bloquea hasta
	 * terminar (o hasta que se cancele con [detener] o el receptor devuelva
	 * false).
	 *
	 * [alEmpezar] recibe la frecuencia de muestreo antes de sintetizar nada
	 * (para abrir la salida de audio sin retraso); si devuelve false no se
	 * sintetiza. [ordenes] son órdenes ESC{...} que se anteponen al texto.
	 * Un texto vacío termina bien sin producir sonido.
	 */
	fun hablar(idioma: String, personaje: String, texto: String, ordenes: String, alEmpezar: (frecuencia: Int) -> Boolean, receptor: Receptor): Int {
		if (!valido) return ERROR
		exclusiva.lock()
		try {
			if (!Nativo.fijarIdioma(asa, idioma)) Log.e(ETIQUETA, "El motor no admite el idioma $idioma")
			if (!Nativo.fijarVoz(asa, personaje)) Log.e(ETIQUETA, "El motor no tiene el personaje $personaje")
			if (!alEmpezar(Nativo.frecuencia(asa))) return CANCELADO
			if (texto.isEmpty()) return COMPLETO
			return Nativo.sintetizar(asa, ordenes + texto, receptor)
		} finally {
			exclusiva.unlock()
		}
	}

	/** Sintetiza un texto mínimo sin salida, para que las tablas del motor ya estén cargadas en la primera frase real. */
	fun calentar(idioma: String, personaje: String) {
		val nada = object : Receptor {
			override fun audio(datos: ByteArray, cantidad: Int) = true
			override fun marca(indice: Int) {}
		}
		hablar(idioma, personaje, "a", "", { true }, nada)
	}

	companion object {
		private const val ETIQUETA = "TiresiasMotor"

		const val COMPLETO = 0
		const val CANCELADO = 1
		const val ERROR = -1

		/** Lo instala el almacén de ajustes: deja un motor recién creado con todos los ajustes del usuario. */
		@Volatile
		var configurador: ((Motor) -> Unit)? = null

		private val creados = CopyOnWriteArrayList<Motor>()

		/** Los motores ya creados (para aplicarles un cambio de ajustes al instante). */
		val vivos: List<Motor> get() = creados

		private fun nuevo(): Motor {
			val motor = Motor(if (Nativo.disponible) Nativo.crear() else 0L)
			if (!motor.valido) Log.e(ETIQUETA, "No se pudo crear el motor nativo")
			// Primero a la lista: un cambio de ajustes que llegue mientras se configura no se pierde
			creados += motor
			configurador?.invoke(motor)
			return motor
		}

		@Volatile
		private var delServicio: Motor? = null

		/** El motor del servicio de texto a voz. */
		val servicio: Motor
			get() = delServicio ?: synchronized(this) {
				delServicio ?: nuevo().also { delServicio = it }
			}

		/** El motor del servicio si ya existe (para «detener» sin crearlo). */
		val servicioSiExiste: Motor? get() = delServicio

		/** El motor de la zona de prueba de la app. */
		val prueba: Motor by lazy { nuevo() }

		val disponible: Boolean get() = Nativo.disponible

		val version: String by lazy { if (Nativo.disponible) Nativo.version().orEmpty() else "" }

		val parametros: List<Parametro> by lazy { Catalogo.parametros(if (Nativo.disponible) Nativo.parametros() else null) }

		val idiomas: List<IdiomaMotor> by lazy { Catalogo.idiomas(if (Nativo.disponible) Nativo.idiomas() else null) }

		val personajes: List<Personaje> by lazy { Catalogo.personajes(if (Nativo.disponible) Nativo.voces() else null) }

		/** Rasgos propios de cada voz, por su id (vacío si la biblioteca no los da). */
		val rasgos: Map<String, Rasgos> by lazy {
			val resultado = LinkedHashMap<String, Rasgos>()
			try {
				personajes.forEachIndexed { i, voz ->
					val r = IntArray(6) { rasgo -> Nativo.vozRasgo(i, rasgo) }
					if (r.drop(1).all { it >= 0 }) resultado[voz.id] = Rasgos(cabeza = r[1], tono = r[2], inflexion = r[3], rugosidad = r[4], soplo = r[5])
				}
			} catch (e: LinkageError) {
				Log.e(ETIQUETA, "La biblioteca nativa no tiene vozRasgo: es de otra versión", e)
			}
			resultado
		}

		/** El idioma del motor más cercano a una etiqueta («es-VE», «ca-ES-valencia»), según el propio motor; null si no tiene ninguno. */
		fun resolverIdioma(etiqueta: String): String? = try {
			if (Nativo.disponible) Nativo.resolverIdioma(etiqueta) else null
		} catch (e: LinkageError) {
			Log.e(ETIQUETA, "La biblioteca nativa no tiene resolverIdioma: es de otra versión", e)
			null
		}

		/** Texto de muestra del idioma [idioma] (cadena vacía si no hay motor). Usa un motor temporal para no tocar los compartidos. */
		fun muestraDe(idioma: String): String {
			if (!Nativo.disponible) return ""
			val asa = Nativo.crear()
			if (asa == 0L) return ""
			try {
				Nativo.fijarIdioma(asa, idioma)
				return Nativo.muestra(asa).orEmpty()
			} finally {
				Nativo.destruir(asa)
			}
		}
	}
}
