// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.interfaz

import android.content.Context
import android.net.Uri
import android.view.View
import android.view.ViewGroup
import androidx.activity.enableEdgeToEdge
import androidx.annotation.LayoutRes
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.updatePadding
import es.tiresias.tts.R
import es.tiresias.tts.accesibilidad.configurarBarra
import es.tiresias.tts.accesibilidad.encabezado
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.IOException

/**
 * Base de todas las pantallas: borde a borde con los márgenes del sistema
 * aplicados, barra superior con el título (lo que TalkBack anuncia al entrar)
 * y los títulos de sección marcados como encabezados.
 *
 * El diseño de cada pantalla debe tener una vista raíz con id «raiz» y una
 * MaterialToolbar con id «barra».
 */
abstract class ActividadBase : AppCompatActivity() {

	protected fun montar(@LayoutRes diseno: Int, titulo: String, conArriba: Boolean = true) {
		enableEdgeToEdge()
		setContentView(diseno)
		val raiz = findViewById<View>(R.id.raiz)
		ViewCompat.setOnApplyWindowInsetsListener(raiz) { vista, margenes ->
			val barras = margenes.getInsets(
				WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime(),
			)
			vista.updatePadding(left = barras.left, top = barras.top, right = barras.right, bottom = barras.bottom)
			WindowInsetsCompat.CONSUMED
		}
		configurarBarra(findViewById(R.id.barra), titulo, conArriba)
		marcarEncabezados(raiz)
	}

	/** Las vistas con la etiqueta «encabezado» en el diseño pasan a ser encabezados para TalkBack. */
	private fun marcarEncabezados(vista: View) {
		if (vista.tag == ETIQUETA_ENCABEZADO) vista.encabezado()
		if (vista is ViewGroup) for (i in 0 until vista.childCount) marcarEncabezados(vista.getChildAt(i))
	}

	companion object {
		const val ETIQUETA_ENCABEZADO = "encabezado"
	}
}

/** Lee un fichero de texto (UTF-8) elegido con el selector del sistema. Falla si pasa de [maximo] caracteres. */
suspend fun Context.leerTexto(uri: Uri, maximo: Int): String = withContext(Dispatchers.IO) {
	val entrada = contentResolver.openInputStream(uri) ?: throw IOException("No se pudo abrir $uri para leer")
	entrada.bufferedReader(Charsets.UTF_8).use { lector ->
		val texto = StringBuilder()
		val bloque = CharArray(8192)
		while (true) {
			val leidos = lector.read(bloque)
			if (leidos < 0) break
			texto.append(bloque, 0, leidos)
			if (texto.length > maximo) throw IOException("El fichero es demasiado grande")
		}
		texto.toString()
	}
}

/** Escribe un fichero de texto (UTF-8) en el destino elegido con el selector del sistema, sustituyendo lo que hubiera. */
suspend fun Context.escribirTexto(uri: Uri, texto: String) = withContext(Dispatchers.IO) {
	val salida = contentResolver.openOutputStream(uri, "wt") ?: throw IOException("No se pudo abrir $uri para escribir")
	salida.bufferedWriter(Charsets.UTF_8).use { it.write(texto) }
}
