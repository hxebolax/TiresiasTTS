// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.actualizaciones

import android.content.Context
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.os.Build
import android.util.Log
import androidx.annotation.StringRes
import es.tiresias.tts.BuildConfig
import es.tiresias.tts.R
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest

/** Un fallo que se explica a la persona con el texto [texto]. */
class FalloActualizacion(@StringRes val texto: Int) : Exception()

/** La última versión publicada en GitHub. */
data class VersionPublicada(val version: String, val url: String, val archivo: String, val sha256: String, val tamano: Long, val notas: String)

/**
 * Actualizaciones de la app desde las versiones publicadas en GitHub:
 *
 * 1. Se lee la última versión y se compara con la instalada.
 * 2. Se descarga su APK a la caché de la app.
 * 3. Se comprueba que es el publicado (tamaño y SHA-256) y que es Tiresias,
 *    más nueva y firmada con la misma clave que la instalada. Android rechaza
 *    además cualquier APK con otra firma.
 * 4. El instalador del sistema pide la confirmación.
 */
object Actualizador {

	private const val PROYECTO = "hxebolax/TiresiasTTS"
	private const val API = "https://api.github.com/repos/$PROYECTO/releases/latest"
	private const val DESCARGAS = "https://github.com/$PROYECTO/releases/download/"

	/** Genérico: no dice nada de la persona ni de su teléfono. */
	private const val AGENTE = "Android-app-updater"
	private const val ESPERA_MS = 20_000

	/** Cortes seguidos sin avanzar antes de rendirse. */
	private const val REINTENTOS = 8
	private const val ETIQUETA = "TiresiasActualizador"

	/** Carpeta de la caché donde se descarga el APK (res/xml/ficheros_compartidos.xml). */
	fun carpeta(contexto: Context): File = File(contexto.cacheDir, "actualizaciones").apply { mkdirs() }

	fun limpiar(contexto: Context) {
		carpeta(contexto).listFiles()?.forEach { it.delete() }
	}

	private fun conexion(url: String): HttpURLConnection =
		(URL(url).openConnection() as HttpURLConnection).apply {
			connectTimeout = ESPERA_MS
			readTimeout = ESPERA_MS
			useCaches = false
			setRequestProperty("User-Agent", AGENTE)
			// Conexión nueva cada vez: una reutilizada que el servidor ya cerró corta la descarga
			setRequestProperty("Connection", "close")
		}

	/** «1.2.10» es mayor que «1.2.9»: compara número a número. */
	fun compararVersiones(a: String, b: String): Int {
		val x = Regex("\\d+").findAll(a).map { it.value.toInt() }.toList()
		val y = Regex("\\d+").findAll(b).map { it.value.toInt() }.toList()
		for (i in 0 until maxOf(x.size, y.size)) {
			val c = x.getOrElse(i) { 0 }.compareTo(y.getOrElse(i) { 0 })
			if (c != 0) return c
		}
		return 0
	}

	fun esNueva(v: VersionPublicada): Boolean = compararVersiones(v.version, BuildConfig.VERSION_NAME) > 0

	/** La última versión publicada, con un reintento si falla la red. */
	suspend fun versionPublicada(enEspanol: Boolean): VersionPublicada = withContext(Dispatchers.IO) {
		try {
			leer(enEspanol)
		} catch (e: IOException) {
			Log.w(ETIQUETA, "No se pudo leer la versión publicada", e)
			delay(1500)
			leer(enEspanol)
		}
	}

	private fun leer(enEspanol: Boolean): VersionPublicada {
		val c = conexion(API)
		c.setRequestProperty("Accept", "application/vnd.github+json")
		try {
			return when (c.responseCode) {
				200 -> analizar(c.inputStream.bufferedReader(Charsets.UTF_8).use { it.readText() }, enEspanol)
				404 -> throw FalloActualizacion(R.string.act_sin_versiones)
				403, 429 -> throw FalloActualizacion(R.string.act_limite)
				else -> throw FalloActualizacion(R.string.act_respuesta_no_valida)
			}
		} finally {
			c.disconnect()
		}
	}

	/** Lo que responde GitHub sobre su última versión. Solo vale un APK del propio proyecto y con su huella. */
	fun analizar(respuesta: String, enEspanol: Boolean): VersionPublicada {
		val o = JSONObject(respuesta)
		val version = o.optString("tag_name").removePrefix("v")
		if (!Regex("\\d{1,4}(\\.\\d{1,4}){1,3}").matches(version)) throw FalloActualizacion(R.string.act_respuesta_no_valida)
		val archivo = "TiresiasTTS-$version.apk"
		val adjuntos = o.optJSONArray("assets")
		val apk = (0 until (adjuntos?.length() ?: 0)).map { adjuntos!!.getJSONObject(it) }.firstOrNull { it.optString("name") == archivo }
			?: throw FalloActualizacion(R.string.act_sin_apk)
		val url = "${DESCARGAS}v$version/$archivo"
		val sha256 = apk.optString("digest").removePrefix("sha256:").lowercase()
		if (apk.optString("browser_download_url") != url || !Regex("[0-9a-f]{64}").matches(sha256)) {
			throw FalloActualizacion(R.string.act_respuesta_no_valida)
		}
		return VersionPublicada(version, url, archivo, sha256, apk.optLong("size", 0L), novedades(o.optString("body"), enEspanol))
	}

	/** El apartado «Qué cambia» de las notas, en el idioma de la app y sin marcas de formato. */
	fun novedades(notas: String, enEspanol: Boolean): String {
		val titulo = if (enEspanol) "## Qué cambia" else "## What changes"
		val lineas = notas.lines().map { it.trim() }
		val desde = lineas.indexOf(titulo)
		if (desde < 0) return ""
		return lineas.drop(desde + 1).takeWhile { !it.startsWith("## ") }
			.filter { it.isNotEmpty() }
			.joinToString("\n") { it.removePrefix("- ").replace("**", "").replace("`", "") }
	}

	/**
	 * Descarga el APK y lo comprueba. [progreso] (octetos, total) se llama
	 * desde el hilo de fondo. Devuelve el fichero listo para instalar.
	 */
	suspend fun descargar(contexto: Context, v: VersionPublicada, progreso: (Long, Long) -> Unit): File = withContext(Dispatchers.IO) {
		limpiar(contexto)
		val destino = File(carpeta(contexto), v.archivo)
		try {
			var leidos = 0L
			var intentos = 0
			// Si la conexión se corta (datos móviles, cambio de red), se sigue donde se quedó
			while (true) {
				ensureActive()
				val c = conexion(v.url)
				val alEmpezar = leidos
				if (leidos > 0) c.setRequestProperty("Range", "bytes=$leidos-")
				try {
					val codigo = c.responseCode
					if (codigo == 200) {
						leidos = 0 // lo manda entero: se empieza de nuevo
					} else if (codigo != 206 || leidos == 0L) {
						throw FalloActualizacion(R.string.act_respuesta_no_valida)
					}
					c.inputStream.use { entrada ->
						FileOutputStream(destino, leidos > 0).use { salida ->
							val bufer = ByteArray(64 * 1024)
							while (true) {
								ensureActive()
								val n = entrada.read(bufer)
								if (n < 0) break
								leidos += n
								if (leidos > v.tamano) throw FalloActualizacion(R.string.act_no_coincide)
								salida.write(bufer, 0, n)
								progreso(leidos, v.tamano)
							}
						}
					}
					if (leidos < v.tamano) throw IOException("Faltan ${v.tamano - leidos} octetos")
					break
				} catch (e: IOException) {
					Log.w(ETIQUETA, "Descarga cortada en $leidos de ${v.tamano} octetos", e)
					if (leidos > alEmpezar) intentos = 0
					if (++intentos > REINTENTOS) throw FalloActualizacion(R.string.act_cortes)
					delay(2000L * minOf(intentos, 5))
				} finally {
					c.disconnect()
				}
			}
			if (sha256(destino) != v.sha256) throw FalloActualizacion(R.string.act_no_coincide)
			comprobarApk(contexto, destino)
			destino
		} catch (e: Exception) {
			destino.delete()
			throw e
		}
	}

	private fun sha256(archivo: File): String {
		val resumen = MessageDigest.getInstance("SHA-256")
		archivo.inputStream().use { entrada ->
			val bufer = ByteArray(1024 * 1024)
			while (true) {
				val n = entrada.read(bufer)
				if (n < 0) break
				resumen.update(bufer, 0, n)
			}
		}
		return hexadecimal(resumen.digest())
	}

	private fun hexadecimal(datos: ByteArray): String = datos.joinToString("") { "%02x".format(it) }

	/** El APK debe ser Tiresias, más nueva y con la misma firma que la instalada. */
	private fun comprobarApk(contexto: Context, apk: File) {
		val pm = contexto.packageManager
		val banderas = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
			PackageManager.GET_SIGNING_CERTIFICATES
		} else {
			@Suppress("DEPRECATION")
			PackageManager.GET_SIGNATURES
		}
		val nueva = pm.getPackageArchiveInfo(apk.absolutePath, banderas) ?: throw FalloActualizacion(R.string.act_no_coincide)
		val codigo = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
			nueva.longVersionCode
		} else {
			@Suppress("DEPRECATION")
			nueva.versionCode.toLong()
		}
		if (nueva.packageName != contexto.packageName || codigo <= BuildConfig.VERSION_CODE) throw FalloActualizacion(R.string.act_no_coincide)
		val firmasNuevas = firmas(nueva)
		// Si el sistema no da las firmas del fichero, el instalador las comprobará igualmente
		if (firmasNuevas.isNotEmpty() && firmasNuevas.intersect(firmas(pm.getPackageInfo(contexto.packageName, banderas))).isEmpty()) {
			throw FalloActualizacion(R.string.act_otra_firma)
		}
	}

	private fun firmas(info: PackageInfo): Set<String> {
		val lista = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
			info.signingInfo?.let { if (it.hasMultipleSigners()) it.apkContentsSigners else it.signingCertificateHistory }
		} else {
			@Suppress("DEPRECATION")
			info.signatures
		}
		return lista.orEmpty().map { hexadecimal(MessageDigest.getInstance("SHA-256").digest(it.toByteArray())) }.toSet()
	}
}
