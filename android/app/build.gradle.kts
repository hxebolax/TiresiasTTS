// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
import java.util.Properties
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
	id("com.android.application")
	id("org.jetbrains.kotlin.android")
}

// Firma propia en la carpeta «firma» de la raíz del proyecto (la crea
// compilar_android.bat). Sin ella, la versión release se firma con la clave de
// depuración.
val propiedadesFirma = Properties().apply {
	val archivo = rootProject.file("../firma/firma.properties")
	if (archivo.exists()) archivo.inputStream().use { load(it) }
}

// La versión es la del proyecto: [workspace.package] version del Cargo.toml de la raíz.
// Si no se encuentra, vale versionTiresias de gradle.properties.
val versionDelProyecto: String = run {
	val cargo = rootProject.file("../Cargo.toml")
	val hallada = if (cargo.exists()) Regex("""(?m)^version\s*=\s*"([^"]+)"""").find(cargo.readText())?.groupValues?.get(1) else null
	hallada ?: (project.findProperty("versionTiresias") as String? ?: "0.0.0")
}

// Código de versión: 1.2.3 -> 10203 (crece con cada versión, que es lo que exige Android para actualizar).
// codigoVersionTiresias de gradle.properties lo sustituye si es mayor.
val codigoDelProyecto: Int = run {
	val n = versionDelProyecto.split('.', '-', '+').mapNotNull { it.toIntOrNull() }
	val calculado = n.getOrElse(0) { 0 } * 10000 + n.getOrElse(1) { 0 } * 100 + n.getOrElse(2) { 0 }
	maxOf(calculado, (project.findProperty("codigoVersionTiresias") as String?)?.toIntOrNull() ?: 0, 1)
}

android {
	namespace = "es.tiresias.tts"
	compileSdk = 36
	buildToolsVersion = "36.0.0"

	defaultConfig {
		applicationId = "es.tiresias.tts"
		minSdk = 24
		targetSdk = 36
		versionCode = codigoDelProyecto
		versionName = versionDelProyecto
		ndk {
			abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
		}
	}

	signingConfigs {
		if (propiedadesFirma.isNotEmpty()) {
			create("propia") {
				storeFile = rootProject.file(propiedadesFirma.getProperty("archivo"))
				storePassword = propiedadesFirma.getProperty("clave")
				keyAlias = propiedadesFirma.getProperty("alias")
				keyPassword = propiedadesFirma.getProperty("clave")
			}
		}
	}

	buildTypes {
		release {
			// Sin reducción de código: la biblioteca nativa llama por nombre a
			// métodos de Kotlin (Receptor.audio y Receptor.marca).
			isMinifyEnabled = false
			signingConfig = signingConfigs.findByName("propia") ?: signingConfigs.getByName("debug")
		}
	}

	compileOptions {
		sourceCompatibility = JavaVersion.VERSION_17
		targetCompatibility = JavaVersion.VERSION_17
	}

	buildFeatures {
		buildConfig = true
	}

	packaging {
		// Las .so van sin comprimir y alineadas (páginas de 16 KB)
		jniLibs.useLegacyPackaging = false
	}

	testOptions {
		unitTests.isReturnDefaultValues = true
	}

	androidResources {
		// Solo los idiomas de la app: las bibliotecas traen cadenas en decenas de idiomas que aquí sobran
		localeFilters += listOf("es", "en")
	}

	lint {
		abortOnError = true
		checkReleaseBuilds = true
		// Las versiones de las bibliotecas se suben a propósito, probando: no es un fallo ir una por detrás
		disable += listOf("GradleDependency", "NewerVersionAvailable", "AndroidGradlePluginVersion")
	}
}

kotlin {
	compilerOptions {
		jvmTarget.set(JvmTarget.JVM_17)
	}
}

dependencies {
	implementation("androidx.core:core-ktx:1.15.0")
	implementation("androidx.appcompat:appcompat:1.7.0")
	implementation("androidx.activity:activity-ktx:1.9.3")
	implementation("androidx.fragment:fragment-ktx:1.8.5")
	implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
	implementation("androidx.recyclerview:recyclerview:1.3.2")
	implementation("androidx.preference:preference-ktx:1.2.1")
	implementation("com.google.android.material:material:1.12.0")
	implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")

	testImplementation("junit:junit:4.13.2")
	// org.json real para las pruebas en la JVM (el de android.jar es un simulacro)
	testImplementation("org.json:json:20240303")
}
