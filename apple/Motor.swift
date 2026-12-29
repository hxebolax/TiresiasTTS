// Lo que comparten la app y la extensión: las listas del motor y la carpeta de los ajustes.
// SPDX-License-Identifier: GPL-2.0-or-later

import Foundation

/// El texto en español si el sistema está en español; si no, en inglés.
let enIngles = !(Locale.preferredLanguages.first ?? "").hasPrefix("es")
func t(_ es: String, _ en: String) -> String { enIngles ? en : es }

/// Una voz: un personaje en un idioma.
struct Voz: Decodable, Hashable {
	let id, nombre, idioma, sistema, etiqueta: String
	let genero: Int
	let dialecto: Bool

	static let todas: [Voz] = leer(tap_voces(enIngles)) ?? []
	static let prefijo = "es.tiresias.tts."
	var identificador: String { "\(Voz.prefijo)\(idioma).\(id)" }
}

struct Opcion: Decodable {
	let nombre, ayuda, tipo: String
	let min, max, valor: Int
	let elegir: [String]
}

struct Pestana: Decodable {
	let titulo: String
	let opciones: [Opcion]
}

func texto(_ p: UnsafeMutablePointer<CChar>?) -> String {
	guard let p else { return "" }
	defer { tap_liberar(p) }
	return String(cString: p)
}

func leer<T: Decodable>(_ p: UnsafeMutablePointer<CChar>?) -> T? {
	try? JSONDecoder().decode(T.self, from: Data(texto(p).utf8))
}

/// Los ajustes están en la carpeta personal de verdad, también para la extensión,
/// que vive en una zona aislada y solo tiene permiso para leerlos.
let carpetaDeAjustes: String = {
	let casa = getpwuid(getuid()).flatMap { String(cString: $0.pointee.pw_dir) } ?? NSHomeDirectory()
	return casa + "/Library/Application Support/TiresiasTTS"
}()
