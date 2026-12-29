// App de macOS: instala las voces y tiene sus ajustes. Se escribe con los controles
// normales del sistema, que VoiceOver lee solos.
// SPDX-License-Identifier: GPL-2.0-or-later

import AVFoundation
import SwiftUI

@main
struct TiresiasApp: App {
	init() {
		// Con «--probar» no abre la ventana: comprueba que macOS ve las voces y habla.
		if CommandLine.arguments.contains("--probar") { Comprobacion.empezar() }
		AVSpeechSynthesisProviderVoice.updateSpeechVoices()
	}

	var body: some Scene {
		Window("Tiresias TTS", id: "principal") {
			Principal().frame(minWidth: 560, minHeight: 520)
		}
	}
}

/// Dice frases con el motor directamente, sin pasar por el sistema.
final class Altavoz {
	private let motor = AVAudioEngine()
	private let pista = AVAudioPlayerNode()
	private let formato = AVAudioFormat(standardFormatWithSampleRate: 22050, channels: 1)

	init() {
		motor.attach(pista)
		motor.connect(pista, to: motor.mainMixerNode, format: formato)
	}

	func decir(_ v: Voz) {
		final class Sonido { var muestras: [Float] = [] }
		let sonido = Sonido()
		_ = tap_hablar(texto(tap_frase(v.idioma)), v.id, v.idioma, carpetaDeAjustes, { dato, m, n, _ in
			guard let dato, let m, n > 0 else { return true }
			Unmanaged<Sonido>.fromOpaque(dato).takeUnretainedValue().muestras.append(contentsOf: UnsafeBufferPointer(start: m, count: n).lazy.map { Float($0) / 32768 })
			return true
		}, Unmanaged.passUnretained(sonido).toOpaque())
		let n = sonido.muestras.count
		guard n > 0, let formato, let b = AVAudioPCMBuffer(pcmFormat: formato, frameCapacity: AVAudioFrameCount(n)) else { return }
		b.frameLength = AVAudioFrameCount(n)
		sonido.muestras.withUnsafeBufferPointer { b.floatChannelData![0].update(from: $0.baseAddress!, count: n) }
		do {
			try motor.start()
			pista.scheduleBuffer(b, at: nil, options: .interrupts)
			pista.play()
		} catch {
			NSSound.beep()
		}
	}
}

struct Principal: View {
	@State private var pestanas: [Pestana] = leer(tap_opciones(carpetaDeAjustes, enIngles)) ?? []
	@State private var idioma = Voz.todas.first { $0.sistema == Locale.current.identifier(.bcp47) }?.idioma ?? "es-ES"
	@State private var personaje = "tiresias"
	@State private var confirmar = false
	@State private var fallo = false
	private let altavoz = Altavoz()

	private func recargar() { pestanas = leer(tap_opciones(carpetaDeAjustes, enIngles)) ?? [] }
	private func poner(_ p: Int, _ o: Int, _ v: Int) {
		fallo = !tap_poner(carpetaDeAjustes, Int32(p), Int32(o), Int32(v))
		recargar()
	}

	var body: some View {
		VStack(alignment: .leading) {
			TabView {
				inicio.tabItem { Text(t("Inicio", "Start")) }
				ForEach(pestanas.indices, id: \.self) { p in
					Form {
						ForEach(pestanas[p].opciones.indices.filter { pestanas[p].opciones[$0].tipo != "oculta" }, id: \.self) { o in
							control(p, o, pestanas[p].opciones[o])
						}
					}
					.formStyle(.grouped)
					.tabItem { Text(pestanas[p].titulo) }
				}
			}
			HStack {
				Button(t("Probar la voz", "Try the voice")) {
					if let v = Voz.todas.first(where: { $0.idioma == idioma && $0.id == personaje }) { altavoz.decir(v) }
				}
				Button(t("Abrir el diccionario", "Open the dictionary"), action: abrirDiccionario)
				Button(t("Valores de fábrica…", "Factory values…")) { confirmar = true }
			}
		}
		.padding()
		.confirmationDialog(t("¿Devolver todos los ajustes a sus valores de fábrica?", "Return all the settings to their factory values?"), isPresented: $confirmar) {
			Button(t("Valores de fábrica", "Factory values"), role: .destructive) { poner(-1, 0, 0) }
		}
		.alert(t("No se pudieron guardar los ajustes.", "The settings could not be saved."), isPresented: $fallo) {}
	}

	private var inicio: some View {
		Form {
			Text(t("Las voces de Tiresias ya están en este Mac. Para usarlas en VoiceOver, abra Ajustes del Sistema, Accesibilidad, VoiceOver, Voz. Para el contenido leído, Ajustes del Sistema, Accesibilidad, Contenido leído. Busque las voces que empiezan por «Tiresias». Si no aparecen, reinicie el Mac con la app en la carpeta Aplicaciones.",
			       "The Tiresias voices are now on this Mac. To use them in VoiceOver, open System Settings, Accessibility, VoiceOver, Speech. For spoken content, System Settings, Accessibility, Spoken Content. Look for the voices that start with \"Tiresias\". If they do not appear, restart the Mac with the app in the Applications folder."))
			Button(t("Abrir los ajustes de accesibilidad", "Open the accessibility settings")) {
				if let u = URL(string: "x-apple.systempreferences:com.apple.preference.universalaccess") { NSWorkspace.shared.open(u) }
			}
			Picker(t("Idioma para probar la voz", "Language to try the voice"), selection: $idioma) {
				ForEach(Voz.todas.filter { $0.id == "tiresias" }, id: \.idioma) { Text($0.etiqueta).tag($0.idioma) }
			}
			Picker(t("Voz para probar", "Voice to try"), selection: $personaje) {
				ForEach(Voz.todas.filter { $0.idioma == "es-ES" }, id: \.id) { Text($0.nombre).tag($0.id) }
			}
		}
		.formStyle(.grouped)
	}

	@ViewBuilder
	private func control(_ p: Int, _ o: Int, _ op: Opcion) -> some View {
		let valor = Binding(get: { pestanas[p].opciones[o].valor }, set: { poner(p, o, $0) })
		Group {
			switch op.tipo {
			case "casilla":
				Toggle(op.nombre, isOn: Binding(get: { valor.wrappedValue != 0 }, set: { valor.wrappedValue = $0 ? 1 : 0 }))
			case "lista":
				Picker(op.nombre, selection: valor) {
					ForEach(op.elegir.indices, id: \.self) { Text(op.elegir[$0]).tag($0) }
				}
			case "numero":
				Stepper(value: valor, in: op.min...op.max, step: op.max > 200 ? 50 : (op.max > 20 ? 5 : 1)) {
					LabeledContent(op.nombre, value: "\(op.valor)")
				}
			default:
				Slider(value: Binding(get: { Double(valor.wrappedValue) }, set: { valor.wrappedValue = Int($0.rounded()) }), in: 0...100, step: 1) { Text(op.nombre) }
					.accessibilityValue("\(op.valor)")
			}
		}
		.accessibilityHint(op.ayuda)
		.help(op.ayuda)
	}

	private func abrirDiccionario() {
		let u = URL(fileURLWithPath: carpetaDeAjustes).appendingPathComponent("diccionario.txt")
		if !FileManager.default.fileExists(atPath: u.path) {
			try? FileManager.default.createDirectory(at: u.deletingLastPathComponent(), withIntermediateDirectories: true)
			let ayuda = t("# Diccionario de Tiresias TTS. Una palabra por línea, un igual y cómo quiere que suene. Por ejemplo:\n# nvda=ene uve de a\n",
			              "# Tiresias TTS dictionary. One word per line, an equals sign and how you want it to sound. For example:\n# nvda=en vee dee ay\n")
			try? ayuda.write(to: u, atomically: true, encoding: .utf8)
		}
		NSWorkspace.shared.open(u)
	}
}

/// La comprobación que hace el servidor de compilación: busca las voces en el
/// sistema, pide una frase a macOS y mide el sonido.
enum Comprobacion {
	private static let sintetizador = AVSpeechSynthesizer()

	static func empezar() {
		AVSpeechSynthesisProviderVoice.updateSpeechVoices()
		var voces: [AVSpeechSynthesisVoice] = []
		for _ in 0..<40 {
			voces = AVSpeechSynthesisVoice.speechVoices().filter { $0.identifier.contains(Voz.prefijo) }
			if !voces.isEmpty { break }
			RunLoop.main.run(until: Date().addingTimeInterval(0.5))
		}
		print("Voces de Tiresias que ve macOS: \(voces.count)")
		guard let v = voces.first(where: { $0.identifier.hasSuffix("es-ES.tiresias") }) else { exit(3) }
		let frase = AVSpeechUtterance(string: "Hola, esto es una prueba de la voz de Tiresias en este Mac.")
		frase.voice = v
		var muestras = 0
		var maximo: Float = 0
		var fin = false
		sintetizador.write(frase) { b in
			guard let b = b as? AVAudioPCMBuffer else { return }
			if b.frameLength == 0 { fin = true }
			muestras += Int(b.frameLength)
			if let d = b.floatChannelData?[0] { for i in 0..<Int(b.frameLength) { maximo = max(maximo, abs(d[i])) } }
		}
		let limite = Date().addingTimeInterval(20)
		while !fin && Date() < limite { RunLoop.main.run(until: Date().addingTimeInterval(0.1)) }
		print("Muestras: \(muestras); máximo: \(maximo)")
		exit(muestras > 40000 && maximo > 0.05 ? 0 : 4)
	}
}
