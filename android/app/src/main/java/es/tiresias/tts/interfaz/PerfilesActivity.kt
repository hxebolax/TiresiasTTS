// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.interfaz

import android.content.ActivityNotFoundException
import android.net.Uri
import android.os.Bundle
import android.util.Log
import android.view.Menu
import android.view.MenuItem
import android.view.View
import android.widget.Button
import android.widget.TextView
import androidx.activity.result.contract.ActivityResultContracts
import androidx.lifecycle.lifecycleScope
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import es.tiresias.tts.R
import es.tiresias.tts.accesibilidad.avisar
import es.tiresias.tts.accesibilidad.conEspera
import es.tiresias.tts.accesibilidad.confirmar
import es.tiresias.tts.accesibilidad.mensaje
import es.tiresias.tts.accesibilidad.pedirTexto
import es.tiresias.tts.accesibilidad.sinFocoPropio
import es.tiresias.tts.datos.Almacen
import es.tiresias.tts.datos.Claves
import es.tiresias.tts.datos.Copia
import es.tiresias.tts.datos.Perfil
import es.tiresias.tts.motor.Motor
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import java.io.IOException

/**
 * Perfiles (conjuntos de ajustes con nombre) y copia de seguridad: guardar la
 * configuración actual, cargar, renombrar y borrar perfiles; exportar e
 * importar toda la configuración a un fichero JSON; y volver a los valores de
 * fábrica.
 */
class PerfilesActivity : ActividadBase() {

	private val adaptador = AdaptadorFilas()
	private lateinit var vacio: TextView

	private val importar = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri -> if (uri != null) importarDe(uri) }
	private val exportar = registerForActivityResult(ActivityResultContracts.CreateDocument("application/json")) { uri -> if (uri != null) exportarA(uri) }

	override fun onCreate(estado: Bundle?) {
		super.onCreate(estado)
		montar(R.layout.actividad_lista, getString(R.string.seccion_perfiles))
		vacio = findViewById(R.id.texto_vacio)
		vacio.setText(R.string.perfiles_vacio)
		findViewById<TextView>(R.id.titulo_lista).setText(R.string.perfiles_guardados)
		findViewById<Button>(R.id.boton_principal).apply {
			setText(R.string.guardar_perfil)
			setOnClickListener { pedirNombreParaGuardar() }
		}
		findViewById<RecyclerView>(R.id.lista).apply {
			layoutManager = LinearLayoutManager(this@PerfilesActivity)
			adapter = adaptador
			sinFocoPropio()
		}
		refrescar()
	}

	private fun refrescar() {
		val perfiles = Almacen.perfiles()
		vacio.visibility = if (perfiles.isEmpty()) View.VISIBLE else View.GONE
		adaptador.poner(
			perfiles.map { (nombre, perfil) ->
				Fila(
					nombre,
					nombre,
					detalle(perfil),
					listOf(
						getString(R.string.cargar_perfil) to { cargar(nombre, perfil) },
						getString(R.string.renombrar_perfil) to { pedirNombreNuevo(nombre) },
						getString(R.string.borrar_x, nombre) to { pedirBorrar(nombre) },
					),
				)
			},
		)
	}

	/** Lo más característico del perfil, para distinguirlos de un vistazo (o de una frase). */
	private fun detalle(perfil: Perfil): String {
		val velocidad = perfil.numeros[Claves.VELOCIDAD]
		val personaje = perfil.textos[Claves.PERSONAJE]?.let { id -> Motor.personajes.firstOrNull { it.id == id }?.nombre }
		return when {
			velocidad != null && personaje != null -> getString(R.string.perfil_detalle_voz, velocidad, personaje)
			velocidad != null -> getString(R.string.perfil_detalle, velocidad)
			else -> ""
		}
	}

	// --- Perfiles ------------------------------------------------------------------

	private fun nombreValido(nombre: String): Boolean {
		if (nombre.isEmpty() || nombre.length > Copia.MAX_NOMBRE) {
			mensaje(getString(R.string.error_titulo), getString(R.string.error_nombre_perfil, Copia.MAX_NOMBRE))
			return false
		}
		return true
	}

	private fun pedirNombreParaGuardar() {
		pedirTexto(getString(R.string.guardar_perfil), getString(R.string.nombre_del_perfil)) { nombre ->
			if (!nombreValido(nombre)) return@pedirTexto
			if (Almacen.existePerfil(nombre)) {
				confirmar(getString(R.string.confirmar_sustituir_perfil, nombre), getString(R.string.sustituir)) { guardar(nombre) }
			} else {
				guardar(nombre)
			}
		}
	}

	private fun guardar(nombre: String) {
		Almacen.guardarPerfil(nombre, Almacen.instantanea())
		refrescar()
		avisar(getString(R.string.perfil_guardado, nombre))
	}

	private fun cargar(nombre: String, perfil: Perfil) {
		Almacen.restaurar(perfil, sustituir = false)
		avisar(getString(R.string.perfil_cargado, nombre))
	}

	private fun pedirNombreNuevo(anterior: String) {
		pedirTexto(getString(R.string.renombrar_perfil), getString(R.string.nombre_del_perfil), inicial = anterior) { nuevo ->
			if (!nombreValido(nuevo) || nuevo == anterior) return@pedirTexto
			if (Almacen.renombrarPerfil(anterior, nuevo)) {
				refrescar()
				avisar(getString(R.string.perfil_renombrado, nuevo))
			} else {
				mensaje(getString(R.string.error_titulo), getString(R.string.error_perfil_repetido, nuevo))
			}
		}
	}

	private fun pedirBorrar(nombre: String) {
		confirmar(getString(R.string.confirmar_borrar_perfil, nombre), getString(R.string.borrar)) {
			Almacen.borrarPerfil(nombre)
			refrescar()
			avisar(getString(R.string.perfil_borrado, nombre))
		}
	}

	// --- Menú: copia de seguridad y valores de fábrica ------------------------------

	override fun onCreateOptionsMenu(menu: Menu): Boolean {
		menuInflater.inflate(R.menu.perfiles, menu)
		return true
	}

	override fun onOptionsItemSelected(elemento: MenuItem): Boolean = when (elemento.itemId) {
		R.id.menu_exportar_todo -> {
			lanzarSelector { exportar.launch(getString(R.string.nombre_fichero_configuracion)) }
			true
		}
		R.id.menu_importar_todo -> {
			lanzarSelector { importar.launch(arrayOf("application/json", "text/*", "application/octet-stream")) }
			true
		}
		R.id.menu_restablecer -> {
			confirmar(getString(R.string.confirmar_restablecer), getString(R.string.restablecer)) {
				Almacen.restablecer()
				avisar(getString(R.string.restablecido))
			}
			true
		}
		else -> super.onOptionsItemSelected(elemento)
	}

	private fun lanzarSelector(lanzar: () -> Unit) {
		try {
			lanzar()
		} catch (e: ActivityNotFoundException) {
			Log.e(ETIQUETA, "Este dispositivo no tiene selector de ficheros", e)
			mensaje(getString(R.string.error_titulo), getString(R.string.error_sin_selector))
		}
	}

	private fun exportarA(uri: Uri) {
		lifecycleScope.launch {
			try {
				val texto = Copia.aTexto(Almacen.copia())
				conEspera(getString(R.string.exportar_configuracion)) { escribirTexto(uri, texto) }
				mensaje(getString(R.string.exportar_configuracion), getString(R.string.configuracion_exportada))
			} catch (e: CancellationException) {
				throw e
			} catch (e: IOException) {
				Log.e(ETIQUETA, "No se pudo escribir la configuración en $uri", e)
				mensaje(getString(R.string.error_titulo), getString(R.string.error_escribir_fichero))
			} catch (e: SecurityException) {
				Log.e(ETIQUETA, "Sin acceso al fichero $uri", e)
				mensaje(getString(R.string.error_titulo), getString(R.string.error_escribir_fichero))
			}
		}
	}

	private fun importarDe(uri: Uri) {
		lifecycleScope.launch {
			try {
				val contenido = conEspera(getString(R.string.importar_configuracion)) { Copia.deTexto(leerTexto(uri, Copia.MAX_FICHERO)) }
				// Sustituye todo: se confirma antes, diciendo qué se va a perder
				confirmar(getString(R.string.confirmar_importar_configuracion), getString(R.string.importar)) {
					Almacen.restaurarCopia(contenido)
					refrescar()
					avisar(getString(R.string.configuracion_importada))
				}
			} catch (e: CancellationException) {
				throw e
			} catch (e: Copia.FormatoNoValido) {
				Log.e(ETIQUETA, "El fichero $uri no es una copia de la configuración", e)
				mensaje(getString(R.string.error_titulo), getString(R.string.error_formato_configuracion))
			} catch (e: IOException) {
				Log.e(ETIQUETA, "No se pudo leer la configuración de $uri", e)
				mensaje(getString(R.string.error_titulo), getString(R.string.error_leer_fichero))
			} catch (e: SecurityException) {
				Log.e(ETIQUETA, "Sin acceso al fichero $uri", e)
				mensaje(getString(R.string.error_titulo), getString(R.string.error_leer_fichero))
			}
		}
	}

	private companion object {
		const val ETIQUETA = "TiresiasPerfiles"
	}
}
