// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts

import es.tiresias.tts.actualizaciones.Actualizador
import es.tiresias.tts.actualizaciones.FalloActualizacion
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

/** Lo que se acepta de GitHub y cómo se comparan las versiones. */
class ActualizadorTest {

	private val huella = "a".repeat(64)
	private val notas = "Texto. English below.\r\n\r\n## Qué cambia\r\n\r\n- La **jota** de `Ángel`.\r\n- Otra cosa.\r\n\r\n## Qué descargar\r\n\r\n- NVDA.\r\n\r\n## What changes\r\n\r\n- The \"j\".\r\n"

	private fun respuesta(
		etiqueta: String = "v9.9.9",
		nombre: String = "TiresiasTTS-9.9.9.apk",
		url: String = "https://github.com/hxebolax/TiresiasTTS/releases/download/v9.9.9/TiresiasTTS-9.9.9.apk",
		digest: String = "sha256:$huella",
	): String = org.json.JSONObject()
		.put("tag_name", etiqueta)
		.put("body", notas)
		.put(
			"assets",
			org.json.JSONArray()
				.put(org.json.JSONObject().put("name", "otro.zip"))
				.put(org.json.JSONObject().put("name", nombre).put("browser_download_url", url).put("digest", digest).put("size", 123)),
		).toString()

	@Test
	fun compararVersiones() {
		assertTrue(Actualizador.compararVersiones("1.3.10", "1.3.9") > 0)
		assertTrue(Actualizador.compararVersiones("1.4", "1.3.9") > 0)
		assertTrue(Actualizador.compararVersiones("1.3.2", "1.3.3") < 0)
		assertEquals(0, Actualizador.compararVersiones("1.3", "1.3.0"))
	}

	@Test
	fun leerLaVersionDeGitHub() {
		val v = Actualizador.analizar(respuesta(), enEspanol = true)
		assertEquals("9.9.9", v.version)
		assertEquals(huella, v.sha256)
		assertEquals(123L, v.tamano)
		assertEquals("La jota de Ángel.\nOtra cosa.", v.notas)
		assertTrue(Actualizador.esNueva(v))
		assertEquals("The \"j\".", Actualizador.analizar(respuesta(), enEspanol = false).notas)
		assertEquals("", Actualizador.novedades("Sin apartados", true))
	}

	@Test
	fun rechazarLoQueNoEsDelProyecto() {
		val malas = listOf(
			respuesta(url = "https://github.com/otro/TiresiasTTS/releases/download/v9.9.9/TiresiasTTS-9.9.9.apk"),
			respuesta(url = "http://github.com/hxebolax/TiresiasTTS/releases/download/v9.9.9/TiresiasTTS-9.9.9.apk"),
			respuesta(nombre = "../TiresiasTTS-9.9.9.apk"),
			respuesta(etiqueta = "v9.9.9/../x"),
			respuesta(etiqueta = "v99999999999.1"),
			respuesta(digest = ""),
			"{}",
		)
		for (mala in malas) assertThrows(mala, FalloActualizacion::class.java) { Actualizador.analizar(mala, true) }
	}
}
