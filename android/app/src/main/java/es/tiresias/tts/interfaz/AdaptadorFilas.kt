// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.interfaz

import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.TextView
import androidx.recyclerview.widget.RecyclerView
import es.tiresias.tts.R
import es.tiresias.tts.accesibilidad.Accion
import es.tiresias.tts.accesibilidad.accionesAccesibles
import es.tiresias.tts.accesibilidad.elegir
import es.tiresias.tts.accesibilidad.etiquetaPulsar

/**
 * Una fila de lista: [clave] la identifica aunque cambie de sitio, y
 * [acciones] es todo lo que se puede hacer con ella.
 */
class Fila(val clave: String, val titulo: String, val detalle: String, val acciones: List<Accion>)

/**
 * Lista de filas de una sola parada para TalkBack: lee el título y el detalle
 * en una frase. El doble toque abre un menú con todas las acciones, y las
 * mismas acciones están en el menú de acciones de TalkBack. Los ids son
 * estables para que el foco no se pierda al refrescar la lista.
 */
class AdaptadorFilas : RecyclerView.Adapter<AdaptadorFilas.Soporte>() {

	class Soporte(vista: View) : RecyclerView.ViewHolder(vista) {
		val titulo: TextView = vista.findViewById(R.id.fila_titulo)
		val detalle: TextView = vista.findViewById(R.id.fila_detalle)
	}

	private var filas: List<Fila> = emptyList()
	private val ids = HashMap<String, Long>()

	init {
		setHasStableIds(true)
	}

	fun poner(nuevas: List<Fila>) {
		filas = nuevas
		@Suppress("NotifyDataSetChanged") // Listas cortas y con ids estables: el foco se conserva
		notifyDataSetChanged()
	}

	override fun getItemCount(): Int = filas.size

	override fun getItemId(posicion: Int): Long = ids.getOrPut(filas[posicion].clave) { ids.size + 1L }

	override fun onCreateViewHolder(padre: ViewGroup, tipo: Int): Soporte =
		Soporte(LayoutInflater.from(padre.context).inflate(R.layout.fila, padre, false))

	override fun onBindViewHolder(soporte: Soporte, posicion: Int) {
		val fila = filas[posicion]
		soporte.titulo.text = fila.titulo
		soporte.detalle.text = fila.detalle
		val vista = soporte.itemView
		vista.setOnClickListener { vista.context.elegir(fila.titulo, fila.acciones) }
		vista.etiquetaPulsar(vista.context.getString(R.string.ver_opciones))
		// Sustituye las acciones del uso anterior de esta vista (las filas se reciclan)
		vista.accionesAccesibles(fila.acciones)
	}
}
