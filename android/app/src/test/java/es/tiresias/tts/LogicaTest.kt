// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts

import es.tiresias.tts.datos.Catalogo
import es.tiresias.tts.datos.Claves
import es.tiresias.tts.datos.CodigosIdioma
import es.tiresias.tts.datos.Copia
import es.tiresias.tts.datos.Diccionario
import es.tiresias.tts.datos.Entrada
import es.tiresias.tts.datos.Escala
import es.tiresias.tts.datos.Esquema
import es.tiresias.tts.datos.Migracion
import es.tiresias.tts.datos.NombreVoz
import es.tiresias.tts.datos.Ordenes
import es.tiresias.tts.datos.Parametro
import es.tiresias.tts.datos.Perfil
import es.tiresias.tts.datos.Presentacion
import es.tiresias.tts.datos.Rasgos
import org.json.JSONObject
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

/** Pruebas de la lógica pura (sin Android ni biblioteca nativa). */
class LogicaTest {

	private val idiomas = listOf("es-ES", "es-MX", "en-US", "en-GB", "pt-BR", "pt-PT", "fr-FR", "it-IT", "de-DE", "ca-ES", "gl-ES", "fr-CA", "fi-FI")

	// Con el mismo formato que entrega Nativo.parametros()
	private val textoParametros = "1\tvelocidad\t0\t250\t50\n2\ttono\t0\t100\t50\n12\tacelerar\t0\t1\t0\n" +
		"13\tpuntuacion\t0\t3\t1\n17\tfrecuencia_muestreo\t8000\t48000\t22050\n"

	// Todo lo que interviene en la escala de IBMTTS
	private val textoCompleto = textoParametros + "3\tentonacion\t0\t100\t50\n4\tvolumen\t0\t100\t92\n5\tcabeza\t0\t100\t50\n" +
		"6\taspereza\t0\t100\t0\n7\tsoplo\t0\t100\t0\n9\tpausas\t0\t100\t50\n21\tpausa_frase\t0\t300\t50\n22\tpausa_coma\t0\t300\t50\n" +
		"14\temojis\t0\t1\t1\n20\ttonos_piel\t0\t1\t1\n23\trepeticiones\t0\t1\t1\n15\tnumeros\t0\t2\t0\n34\tcifras_desde\t0\t20\t0\n" +
		"18\tabreviaturas\t0\t2\t1\n27\tsiglas\t0\t1\t1\n30\textranjerismos\t0\t1\t1\n11\ttemblor\t0\t100\t50\n" +
		"26\tdecir_mayuscula\t0\t1\t0\n16\tmayusculas_tono\t0\t100\t0\n36\tvelocidad_deletreo\t25\t200\t100\n" +
		"29\tagudos_clasicos\t0\t1\t0\n31\tagudos_extendidos\t0\t100\t0\n35\ttransiciones\t0\t1\t0\n" +
		"32\tgraves\t0\t100\t50\n33\tpreguntas\t0\t2\t2\n"

	// Los rasgos de tres voces del motor (nucleo/src/voces.rs)
	private val rasgos = mapOf(
		"tiresias" to Rasgos(cabeza = 50, tono = 65, inflexion = 30, rugosidad = 0, soplo = 0),
		"manto" to Rasgos(cabeza = 50, tono = 81, inflexion = 30, rugosidad = 0, soplo = 50),
		"atlas" to Rasgos(cabeza = 88, tono = 53, inflexion = 42, rugosidad = 0, soplo = 0),
	)

	private fun esquema(texto: String = textoParametros) = Esquema(Catalogo.parametros(texto), idiomas, listOf("tiresias", "manto", "atlas"), rasgos)

	// --- Catálogo ------------------------------------------------------------------

	@Test
	fun parametrosDelMotor() {
		val p = Catalogo.parametros(textoParametros)
		assertEquals(5, p.size)
		assertEquals("velocidad", p[0].clave)
		assertEquals(50, p[0].defecto)
		assertEquals(250, p[0].max)
		assertEquals(8000, p[4].min)
		assertEquals(48000, p[4].max)
	}

	@Test
	fun parametrosMalFormadosSeIgnoran() {
		assertTrue(Catalogo.parametros(null).isEmpty())
		assertTrue(Catalogo.parametros("").isEmpty())
		assertEquals(1, Catalogo.parametros("basura\nx\ty\n3\tentonacion\t0\t100\t50\n9\tmal\t10\t0\t5").size)
	}

	@Test
	fun idiomasYPersonajes() {
		val i = Catalogo.idiomas("es-ES\tEspañol (España)\tSpanish (Spain)\nen-US\tInglés\tEnglish")
		assertEquals(listOf("es-ES", "en-US"), i.map { it.codigo })
		assertEquals("Español (España)", i[0].nombre(true))
		assertEquals("Spanish (Spain)", i[0].nombre(false))
		val v = Catalogo.personajes("tiresias\tTiresias\tHombre adulto\tAdult male\nrota")
		assertEquals(1, v.size)
		assertEquals("Adult male", v[0].descripcion(false))
	}

	@Test
	fun nombresDeVoz() {
		assertEquals("es-ES-tiresias", NombreVoz.componer("es-ES", "tiresias"))
		assertEquals("es-MX" to "manto", NombreVoz.separar("es-MX-manto"))
		assertNull(NombreVoz.separar(null))
		assertNull(NombreVoz.separar("tiresias"))
		assertNull(NombreVoz.separar("es-ES-"))
	}

	// --- Códigos de idioma ---------------------------------------------------------

	@Test
	fun codigosDeTresYDeDosLetras() {
		assertEquals("es", CodigosIdioma.idioma2("spa"))
		assertEquals("es", CodigosIdioma.idioma2("es"))
		assertEquals("es", CodigosIdioma.idioma2("ES"))
		assertEquals("en", CodigosIdioma.idioma2("eng"))
		assertEquals("pt", CodigosIdioma.idioma2("por"))
		assertEquals("fr", CodigosIdioma.idioma2("fra"))
		assertEquals("fr", CodigosIdioma.idioma2("fre"))
		assertEquals("it", CodigosIdioma.idioma2("ita"))
		assertEquals("de", CodigosIdioma.idioma2("deu"))
		assertEquals("de", CodigosIdioma.idioma2("ger"))
		assertEquals("ca", CodigosIdioma.idioma2("cat"))
		assertEquals("gl", CodigosIdioma.idioma2("glg"))
		assertEquals("es", CodigosIdioma.idioma2("es_MX"))
		assertEquals("", CodigosIdioma.idioma2(null))
		assertEquals("ES", CodigosIdioma.pais2("ESP"))
		assertEquals("MX", CodigosIdioma.pais2("mex"))
		assertEquals("US", CodigosIdioma.pais2("USA"))
		assertEquals("GB", CodigosIdioma.pais2("GBR"))
		assertEquals("BR", CodigosIdioma.pais2("BRA"))
		assertEquals("PT", CodigosIdioma.pais2("PRT"))
		assertEquals("ES", CodigosIdioma.pais2("es"))
		assertEquals("", CodigosIdioma.pais2(""))
	}

	@Test
	fun resolverIdiomaYPais() {
		assertEquals(CodigosIdioma.Resuelto("es-ES", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("spa", "ESP", idiomas))
		assertEquals(CodigosIdioma.Resuelto("es-ES", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("es", "ES", idiomas))
		assertEquals(CodigosIdioma.Resuelto("es-MX", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("spa", "MEX", idiomas))
		assertEquals(CodigosIdioma.Resuelto("en-US", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("eng", "USA", idiomas))
		assertEquals(CodigosIdioma.Resuelto("en-GB", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("eng", "GBR", idiomas))
		assertEquals(CodigosIdioma.Resuelto("pt-BR", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("por", "BRA", idiomas))
		assertEquals(CodigosIdioma.Resuelto("pt-PT", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("por", "PRT", idiomas))
		assertEquals("fr-FR", CodigosIdioma.resolver("fra", "FRA", idiomas)?.codigo)
		assertEquals(CodigosIdioma.Resuelto("fr-CA", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("fra", "CAN", idiomas))
		assertEquals("fr-FR", CodigosIdioma.resolver("fre", "", idiomas)?.codigo)
		assertEquals(CodigosIdioma.Resuelto("fi-FI", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("fin", "FIN", idiomas))
		assertEquals("it-IT", CodigosIdioma.resolver("ita", "ITA", idiomas)?.codigo)
		assertEquals("de-DE", CodigosIdioma.resolver("deu", "DEU", idiomas)?.codigo)
		assertEquals("ca-ES", CodigosIdioma.resolver("cat", "ESP", idiomas)?.codigo)
		assertEquals("gl-ES", CodigosIdioma.resolver("glg", "", idiomas)?.codigo)
	}

	@Test
	fun laVarianteElegidaMandaEnSuIdioma() {
		// Teléfono en español de México y español de España elegido en la app
		assertEquals("es-ES", CodigosIdioma.conElegido("es-MX", "es-ES"))
		assertEquals("en-GB", CodigosIdioma.conElegido("en-US", "en-GB"))
		assertEquals("en-US", CodigosIdioma.conElegido("en-US", "es-ES"))
		// Sin elección se dice lo que se pide
		assertEquals("es-MX", CodigosIdioma.conElegido("es-MX", null))
	}

	@Test
	fun resolverSinPaisUsaElPreferido() {
		assertEquals(CodigosIdioma.Resuelto("es-ES", CodigosIdioma.DISPONIBLE), CodigosIdioma.resolver("spa", "", idiomas))
		assertEquals(CodigosIdioma.Resuelto("es-MX", CodigosIdioma.DISPONIBLE), CodigosIdioma.resolver("spa", null, idiomas, "es-MX"))
		// El preferido de otro idioma no cuenta
		assertEquals("en-US", CodigosIdioma.resolver("en", "", idiomas, "es-MX")?.codigo)
	}

	/** Imita lo que responde el motor (Nativo.resolverIdioma) con los idiomas de estas pruebas. */
	private fun motorDePrueba(etiqueta: String): String? {
		val partes = etiqueta.lowercase().split('-')
		val region = partes.getOrElse(1) { "" }
		return when (partes[0]) {
			"es" -> if (region.isEmpty() || region == "es") "es-ES" else "es-MX"
			"pt" -> if (region == "br") "pt-BR" else "pt-PT"
			"en" -> if (region in setOf("gb", "au", "nz", "ie", "za", "in")) "en-GB" else "en-US"
			else -> idiomas.firstOrNull { it.lowercase().startsWith(partes[0] + "-") }
		}
	}

	@Test
	fun resolverVariantesCercanas() {
		fun r(idioma: String, pais: String) = CodigosIdioma.resolver(idioma, pais, idiomas, null, null, ::motorDePrueba)
		// Español de América → la variante que diga el motor, y con país para que Android no lo descarte
		assertEquals(CodigosIdioma.Resuelto("es-MX", CodigosIdioma.CON_PAIS), r("spa", "ARG"))
		assertEquals(CodigosIdioma.Resuelto("en-GB", CodigosIdioma.CON_PAIS), r("eng", "AUS"))
		// El motor no ofrece nada más cercano que su voz general: solo «disponible»
		assertEquals(CodigosIdioma.Resuelto("en-US", CodigosIdioma.DISPONIBLE), r("eng", "CAN"))
		assertEquals(CodigosIdioma.Resuelto("fr-FR", CodigosIdioma.DISPONIBLE), r("fra", "BEL"))
		// El francés de Canadá tiene voz propia
		assertEquals(CodigosIdioma.Resuelto("fr-CA", CodigosIdioma.CON_PAIS), r("fra", "CAN"))
		// Sin motor a quien preguntar: la general del idioma
		assertEquals(CodigosIdioma.Resuelto("es-ES", CodigosIdioma.DISPONIBLE), CodigosIdioma.resolver("spa", "ARG", idiomas))
	}

	@Test
	fun codigosConDialectoYRegionNumerica() {
		val lista = listOf("es-ES", "es-ES-andaluz", "es-IC", "es-MX", "es-419", "ca-ES", "ca-ES-valencia", "eu-ES")
		assertEquals("es", CodigosIdioma.base("es-ES-andaluz"))
		assertEquals("ES", CodigosIdioma.pais("es-ES-andaluz"))
		assertEquals("andaluz", CodigosIdioma.variante("es-ES-andaluz"))
		assertEquals("419", CodigosIdioma.pais("es-419"))
		assertEquals("", CodigosIdioma.variante("es-419"))
		assertEquals("", CodigosIdioma.pais("ca-valencia"))
		assertEquals("valencia", CodigosIdioma.variante("ca-valencia"))
		// Idioma y país: la voz general de ese país, no el dialecto
		assertEquals(CodigosIdioma.Resuelto("es-ES", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("spa", "ESP", lista))
		// Con dialecto, por el campo de variante o dentro de la etiqueta
		assertEquals(CodigosIdioma.Resuelto("es-ES-andaluz", CodigosIdioma.CON_VARIANTE), CodigosIdioma.resolver("spa", "ESP", lista, null, "andaluz"))
		assertEquals(CodigosIdioma.Resuelto("ca-ES-valencia", CodigosIdioma.CON_VARIANTE), CodigosIdioma.resolver("ca-ES-valencia", null, lista))
		assertEquals("ca-ES-valencia", CodigosIdioma.resolver("cat", "", lista, null, "valencia")?.codigo)
		// El dialecto preferido por el usuario gana cuando solo se pide el idioma o su país
		assertEquals("es-ES-andaluz", CodigosIdioma.resolver("es", "", lista, "es-ES-andaluz")?.codigo)
		assertEquals("es-ES-andaluz", CodigosIdioma.resolver("es", "ES", lista, "es-ES-andaluz")?.codigo)
		assertEquals(CodigosIdioma.Resuelto("es-419", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("es", "419", lista))
		assertEquals(CodigosIdioma.Resuelto("es-IC", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("es", "IC", lista))
		// Euskera con los dos códigos de tres letras
		assertEquals("eu-ES", CodigosIdioma.resolver("eus", "ESP", lista)?.codigo)
		assertEquals("eu-ES", CodigosIdioma.resolver("baq", "", lista)?.codigo)
		assertEquals("andaluz", CodigosIdioma.iso3("es-ES-andaluz")[2])
		assertEquals("valencia", CodigosIdioma.local("ca-ES-valencia").variant)
		assertEquals("es-ES-andaluz" to "atlas", NombreVoz.separar("es-ES-andaluz-atlas"))
	}

	@Test
	fun resolverEtiquetasYNoAdmitidos() {
		assertEquals(CodigosIdioma.Resuelto("es-MX", CodigosIdioma.CON_PAIS), CodigosIdioma.resolver("es-MX", "", idiomas))
		assertEquals("en-GB", CodigosIdioma.resolver("en_GB", null, idiomas)?.codigo)
		assertNull(CodigosIdioma.resolver("jpn", "JPN", idiomas))
		assertNull(CodigosIdioma.resolver("", "", idiomas))
		assertNull(CodigosIdioma.resolver(null, null, idiomas))
		assertNull(CodigosIdioma.resolver("spa", "ESP", emptyList()))
	}

	@Test
	fun codigosParaAndroid() {
		assertArrayEquals(arrayOf("spa", "ESP", ""), CodigosIdioma.iso3("es-ES"))
		assertArrayEquals(arrayOf("eng", "USA", ""), CodigosIdioma.iso3("en-US"))
		assertEquals("spa-MEX", CodigosIdioma.etiquetaIso3("es-MX"))
		assertEquals("cat-ESP", CodigosIdioma.etiquetaIso3("ca-ES"))
	}

	// --- Órdenes -------------------------------------------------------------------

	@Test
	fun limpiarQuitaLosEscapes() {
		assertEquals("hola{v=500} mundo", Ordenes.limpiar("ho\u001bla\u001b{v=500} mundo"))
		assertEquals("sin cambios", Ordenes.limpiar("sin cambios"))
		assertEquals("", Ordenes.limpiar(null))
	}

	@Test
	fun prefijoDeVelocidadYTono() {
		assertEquals("\u001b{v=250}\u001b{t=120}", Ordenes.prefijo(250, 120, true, true))
		assertEquals("\u001b{v=250}", Ordenes.prefijo(250, 120, true, false))
		assertEquals("\u001b{t=120}", Ordenes.prefijo(250, 120, false, true))
		assertEquals("", Ordenes.prefijo(250, 120, false, false))
		// Lo normal no genera orden
		assertEquals("", Ordenes.prefijo(100, 100, true, true))
	}

	@Test
	fun prefijoConValoresExtremos() {
		// TalkBack pide velocidades muy altas: no se recortan
		assertEquals("\u001b{v=600}", Ordenes.prefijo(600, 100, true, true))
		assertEquals("\u001b{v=10}\u001b{t=2000}", Ordenes.prefijo(1, 99999, true, true))
		// Cero o negativo no tiene sentido: cuenta como normal
		assertEquals("", Ordenes.prefijo(0, -5, true, true))
	}

	@Test
	fun caracterSuelto() {
		assertEquals('a'.code, Ordenes.caracterSuelto("a"))
		assertEquals('.'.code, Ordenes.caracterSuelto("."))
		assertEquals(' '.code, Ordenes.caracterSuelto(" "))
		assertEquals(0x1F600, Ordenes.caracterSuelto("\uD83D\uDE00"))
		// Un signo con espacios alrededor también cuenta; una letra con espacios, no
		assertEquals('?'.code, Ordenes.caracterSuelto(" ? "))
		assertNull(Ordenes.caracterSuelto(" a "))
		assertNull(Ordenes.caracterSuelto("ab"))
		assertNull(Ordenes.caracterSuelto(""))
		assertNull(Ordenes.caracterSuelto("    .    "))
	}

	// --- Escala de IBMTTS ------------------------------------------------------------

	@Test
	fun velocidadComoEnIbmtts() {
		// De 0 a 100 recorre de 40 a 156 en la escala del motor
		assertEquals(40.0, Escala.velocidadDelMotor(0, false), 1e-9)
		assertEquals(98.0, Escala.velocidadDelMotor(50, false), 1e-9)
		assertEquals(103.8, Escala.velocidadDelMotor(55, false), 1e-9)
		assertEquals(156.0, Escala.velocidadDelMotor(100, false), 1e-9)
		// El potenciador multiplica por 1,6, con tope en 250
		assertEquals(166.08, Escala.velocidadDelMotor(55, true), 1e-9)
		assertEquals(249.6, Escala.velocidadDelMotor(100, true), 1e-9)
		assertEquals(64.0, Escala.velocidadDelMotor(0, true), 1e-9)
		// Fuera de rango se recorta
		assertEquals(156.0, Escala.velocidadDelMotor(500, false), 1e-9)
		assertEquals(40.0, Escala.velocidadDelMotor(-3, false), 1e-9)
		// 50 del motor es el ritmo normal; cada punto multiplica por e^0,0202
		assertEquals(1.0, Escala.ritmo(50.0), 1e-9)
		assertEquals(2.0, Escala.ritmo(50.0 + Math.log(2.0) / 0.0202), 1e-9)
		assertEquals(2.96, Escala.ritmo(Escala.velocidadDelMotor(55, false)), 0.01)
		// Por encima de 110 el motor acelera algo menos (Ajustes::tempo): un 8 % menos a 170
		assertEquals(Math.exp(60 * 0.0202), Escala.ritmo(110.0), 1e-9)
		assertEquals(Math.exp(120 * 0.0202) / 1.078, Escala.ritmo(170.0), 1e-9)
	}

	/** Lo que llega al motor con unos ajustes guardados y la voz dada. */
	private fun alMotor(ajustes: Map<String, Int>, voz: String): Map<String, Int> {
		val e = esquema(textoCompleto)
		val lee = { clave: String -> ajustes[clave] ?: e.numericos.getValue(clave).defecto }
		return e.delMotor.associate { it.clave to Escala.valorDelMotor(it, lee, e.rasgosDe(voz)) }
	}

	@Test
	fun valoresInicialesDeLaApp() {
		val e = esquema(textoCompleto)
		val inicial = e.numerosIniciales()
		assertEquals(55, inicial["velocidad"])
		assertEquals(0, inicial[Claves.POTENCIADOR])
		assertEquals(65, inicial["tono"])
		assertEquals(35, inicial["entonacion"])
		assertEquals(95, inicial["volumen"])
		assertEquals(50, inicial["cabeza"])
		assertEquals(0, inicial["aspereza"])
		assertEquals(0, inicial["soplo"])
		assertEquals(Escala.PAUSAS_ACORTAR_TODAS, inicial[Claves.MODO_PAUSAS])
		assertEquals(22050, inicial["frecuencia_muestreo"])
		assertEquals("tiresias", e.personajeInicial)
		// La velocidad de la app va de 0 a 100 aunque la del motor llegue a 250
		assertEquals(100, e.numericos.getValue("velocidad").max)
		// El acelerador del motor no es un ajuste de la app: lo sustituye el potenciador
		assertFalse(e.esNumerico("acelerar"))
		assertTrue(e.esNumerico(Claves.POTENCIADOR))
		// Y así llegan al motor con la voz inicial
		val m = alMotor(emptyMap(), "tiresias")
		assertEquals(104, m["velocidad"])
		assertEquals(0, m["acelerar"])
		assertEquals(50, m["tono"])
		assertEquals(55, m["entonacion"])
		assertEquals(95, m["volumen"])
		assertEquals(50, m["cabeza"])
		assertEquals(0, m["aspereza"])
		assertEquals(0, m["soplo"])
		assertEquals(4, m["pausa_frase"])
		assertEquals(4, m["pausa_coma"])
		assertEquals(50, m["pausas"])
		assertEquals(22050, m["frecuencia_muestreo"])
	}

	@Test
	fun idiomaInicialSegunElSistema() {
		val e = esquema()
		// El idioma del sistema, si el motor lo tiene
		assertEquals("en-US", e.idiomaPara("en", "US", "", ::motorDePrueba))
		assertEquals("en-GB", e.idiomaPara("en", "GB", "", ::motorDePrueba))
		assertEquals("es-MX", e.idiomaPara("es", "MX", "", ::motorDePrueba))
		assertEquals("pt-BR", e.idiomaPara("pt", "BR", "", ::motorDePrueba))
		assertEquals("gl-ES", e.idiomaPara("gl", "ES", "", ::motorDePrueba))
		// Una región que el motor no tiene tal cual: la variante que diga el motor
		assertEquals("es-MX", e.idiomaPara("es", "AR", "", ::motorDePrueba))
		assertEquals("en-GB", e.idiomaPara("en", "AU", "", ::motorDePrueba))
		assertEquals("fr-FR", e.idiomaPara("fr", "BE", "", ::motorDePrueba))
		assertEquals("fr-CA", e.idiomaPara("fr", "CA", "", ::motorDePrueba))
		// Solo el idioma, sin país
		assertEquals("de-DE", e.idiomaPara("de", "", "", ::motorDePrueba))
		// Un idioma que el motor no habla: español de España como reserva
		assertEquals("es-ES", e.idiomaPara("ja", "JP", "", ::motorDePrueba))
		assertEquals("es-ES", e.idiomaPara("", "", "", ::motorDePrueba))
		assertEquals("es-ES", e.idiomaPara(null, null))
		// La reserva es es-ES aunque no sea el primero del motor; si falta, el primero
		val otro = Esquema(Catalogo.parametros(textoParametros), listOf("en-US", "es-ES"), listOf("tiresias"))
		assertEquals("es-ES", otro.idiomaPara("ja", "JP"))
		assertEquals("en-US", Esquema(Catalogo.parametros(textoParametros), listOf("en-US", "fr-FR"), listOf("tiresias")).idiomaPara("ja", "JP"))
	}

	@Test
	fun potenciadorYTopeDeVelocidad() {
		assertEquals(166, alMotor(mapOf(Claves.POTENCIADOR to 1), "tiresias")["velocidad"])
		assertEquals(250, alMotor(mapOf("velocidad" to 100, Claves.POTENCIADOR to 1), "tiresias")["velocidad"])
		assertEquals(40, alMotor(mapOf("velocidad" to 0), "tiresias")["velocidad"])
		// El acelerador del motor nunca se usa
		assertEquals(0, alMotor(mapOf(Claves.POTENCIADOR to 1), "tiresias")["acelerar"])
	}

	@Test
	fun valoresAbsolutos() {
		// Con el valor igual al rasgo de la voz, el motor recibe el punto neutro
		val neutro = alMotor(mapOf("tono" to 81, "entonacion" to 30, "cabeza" to 50, "aspereza" to 0, "soplo" to 50), "manto")
		assertEquals(50, neutro["tono"])
		assertEquals(50, neutro["entonacion"])
		assertEquals(50, neutro["cabeza"])
		assertEquals(0, neutro["aspereza"])
		assertEquals(0, neutro["soplo"])
		// El mismo número absoluto da distinto ajuste del motor según la voz
		assertEquals(50, alMotor(mapOf("tono" to 65), "tiresias")["tono"])
		assertEquals(34, alMotor(mapOf("tono" to 65), "manto")["tono"])
		assertEquals(62, alMotor(mapOf("tono" to 65), "atlas")["tono"])
		assertEquals(12, alMotor(mapOf("cabeza" to 50), "atlas")["cabeza"])
		// Rugosidad y soplo se suman desde cero y no bajan del rasgo de la voz
		assertEquals(20, alMotor(mapOf("soplo" to 70), "manto")["soplo"])
		assertEquals(0, alMotor(mapOf("soplo" to 10), "manto")["soplo"])
		assertEquals(30, alMotor(mapOf("aspereza" to 30), "tiresias")["aspereza"])
		// Nunca se sale del rango del motor
		assertEquals(97, alMotor(mapOf("tono" to 100), "atlas")["tono"])
		assertEquals(100, alMotor(mapOf("cabeza" to 100), "tiresias")["cabeza"])
		assertEquals(0, alMotor(mapOf("tono" to 0), "manto")["tono"])
		// Una voz que el motor no describe se trata como una voz normal
		assertEquals(Rasgos.NORMALES, esquema().rasgosDe("desconocida"))
	}

	@Test
	fun cambioDeVoz() {
		// Al cambiar de voz, los cinco ajustes pasan a ser los rasgos de la voz nueva...
		val nuevos = Escala.absolutosDe(rasgos.getValue("atlas"))
		assertEquals(mapOf("tono" to 53, "entonacion" to 42, "cabeza" to 88, "aspereza" to 0, "soplo" to 0), nuevos)
		assertEquals(mapOf("tono" to 81, "entonacion" to 30, "cabeza" to 50, "aspereza" to 0, "soplo" to 50), Escala.absolutosDe(rasgos.getValue("manto")))
		// ...y con ellos el motor queda en su punto neutro: la voz suena con su timbre propio
		val m = alMotor(nuevos, "atlas")
		assertEquals(50, m["tono"])
		assertEquals(50, m["entonacion"])
		assertEquals(50, m["cabeza"])
		assertEquals(0, m["aspereza"])
		assertEquals(0, m["soplo"])
	}

	@Test
	fun modosDePausa() {
		val propias = mapOf(Claves.PAUSA_FRASE_MS to 600, Claves.PAUSA_COMA_MS to 75)
		fun pausas(ajustes: Map<String, Int>, modo: Int) = alMotor(ajustes + (Claves.MODO_PAUSAS to modo), "tiresias").let { it["pausa_frase"] to it["pausa_coma"] }
		// Las duraciones elegidas solo cuentan en «personalizadas»
		assertEquals(4 to 4, pausas(propias, Escala.PAUSAS_ACORTAR_TODAS))
		assertEquals(50 to 50, pausas(propias, Escala.PAUSAS_NO_ACORTAR))
		assertEquals(50 to 50, pausas(propias, Escala.PAUSAS_ACORTAR_FINAL))
		assertEquals(75 to 25, pausas(propias, Escala.PAUSAS_PERSONALIZADAS))
		// Las naturales, los extremos y el máximo caben en el motor
		assertEquals(50 to 50, pausas(emptyMap(), Escala.PAUSAS_PERSONALIZADAS))
		assertEquals(0 to 0, pausas(mapOf(Claves.PAUSA_FRASE_MS to 0, Claves.PAUSA_COMA_MS to 0), Escala.PAUSAS_PERSONALIZADAS))
		assertEquals(250 to 267, pausas(mapOf(Claves.PAUSA_FRASE_MS to 2000, Claves.PAUSA_COMA_MS to 800), Escala.PAUSAS_PERSONALIZADAS))
		// La escala general del motor no se toca
		assertEquals(50, alMotor(propias, "tiresias")["pausas"])
	}

	@Test
	fun ajustesQueMuevenVariosParametros() {
		fun caracter(valor: Int) = alMotor(mapOf(Claves.CARACTER to valor), "tiresias").let { listOf(it["agudos_clasicos"], it["transiciones"], it["agudos_extendidos"]) }
		assertEquals(listOf(0, 0, 0), caracter(Escala.CARACTER_CLASICO))
		assertEquals(listOf(1, 0, 0), caracter(Escala.CARACTER_RASPOSO))
		assertEquals(listOf(0, 1, 0), caracter(Escala.CARACTER_SUAVE))
		assertEquals(listOf(0, 0, 100), caracter(Escala.CARACTER_NITIDO))
		fun emojis(valor: Int) = alMotor(mapOf(Claves.LECTURA_EMOJIS to valor), "tiresias").let { it["emojis"] to it["tonos_piel"] }
		assertEquals(0 to 0, emojis(Escala.EMOJIS_NO_LEER))
		assertEquals(1 to 0, emojis(Escala.EMOJIS_SIN_TONO))
		assertEquals(1 to 1, emojis(Escala.EMOJIS_COMPLETOS))
		fun numeros(valor: Int) = alMotor(mapOf("numeros" to valor, Claves.CIFRAS_LARGO to 7), "tiresias").let { it["numeros"] to it["cifras_desde"] }
		assertEquals(0 to 0, numeros(0))
		assertEquals(1 to 0, numeros(1))
		assertEquals(2 to 0, numeros(2))
		assertEquals(0 to 7, numeros(Escala.NUMEROS_LARGOS))
		assertEquals(5, alMotor(mapOf("numeros" to Escala.NUMEROS_LARGOS), "tiresias")["cifras_desde"])
	}

	@Test
	fun loQueNoEsAjusteSeQuedaComoEnElMotor() {
		val e = esquema(textoCompleto)
		val m = alMotor(emptyMap(), "tiresias")
		for (clave in listOf("temblor", "siglas", "pausas", "decir_mayuscula", "mayusculas_tono", "acelerar")) {
			assertFalse(clave, e.esNumerico(clave))
			assertEquals(clave, e.delMotor.first { it.clave == clave }.defecto, m[clave])
		}
		// TalkBack no cubre la puntuación en todas partes: sigue siendo un ajuste
		assertTrue(e.esNumerico("puntuacion"))
	}

	@Test
	fun ajustesQueArrastranAOtro() {
		val e = esquema(textoCompleto)
		assertEquals(Claves.MODO_PAUSAS to Escala.PAUSAS_PERSONALIZADAS, e.arrastra(Claves.PAUSA_FRASE_MS))
		assertEquals(Claves.MODO_PAUSAS to Escala.PAUSAS_PERSONALIZADAS, e.arrastra(Claves.PAUSA_COMA_MS))
		assertEquals(Claves.NUMEROS to Escala.NUMEROS_LARGOS, e.arrastra(Claves.CIFRAS_LARGO))
		assertNull(e.arrastra(Claves.MODO_PAUSAS))
		assertNull(e.arrastra("velocidad"))
	}

	@Test
	fun silencioAlFinalDelTexto() {
		fun lee(modo: Int, frase: Int = 400, coma: Int = 150) = { clave: String ->
			when (clave) {
				Claves.MODO_PAUSAS -> modo
				Claves.PAUSA_FRASE_MS -> frase
				Claves.PAUSA_COMA_MS -> coma
				else -> 0
			}
		}
		// Los modos que acortan no ponen silencio al final
		assertEquals(0.0, Escala.pausaFinalMs("Hola.", lee(Escala.PAUSAS_ACORTAR_TODAS), 1.0), 1e-9)
		assertEquals(0.0, Escala.pausaFinalMs("Hola.", lee(Escala.PAUSAS_ACORTAR_FINAL), 1.0), 1e-9)
		val no = Escala.PAUSAS_NO_ACORTAR
		// Las duraciones del motor (Analizador::pausa)
		assertEquals(397.0, Escala.pausaFinalMs("Hola.", lee(no), 1.0), 1e-9)
		assertEquals(397.0, Escala.pausaFinalMs("¿Seguro?  \n", lee(no), 1.0), 1e-9)
		assertEquals(147.0, Escala.pausaFinalMs("Hola,", lee(no), 1.0), 1e-9)
		assertEquals(147.0, Escala.pausaFinalMs("Hola…", lee(no), 1.0), 1e-9)
		assertEquals(147.0, Escala.pausaFinalMs("Hola...", lee(no), 1.0), 1e-9)
		assertEquals(247.0, Escala.pausaFinalMs("Hola;", lee(no), 1.0), 1e-9)
		assertEquals(397.0, Escala.pausaFinalMs("Hola:", lee(no), 1.0), 1e-9)
		// Sin puntuación al final no hay pausa, ni en un texto vacío
		assertEquals(0.0, Escala.pausaFinalMs("Hola", lee(no), 1.0), 1e-9)
		assertEquals(0.0, Escala.pausaFinalMs("", lee(no), 1.0), 1e-9)
		// Se acorta con el ritmo, que el motor limita a 12
		assertEquals(198.5, Escala.pausaFinalMs("Hola.", lee(no), 2.0), 1e-9)
		assertEquals(397.0 / 12, Escala.pausaFinalMs("Hola.", lee(no), 30.0), 1e-9)
		// «No acortar» no hace caso de las duraciones elegidas; «personalizadas», sí
		assertEquals(397.0, Escala.pausaFinalMs("Hola.", lee(no, frase = 800), 1.0), 1e-9)
		val propias = lee(Escala.PAUSAS_PERSONALIZADAS, frase = 800, coma = 0)
		assertEquals(794.0, Escala.pausaFinalMs("Hola.", propias, 1.0), 1e-9)
		assertEquals(0.0, Escala.pausaFinalMs("Hola,", propias, 1.0), 1e-9)
	}

	@Test
	fun marcasDePalabra() {
		val esc = "\u001b"
		val m = Ordenes.marcar("Hola mundo, adiós.")
		assertEquals("$esc{i=0}Hola $esc{i=1}mundo, $esc{i=2}adiós.", m.texto)
		assertArrayEquals(intArrayOf(0, 5, 12), m.inicios)
		assertArrayEquals(intArrayOf(4, 11, 18), m.finales)
	}

	@Test
	fun marcasQueNoEstorbanAlMotor() {
		val esc = "\u001b"
		// Tras un número no se marca (el motor mira la unidad o el mes que sigue): el tramo se alarga
		val n = Ordenes.marcar("Faltan 5 km para llegar")
		assertEquals("$esc{i=0}Faltan 5 km $esc{i=1}para $esc{i=2}llegar", n.texto)
		assertArrayEquals(intArrayOf(0, 12, 17), n.inicios)
		assertArrayEquals(intArrayOf(11, 16, 23), n.finales)
		// Ni tras una abreviatura corta con punto: «p. ej.» queda entera dentro de un tramo
		val a = Ordenes.marcar("Algo, p. ej. esto")
		assertEquals("$esc{i=0}Algo, $esc{i=1}p. ej. esto", a.texto)
		assertArrayEquals(intArrayOf(5, 17), intArrayOf(a.finales[0], a.finales[1]))
		// Tras el punto de una palabra larga sí
		assertEquals("$esc{i=0}Termina. $esc{i=1}Empieza", Ordenes.marcar("Termina. Empieza").texto)
		// Los ESC que traiga el texto se quitan, y los índices siguen siendo los del texto recibido
		val e = Ordenes.marcar("a${esc}b  c${esc}")
		assertEquals("$esc{i=0}ab  $esc{i=1}c", e.texto)
		assertArrayEquals(intArrayOf(0, 5), e.inicios)
		assertArrayEquals(intArrayOf(3, 7), e.finales)
		// Un texto que empieza por número no lleva marca hasta la primera palabra marcable
		val d = Ordenes.marcar("3 km de paseo")
		assertEquals("3 km $esc{i=0}de $esc{i=1}paseo", d.texto)
		assertArrayEquals(intArrayOf(5, 8), d.inicios)
		assertTrue(Ordenes.marcar("").inicios.isEmpty())
		assertTrue(Ordenes.marcar("123 456").inicios.isEmpty())
	}

	// --- Presentación de los parámetros ----------------------------------------------

	@Test
	fun parametrosPorGrupos() {
		val nuevos = "40\tnuevo_del_motor\t0\t100\t50\n"
		val e = Esquema(Catalogo.parametros(textoCompleto + nuevos), idiomas, listOf("tiresias"), rasgos)
		val grupos = Presentacion.agrupar(e.parametros)
		assertEquals(listOf("ritmo", "tono", "timbre", "pausas", "simbolos", "numeros_palabras", "deletreo", "sonido", Presentacion.OTROS), grupos.map { it.first })
		assertEquals(listOf("velocidad", Claves.POTENCIADOR), grupos[0].second.map { it.clave })
		assertEquals(listOf(Claves.MODO_PAUSAS, Claves.PAUSA_FRASE_MS, Claves.PAUSA_COMA_MS), grupos[3].second.map { it.clave })
		assertEquals(listOf("tono", "entonacion", "preguntas"), grupos[1].second.map { it.clave })
		assertEquals(listOf("puntuacion", Claves.LECTURA_EMOJIS, "repeticiones"), grupos[4].second.map { it.clave })
		assertEquals(listOf("abreviaturas", "numeros", Claves.CIFRAS_LARGO, "extranjerismos"), grupos[5].second.map { it.clave })
		assertEquals(listOf(Claves.CARACTER, "graves", "frecuencia_muestreo"), grupos[7].second.map { it.clave })
		for (clave in listOf("abreviaturas", "numeros", "preguntas", Claves.CARACTER, Claves.LECTURA_EMOJIS)) {
			assertEquals(clave, Presentacion.Control.LISTA, Presentacion.control(e.numericos.getValue(clave)))
		}
		// Lo que el motor añada sin que la app lo conozca también sale
		assertEquals(listOf("nuevo_del_motor"), grupos.last().second.map { it.clave })
		assertEquals(e.parametros.size, grupos.sumOf { it.second.size })
		assertEquals(listOf("simbolos", "numeros_palabras", "deletreo"), Presentacion.agrupar(e.parametros, Presentacion.LECTURA).map { it.first })
		// El potenciador es un interruptor y el modo de pausas, una lista de cuatro opciones
		assertEquals(Presentacion.Control.INTERRUPTOR, Presentacion.control(e.numericos.getValue(Claves.POTENCIADOR)))
		assertEquals(Presentacion.Control.LISTA, Presentacion.control(e.numericos.getValue(Claves.MODO_PAUSAS)))
		assertEquals(Presentacion.Control.DESLIZADOR, Presentacion.control(e.numericos.getValue("velocidad")))
	}

	@Test
	fun controlSegunElRango() {
		assertEquals(Presentacion.Control.INTERRUPTOR, Presentacion.control(Parametro(12, "acelerar", 0, 1, 0)))
		assertEquals(Presentacion.Control.LISTA, Presentacion.control(Parametro(13, "puntuacion", 0, 3, 1)))
		assertEquals(Presentacion.Control.LISTA, Presentacion.control(Parametro(17, "frecuencia_muestreo", 8000, 48000, 22050)))
		assertEquals(Presentacion.Control.DESLIZADOR, Presentacion.control(Parametro(1, "velocidad", 0, 100, 50)))
		assertEquals(5, Presentacion.paso(Parametro(1, "velocidad", 0, 100, 50)))
		assertEquals(10, Presentacion.paso(Parametro(99, "otro", 0, 200, 50)))
		assertEquals(1, Presentacion.paso(Parametro(99, "otro", 0, 15, 5)))
		assertEquals(Presentacion.Unidad.POR_CIENTO, Presentacion.unidad(Parametro(1, "velocidad", 0, 100, 50)))
		assertEquals(Presentacion.Unidad.NINGUNA, Presentacion.unidad(Parametro(99, "otro", 0, 200, 50)))
		// Los ajustes con otra escala: su unidad y un paso redondo
		val n = esquema(textoCompleto).numericos
		fun forma(clave: String) = Presentacion.unidad(n.getValue(clave)) to Presentacion.paso(n.getValue(clave))
		assertEquals(Presentacion.Unidad.MILISEGUNDOS to 50, forma(Claves.PAUSA_FRASE_MS))
		assertEquals(Presentacion.Unidad.MILISEGUNDOS to 50, forma(Claves.PAUSA_COMA_MS))
		assertEquals(Presentacion.Unidad.CIFRAS to 1, forma(Claves.CIFRAS_LARGO))
		assertEquals(Presentacion.Unidad.POR_CIENTO to 5, forma("velocidad_deletreo"))
		assertEquals("Nuevo del motor", Presentacion.nombreDeRespaldo("nuevo_del_motor"))
	}

	// --- Diccionario ---------------------------------------------------------------

	@Test
	fun analizarDiccionario() {
		val texto = "﻿# comentario\n\nNVDA = ene uve de a\r\nGitHub=guit jab\nsin igual\n=sin palabra\nvacia=\nNvda=otra vez\n"
		val entradas = Diccionario.analizar(texto)
		assertEquals(listOf(Entrada("github", "guit jab"), Entrada("nvda", "otra vez")), entradas)
		assertTrue(Diccionario.analizar(null).isEmpty())
	}

	@Test
	fun formatearYVolverALeer() {
		val entradas = listOf(Entrada("kotlin", "cotlin"), Entrada("ñu", "ñu = antílope"))
		val texto = Diccionario.formatear(entradas)
		assertEquals("kotlin=cotlin\nñu=ñu = antílope\n", texto)
		assertEquals(entradas, Diccionario.analizar(texto))
		assertEquals("", Diccionario.formatear(emptyList()))
	}

	@Test
	fun validarEntradas() {
		assertNull(Diccionario.validar("hola", "ola"))
		assertEquals(Diccionario.Fallo.PALABRA_VACIA, Diccionario.validar("", "x"))
		assertEquals(Diccionario.Fallo.PALABRA_LARGA, Diccionario.validar("a".repeat(65), "x"))
		assertNull(Diccionario.validar("a".repeat(64), "x"))
		assertEquals(Diccionario.Fallo.PALABRA_NO_VALIDA, Diccionario.validar("a=b", "x"))
		assertEquals(Diccionario.Fallo.PALABRA_NO_VALIDA, Diccionario.validar("#a", "x"))
		assertEquals(Diccionario.Fallo.TEXTO_VACIO, Diccionario.validar("a", ""))
		assertEquals(Diccionario.Fallo.TEXTO_LARGO, Diccionario.validar("a", "b".repeat(257)))
		assertNull(Diccionario.validar("a", "b".repeat(256)))
	}

	@Test
	fun normalizarEntradas() {
		assertEquals("ángel", Diccionario.normalizarPalabra("  Ángel "))
		assertEquals("una sola línea", Diccionario.normalizarTexto(" una\u001b sola\nlínea "))
	}

	@Test
	fun ponerQuitarYFusionar() {
		var d = Diccionario.poner(emptyList(), Entrada("b", "be"))
		d = Diccionario.poner(d, Entrada("a", "a"))
		assertEquals(listOf("a", "b"), d.map { it.palabra })
		// Sustituir la misma palabra
		d = Diccionario.poner(d, Entrada("a", "otra"))
		assertEquals("otra", Diccionario.buscar(d, " A ")?.seDice)
		assertEquals(2, d.size)
		// Editar cambiando la palabra quita la anterior
		d = Diccionario.poner(d, Entrada("c", "ce"), original = "a")
		assertEquals(listOf("b", "c"), d.map { it.palabra })
		assertEquals(listOf("c"), Diccionario.quitar(d, "B").map { it.palabra })
		val f = Diccionario.fusionar(d, listOf(Entrada("c", "nueva"), Entrada("a", "a")))
		assertEquals(listOf(Entrada("a", "a"), Entrada("b", "be"), Entrada("c", "nueva")), f)
	}

	// --- Perfiles y JSON -----------------------------------------------------------

	@Test
	fun perfilIdaYVueltaPorJson() {
		val perfil = Perfil(mapOf("velocidad" to 80, "potenciador" to 1), mapOf(Claves.PERSONAJE to "atlas", Claves.personajeDe("es-MX") to ""))
		val leido = Perfil.deJson(JSONObject(perfil.aJson().toString()))
		assertEquals(perfil, leido)
	}

	@Test
	fun perfilLecturaTolerante() {
		val o = JSONObject("""{"numeros":{"velocidad":"70","acelerar":true,"tono":55.9,"raro":[1]},"textos":{"personaje":"manto","otro":5}}""")
		val p = Perfil.deJson(o)
		assertEquals(mapOf("velocidad" to 70, "acelerar" to 1, "tono" to 55), p.numeros)
		assertEquals(mapOf("personaje" to "manto"), p.textos)
		assertEquals(Perfil(), Perfil.deJson(null))
		assertEquals(Perfil(), Perfil.deJson(JSONObject("{}")))
	}

	@Test
	fun esquemaConoceLosAjustes() {
		val e = esquema()
		assertTrue(e.esNumerico("velocidad"))
		assertTrue(e.esNumerico(Claves.RESPETAR_VELOCIDAD))
		assertFalse(e.esNumerico("idioma"))
		assertEquals(1, e.numerosIniciales()[Claves.RESPETAR_TONO])
		assertEquals(0, e.numerosIniciales()[Claves.FORZAR_IDIOMA])
		assertEquals(1, e.numerosIniciales()[Claves.MARCAS_PALABRA])
		assertEquals(55, e.numerosIniciales()["velocidad"])
		assertTrue(e.esTexto(Claves.IDIOMA))
		assertTrue(e.esTexto(Claves.personajeDe("es-MX")))
		assertFalse(e.esTexto(Claves.personajeDe("ja-JP")))
		assertTrue(e.textoValido(Claves.IDIOMA, "es-MX"))
		assertFalse(e.textoValido(Claves.IDIOMA, "ja-JP"))
		assertTrue(e.textoValido(Claves.personajeDe("es-MX"), ""))
		assertFalse(e.textoValido(Claves.PERSONAJE, ""))
		assertEquals("es-ES", e.idiomaInicial)
		assertEquals("tiresias", e.textoInicial(Claves.PERSONAJE))
	}

	@Test
	fun sanearRecortaYDescarta() {
		val sucio = Perfil(
			mapOf("velocidad" to 500, "tono" to -3, "frecuencia_muestreo" to 1, "inventado" to 7, Claves.FORZAR_IDIOMA to 9),
			mapOf(Claves.IDIOMA to "ja-JP", Claves.PERSONAJE to "manto", Claves.personajeDe("en-GB") to "nadie", Claves.personajeDe("es-MX") to "atlas", "otra" to "x"),
		)
		val limpio = esquema().sanear(sucio)
		assertEquals(mapOf("velocidad" to 100, "tono" to 0, "frecuencia_muestreo" to 8000, Claves.FORZAR_IDIOMA to 1), limpio.numeros)
		assertEquals(mapOf(Claves.PERSONAJE to "manto", Claves.personajeDe("es-MX") to "atlas"), limpio.textos)
	}

	// --- Ajustes de la versión 1.1.0 -------------------------------------------------

	/** Un perfil completo de la versión 1.1.0, con sus valores iniciales. */
	private val deLa110 = mapOf(
		"velocidad" to 55, "potenciador" to 0, "modo_pausas" to 2, "pausas" to 50, "pausa_frase" to 50, "pausa_coma" to 50,
		"abreviaturas" to 1, "siglas" to 1, "numeros" to 0, "cifras_desde" to 0, "emojis" to 1, "tonos_piel" to 1, "puntuacion" to 1,
		"agudos_clasicos" to 0, "agudos_extendidos" to 0, "transiciones" to 0, "temblor" to 50, "decir_mayuscula" to 0, "mayusculas_tono" to 0,
	)

	private fun traducido(vararg cambios: Pair<String, Int>) = esquema(textoCompleto).sanear(Perfil(deLa110 + cambios)).numeros

	@Test
	fun migrarLosValoresIniciales() {
		val e = esquema(textoCompleto)
		val m = traducido()
		// No queda ninguna clave antigua y todo vale lo mismo que en una instalación nueva
		assertTrue(m.keys.none { it in Esquema.SIN_AJUSTE })
		for ((clave, valor) in m) assertEquals(clave, e.numericos.getValue(clave).defecto, valor)
	}

	@Test
	fun migrarLoElegido() {
		assertEquals(0, traducido("abreviaturas" to 0)["abreviaturas"])
		assertEquals(3, traducido("puntuacion" to 3)["puntuacion"])
		// Carácter del sonido: manda lo que más se oía
		assertEquals(Escala.CARACTER_RASPOSO, traducido("agudos_clasicos" to 1, "transiciones" to 1)[Claves.CARACTER])
		assertEquals(Escala.CARACTER_SUAVE, traducido("transiciones" to 1, "agudos_extendidos" to 90)[Claves.CARACTER])
		assertEquals(Escala.CARACTER_NITIDO, traducido("agudos_extendidos" to 50)[Claves.CARACTER])
		assertEquals(Escala.CARACTER_CLASICO, traducido("agudos_extendidos" to 49)[Claves.CARACTER])
		// Emojis
		assertEquals(Escala.EMOJIS_NO_LEER, traducido("emojis" to 0)[Claves.LECTURA_EMOJIS])
		assertEquals(Escala.EMOJIS_SIN_TONO, traducido("tonos_piel" to 0)[Claves.LECTURA_EMOJIS])
		// Números largos: solo si se leían como cantidades
		val largos = traducido("cifras_desde" to 7)
		assertEquals(Escala.NUMEROS_LARGOS to 7, largos["numeros"] to largos[Claves.CIFRAS_LARGO])
		assertEquals(2, traducido("cifras_desde" to 7, "numeros" to 2)["numeros"])
		assertEquals(0, traducido("cifras_desde" to 1)["numeros"])
	}

	@Test
	fun migrarLasPausas() {
		fun pausas(vararg cambios: Pair<String, Int>) = traducido(*cambios).let { listOf(it[Claves.MODO_PAUSAS], it[Claves.PAUSA_FRASE_MS], it[Claves.PAUSA_COMA_MS]) }
		// Con las pausas finas cambiadas, «no acortar» pasa a «personalizadas»
		assertEquals(listOf(3, 480, 120), pausas("modo_pausas" to 0, "pausa_frase" to 60, "pausa_coma" to 40))
		// La escala general multiplica a las dos
		assertEquals(listOf(3, 576, 198), pausas("modo_pausas" to 0, "pausas" to 60, "pausa_frase" to 60, "pausa_coma" to 55))
		assertEquals(listOf(3, 0, 0), pausas("modo_pausas" to 0, "pausas" to 0))
		assertEquals(listOf(3, 1600, 600), pausas("modo_pausas" to 0, "pausas" to 100, "pausa_frase" to 100, "pausa_coma" to 100))
		// Sin cambiarlas, el modo se queda como estaba
		assertEquals(listOf(0, 400, 150), pausas("modo_pausas" to 0))
		// Los modos que acortan también, y las duraciones quedan guardadas
		assertEquals(listOf(1, 480, 150), pausas("modo_pausas" to 1, "pausa_frase" to 60))
		assertEquals(listOf(2, 480, 150), pausas("modo_pausas" to 2, "pausa_frase" to 60))
		// Ajustes sueltos sin el modo guardado: vale el inicial, que acorta todas
		assertNull(Migracion.ponerAlDia(mapOf("pausa_frase" to 60))[Claves.MODO_PAUSAS])
	}

	@Test
	fun migrarNoTocaLoDeAhora() {
		val deAhora = esquema(textoCompleto).numerosIniciales() + mapOf(Claves.MODO_PAUSAS to 0, Claves.PAUSA_FRASE_MS to 700, "numeros" to 3)
		assertFalse(Migracion.haceFalta(deAhora.keys))
		assertEquals(deAhora, Migracion.ponerAlDia(deAhora))
		// Traducir dos veces da lo mismo que una
		val una = Migracion.ponerAlDia(deLa110 + mapOf("modo_pausas" to 0, "pausa_frase" to 60, "cifras_desde" to 9))
		assertEquals(una, Migracion.ponerAlDia(una))
		// Si vienen el ajuste antiguo y el de ahora, manda el de ahora
		assertEquals(Escala.EMOJIS_COMPLETOS, Migracion.ponerAlDia(mapOf("emojis" to 0, Claves.LECTURA_EMOJIS to 2))[Claves.LECTURA_EMOJIS])
		// Un perfil que solo trae algunos ajustes no gana otros
		assertEquals(mapOf("velocidad" to 70), Migracion.ponerAlDia(mapOf("velocidad" to 70, "temblor" to 30)))
	}

	@Test
	fun copiaDeLa110() {
		val texto = """{"formato":"tiresias-configuracion","version":1,
			"ajustes":{"numeros":{"velocidad":60,"emojis":0,"transiciones":1},"textos":{"idioma":"es-MX"}},
			"perfiles":{"Lento":{"numeros":{"velocidad":10,"modo_pausas":0,"pausas":60,"pausa_frase":60,"pausa_coma":55}}}}"""
		val e = esquema(textoCompleto)
		val c = Copia.deTexto(texto)
		val ajustes = e.sanear(c.ajustes)
		assertEquals(mapOf("velocidad" to 60, Claves.LECTURA_EMOJIS to 0, Claves.CARACTER to Escala.CARACTER_SUAVE), ajustes.numeros)
		assertEquals("es-MX", ajustes.textos[Claves.IDIOMA])
		assertEquals(
			mapOf("velocidad" to 10, Claves.MODO_PAUSAS to 3, Claves.PAUSA_FRASE_MS to 576, Claves.PAUSA_COMA_MS to 198),
			e.sanear(c.perfiles.getValue("Lento")).numeros,
		)
	}

	@Test
	fun copiaIdaYVuelta() {
		val contenido = Copia.Contenido(
			Perfil(mapOf("velocidad" to 60), mapOf(Claves.IDIOMA to "es-MX")),
			listOf(Entrada("github", "guit jab"), Entrada("nvda", "ene uve de a")),
			mapOf("Rápido" to Perfil(mapOf("velocidad" to 90), emptyMap()), "Con \"comillas\"" to Perfil()),
		)
		val texto = Copia.aTexto(contenido)
		assertTrue(texto.contains("tiresias-configuracion"))
		assertEquals(contenido, Copia.deTexto(texto))
	}

	@Test
	fun copiaRechazaLoQueNoEsSuyo() {
		for (malo in listOf(null, "", "no es json", "[1,2]", "{}", """{"formato":"otra-cosa"}""", """{"formato":"tiresias-configuracion","version":99}""")) {
			try {
				Copia.deTexto(malo)
				fail("Debería rechazar: $malo")
			} catch (e: Copia.FormatoNoValido) {
				assertNotNull(e.message)
			}
		}
	}

	@Test
	fun copiaToleraPartesQueFaltanODanadas() {
		val texto = """{"formato":"tiresias-configuracion","version":1,"diccionario":[{"palabra":"A=B","se_dice":"x"},{"palabra":" Hola ","se_dice":"ola"},7],"perfiles":{"  ":{},"Uno":{"numeros":{"velocidad":10}}}}"""
		val c = Copia.deTexto(texto)
		assertEquals(Perfil(), c.ajustes)
		assertEquals(listOf(Entrada("hola", "ola")), c.diccionario)
		assertEquals(mapOf("Uno" to Perfil(mapOf("velocidad" to 10), emptyMap())), c.perfiles)
	}
}
