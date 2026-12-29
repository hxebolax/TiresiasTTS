// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.interfaz

import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.os.Bundle
import androidx.annotation.StringRes
import androidx.core.os.bundleOf
import androidx.fragment.app.commit
import androidx.preference.ListPreference
import androidx.preference.Preference
import androidx.preference.PreferenceCategory
import androidx.preference.PreferenceFragmentCompat
import androidx.preference.PreferenceGroup
import androidx.preference.SwitchPreferenceCompat
import es.tiresias.tts.BuildConfig
import es.tiresias.tts.R
import es.tiresias.tts.accesibilidad.DeslizadorAjuste
import es.tiresias.tts.accesibilidad.avisar
import es.tiresias.tts.accesibilidad.confirmar
import es.tiresias.tts.actualizaciones.GestorActualizaciones
import es.tiresias.tts.datos.Almacen
import es.tiresias.tts.datos.AlmacenPreferencias
import es.tiresias.tts.datos.Claves
import es.tiresias.tts.datos.Esquema
import es.tiresias.tts.datos.Parametro
import es.tiresias.tts.datos.Presentacion
import es.tiresias.tts.motor.Motor
import es.tiresias.tts.motor.Reproductor

/** Una pantalla de ajustes. Cuál es llega en el extra [SECCION] y da título a la pantalla. */
class AjustesActivity : ActividadBase() {

	internal val actualizaciones = GestorActualizaciones(this)

	override fun onCreate(estado: Bundle?) {
		super.onCreate(estado)
		val seccion = intent.getStringExtra(SECCION) ?: VOZ
		montar(R.layout.actividad_ajustes, getString(titulo(seccion)))
		if (estado == null) {
			supportFragmentManager.commit {
				replace(R.id.contenedor, AjustesFragment().apply { arguments = bundleOf(SECCION to seccion) })
			}
		}
	}

	companion object {
		const val SECCION = "seccion"

		/** Idioma predeterminado, voz general y voz de cada idioma. */
		const val VOZ = "voz"

		/** Puntuación, emojis, lectura del texto y de los números, y deletreo. */
		const val LECTURA = "lectura"

		/** Todos los parámetros que enumera el motor. */
		const val AVANZADOS = "avanzados"

		/** Cómo se entiende la app con Android y TalkBack. */
		const val SISTEMA = "sistema"

		/** Buscar versiones nuevas de la app. */
		const val ACTUALIZACIONES = "actualizaciones"

		fun intencion(contexto: Context, seccion: String): Intent =
			Intent(contexto, AjustesActivity::class.java).putExtra(SECCION, seccion)

		@StringRes
		fun titulo(seccion: String): Int = when (seccion) {
			LECTURA -> R.string.seccion_lectura
			AVANZADOS -> R.string.seccion_avanzados
			SISTEMA -> R.string.seccion_sistema
			ACTUALIZACIONES -> R.string.seccion_actualizaciones
			else -> R.string.seccion_voz
		}
	}
}

/**
 * Los ajustes de una pantalla. Se construyen en código, a partir de la lista
 * de parámetros que enumera la biblioteca nativa ([Almacen.esquema]): cada
 * parámetro recibe el control que corresponde a su rango ([Presentacion]) y
 * sus textos se buscan por nombre en los recursos. Un parámetro que el motor
 * añada mañana aparece aquí sin tocar el código.
 *
 * Todo se guarda a través de [AlmacenPreferencias] (almacenamiento protegido
 * por dispositivo) y se aplica al motor en el acto.
 */
class AjustesFragment : PreferenceFragmentCompat() {

	private val enEspanol: Boolean by lazy { resources.getBoolean(R.bool.interfaz_en_espanol) }
	private val contexto: Context get() = preferenceManager.context

	/** Las claves de los ajustes numéricos de esta pantalla (lo que restablece el botón del final). */
	private val claves = ArrayList<String>()

	override fun onCreatePreferences(estado: Bundle?, raiz: String?) {
		preferenceManager.preferenceDataStore = AlmacenPreferencias
		construir()
	}

	private fun construir() {
		claves.clear()
		val pantalla = preferenceManager.createPreferenceScreen(contexto)
		preferenceScreen = pantalla
		if (arguments?.getString(AjustesActivity.SECCION) == AjustesActivity.ACTUALIZACIONES) return actualizaciones(pantalla)
		// Primera fila de cada pantalla: oír el resultado sin salir de ella
		pantalla.addPreference(
			Preference(contexto).apply {
				key = "probar"
				isPersistent = false
				isIconSpaceReserved = false
				setTitle(R.string.decir_muestra)
				setSummary(R.string.resumen_decir_muestra)
				setOnPreferenceClickListener {
					Reproductor.decir(null)
					true
				}
			},
		)
		when (arguments?.getString(AjustesActivity.SECCION)) {
			AjustesActivity.LECTURA -> parametros(pantalla, Presentacion.LECTURA)
			AjustesActivity.AVANZADOS -> parametros(pantalla, null)
			AjustesActivity.SISTEMA -> for (p in Esquema.PROPIOS) control(pantalla, p)
			else -> voz(pantalla)
		}
		if (claves.isNotEmpty()) botonRestablecer(pantalla)
	}

	// --- Pantallas -----------------------------------------------------------------

	private fun actualizaciones(pantalla: PreferenceGroup) {
		pantalla.addPreference(
			Preference(contexto).apply {
				key = "buscar_ahora"
				isPersistent = false
				isIconSpaceReserved = false
				setTitle(R.string.act_buscar_ahora)
				summary = getString(R.string.act_version_instalada, BuildConfig.VERSION_NAME)
				setOnPreferenceClickListener {
					(requireActivity() as AjustesActivity).actualizaciones.buscarAhora()
					true
				}
			},
		)
		pantalla.addPreference(
			SwitchPreferenceCompat(contexto).apply {
				key = "buscar_al_abrir"
				isPersistent = false
				isIconSpaceReserved = false
				setTitle(R.string.act_al_abrir)
				setSummary(R.string.resumen_act_al_abrir)
				isChecked = GestorActualizaciones.automatica(contexto)
				setOnPreferenceChangeListener { _, si ->
					GestorActualizaciones.fijarAutomatica(contexto, si as Boolean)
					true
				}
			},
		)
	}

	private fun voz(grupo: PreferenceGroup) {
		val idiomas = Motor.idiomas
		val personajes = Motor.personajes
		val nombresDePersonajes = personajes.map { getString(R.string.personaje_con_descripcion, it.nombre, it.descripcion(enEspanol)) }
		lista(grupo, Claves.IDIOMA, getString(R.string.ajuste_idioma), getString(R.string.resumen_idioma), idiomas.map { it.nombre(enEspanol) }, idiomas.map { it.codigo })
		lista(grupo, Claves.PERSONAJE, getString(R.string.ajuste_personaje), getString(R.string.resumen_personaje), nombresDePersonajes, personajes.map { it.id })
		if (idiomas.isEmpty() || personajes.isEmpty()) return
		val porIdioma = categoria(grupo, getString(R.string.categoria_personaje_por_idioma))
		for (idioma in idiomas) {
			lista(
				porIdioma,
				Claves.personajeDe(idioma.codigo),
				idioma.nombre(enEspanol),
				null,
				listOf(getString(R.string.personaje_general)) + nombresDePersonajes,
				listOf("") + personajes.map { it.id },
				tituloDelDialogo = getString(R.string.personaje_para_idioma, idioma.nombre(enEspanol)),
			)
		}
	}

	/** Los parámetros del motor, por grupos. Con [soloGrupos] nulo salen todos. */
	private fun parametros(pantalla: PreferenceGroup, soloGrupos: List<String>?) {
		for ((grupo, suyos) in Presentacion.agrupar(Almacen.esquema.parametros, soloGrupos)) {
			val categoria = categoria(pantalla, texto("categoria_$grupo") ?: Presentacion.nombreDeRespaldo(grupo))
			for (p in suyos) control(categoria, p)
		}
	}

	/** Última fila: devuelve a su valor inicial los ajustes de esta pantalla, tras confirmarlo. */
	private fun botonRestablecer(pantalla: PreferenceGroup) {
		pantalla.addPreference(
			Preference(contexto).apply {
				key = "restablecer_pantalla"
				isPersistent = false
				isIconSpaceReserved = false
				setTitle(R.string.restablecer_pantalla)
				setSummary(R.string.resumen_restablecer_pantalla)
				setOnPreferenceClickListener {
					val actividad = requireActivity()
					actividad.confirmar(getString(R.string.confirmar_restablecer_pantalla), getString(R.string.restablecer)) {
						Almacen.restablecer(claves.toList())
						mostrarValores()
						actividad.avisar(getString(R.string.pantalla_restablecida))
					}
					true
				}
			},
		)
	}

	/**
	 * Pone en cada control el valor guardado, sin rehacer la pantalla: así el
	 * foco de TalkBack sigue en su sitio tras restablecer.
	 */
	private fun mostrarValores() {
		for (clave in claves) {
			val valor = Almacen.numero(clave)
			when (val control = findPreference<Preference>(clave)) {
				is DeslizadorAjuste -> control.value = valor
				is SwitchPreferenceCompat -> control.isChecked = valor != 0
				is ListPreference -> control.value = valor.toString()
				else -> Unit
			}
		}
	}

	// --- Piezas --------------------------------------------------------------------

	/** Busca un texto por su nombre de recurso («ajuste_velocidad»); null si no existe. */
	@SuppressLint("DiscouragedApi") // A propósito: los nombres salen de las claves que enumera el motor
	private fun texto(nombre: String): String? {
		val id = resources.getIdentifier(nombre, "string", contexto.packageName)
		return if (id != 0) getString(id) else null
	}

	@SuppressLint("DiscouragedApi")
	private fun opciones(clave: String): List<String>? {
		val id = resources.getIdentifier("opciones_$clave", "array", contexto.packageName)
		return if (id != 0) resources.getStringArray(id).toList() else null
	}

	/** Título de grupo; androidx.preference lo marca como encabezado para TalkBack. */
	private fun categoria(grupo: PreferenceGroup, titulo: String): PreferenceCategory {
		val categoria = PreferenceCategory(contexto).apply {
			title = titulo
			isIconSpaceReserved = false
		}
		grupo.addPreference(categoria)
		return categoria
	}

	/** Crea el control que corresponde al rango del ajuste [p], con su nombre y su explicación. */
	private fun control(grupo: PreferenceGroup, p: Parametro): Preference {
		val titulo = texto("ajuste_${p.clave}") ?: Presentacion.nombreDeRespaldo(p.clave)
		val resumen = texto("resumen_${p.clave}")
		claves += p.clave
		return when (Presentacion.control(p)) {
			Presentacion.Control.INTERRUPTOR -> interruptor(grupo, p, titulo, resumen)
			Presentacion.Control.DESLIZADOR -> deslizador(grupo, p, titulo, resumen)
			Presentacion.Control.LISTA -> if (p.clave == Claves.FRECUENCIA) frecuencia(grupo, p, titulo, resumen) else listaNumerica(grupo, p, titulo, resumen)
		}
	}

	/** Deslizador con el rango y el valor inicial que declara el motor. TalkBack dice «50 por ciento, Velocidad». */
	private fun deslizador(grupo: PreferenceGroup, p: Parametro, titulo: String, resumen: String?): Preference {
		val deslizador = DeslizadorAjuste(contexto).apply {
			key = p.clave
			title = titulo
			summary = resumen
			max = p.max
			min = p.min
			seekBarIncrement = Presentacion.paso(p)
			showSeekBarValue = true
			isIconSpaceReserved = false
			formato = when (Presentacion.unidad(p)) {
				Presentacion.Unidad.POR_CIENTO -> DeslizadorAjuste.porCiento
				Presentacion.Unidad.MILISEGUNDOS -> DeslizadorAjuste.milisegundos
				Presentacion.Unidad.CIFRAS -> DeslizadorAjuste.cifras
				Presentacion.Unidad.NINGUNA -> null
			}
			inicial = p.defecto
			setDefaultValue(p.defecto)
			if (Almacen.esquema.arrastra(p.clave) != null) {
				// El aviso llega antes de guardar: se espera a que esté guardado para mostrar el otro ajuste
				setOnPreferenceChangeListener { _, _ ->
					listView?.post { mostrarValores() }
					true
				}
			}
		}
		grupo.addPreference(deslizador)
		return deslizador
	}

	private fun interruptor(grupo: PreferenceGroup, p: Parametro, titulo: String, resumen: String?): Preference {
		val interruptor = SwitchPreferenceCompat(contexto).apply {
			key = p.clave
			title = titulo
			summary = resumen
			isIconSpaceReserved = false
			setDefaultValue(p.defecto != 0)
		}
		grupo.addPreference(interruptor)
		return interruptor
	}

	/** Lista de un parámetro de pocos valores (0, 1, 2...): cada valor con su nombre si los recursos lo traen. */
	private fun listaNumerica(grupo: PreferenceGroup, p: Parametro, titulo: String, resumen: String?): Preference {
		val valores = (p.min..p.max).toList()
		val traducidos = opciones(p.clave)
		val nombres = valores.mapIndexed { i, v -> traducidos?.getOrNull(i) ?: v.toString() }
		return lista(grupo, p.clave, titulo, resumen, nombres, valores.map { it.toString() })!!
	}

	/** La frecuencia de muestreo: el motor admite unos valores concretos dentro de su rango. */
	private fun frecuencia(grupo: PreferenceGroup, p: Parametro, titulo: String, resumen: String?): Preference {
		val frecuencias = Esquema.FRECUENCIAS.filter { it in p.min..p.max }.ifEmpty { listOf(p.defecto) }
		return lista(
			grupo,
			p.clave,
			titulo,
			resumen,
			frecuencias.map { getString(if (it == p.defecto) R.string.valor_hercios_recomendada else R.string.valor_hercios, it) },
			frecuencias.map { it.toString() },
		)!!
	}

	/** Lista de una sola elección. El resumen dice el valor actual y después la explicación. */
	private fun lista(
		grupo: PreferenceGroup,
		clave: String,
		titulo: String,
		explicacion: String?,
		nombres: List<String>,
		valores: List<String>,
		tituloDelDialogo: String = titulo,
	): Preference? {
		if (valores.isEmpty()) return null
		val lista = ListPreference(contexto).apply {
			key = clave
			title = titulo
			dialogTitle = tituloDelDialogo
			entries = nombres.toTypedArray()
			entryValues = valores.toTypedArray()
			isIconSpaceReserved = false
			setNegativeButtonText(R.string.cancelar)
			summaryProvider = Preference.SummaryProvider<ListPreference> { preferencia ->
				val actual = preferencia.entry?.toString().orEmpty()
				if (explicacion == null) actual else getString(R.string.valor_y_explicacion, actual, explicacion)
			}
		}
		grupo.addPreference(lista)
		return lista
	}
}
