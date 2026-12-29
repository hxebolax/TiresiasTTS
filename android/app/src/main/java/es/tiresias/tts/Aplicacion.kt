// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
package es.tiresias.tts

import android.app.Activity
import android.app.Application
import android.os.Bundle
import es.tiresias.tts.accesibilidad.MemoriaFoco
import es.tiresias.tts.datos.Almacen
import es.tiresias.tts.motor.Reproductor

/**
 * Arranque del proceso. También se crea en el arranque directo (antes del
 * primer desbloqueo) cuando el sistema enlaza el servicio de voz: por eso
 * aquí no se toca nada del almacenamiento protegido por credenciales.
 */
class Aplicacion : Application() {

	override fun onCreate() {
		super.onCreate()
		Almacen.iniciar(this)
		// El foco de TalkBack vuelve a su sitio al cerrar diálogos y pantallas, en toda la app
		registerActivityLifecycleCallbacks(MemoriaFoco)
		registerActivityLifecycleCallbacks(CallarAlSalir)
	}

	/** Cuando no queda ninguna pantalla de la app a la vista, se calla la prueba de voz (girar la pantalla no cuenta). */
	private object CallarAlSalir : ActivityLifecycleCallbacks {
		private var visibles = 0

		override fun onActivityStarted(actividad: Activity) {
			visibles++
		}

		override fun onActivityStopped(actividad: Activity) {
			visibles = (visibles - 1).coerceAtLeast(0)
			if (visibles == 0 && !actividad.isChangingConfigurations) Reproductor.detener()
		}

		override fun onActivityCreated(actividad: Activity, estado: Bundle?) {}
		override fun onActivityResumed(actividad: Activity) {}
		override fun onActivityPaused(actividad: Activity) {}
		override fun onActivitySaveInstanceState(actividad: Activity, estado: Bundle) {}
		override fun onActivityDestroyed(actividad: Activity) {}
	}
}
