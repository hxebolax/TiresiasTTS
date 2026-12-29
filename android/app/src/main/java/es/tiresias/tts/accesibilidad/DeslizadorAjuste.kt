// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.accesibilidad

import android.content.Context
import android.os.Bundle
import android.util.AttributeSet
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.SeekBar
import android.widget.TextView
import androidx.core.view.AccessibilityDelegateCompat
import androidx.core.view.ViewCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat
import androidx.preference.PreferenceViewHolder
import androidx.preference.SeekBarPreference
import es.tiresias.tts.R

/**
 * Deslizador de Ajustes accesible (androidx.preference): TalkBack dice el valor
 * con su unidad («10 segundos», «100 por ciento», «18 puntos») en vez de un
 * porcentaje del recorrido, y al deslizar arriba o abajo cambia exactamente un
 * paso (de 5 en 5, de 10 en 10...), siempre en múltiplos del paso, no un 5 %
 * del recorrido. Es una sola parada: «20 puntos, Tamaño de letra, control
 * deslizante», con la descripción del ajuste como pista.
 *
 * En el XML de preferencias:
 *
 *     <es.tiresias.tts.accesibilidad.DeslizadorAjuste
 *         app:key="velocidad"
 *         app:title="@string/velocidad"
 *         app:min="50"
 *         android:max="300"
 *         app:seekBarIncrement="5"
 *         app:showSeekBarValue="true"
 *         android:defaultValue="100" />
 *
 * Y una vez, al arrancar (Application.onCreate), cómo se dice cada valor:
 *
 *     DeslizadorAjuste.formatos["velocidad"] = DeslizadorAjuste.porCiento
 *     DeslizadorAjuste.formatos["salto"] = DeslizadorAjuste.segundos
 *
 * Cadenas: valor_por_ciento, valor_milisegundos y los plurales valor_puntos, valor_cifras y segundos.
 *
 * Adaptado para Tiresias: además del paso, ofrece en el menú de acciones de
 * TalkBack «Aumentar 1», «Disminuir 1», «Escribir el valor exacto» y, si se
 * da [inicial], «Restablecer el valor inicial» (cadenas aumentar_uno,
 * disminuir_uno, escribir_valor, valor_entre y restablecer_valor). También
 * declara el rango real (rangeInfo) y atiende la orden de fijar un valor
 * exacto que usan Voice Access y otros servicios.
 */
class DeslizadorAjuste @JvmOverloads constructor(contexto: Context, atributos: AttributeSet? = null) : SeekBarPreference(contexto, atributos) {

	companion object {
		/** Cómo se dice el valor de cada ajuste, por su clave. */
		val formatos = HashMap<String, (Context, Int) -> String>()

		val porCiento: (Context, Int) -> String = { c, v -> c.getString(R.string.valor_por_ciento, v) }
		val segundos: (Context, Int) -> String = { c, v -> c.resources.getQuantityString(R.plurals.segundos, v, v) }
		val puntos: (Context, Int) -> String = { c, v -> c.resources.getQuantityString(R.plurals.valor_puntos, v, v) }
		val milisegundos: (Context, Int) -> String = { c, v -> c.getString(R.string.valor_milisegundos, v) }
		val cifras: (Context, Int) -> String = { c, v -> c.resources.getQuantityString(R.plurals.valor_cifras, v, v) }
	}

	/** Formato solo para este deslizador (si se crea en código); si no, el de formatos[key]; si no, el número. */
	var formato: ((Context, Int) -> String)? = null

	/** Valor inicial del ajuste; si se da, el menú de acciones de TalkBack ofrece volver a él. */
	var inicial: Int? = null

	private val paso get() = seekBarIncrement.coerceAtLeast(1)

	/** El valor dicho con su unidad. */
	fun texto(v: Int): String = (formato ?: key?.let { formatos[it] })?.invoke(context, v) ?: v.toString()

	/** Cambia el valor (dentro del rango) y lo dice. Devuelve false si no ha cambiado. */
	private fun cambiar(pedido: Int, vista: View?): Boolean {
		val nuevo = pedido.coerceIn(min, max)
		if (nuevo == value || !callChangeListener(nuevo)) return false
		value = nuevo
		// Obsoleto en API 36; probado y aún funciona. Ver referencias/deslizadores-y-valores.md del agente
		@Suppress("DEPRECATION")
		vista?.announceForAccessibility(texto(nuevo))
		return true
	}

	/** Pide el valor exacto por teclado: la alternativa a arrastrar con precisión. */
	private fun pedirValor(vista: View?) {
		context.pedirTexto(
			titulo = title?.toString().orEmpty(),
			pista = context.getString(R.string.valor_entre, min, max),
			inicial = value.toString(),
			numerico = true,
		) { escrito -> escrito.toIntOrNull()?.let { cambiar(it, vista) } }
	}

	override fun onBindViewHolder(holder: PreferenceViewHolder) {
		super.onBindViewHolder(holder)
		val barra = holder.findViewById(androidx.preference.R.id.seekbar) as? SeekBar ?: return
		// Una sola parada para TalkBack, la barra (la fila, el título y el número sin unidad no se leen aparte)
		holder.itemView.isFocusable = false
		holder.itemView.isClickable = false
		for (id in listOf(android.R.id.title, android.R.id.summary, androidx.preference.R.id.seekbar_value)) {
			holder.findViewById(id)?.let {
				it.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
				(it as? TextView)?.labelFor = View.NO_ID
			}
		}
		barra.contentDescription = title
		ViewCompat.setAccessibilityDelegate(barra, object : AccessibilityDelegateCompat() {
			override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
				super.onInitializeAccessibilityNodeInfo(host, info)
				info.stateDescription = texto(value)
				info.rangeInfo = AccessibilityNodeInfoCompat.RangeInfoCompat.obtain(
					AccessibilityNodeInfoCompat.RangeInfoCompat.RANGE_TYPE_INT,
					min.toFloat(),
					max.toFloat(),
					value.toFloat(),
				)
				summary?.takeIf { it.isNotBlank() }?.let { info.hintText = it }
			}

			override fun performAccessibilityAction(host: View, accion: Int, argumentos: Bundle?): Boolean {
				val nuevo = when (accion) {
					AccessibilityNodeInfo.ACTION_SCROLL_FORWARD -> (Math.floorDiv(value, paso) + 1) * paso
					AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD -> Math.floorDiv(value - 1, paso) * paso
					android.R.id.accessibilityActionSetProgress -> {
						// El valor llega en la escala real que declara rangeInfo
						val pedido = argumentos?.getFloat(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE, Float.NaN) ?: Float.NaN
						if (pedido.isNaN()) return false
						Math.round(pedido)
					}
					else -> return super.performAccessibilityAction(host, accion, argumentos)
				}
				cambiar(nuevo, host)
				return true
			}
		})
		// Ajuste fino en el menú de acciones de TalkBack: deslizar cambia un paso (de 5 en 5);
		// estas acciones permiten llegar a cualquier valor intermedio
		val acciones = arrayListOf<Accion>(
			context.getString(R.string.aumentar_uno) to { cambiar(value + 1, barra); Unit },
			context.getString(R.string.disminuir_uno) to { cambiar(value - 1, barra); Unit },
			context.getString(R.string.escribir_valor) to { pedirValor(barra) },
		)
		inicial?.let { v -> acciones += context.getString(R.string.restablecer_valor, texto(v)) to { cambiar(v, barra); Unit } }
		barra.accionesAccesibles(acciones)
	}
}
