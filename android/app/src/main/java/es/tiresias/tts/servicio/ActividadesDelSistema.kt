// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.servicio

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.speech.tts.TextToSpeech
import es.tiresias.tts.datos.Almacen
import es.tiresias.tts.datos.CodigosIdioma
import es.tiresias.tts.motor.Motor

/*
 * Actividades sin interfaz que Android exige a un motor de texto a voz.
 * Las tres responden y terminan al instante, dentro de onCreate.
 */

/** CHECK_TTS_DATA: dice qué voces están instaladas. Todo va dentro de la app, así que siempre están todas. */
class ComprobarDatosActivity : Activity() {
	override fun onCreate(estado: Bundle?) {
		super.onCreate(estado)
		Almacen.iniciar(this)
		val disponibles = ArrayList(Almacen.esquema.idiomas.map { CodigosIdioma.etiquetaIso3(it) }.distinct())
		val respuesta = Intent()
			.putStringArrayListExtra(TextToSpeech.Engine.EXTRA_AVAILABLE_VOICES, disponibles)
			.putStringArrayListExtra(TextToSpeech.Engine.EXTRA_UNAVAILABLE_VOICES, ArrayList())
		val codigo = if (disponibles.isEmpty()) TextToSpeech.Engine.CHECK_VOICE_DATA_FAIL else TextToSpeech.Engine.CHECK_VOICE_DATA_PASS
		setResult(codigo, respuesta)
		finish()
	}
}

/** INSTALL_TTS_DATA: no hay nada que descargar ni instalar. */
class InstalarDatosActivity : Activity() {
	override fun onCreate(estado: Bundle?) {
		super.onCreate(estado)
		setResult(RESULT_OK)
		finish()
	}
}

/** GET_SAMPLE_TEXT: el texto del botón «Escuchar un ejemplo» de los ajustes de Android, en el idioma pedido. */
class TextoDeMuestraActivity : Activity() {
	override fun onCreate(estado: Bundle?) {
		super.onCreate(estado)
		Almacen.iniciar(this)
		val predeterminado = Almacen.idiomaPredeterminado()
		val idioma = CodigosIdioma.resolver(
			intent?.getStringExtra("language"),
			intent?.getStringExtra("country"),
			Almacen.esquema.idiomas,
			predeterminado,
			intent?.getStringExtra("variant"),
			Motor::resolverIdioma,
		)?.codigo ?: predeterminado
		val respuesta = Intent().putExtra(TextToSpeech.Engine.EXTRA_SAMPLE_TEXT, Motor.muestraDe(idioma))
		setResult(TextToSpeech.LANG_AVAILABLE, respuesta)
		finish()
	}
}
