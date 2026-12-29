// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.interfaz

import android.content.ActivityNotFoundException
import android.content.Intent
import android.os.Bundle
import android.provider.Settings
import android.util.Log
import android.view.View
import android.widget.Button
import android.widget.TextView
import androidx.annotation.IdRes
import androidx.annotation.StringRes
import com.google.android.material.materialswitch.MaterialSwitch
import com.google.android.material.textfield.TextInputEditText
import com.google.android.material.textfield.TextInputLayout
import es.tiresias.tts.R
import es.tiresias.tts.accesibilidad.Deslizador
import es.tiresias.tts.accesibilidad.elegirUno
import es.tiresias.tts.accesibilidad.mensaje
import es.tiresias.tts.actualizaciones.GestorActualizaciones
import es.tiresias.tts.datos.Almacen
import es.tiresias.tts.datos.Claves
import es.tiresias.tts.datos.Escala
import es.tiresias.tts.datos.Presentacion
import es.tiresias.tts.motor.Motor
import es.tiresias.tts.motor.Reproductor

/**
 * Pantalla principal (y la de ajustes del motor que abre Android). Tiene lo
 * que casi todo el mundo necesita, sin entrar en ningún menú: el estado de la
 * voz del sistema y el botón para establecerla, la prueba de voz, el idioma,
 * la voz y los mismos ajustes que el complemento IBMTTS de NVDA, con su misma
 * escala ([Escala]): velocidad, potenciador de velocidad, tono, inflexión,
 * volumen, tamaño de cabeza, rugosidad, soplo y pausas. Lo demás está detrás
 * de los botones de «Más ajustes».
 */
class PrincipalActivity : ActividadBase() {

	private val actualizaciones = GestorActualizaciones(this)

	private lateinit var estadoMotor: TextView
	private lateinit var botonEstablecer: Button
	private lateinit var botonDetener: Button
	private lateinit var botonIdioma: Button
	private lateinit var botonPersonaje: Button
	private lateinit var botonPausas: Button
	private lateinit var potenciador: MaterialSwitch

	/** Los deslizadores de la pantalla, con la clave del ajuste que mueve cada uno. */
	private val deslizadores = ArrayList<Pair<String, Deslizador>>()

	private val enEspanol: Boolean by lazy { resources.getBoolean(R.bool.interfaz_en_espanol) }

	/** El aviso del reproductor de esta pantalla (para quitar solo el propio al ocultarse). */
	private val avisoReproductor: (Boolean) -> Unit = { hablando -> botonDetener.isEnabled = hablando }

	override fun onCreate(estado: Bundle?) {
		super.onCreate(estado)
		montar(R.layout.actividad_principal, getString(R.string.app_name), conArriba = false)
		estadoMotor = findViewById(R.id.estado_motor)
		botonEstablecer = findViewById(R.id.boton_establecer)
		botonDetener = findViewById(R.id.boton_detener)
		botonIdioma = findViewById(R.id.boton_idioma)
		botonPersonaje = findViewById(R.id.boton_personaje)
		val contenedor = findViewById<TextInputLayout>(R.id.contenedor_texto)
		val campo = findViewById<TextInputEditText>(R.id.campo_texto)

		botonEstablecer.setOnClickListener { abrirAjustesDeVozDelSistema() }
		findViewById<Button>(R.id.boton_decir).setOnClickListener {
			val texto = campo.text?.toString().orEmpty()
			if (texto.isBlank()) {
				// El error va en el campo y dice cómo seguir; el foco vuelve a él
				contenedor.error = getString(R.string.error_texto_vacio)
				campo.requestFocus()
			} else {
				contenedor.error = null
				Reproductor.decir(texto)
			}
		}
		botonDetener.setOnClickListener { Reproductor.detener() }
		findViewById<Button>(R.id.boton_muestra).setOnClickListener {
			contenedor.error = null
			Reproductor.decir(null)
		}

		botonIdioma.setOnClickListener { elegirIdioma() }
		botonPersonaje.setOnClickListener { elegirPersonaje() }
		botonPausas = findViewById(R.id.boton_pausas)
		botonPausas.setOnClickListener { elegirPausas() }
		potenciador = findViewById(R.id.interruptor_potenciador)
		potenciador.setOnCheckedChangeListener { _, activo ->
			if (activo != Almacen.activo(Claves.POTENCIADOR)) Almacen.fijarNumero(Claves.POTENCIADOR, if (activo) 1 else 0)
		}
		deslizador(R.id.deslizador_velocidad, Claves.VELOCIDAD, R.string.ajuste_velocidad, R.string.resumen_velocidad)
		deslizador(R.id.deslizador_tono, Claves.TONO, R.string.ajuste_tono, R.string.resumen_tono)
		deslizador(R.id.deslizador_entonacion, Claves.ENTONACION, R.string.ajuste_entonacion, R.string.resumen_entonacion)
		deslizador(R.id.deslizador_volumen, Claves.VOLUMEN, R.string.ajuste_volumen, R.string.resumen_volumen)
		deslizador(R.id.deslizador_cabeza, Claves.CABEZA, R.string.ajuste_cabeza, R.string.resumen_cabeza)
		deslizador(R.id.deslizador_aspereza, Claves.ASPEREZA, R.string.ajuste_aspereza, R.string.resumen_aspereza)
		deslizador(R.id.deslizador_soplo, Claves.SOPLO, R.string.ajuste_soplo, R.string.resumen_soplo)

		val secciones = mapOf(
			R.id.boton_voz to AjustesActivity.VOZ,
			R.id.boton_lectura to AjustesActivity.LECTURA,
			R.id.boton_avanzados to AjustesActivity.AVANZADOS,
			R.id.boton_sistema to AjustesActivity.SISTEMA,
			R.id.boton_actualizaciones to AjustesActivity.ACTUALIZACIONES,
		)
		for ((id, seccion) in secciones) {
			findViewById<Button>(id).setOnClickListener { startActivity(AjustesActivity.intencion(this, seccion)) }
		}
		findViewById<Button>(R.id.boton_diccionario).setOnClickListener { startActivity(Intent(this, DiccionarioActivity::class.java)) }
		findViewById<Button>(R.id.boton_perfiles).setOnClickListener { startActivity(Intent(this, PerfilesActivity::class.java)) }
		findViewById<Button>(R.id.boton_ayuda).setOnClickListener { startActivity(AyudaActivity.intencion(this, acercaDe = false)) }
		findViewById<Button>(R.id.boton_acerca).setOnClickListener { startActivity(AyudaActivity.intencion(this, acercaDe = true)) }
		// Al girar la pantalla no se vuelve a buscar
		if (estado == null) actualizaciones.alIniciar()
	}

	override fun onStart() {
		super.onStart()
		Reproductor.alCambiar = avisoReproductor
		avisoReproductor(Reproductor.hablando)
	}

	override fun onStop() {
		if (Reproductor.alCambiar === avisoReproductor) Reproductor.alCambiar = null
		super.onStop()
	}

	override fun onResume() {
		super.onResume()
		// Al volver de los ajustes de Android puede haber cambiado el motor predeterminado,
		// y al volver de otra pantalla de la app (un perfil cargado), cualquier ajuste
		mostrarEstadoDelMotor()
		mostrarVoz()
	}

	// --- Voz: idioma, voz, velocidad, tono y volumen ---------------------------------

	/** Monta un deslizador sobre un parámetro del motor. Si este motor no lo tiene, el deslizador no se muestra. */
	private fun deslizador(@IdRes id: Int, clave: String, @StringRes titulo: Int, @StringRes pista: Int) {
		val vista = findViewById<View>(id)
		val p = Almacen.esquema.numericos[clave]
		if (p == null) {
			vista.visibility = View.GONE
			return
		}
		val porCiento = Presentacion.unidad(p) == Presentacion.Unidad.POR_CIENTO
		deslizadores += clave to Deslizador(
			raiz = vista,
			titulo = getString(titulo),
			pista = getString(pista),
			minimo = p.min,
			maximo = p.max,
			paso = Presentacion.paso(p),
			inicial = p.defecto,
			formato = { v -> if (porCiento) getString(R.string.valor_por_ciento, v) else getString(R.string.valor_numero, v) },
			alCambiar = { v -> Almacen.fijarNumero(clave, v) },
		)
	}

	/** Pone en los botones y en los deslizadores lo que hay guardado. */
	private fun mostrarVoz() {
		val idiomas = Motor.idiomas
		val personajes = Motor.personajes
		val hayMotor = idiomas.isNotEmpty() && personajes.isNotEmpty()
		botonIdioma.visibility = if (hayMotor) View.VISIBLE else View.GONE
		botonPersonaje.visibility = if (hayMotor) View.VISIBLE else View.GONE
		if (hayMotor) {
			val codigo = Almacen.idiomaPredeterminado()
			val idioma = idiomas.firstOrNull { it.codigo == codigo }
			botonIdioma.text = getString(R.string.boton_idioma, idioma?.nombre(enEspanol) ?: codigo)
			val id = Almacen.personajePara(codigo)
			val personaje = personajes.firstOrNull { it.id == id }
			botonPersonaje.text = getString(R.string.boton_personaje, personaje?.nombre ?: id)
		}
		for ((clave, deslizador) in deslizadores) deslizador.valor = Almacen.numero(clave)
		val hayAjustes = Almacen.esquema.esNumerico(Claves.MODO_PAUSAS)
		potenciador.visibility = if (hayAjustes) View.VISIBLE else View.GONE
		botonPausas.visibility = if (hayAjustes) View.VISIBLE else View.GONE
		if (hayAjustes) {
			potenciador.isChecked = Almacen.activo(Claves.POTENCIADOR)
			val modos = resources.getStringArray(R.array.opciones_modo_pausas)
			botonPausas.text = getString(R.string.boton_pausas, modos.getOrElse(Almacen.numero(Claves.MODO_PAUSAS)) { "" })
		}
	}

	private fun elegirPausas() {
		val modos = resources.getStringArray(R.array.opciones_modo_pausas).toMutableList()
		// Las dos duraciones no están en esta pantalla: la opción dice dónde se eligen
		if (Escala.PAUSAS_PERSONALIZADAS in modos.indices) modos[Escala.PAUSAS_PERSONALIZADAS] = getString(R.string.pausas_personalizadas_donde)
		elegirUno(getString(R.string.ajuste_modo_pausas), modos, Almacen.numero(Claves.MODO_PAUSAS)) { elegido ->
			Almacen.fijarNumero(Claves.MODO_PAUSAS, elegido)
			mostrarVoz()
		}
	}

	private fun elegirIdioma() {
		val idiomas = Motor.idiomas
		val actual = idiomas.indexOfFirst { it.codigo == Almacen.idiomaPredeterminado() }
		elegirUno(getString(R.string.elegir_idioma), idiomas.map { it.nombre(enEspanol) }, actual) { elegido ->
			Almacen.fijarTexto(Claves.IDIOMA, idiomas[elegido].codigo)
			mostrarVoz()
		}
	}

	private fun elegirPersonaje() {
		val personajes = Motor.personajes
		val idioma = Almacen.idiomaPredeterminado()
		val actual = personajes.indexOfFirst { it.id == Almacen.personajePara(idioma) }
		val nombres = personajes.map { getString(R.string.personaje_con_descripcion, it.nombre, it.descripcion(enEspanol)) }
		elegirUno(getString(R.string.elegir_personaje), nombres, actual) { elegido ->
			// Al cambiar de voz, el tono, la inflexión, la cabeza, la rugosidad y el soplo pasan a ser los suyos
			Almacen.fijarTexto(Claves.PERSONAJE, personajes[elegido].id)
			// Si el idioma predeterminado tenía una voz propia, se quita: aquí se elige la que se va a oír
			Almacen.fijarTexto(Claves.personajeDe(idioma), "")
			mostrarVoz()
		}
	}

	// --- Voz del sistema --------------------------------------------------------------

	/** Dice si Tiresias es ya la voz del sistema. El botón para establecerla se ofrece mientras no lo sea. */
	private fun mostrarEstadoDelMotor() {
		if (!Motor.disponible) {
			estadoMotor.setText(R.string.estado_sin_motor)
			return
		}
		@Suppress("DEPRECATION") // Sigue siendo la forma de leerlo sin enlazar un TextToSpeech
		val predeterminado = try {
			Settings.Secure.getString(contentResolver, Settings.Secure.TTS_DEFAULT_SYNTH)
		} catch (e: SecurityException) {
			Log.e(ETIQUETA, "No se permite leer el motor de voz predeterminado", e)
			null
		}
		when (predeterminado) {
			null, "" -> {
				estadoMotor.setText(R.string.estado_desconocido)
				botonEstablecer.setText(R.string.abrir_ajustes_voz)
			}
			packageName -> {
				estadoMotor.setText(R.string.estado_es_predeterminado)
				botonEstablecer.setText(R.string.abrir_ajustes_voz)
			}
			else -> {
				estadoMotor.setText(R.string.estado_no_es_predeterminado)
				botonEstablecer.setText(R.string.establecer_voz_sistema)
			}
		}
	}

	/**
	 * Abre la pantalla de Android donde se elige el motor de voz preferido.
	 * Una app no puede cambiarlo por su cuenta: lo elige la persona allí.
	 */
	private fun abrirAjustesDeVozDelSistema() {
		val intentos = listOf(Intent("com.android.settings.TTS_SETTINGS"), Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS), Intent(Settings.ACTION_SETTINGS))
		for (intento in intentos) {
			try {
				startActivity(intento)
				return
			} catch (e: ActivityNotFoundException) {
				Log.e(ETIQUETA, "Este dispositivo no tiene la pantalla ${intento.action}", e)
			} catch (e: SecurityException) {
				Log.e(ETIQUETA, "No se permite abrir la pantalla ${intento.action}", e)
			}
		}
		mensaje(getString(R.string.establecer_voz_sistema), getString(R.string.error_sin_ajustes_voz))
	}

	private companion object {
		const val ETIQUETA = "TiresiasPrincipal"
	}
}
