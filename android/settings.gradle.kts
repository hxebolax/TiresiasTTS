// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Héctor J. Benítez Corredera
pluginManagement {
	repositories {
		google()
		mavenCentral()
		gradlePluginPortal()
	}
}

dependencyResolutionManagement {
	repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
	repositories {
		google()
		mavenCentral()
	}
}

rootProject.name = "TiresiasTTS"
include(":app")
