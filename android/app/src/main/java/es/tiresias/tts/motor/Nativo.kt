// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.motor

import android.util.Log
import androidx.annotation.Keep

/**
 * Recibe el sonido que produce el motor. La biblioteca nativa llama a estos
 * métodos POR NOMBRE y firma («audio([BI)Z» y «marca(I)V»): no los renombres.
 */
@Keep
interface Receptor {
	/** PCM de 16 bits, mono, little-endian: los primeros [cantidad] octetos de [datos]. Devuelve false para abortar. */
	fun audio(datos: ByteArray, cantidad: Int): Boolean

	/** Se ha alcanzado la marca de índice [indice] (orden ESC{i=N} del texto). */
	fun marca(indice: Int)
}

/**
 * Puente JNI con la biblioteca nativa libtiresias.so (núcleo en Rust,
 * nucleo/src/android.rs). Los nombres y las firmas deben coincidir
 * EXACTAMENTE con las funciones Java_es_tiresias_tts_motor_Nativo_* de ese
 * fichero. No uses esta clase directamente: usa [Motor].
 */
@Keep
object Nativo {
	private const val ETIQUETA = "TiresiasNativo"

	/** false si la biblioteca no se pudo cargar: entonces no se puede llamar a ninguna función. */
	@JvmField
	val disponible: Boolean = try {
		System.loadLibrary("tiresias")
		true
	} catch (e: UnsatisfiedLinkError) {
		Log.e(ETIQUETA, "No se pudo cargar la biblioteca nativa libtiresias.so", e)
		false
	} catch (e: SecurityException) {
		Log.e(ETIQUETA, "No se permite cargar la biblioteca nativa libtiresias.so", e)
		false
	}

	/** Crea un motor; devuelve su asa (0 si falla). */
	@JvmStatic external fun crear(): Long

	/** Destruye un motor. No debe haber ninguna síntesis en curso. */
	@JvmStatic external fun destruir(asa: Long)

	@JvmStatic external fun version(): String?

	@JvmStatic external fun fijarParametro(asa: Long, id: Int, valor: Int): Boolean

	/** -1 si el parámetro no existe. */
	@JvmStatic external fun leerParametro(asa: Long, id: Int): Int

	@JvmStatic external fun fijarVoz(asa: Long, id: String): Boolean

	@JvmStatic external fun fijarIdioma(asa: Long, codigo: String): Boolean

	@JvmStatic external fun idiomaDisponible(codigo: String): Boolean

	/** Código del idioma del motor que atendería [codigo] («es-VE» → la variante más cercana), o null si no hay ninguno. */
	@JvmStatic external fun resolverIdioma(codigo: String): String?

	/** Frecuencia de muestreo efectiva en Hz. */
	@JvmStatic external fun frecuencia(asa: Long): Int

	@JvmStatic external fun modoCaracter(asa: Long, activo: Boolean)

	/** Carga el diccionario («palabra=texto» por línea); devuelve el número de entradas aceptadas. */
	@JvmStatic external fun diccionario(asa: Long, contenido: String): Int

	/** Texto de muestra en el idioma configurado en el motor. */
	@JvmStatic external fun muestra(asa: Long): String?

	/** Una voz por línea: «id TAB nombre TAB descripción en español TAB en inglés». */
	@JvmStatic external fun voces(): String?

	/**
	 * Rasgo propio de la voz número [indice] (el orden de [voces]): 0 género, 1 tamaño de cabeza,
	 * 2 tono, 3 inflexión, 4 rugosidad, 5 soplo. De 0 a 100; -1 si no existe.
	 */
	@JvmStatic external fun vozRasgo(indice: Int, rasgo: Int): Int

	/** Un idioma por línea: «código TAB nombre en español TAB nombre en inglés». */
	@JvmStatic external fun idiomas(): String?

	/** Un parámetro por línea: «id TAB clave TAB mínimo TAB máximo TAB inicial». */
	@JvmStatic external fun parametros(): String?

	/** Interrumpe la síntesis en curso. Se puede llamar desde cualquier hilo. */
	@JvmStatic external fun detener(asa: Long)

	/** Sintetiza [texto]. Devuelve 0 si terminó, 1 si se canceló y un número negativo si falló. */
	@JvmStatic external fun sintetizar(asa: Long, texto: String, receptor: Receptor): Int
}
