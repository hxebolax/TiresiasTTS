// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.interfaz

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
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
import com.google.android.material.textfield.TextInputEditText
import com.google.android.material.textfield.TextInputLayout
import es.tiresias.tts.R
import es.tiresias.tts.accesibilidad.avisar
import es.tiresias.tts.accesibilidad.conEspera
import es.tiresias.tts.accesibilidad.confirmar
import es.tiresias.tts.accesibilidad.mensaje
import es.tiresias.tts.accesibilidad.sinFocoPropio
import es.tiresias.tts.datos.Almacen
import es.tiresias.tts.datos.Diccionario
import es.tiresias.tts.datos.Entrada
import es.tiresias.tts.motor.Reproductor
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import java.io.IOException

/**
 * Diccionario de pronunciación: palabras que la voz debe decir de otra
 * manera. Se puede añadir, editar, borrar y probar cada entrada, e importar y
 * exportar el diccionario entero a un fichero de texto con el selector del
 * sistema (sin permisos).
 */
class DiccionarioActivity : ActividadBase() {

	private val adaptador = AdaptadorFilas()
	private lateinit var vacio: TextView

	private val importar = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri -> if (uri != null) importarDe(uri) }
	private val exportar = registerForActivityResult(ActivityResultContracts.CreateDocument("text/plain")) { uri -> if (uri != null) exportarA(uri) }

	override fun onCreate(estado: Bundle?) {
		super.onCreate(estado)
		montar(R.layout.actividad_lista, getString(R.string.seccion_diccionario))
		vacio = findViewById(R.id.texto_vacio)
		vacio.setText(R.string.diccionario_vacio)
		findViewById<TextView>(R.id.titulo_lista).setText(R.string.diccionario_entradas)
		findViewById<Button>(R.id.boton_principal).apply {
			setText(R.string.anadir_entrada)
			setOnClickListener { startActivity(EntradaActivity.intencion(this@DiccionarioActivity, null)) }
		}
		findViewById<RecyclerView>(R.id.lista).apply {
			layoutManager = LinearLayoutManager(this@DiccionarioActivity)
			adapter = adaptador
			sinFocoPropio()
		}
	}

	override fun onStart() {
		super.onStart()
		// Al volver de añadir o editar una entrada, la lista se pone al día
		refrescar()
	}

	private fun refrescar() {
		val entradas = Almacen.diccionario()
		vacio.visibility = if (entradas.isEmpty()) View.VISIBLE else View.GONE
		adaptador.poner(
			entradas.map { entrada ->
				Fila(
					entrada.palabra,
					entrada.palabra,
					getString(R.string.se_dice_x, entrada.seDice),
					listOf(
						getString(R.string.editar_entrada) to { startActivity(EntradaActivity.intencion(this, entrada.palabra)) },
						getString(R.string.probar_entrada) to { Reproductor.decir(entrada.palabra) },
						getString(R.string.borrar_x, entrada.palabra) to { pedirBorrar(entrada) },
					),
				)
			},
		)
	}

	private fun pedirBorrar(entrada: Entrada) {
		confirmar(getString(R.string.confirmar_borrar_entrada, entrada.palabra), getString(R.string.borrar)) {
			Almacen.guardarDiccionario(Diccionario.quitar(Almacen.diccionario(), entrada.palabra))
			refrescar()
			avisar(getString(R.string.entrada_borrada, entrada.palabra))
		}
	}

	// --- Menú: importar y exportar --------------------------------------------------

	override fun onCreateOptionsMenu(menu: Menu): Boolean {
		menuInflater.inflate(R.menu.diccionario, menu)
		return true
	}

	override fun onOptionsItemSelected(elemento: MenuItem): Boolean = when (elemento.itemId) {
		R.id.menu_importar -> {
			lanzarSelector { importar.launch(arrayOf("text/*", "application/octet-stream")) }
			true
		}
		R.id.menu_exportar -> {
			if (Almacen.diccionario().isEmpty()) {
				mensaje(getString(R.string.exportar_diccionario), getString(R.string.diccionario_vacio_exportar))
			} else {
				lanzarSelector { exportar.launch(getString(R.string.nombre_fichero_diccionario)) }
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

	private fun importarDe(uri: Uri) {
		lifecycleScope.launch {
			try {
				val texto = conEspera(getString(R.string.importar_diccionario)) { leerTexto(uri, Diccionario.MAX_FICHERO) }
				val nuevas = Diccionario.analizar(texto)
				if (nuevas.isEmpty()) {
					mensaje(getString(R.string.importar_diccionario), getString(R.string.importar_diccionario_sin_entradas))
				} else {
					Almacen.guardarDiccionario(Diccionario.fusionar(Almacen.diccionario(), nuevas))
					refrescar()
					mensaje(getString(R.string.importar_diccionario), resources.getQuantityString(R.plurals.entradas_importadas, nuevas.size, nuevas.size))
				}
			} catch (e: CancellationException) {
				throw e
			} catch (e: IOException) {
				Log.e(ETIQUETA, "No se pudo leer el diccionario de $uri", e)
				mensaje(getString(R.string.error_titulo), getString(R.string.error_leer_fichero))
			} catch (e: SecurityException) {
				Log.e(ETIQUETA, "Sin acceso al fichero $uri", e)
				mensaje(getString(R.string.error_titulo), getString(R.string.error_leer_fichero))
			}
		}
	}

	private fun exportarA(uri: Uri) {
		lifecycleScope.launch {
			try {
				val entradas = Almacen.diccionario()
				conEspera(getString(R.string.exportar_diccionario)) { escribirTexto(uri, Diccionario.formatear(entradas)) }
				mensaje(getString(R.string.exportar_diccionario), resources.getQuantityString(R.plurals.entradas_exportadas, entradas.size, entradas.size))
			} catch (e: CancellationException) {
				throw e
			} catch (e: IOException) {
				Log.e(ETIQUETA, "No se pudo escribir el diccionario en $uri", e)
				mensaje(getString(R.string.error_titulo), getString(R.string.error_escribir_fichero))
			} catch (e: SecurityException) {
				Log.e(ETIQUETA, "Sin acceso al fichero $uri", e)
				mensaje(getString(R.string.error_titulo), getString(R.string.error_escribir_fichero))
			}
		}
	}

	private companion object {
		const val ETIQUETA = "TiresiasDiccionario"
	}
}

/** Añadir o editar una entrada del diccionario. Es una pantalla (y no un diálogo) para no perder lo escrito al girar el teléfono. */
class EntradaActivity : ActividadBase() {

	private lateinit var contenedorPalabra: TextInputLayout
	private lateinit var contenedorSeDice: TextInputLayout
	private lateinit var campoPalabra: TextInputEditText
	private lateinit var campoSeDice: TextInputEditText

	/** La palabra de la entrada que se edita; null al añadir una nueva. */
	private val original: String? by lazy { intent.getStringExtra(PALABRA) }

	override fun onCreate(estado: Bundle?) {
		super.onCreate(estado)
		montar(R.layout.actividad_entrada, getString(if (original == null) R.string.anadir_entrada else R.string.editar_entrada))
		contenedorPalabra = findViewById(R.id.contenedor_palabra)
		contenedorSeDice = findViewById(R.id.contenedor_se_dice)
		campoPalabra = findViewById(R.id.campo_palabra)
		campoSeDice = findViewById(R.id.campo_se_dice)
		if (estado == null) {
			original?.let { palabra ->
				campoPalabra.setText(palabra)
				campoSeDice.setText(Diccionario.buscar(Almacen.diccionario(), palabra)?.seDice.orEmpty())
			}
		}
		findViewById<Button>(R.id.boton_probar).setOnClickListener {
			val seDice = Diccionario.normalizarTexto(campoSeDice.text?.toString().orEmpty())
			if (seDice.isEmpty()) {
				contenedorSeDice.error = getString(R.string.error_se_dice_vacio)
			} else {
				contenedorSeDice.error = null
				Reproductor.decir(seDice)
			}
		}
		findViewById<Button>(R.id.boton_guardar).setOnClickListener { guardar() }
	}

	private fun guardar() {
		val palabra = Diccionario.normalizarPalabra(campoPalabra.text?.toString().orEmpty())
		val seDice = Diccionario.normalizarTexto(campoSeDice.text?.toString().orEmpty())
		contenedorPalabra.error = null
		contenedorSeDice.error = null
		when (Diccionario.validar(palabra, seDice)) {
			Diccionario.Fallo.PALABRA_VACIA -> return errorEn(contenedorPalabra, campoPalabra, getString(R.string.error_palabra_vacia))
			Diccionario.Fallo.PALABRA_LARGA -> return errorEn(contenedorPalabra, campoPalabra, getString(R.string.error_palabra_larga, Diccionario.MAX_PALABRA))
			Diccionario.Fallo.PALABRA_NO_VALIDA -> return errorEn(contenedorPalabra, campoPalabra, getString(R.string.error_palabra_no_valida))
			Diccionario.Fallo.TEXTO_VACIO -> return errorEn(contenedorSeDice, campoSeDice, getString(R.string.error_se_dice_vacio))
			Diccionario.Fallo.TEXTO_LARGO -> return errorEn(contenedorSeDice, campoSeDice, getString(R.string.error_se_dice_largo, Diccionario.MAX_TEXTO))
			null -> Unit
		}
		val actuales = Almacen.diccionario()
		val anterior = original?.let { Diccionario.normalizarPalabra(it) }
		if (palabra != anterior && Diccionario.buscar(actuales, palabra) != null) {
			return errorEn(contenedorPalabra, campoPalabra, getString(R.string.error_palabra_repetida))
		}
		Almacen.guardarDiccionario(Diccionario.poner(actuales, Entrada(palabra, seDice), original))
		avisar(getString(R.string.entrada_guardada, palabra), mostrar = true)
		finish()
	}

	/** El error se muestra en su campo (TalkBack lo lee con él) y el foco va al campo que hay que corregir. */
	private fun errorEn(contenedor: TextInputLayout, campo: TextInputEditText, texto: String) {
		contenedor.error = texto
		campo.requestFocus()
	}

	companion object {
		private const val PALABRA = "palabra"

		fun intencion(contexto: Context, palabra: String?): Intent =
			Intent(contexto, EntradaActivity::class.java).putExtra(PALABRA, palabra)
	}
}
