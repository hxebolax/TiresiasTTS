// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts.motor

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import es.tiresias.tts.datos.Almacen
import es.tiresias.tts.datos.Ordenes

/**
 * Habla con el motor directamente, sin pasar por el servicio de voz del
 * sistema: es la zona de prueba de la app («Decir», «Detener»).
 *
 * Cada frase se sintetiza y se reproduce en un hilo propio con un AudioTrack
 * en modo de flujo, marcado como audio de accesibilidad
 * (USAGE_ASSISTANCE_ACCESSIBILITY): suena por el mismo canal y con el mismo
 * volumen que TalkBack. No pide el foco de audio, así que no hace callar ni
 * atenúa a TalkBack, y usa su propio motor ([Motor.prueba]), de modo que no le
 * quita el turno.
 *
 * Es un objeto del proceso, no de una pantalla: girar el teléfono no corta lo
 * que se está diciendo. No guarda ninguna pantalla salvo el aviso
 * [alCambiar], que cada pantalla pone al mostrarse y quita al ocultarse.
 */
object Reproductor {
	private const val ETIQUETA = "TiresiasReproductor"

	private val principal = Handler(Looper.getMainLooper())

	@Volatile
	private var actual: Tarea? = null

	/** Aviso, en el hilo principal, de que se ha empezado o terminado de hablar. */
	var alCambiar: ((hablando: Boolean) -> Unit)? = null

	val hablando: Boolean get() = actual != null

	/** Dice [texto] con el idioma predeterminado y su personaje. Con null, dice el texto de muestra de ese idioma. Corta lo que estuviera sonando. */
	fun decir(texto: String?) {
		val tarea = Tarea(texto)
		val anterior = actual
		actual = tarea
		anterior?.cancelar()
		tarea.start()
		alCambiar?.invoke(true)
	}

	/** Corta en el acto lo que esté sonando. */
	fun detener() {
		val tarea = actual ?: return
		actual = null
		tarea.cancelar()
		alCambiar?.invoke(false)
	}

	private fun terminada(tarea: Tarea) {
		principal.post {
			if (actual === tarea) {
				actual = null
				alCambiar?.invoke(false)
			}
		}
	}

	private class Tarea(private val texto: String?) : Thread("TiresiasPrueba") {
		@Volatile
		private var cancelada = false

		/** La salida de audio; se toca desde este hilo y desde el que cancela, siempre con el cerrojo de la tarea. */
		private var pista: AudioTrack? = null

		fun cancelar() {
			cancelada = true
			Motor.prueba.detener()
			synchronized(this) {
				val p = pista ?: return
				try {
					// Desbloquea una escritura en curso y tira lo que quedaba por sonar
					p.pause()
					p.flush()
				} catch (e: IllegalStateException) {
					Log.e(ETIQUETA, "No se pudo parar la salida de audio", e)
				}
			}
		}

		private fun abrir(frecuencia: Int): AudioTrack? {
			val minimo = AudioTrack.getMinBufferSize(frecuencia, AudioFormat.CHANNEL_OUT_MONO, AudioFormat.ENCODING_PCM_16BIT)
			// Un quinto de segundo de margen: poca latencia sin cortes
			val tamano = maxOf(if (minimo > 0) minimo else 0, frecuencia / 5 * 2, 4096)
			return try {
				AudioTrack.Builder()
					.setAudioAttributes(
						AudioAttributes.Builder()
							.setUsage(AudioAttributes.USAGE_ASSISTANCE_ACCESSIBILITY)
							.setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
							.build(),
					)
					.setAudioFormat(
						AudioFormat.Builder()
							.setEncoding(AudioFormat.ENCODING_PCM_16BIT)
							.setSampleRate(frecuencia)
							.setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
							.build(),
					)
					.setTransferMode(AudioTrack.MODE_STREAM)
					.setBufferSizeInBytes(tamano)
					.build()
			} catch (e: UnsupportedOperationException) {
				Log.e(ETIQUETA, "El dispositivo no admite una salida de audio de $frecuencia Hz", e)
				null
			} catch (e: IllegalArgumentException) {
				Log.e(ETIQUETA, "Parámetros de audio no válidos para $frecuencia Hz", e)
				null
			}
		}

		override fun run() {
			var octetos = 0L
			try {
				val idioma = Almacen.idiomaPredeterminado()
				val personaje = Almacen.personajePara(idioma)
				val contenido = Ordenes.limpiar(texto ?: Motor.muestraDe(idioma))
				val receptor = object : Receptor {
					override fun audio(datos: ByteArray, cantidad: Int): Boolean {
						val p = pista ?: return false
						var hecho = 0
						while (hecho < cantidad) {
							if (cancelada) return false
							val escritos = p.write(datos, hecho, cantidad - hecho)
							if (escritos < 0) {
								Log.e(ETIQUETA, "La salida de audio devolvió el error $escritos")
								return false
							}
							// Tras un pause() de otro hilo, write devuelve 0: se sale por «cancelada»
							if (escritos == 0) yield()
							hecho += escritos
							octetos += escritos
						}
						return true
					}

					override fun marca(indice: Int) {}
				}
				val resultado = Motor.prueba.hablar(idioma, personaje, contenido, "", { frecuencia ->
					if (cancelada) return@hablar false
					val nueva = abrir(frecuencia) ?: return@hablar false
					synchronized(this) { pista = nueva }
					nueva.play()
					!cancelada
				}, receptor)
				if (resultado < 0) Log.e(ETIQUETA, "El motor devolvió el error $resultado en la prueba")
				// Deja sonar lo que queda en la salida antes de cerrarla
				val p = pista
				if (p != null && !cancelada && resultado == Motor.COMPLETO) {
					val tramas = octetos / 2
					p.stop()
					val limite = SystemClock.elapsedRealtime() + 5000
					while (!cancelada && SystemClock.elapsedRealtime() < limite) {
						val sonadas = p.playbackHeadPosition.toLong() and 0xFFFFFFFFL
						if (sonadas >= tramas) break
						sleep(20)
					}
				}
			} catch (e: InterruptedException) {
				Log.e(ETIQUETA, "Se interrumpió el hilo de la prueba", e)
			} catch (e: RuntimeException) {
				Log.e(ETIQUETA, "Fallo al hablar en la prueba", e)
			} finally {
				// Siempre se libera la salida: sin fugas aunque falle o se cancele
				synchronized(this) {
					pista?.release()
					pista = null
				}
				terminada(this)
			}
		}
	}
}
