// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.actualizaciones

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.os.Build
import android.os.SystemClock
import android.provider.Settings
import android.text.format.Formatter
import android.util.Log
import android.view.View
import android.widget.LinearLayout
import android.widget.TextView
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import androidx.core.content.edit
import androidx.core.net.toUri
import androidx.lifecycle.lifecycleScope
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import com.google.android.material.progressindicator.LinearProgressIndicator
import es.tiresias.tts.BuildConfig
import es.tiresias.tts.R
import es.tiresias.tts.accesibilidad.avisar
import es.tiresias.tts.accesibilidad.conEspera
import es.tiresias.tts.accesibilidad.dp
import es.tiresias.tts.accesibilidad.mensaje
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import org.json.JSONException
import java.io.File
import java.io.IOException

/**
 * Lo que se ve de las actualizaciones: la búsqueda al abrir la app (como mucho
 * cada seis horas) o a mano, el aviso con las novedades, la descarga con su
 * progreso y el paso al instalador de Android.
 *
 * Se crea al construir la actividad: registra el regreso desde el permiso
 * «Instalar aplicaciones desconocidas».
 */
class GestorActualizaciones(private val actividad: AppCompatActivity) {

	private val guardado by lazy { preferencias(actividad) }
	private val enEspanol: Boolean get() = actividad.resources.getBoolean(R.bool.interfaz_en_espanol)
	private var buscando: Job? = null
	private var descarga: Job? = null

	/** APK descargado que espera al permiso de instalar. */
	private var pendiente: File? = null

	private val permisoInstalar = actividad.registerForActivityResult(ActivityResultContracts.StartActivityForResult()) {
		val apk = pendiente ?: return@registerForActivityResult
		if (puedeInstalar()) instalar(apk) else decir(actividad.getString(R.string.act_sin_permiso))
	}

	private fun decir(texto: String) = actividad.mensaje(actividad.getString(R.string.act_titulo), texto)

	/** Al abrir la app: avisa si se acaba de actualizar y, si toca, busca sin molestar. */
	fun alIniciar() {
		val anterior = guardado.getInt(CLAVE_ANTERIOR, 0)
		if (anterior != BuildConfig.VERSION_CODE) {
			guardado.edit { putInt(CLAVE_ANTERIOR, BuildConfig.VERSION_CODE) }
			if (anterior in 1 until BuildConfig.VERSION_CODE) {
				actividad.avisar(actividad.getString(R.string.act_actualizada, BuildConfig.VERSION_NAME))
				Actualizador.limpiar(actividad)
			}
		}
		val pasado = System.currentTimeMillis() - guardado.getLong(CLAVE_ULTIMA, 0L)
		if (!automatica(actividad) || pasado in 0 until CADA_MS || buscando?.isActive == true) return
		buscando = actividad.lifecycleScope.launch {
			try {
				val v = Actualizador.versionPublicada(enEspanol)
				anotarBusqueda()
				if (Actualizador.esNueva(v) && v.version != guardado.getString(CLAVE_OMITIDA, null)) ofrecer(v, conOmitir = true)
			} catch (e: CancellationException) {
				throw e
			} catch (e: Exception) {
				// Nadie la ha pedido: sin conexión no se molesta
				Log.w(ETIQUETA, "No se pudo buscar una versión nueva", e)
			}
		}
	}

	/** «Buscar actualizaciones ahora». */
	fun buscarAhora() {
		if (descarga?.isActive == true) return
		buscando?.cancel()
		buscando = actividad.lifecycleScope.launch {
			try {
				val v = actividad.conEspera(actividad.getString(R.string.act_titulo), actividad.getString(R.string.act_buscando)) {
					Actualizador.versionPublicada(enEspanol)
				}
				anotarBusqueda()
				if (Actualizador.esNueva(v)) ofrecer(v, conOmitir = false) else decir(actividad.getString(R.string.act_al_dia, BuildConfig.VERSION_NAME))
			} catch (e: CancellationException) {
				throw e
			} catch (e: Exception) {
				Log.e(ETIQUETA, "No se pudo buscar una versión nueva", e)
				decir(actividad.getString(R.string.act_error_buscar, motivo(e)))
			}
		}
	}

	private fun anotarBusqueda() = guardado.edit { putLong(CLAVE_ULTIMA, System.currentTimeMillis()) }

	/** Por qué ha fallado, en lenguaje claro. */
	private fun motivo(e: Exception): String = actividad.getString(
		when (e) {
			is FalloActualizacion -> e.texto
			is IOException -> R.string.act_sin_conexion
			is JSONException -> R.string.act_respuesta_no_valida
			else -> R.string.act_inesperado
		},
	)

	private fun tamano(octetos: Long): String = Formatter.formatShortFileSize(actividad, octetos)

	private fun ofrecer(v: VersionPublicada, conOmitir: Boolean) {
		if (actividad.isFinishing) return
		val texto = buildString {
			append(actividad.getString(R.string.act_texto, BuildConfig.VERSION_NAME, v.version, tamano(v.tamano)))
			if (v.notas.isNotEmpty()) append("\n\n").append(actividad.getString(R.string.act_novedades)).append("\n").append(v.notas)
		}
		val dialogo = MaterialAlertDialogBuilder(actividad)
			.setTitle(actividad.getString(R.string.act_disponible, v.version))
			.setMessage(texto)
			.setPositiveButton(R.string.act_actualizar) { _, _ -> descargar(v) }
			.setNegativeButton(R.string.act_mas_tarde, null)
		if (conOmitir) dialogo.setNeutralButton(R.string.act_omitir) { _, _ -> guardado.edit { putString(CLAVE_OMITIDA, v.version) } }
		dialogo.show()
	}

	private fun descargar(v: VersionPublicada) {
		val margen = dp(actividad, 24)
		val estado = TextView(actividad).apply {
			text = actividad.getString(R.string.act_conectando)
			// El porcentaje cambia sin parar: no se anuncia, TalkBack lo lee al tocarlo
			accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_NONE
			setTextAppearance(com.google.android.material.R.style.TextAppearance_Material3_BodyLarge)
		}
		val barra = LinearProgressIndicator(actividad).apply {
			max = 100
			isIndeterminate = true
			importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
		}
		val vista = LinearLayout(actividad).apply {
			orientation = LinearLayout.VERTICAL
			setPadding(margen, margen / 2, margen, 0)
			addView(estado)
			addView(
				barra,
				LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT).apply { topMargin = margen / 2 },
			)
		}
		val dialogo = MaterialAlertDialogBuilder(actividad)
			.setTitle(actividad.getString(R.string.act_descargando, v.version))
			.setView(vista)
			.setCancelable(false)
			.setNegativeButton(R.string.cancelar) { _, _ -> descarga?.cancel() }
			.show()
		var refresco = 0L
		descarga = actividad.lifecycleScope.launch {
			try {
				val apk = Actualizador.descargar(actividad, v) { leidos, total ->
					val ahora = SystemClock.uptimeMillis()
					if (ahora - refresco >= 300 || leidos == total) {
						refresco = ahora
						actividad.runOnUiThread {
							val parte = (leidos * 100 / total).toInt()
							barra.isIndeterminate = false
							barra.progress = parte
							estado.text = actividad.getString(R.string.act_progreso, parte, tamano(leidos), tamano(total))
						}
					}
				}
				dialogo.dismiss()
				prepararInstalacion(apk)
			} catch (e: CancellationException) {
				dialogo.dismiss()
				if (!actividad.isDestroyed) actividad.avisar(actividad.getString(R.string.act_cancelada))
				throw e
			} catch (e: Exception) {
				Log.e(ETIQUETA, "No se pudo descargar la actualización", e)
				dialogo.dismiss()
				decir(actividad.getString(R.string.act_error_actualizar, motivo(e)))
			}
		}
	}

	private fun puedeInstalar(): Boolean = Build.VERSION.SDK_INT < Build.VERSION_CODES.O || actividad.packageManager.canRequestPackageInstalls()

	/** Desde Android 8 hay que permitir una vez que la app instale aplicaciones. */
	private fun prepararInstalacion(apk: File) {
		if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O || puedeInstalar()) return instalar(apk)
		pendiente = apk
		MaterialAlertDialogBuilder(actividad)
			.setTitle(R.string.act_titulo)
			.setMessage(R.string.act_pedir_permiso)
			.setPositiveButton(R.string.act_abrir_ajustes) { _, _ ->
				try {
					permisoInstalar.launch(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, "package:${actividad.packageName}".toUri()))
				} catch (e: ActivityNotFoundException) {
					Log.e(ETIQUETA, "Este dispositivo no tiene la pantalla del permiso", e)
					decir(actividad.getString(R.string.act_sin_permiso))
				}
			}
			.setNegativeButton(R.string.cancelar, null)
			.show()
	}

	private fun instalar(apk: File) {
		pendiente = null
		val uri = FileProvider.getUriForFile(actividad, "${actividad.packageName}.ficheros", apk)
		val intento = Intent(Intent.ACTION_VIEW)
			.setDataAndType(uri, "application/vnd.android.package-archive")
			.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
		try {
			actividad.startActivity(intento)
		} catch (e: ActivityNotFoundException) {
			Log.e(ETIQUETA, "No hay instalador de aplicaciones", e)
			decir(actividad.getString(R.string.act_error_actualizar, actividad.getString(R.string.act_sin_instalador)))
		}
	}

	companion object {
		private const val ETIQUETA = "TiresiasActualizador"
		private const val CADA_MS = 6 * 60 * 60 * 1000L
		private const val CLAVE_AUTOMATICA = "buscar_al_abrir"
		private const val CLAVE_ULTIMA = "ultima_busqueda"
		private const val CLAVE_OMITIDA = "version_omitida"
		private const val CLAVE_ANTERIOR = "version_anterior"

		private fun preferencias(contexto: Context): SharedPreferences = contexto.getSharedPreferences("actualizaciones", Context.MODE_PRIVATE)

		/** Si se busca al abrir la app. No es un ajuste de la voz: no va en los perfiles ni en las copias. */
		fun automatica(contexto: Context): Boolean = preferencias(contexto).getBoolean(CLAVE_AUTOMATICA, true)

		fun fijarAutomatica(contexto: Context, si: Boolean) = preferencias(contexto).edit { putBoolean(CLAVE_AUTOMATICA, si) }
	}
}
