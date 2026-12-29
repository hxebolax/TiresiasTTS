// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.accesibilidad

import android.os.Bundle
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.SeekBar
import android.widget.TextView
import androidx.core.view.AccessibilityDelegateCompat
import androidx.core.view.ViewCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat
import es.tiresias.tts.R

/**
 * Deslizador accesible para pantallas normales (el de las pantallas de
 * ajustes es [DeslizadorAjuste]). Se monta sobre el diseño «deslizador»
 * (título, valor y barra) y hace lo mismo que aquel:
 *
 *  - Una sola parada para TalkBack, la barra: «50 por ciento, Velocidad,
 *    control deslizante», con la explicación como pista.
 *  - Deslizar arriba o abajo (o las teclas de volumen, según TalkBack) cambia
 *    exactamente un paso, siempre a múltiplos del paso, y dice el valor nuevo.
 *  - En el menú de acciones de TalkBack: «Aumentar 1», «Disminuir 1»,
 *    «Escribir el valor exacto» y «Restablecer».
 *
 * [alCambiar] recibe cada valor nuevo, venga del dedo, del teclado o de TalkBack.
 */
class Deslizador(
	raiz: View,
	private val titulo: String,
	private val pista: String?,
	private val minimo: Int,
	private val maximo: Int,
	private val paso: Int,
	private val inicial: Int,
	private val formato: (Int) -> String,
	private val alCambiar: (Int) -> Unit,
) {
	private val barra: SeekBar = raiz.findViewById(R.id.deslizador_barra)
	private val textoValor: TextView = raiz.findViewById(R.id.deslizador_valor)

	/** true mientras se cambia la barra desde el código, para no avisar dos veces. */
	private var silencio = false

	var valor: Int
		get() = minimo + barra.progress
		set(nuevo) {
			val v = nuevo.coerceIn(minimo, maximo)
			silencio = true
			barra.progress = v - minimo
			silencio = false
			textoValor.text = formato(v)
		}

	init {
		val contexto = raiz.context
		val textoTitulo = raiz.findViewById<TextView>(R.id.deslizador_titulo)
		textoTitulo.text = titulo
		// El título y el valor visibles no son paradas aparte: los dice la barra
		textoTitulo.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
		textoValor.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
		// Las tres barras de la pantalla comparten id (vienen del mismo diseño): su valor
		// lo repone la pantalla desde los ajustes, no el estado guardado de la vista
		barra.isSaveEnabled = false
		barra.max = maximo - minimo
		barra.keyProgressIncrement = paso
		barra.contentDescription = titulo
		barra.setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
			override fun onProgressChanged(vista: SeekBar, progreso: Int, delUsuario: Boolean) {
				if (silencio) return
				textoValor.text = formato(minimo + progreso)
				alCambiar(minimo + progreso)
			}

			override fun onStartTrackingTouch(vista: SeekBar) {}
			override fun onStopTrackingTouch(vista: SeekBar) {}
		})
		ViewCompat.setAccessibilityDelegate(barra, object : AccessibilityDelegateCompat() {
			override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
				super.onInitializeAccessibilityNodeInfo(host, info)
				info.className = SeekBar::class.java.name
				info.stateDescription = formato(valor)
				info.rangeInfo = AccessibilityNodeInfoCompat.RangeInfoCompat.obtain(
					AccessibilityNodeInfoCompat.RangeInfoCompat.RANGE_TYPE_INT,
					minimo.toFloat(),
					maximo.toFloat(),
					valor.toFloat(),
				)
				if (!pista.isNullOrBlank()) info.hintText = pista
			}

			override fun performAccessibilityAction(host: View, accion: Int, argumentos: Bundle?): Boolean {
				val nuevo = when (accion) {
					AccessibilityNodeInfo.ACTION_SCROLL_FORWARD -> (Math.floorDiv(valor, paso) + 1) * paso
					AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD -> Math.floorDiv(valor - 1, paso) * paso
					android.R.id.accessibilityActionSetProgress -> {
						// Voice Access y otros servicios piden un valor exacto, en la escala real
						val pedido = argumentos?.getFloat(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE, Float.NaN) ?: Float.NaN
						if (pedido.isNaN()) return false
						Math.round(pedido)
					}
					else -> return super.performAccessibilityAction(host, accion, argumentos)
				}
				cambiar(nuevo)
				return true
			}
		})
		barra.accionesAccesibles(
			listOf(
				contexto.getString(R.string.aumentar_uno) to { cambiar(valor + 1) },
				contexto.getString(R.string.disminuir_uno) to { cambiar(valor - 1) },
				contexto.getString(R.string.escribir_valor) to { pedirValor() },
				contexto.getString(R.string.restablecer_valor, formato(inicial)) to { cambiar(inicial) },
			),
		)
	}

	/** Cambia el valor (dentro del rango), avisa a la pantalla y lo dice. */
	private fun cambiar(pedido: Int) {
		val nuevo = pedido.coerceIn(minimo, maximo)
		if (nuevo == valor) return
		valor = nuevo
		alCambiar(nuevo)
		// Obsoleto en API 36; es lo probado con TalkBack (ver DeslizadorAjuste)
		@Suppress("DEPRECATION")
		barra.announceForAccessibility(formato(nuevo))
	}

	/** Pide el valor exacto por teclado: la alternativa a arrastrar con precisión. */
	private fun pedirValor() {
		val contexto = barra.context
		contexto.pedirTexto(
			titulo = titulo,
			pista = contexto.getString(R.string.valor_entre, minimo, maximo),
			inicial = valor.toString(),
			numerico = true,
		) { escrito -> escrito.toIntOrNull()?.let { cambiar(it) } }
	}
}
