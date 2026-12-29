// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.interfaz

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView
import es.tiresias.tts.BuildConfig
import es.tiresias.tts.R
import es.tiresias.tts.accesibilidad.dp
import es.tiresias.tts.accesibilidad.encabezado
import es.tiresias.tts.motor.Motor

/**
 * Texto con encabezados: el manual de la app (en el idioma de la interfaz) o,
 * con el extra [ACERCA_DE], la pantalla «Acerca de»: versión, autor, licencia,
 * privacidad y avisos de terceros. TalkBack puede saltar de apartado en
 * apartado con la navegación por encabezados.
 */
class AyudaActivity : ActividadBase() {

	private lateinit var contenido: LinearLayout

	override fun onCreate(estado: Bundle?) {
		super.onCreate(estado)
		val acercaDe = intent.getBooleanExtra(ACERCA_DE, false)
		montar(R.layout.actividad_texto, getString(if (acercaDe) R.string.seccion_acerca else R.string.seccion_ayuda))
		contenido = findViewById(R.id.contenido)
		if (acercaDe) {
			apartado(
				getString(R.string.acerca_titulo_versiones),
				getString(R.string.acerca_versiones, BuildConfig.VERSION_NAME, Motor.version.ifEmpty { getString(R.string.version_desconocida) }),
			)
			apartado(getString(R.string.acerca_titulo_autor), getString(R.string.acerca_autor))
			apartado(getString(R.string.acerca_titulo_privacidad), getString(R.string.acerca_privacidad))
			apartado(getString(R.string.acerca_titulo_licencias), getString(R.string.acerca_licencias))
		} else {
			val titulos = resources.getStringArray(R.array.manual_titulos)
			val textos = resources.getStringArray(R.array.manual_textos)
			for (i in titulos.indices) apartado(titulos[i], textos.getOrElse(i) { "" })
		}
	}

	private fun apartado(titulo: String, texto: String) {
		val margen = dp(this, 16)
		contenido.addView(
			TextView(this).apply {
				text = titulo
				setTextAppearance(com.google.android.material.R.style.TextAppearance_Material3_TitleLarge)
				setPadding(0, margen, 0, margen / 2)
				encabezado()
			},
			LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT),
		)
		contenido.addView(
			TextView(this).apply {
				text = texto
				setTextAppearance(com.google.android.material.R.style.TextAppearance_Material3_BodyLarge)
				setLineSpacing(0f, 1.2f)
			},
			LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT),
		)
	}

	companion object {
		private const val ACERCA_DE = "acerca_de"

		fun intencion(contexto: Context, acercaDe: Boolean): Intent =
			Intent(contexto, AyudaActivity::class.java).putExtra(ACERCA_DE, acercaDe)
	}
}
