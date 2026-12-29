// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.datos

import android.content.Context
import android.content.SharedPreferences
import android.util.Log
import androidx.core.content.edit
import androidx.preference.PreferenceDataStore
import es.tiresias.tts.R
import es.tiresias.tts.motor.Motor
import org.json.JSONException
import org.json.JSONObject
import java.util.Locale

/**
 * Todos los ajustes del usuario: parámetros de la voz, idioma y personajes,
 * diccionario de pronunciación y perfiles.
 *
 * Se guardan en el almacenamiento PROTEGIDO POR DISPOSITIVO, no en el
 * protegido por credenciales: así el servicio de voz puede leerlos tras
 * reiniciar el teléfono, antes del primer desbloqueo (arranque directo), y
 * TalkBack habla en la pantalla de bloqueo con la voz que el usuario eligió.
 *
 * Cada cambio se aplica al instante a los motores vivos: la siguiente frase
 * ya suena con él.
 */
object Almacen {
	private const val ETIQUETA = "TiresiasAlmacen"
	private const val CLAVE_DICCIONARIO = "diccionario"
	private const val CLAVE_EJEMPLOS = "ejemplos_creados"

	private lateinit var ajustes: SharedPreferences
	private lateinit var varios: SharedPreferences
	private lateinit var guardados: SharedPreferences

	lateinit var esquema: Esquema
		private set

	@Volatile
	private var iniciado = false

	@Volatile
	private var entradas: List<Entrada>? = null

	/** Prepara el almacén. Se llama al crear el proceso (Aplicacion.onCreate); repetirla no hace nada. */
	@Synchronized
	fun iniciar(contexto: Context) {
		if (iniciado) return
		val app = contexto.applicationContext ?: contexto
		val protegido = app.createDeviceProtectedStorageContext()
		ajustes = protegido.getSharedPreferences("ajustes", Context.MODE_PRIVATE)
		varios = protegido.getSharedPreferences("varios", Context.MODE_PRIVATE)
		guardados = protegido.getSharedPreferences("perfiles", Context.MODE_PRIVATE)
		esquema = Esquema(Motor.parametros, Motor.idiomas.map { it.codigo }, Motor.personajes.map { it.id }, Motor.rasgos)
		ponerAlDia()
		Motor.configurador = ::aplicarTodo
		iniciado = true
		if (!varios.getBoolean(CLAVE_EJEMPLOS, false) && esquema.parametros.isNotEmpty()) {
			crearPerfilesDeEjemplo(app)
			varios.edit { putBoolean(CLAVE_EJEMPLOS, true) }
		}
	}

	/**
	 * Traduce, una sola vez, los ajustes guardados con la versión 1.1.0 o una
	 * anterior. Los perfiles y las copias de seguridad se traducen al leerlos
	 * ([Esquema.sanear]).
	 */
	private fun ponerAlDia() {
		// Sin motor no se sabe qué ajustes existen: se deja todo como está
		if (esquema.delMotor.isEmpty()) return
		val guardado = ajustes.all.mapNotNull { (clave, valor) -> (valor as? Int)?.let { clave to it } }.toMap()
		if (!Migracion.haceFalta(guardado.keys)) return
		val alDia = esquema.sanear(Perfil(guardado)).numeros
		ajustes.edit {
			for (clave in guardado.keys - alDia.keys) remove(clave)
			for ((clave, valor) in alDia) putInt(clave, valor)
		}
	}

	// --- Ajustes numéricos ---------------------------------------------------------

	fun numero(clave: String): Int {
		val p = esquema.numericos[clave] ?: return 0
		return try {
			ajustes.getInt(clave, p.defecto).coerceIn(p.min, p.max)
		} catch (e: ClassCastException) {
			Log.e(ETIQUETA, "El ajuste $clave está guardado con otro tipo; se usa el valor inicial", e)
			p.defecto
		}
	}

	fun activo(clave: String): Boolean = numero(clave) != 0

	/**
	 * Guarda un ajuste numérico (recortado a su rango) y lo aplica a los
	 * motores. Si cambia, cambia también el que depende de él
	 * ([Esquema.arrastra]).
	 */
	fun fijarNumero(clave: String, valor: Int) {
		val p = esquema.numericos[clave] ?: return
		val v = valor.coerceIn(p.min, p.max)
		val otro = if (v != numero(clave)) esquema.arrastra(clave) else null
		ajustes.edit {
			putInt(clave, v)
			otro?.let { (suClave, suValor) -> putInt(suClave, suValor) }
		}
		// Un ajuste de la app puede mover varios parámetros del motor (el modo de pausas, el potenciador)
		for (motor in Motor.vivos) aplicarParametros(motor)
	}

	// --- Ajustes de texto ----------------------------------------------------------

	/** Último idioma del sistema resuelto: se consulta en cada frase y no merece recalcularlo. */
	@Volatile
	private var delSistema: Pair<Locale, String>? = null

	/**
	 * Idioma inicial (instalación nueva y «restablecer»): el del motor que
	 * corresponde al idioma del sistema Android, según el propio motor; si el
	 * motor no lo tiene, español de España.
	 */
	private fun idiomaDelSistema(): String {
		val local = Locale.getDefault()
		delSistema?.let { (para, codigo) -> if (para == local) return codigo }
		val codigo = esquema.idiomaPara(local.language, local.country, local.variant, Motor::resolverIdioma)
		delSistema = local to codigo
		return codigo
	}

	fun texto(clave: String): String {
		val guardado = try {
			ajustes.getString(clave, null)
		} catch (e: ClassCastException) {
			Log.e(ETIQUETA, "El ajuste $clave está guardado con otro tipo; se usa el valor inicial", e)
			null
		}
		if (guardado != null && esquema.textoValido(clave, guardado)) return guardado
		return if (clave == Claves.IDIOMA) idiomaDelSistema() else esquema.textoInicial(clave)
	}

	fun fijarTexto(clave: String, valor: String) {
		if (!esquema.textoValido(clave, valor)) return
		val cambiaLaVoz = clave == Claves.PERSONAJE && valor != texto(Claves.PERSONAJE)
		ajustes.edit {
			putString(clave, valor)
			// Como IBMTTS al cambiar de variante: tono, entonación, tamaño de cabeza, rugosidad y soplo
			// pasan a ser los propios de la voz nueva
			if (cambiaLaVoz) {
				for ((ajuste, v) in Escala.absolutosDe(esquema.rasgosDe(valor))) if (esquema.esNumerico(ajuste)) putInt(ajuste, v)
			}
		}
		if (clave == Claves.PERSONAJE) for (motor in Motor.vivos) aplicarParametros(motor)
	}

	/** Idioma predeterminado del usuario (código del motor, «es-ES»). */
	fun idiomaPredeterminado(): String = texto(Claves.IDIOMA)

	/** El idioma elegido en la app, o null si sigue al del sistema. */
	fun idiomaElegido(): String? = if (ajustes.contains(Claves.IDIOMA)) idiomaPredeterminado() else null

	/** Personaje que el usuario quiere para un idioma: el preferido de ese idioma o, si no eligió, el general. */
	fun personajePara(idioma: String): String = texto(Claves.personajeDe(idioma)).ifEmpty { texto(Claves.PERSONAJE) }

	// --- Diccionario ---------------------------------------------------------------

	fun diccionario(): List<Entrada> {
		entradas?.let { return it }
		val leidas = Diccionario.analizar(varios.getString(CLAVE_DICCIONARIO, ""))
		entradas = leidas
		return leidas
	}

	fun guardarDiccionario(nuevas: List<Entrada>) {
		entradas = nuevas
		val contenido = Diccionario.formatear(nuevas)
		varios.edit { putString(CLAVE_DICCIONARIO, contenido) }
		for (motor in Motor.vivos) motor.fijarDiccionario(contenido)
	}

	// --- Conjuntos de ajustes ------------------------------------------------------

	/** Todos los ajustes actuales. */
	fun instantanea(): Perfil {
		val numeros = esquema.numericos.keys.associateWith { numero(it) }
		val textos = LinkedHashMap<String, String>()
		textos[Claves.IDIOMA] = texto(Claves.IDIOMA)
		textos[Claves.PERSONAJE] = texto(Claves.PERSONAJE)
		for (idioma in esquema.idiomas) textos[Claves.personajeDe(idioma)] = texto(Claves.personajeDe(idioma))
		return Perfil(numeros, textos)
	}

	/**
	 * Aplica un conjunto de ajustes. Con [sustituir], lo que el conjunto no
	 * trae vuelve a su valor de fábrica (importar una copia); sin él, se
	 * queda como está (cargar un perfil).
	 */
	fun restaurar(perfil: Perfil, sustituir: Boolean) {
		val limpio = esquema.sanear(perfil)
		ajustes.edit {
			if (sustituir) clear()
			for ((clave, valor) in limpio.numeros) putInt(clave, valor)
			for ((clave, valor) in limpio.textos) putString(clave, valor)
		}
		for (motor in Motor.vivos) aplicarParametros(motor)
	}

	/** Vuelve a los valores de fábrica. No toca el diccionario ni los perfiles. */
	fun restablecer() {
		ajustes.edit { clear() }
		for (motor in Motor.vivos) aplicarParametros(motor)
	}

	/** Devuelve a su valor inicial solo los ajustes [claves] (los de una pantalla). */
	fun restablecer(claves: Collection<String>) {
		ajustes.edit { for (clave in claves) remove(clave) }
		for (motor in Motor.vivos) aplicarParametros(motor)
	}

	/** Valor inicial de un ajuste numérico. */
	fun inicial(clave: String): Int = esquema.numericos[clave]?.defecto ?: 0

	// --- Perfiles ------------------------------------------------------------------

	/** Los perfiles guardados, ordenados por nombre. */
	fun perfiles(): Map<String, Perfil> {
		val resultado = sortedMapOf<String, Perfil>(String.CASE_INSENSITIVE_ORDER.thenBy { it })
		for ((nombre, valor) in guardados.all) {
			if (valor !is String) continue
			try {
				resultado[nombre] = esquema.sanear(Perfil.deJson(JSONObject(valor)))
			} catch (e: JSONException) {
				Log.e(ETIQUETA, "El perfil «$nombre» está dañado y se ignora", e)
			}
		}
		return resultado
	}

	fun existePerfil(nombre: String): Boolean = guardados.contains(nombre)

	fun guardarPerfil(nombre: String, perfil: Perfil) {
		guardados.edit { putString(nombre, esquema.sanear(perfil).aJson().toString()) }
	}

	fun borrarPerfil(nombre: String) {
		guardados.edit { remove(nombre) }
	}

	/** Cambia el nombre de un perfil. Devuelve false si no existe o el nombre nuevo ya está en uso. */
	fun renombrarPerfil(anterior: String, nuevo: String): Boolean {
		val contenido = try {
			guardados.getString(anterior, null)
		} catch (e: ClassCastException) {
			Log.e(ETIQUETA, "El perfil «$anterior» no es un perfil válido", e)
			null
		} ?: return false
		if (anterior == nuevo) return true
		if (guardados.contains(nuevo)) return false
		guardados.edit {
			remove(anterior)
			putString(nuevo, contenido)
		}
		return true
	}

	// --- Copia de toda la configuración --------------------------------------------

	fun copia(): Copia.Contenido = Copia.Contenido(instantanea(), diccionario(), perfiles())

	/** Sustituye ajustes, diccionario y perfiles por los de una copia. */
	fun restaurarCopia(contenido: Copia.Contenido) {
		restaurar(contenido.ajustes, sustituir = true)
		guardarDiccionario(contenido.diccionario)
		guardados.edit {
			clear()
			for ((nombre, perfil) in contenido.perfiles) putString(nombre, esquema.sanear(perfil).aJson().toString())
		}
	}

	// --- Motores -------------------------------------------------------------------

	/**
	 * Lleva al motor los ajustes de la app, traducidos a su escala ([Escala]).
	 * Los valores absolutos se calculan respecto a la voz elegida por el
	 * usuario: con ella suenan exactamente como dicen los números, y otra voz
	 * que pida una aplicación conserva su carácter con el mismo desplazamiento.
	 */
	private fun aplicarParametros(motor: Motor) {
		val rasgos = esquema.rasgosDe(texto(Claves.PERSONAJE))
		for (p in esquema.delMotor) motor.fijarParametro(p.id, Escala.valorDelMotor(p, ::numero, rasgos))
	}

	/** Ritmo con el que habla el motor ahora mismo (1 = normal), sin contar lo que pida el sistema. */
	fun ritmo(): Double = Escala.ritmo(Escala.velocidadDelMotor(numero(Claves.VELOCIDAD), activo(Claves.POTENCIADOR)))

	/** Deja un motor con todos los ajustes del usuario (parámetros y diccionario). */
	fun aplicarTodo(motor: Motor) {
		aplicarParametros(motor)
		motor.fijarDiccionario(Diccionario.formatear(diccionario()))
	}

	// --- Perfiles de ejemplo -------------------------------------------------------

	private fun crearPerfilesDeEjemplo(contexto: Context) {
		fun ejemplo(nombre: Int, numeros: Map<String, Int>, conVoz: Boolean = false) {
			val titulo = contexto.getString(nombre)
			// Solo los ajustes que este motor tiene de verdad
			val validos = numeros.filterKeys { it in esquema.numericos }
			// El perfil del autor fija también su voz y su idioma (español de España)
			val textos = LinkedHashMap<String, String>()
			if (conVoz && esquema.personajeInicial.isNotEmpty()) textos[Claves.PERSONAJE] = esquema.personajeInicial
			if (conVoz && Esquema.IDIOMA_DE_RESERVA in esquema.idiomas) textos[Claves.IDIOMA] = Esquema.IDIOMA_DE_RESERVA
			if (!guardados.contains(titulo)) guardarPerfil(titulo, Perfil(validos, textos))
		}
		// Los valores del autor en IBMTTS (Eloquence) con NVDA: son también los iniciales de la app.
		// Lleva la voz, porque el tono y el timbre son valores absolutos pensados para ella, y el idioma.
		ejemplo(R.string.perfil_eloquence, esquema.parametros.associate { it.clave to it.defecto }, conVoz = true)
		// Los demás no tocan la voz ni su timbre: solo ritmo, pausas y lectura.
		// Velocidad en la escala de la app: 10 es el ritmo de una conversación; 55, unas tres veces más.
		ejemplo(
			R.string.perfil_principiante,
			mapOf(
				"velocidad" to 10, "potenciador" to 0, "modo_pausas" to Escala.PAUSAS_PERSONALIZADAS, "pausa_frase_ms" to 600, "pausa_coma_ms" to 200,
				"claridad" to 65, "enfasis" to 60, "puntuacion" to 1,
			),
		)
		ejemplo(
			R.string.perfil_lectura,
			mapOf(
				"velocidad" to 25, "potenciador" to 0, "modo_pausas" to Escala.PAUSAS_PERSONALIZADAS, "pausa_frase_ms" to 450, "pausa_coma_ms" to 150,
				"puntuacion" to 0, "lectura_emojis" to Escala.EMOJIS_NO_LEER, "abreviaturas" to 1,
			),
		)
		ejemplo(
			R.string.perfil_navegacion,
			mapOf("velocidad" to 70, "potenciador" to 0, "modo_pausas" to Escala.PAUSAS_ACORTAR_TODAS, "claridad" to 70, "brillo" to 55),
		)
		ejemplo(
			R.string.perfil_programacion,
			mapOf(
				"velocidad" to 45, "potenciador" to 0, "modo_pausas" to Escala.PAUSAS_ACORTAR_FINAL, "claridad" to 65,
				"puntuacion" to 3, "numeros" to 0, "abreviaturas" to 0, "repeticiones" to 1,
			),
		)
	}
}

/**
 * Puente entre las pantallas de ajustes (androidx.preference) y el [Almacen]:
 * los interruptores guardan 0 o 1 y las listas de valores numéricos guardan
 * el número, de modo que todo lo numérico tiene un solo tipo y cada cambio se
 * aplica al motor en el acto.
 */
object AlmacenPreferencias : PreferenceDataStore() {
	override fun getInt(key: String, defValue: Int): Int = Almacen.numero(key)

	override fun putInt(key: String, value: Int) = Almacen.fijarNumero(key, value)

	override fun getBoolean(key: String, defValue: Boolean): Boolean = Almacen.activo(key)

	override fun putBoolean(key: String, value: Boolean) = Almacen.fijarNumero(key, if (value) 1 else 0)

	override fun getString(key: String, defValue: String?): String? =
		if (Almacen.esquema.esNumerico(key)) Almacen.numero(key).toString() else Almacen.texto(key)

	override fun putString(key: String, value: String?) {
		if (Almacen.esquema.esNumerico(key)) {
			value?.trim()?.toIntOrNull()?.let { Almacen.fijarNumero(key, it) }
		} else {
			Almacen.fijarTexto(key, value.orEmpty())
		}
	}
}
