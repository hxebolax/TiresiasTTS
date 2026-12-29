// Extensión de voz de macOS: da las voces de Tiresias a VoiceOver, al contenido
// leído y a todos los programas.
// SPDX-License-Identifier: GPL-2.0-or-later

import AVFoundation
import AudioToolbox

/// macOS crea la voz a través de esta clase, que se nombra en Info.plist.
@objc(FabricaDeVoz)
public final class FabricaDeVoz: NSObject, AUAudioUnitFactory {
	public func beginRequest(with context: NSExtensionContext) {}

	public func createAudioUnit(with componentDescription: AudioComponentDescription) throws -> AUAudioUnit {
		try VozTiresias(componentDescription: componentDescription, options: [])
	}
}

/// El sonido de una frase, desde que el motor lo hace hasta que macOS lo recoge.
private final class Encargo {
	private let cambio = NSCondition()
	private var muestras: [Float] = []
	private var leidas = 0
	private var hecho = false
	private var callado = false
	/// Como mucho, unos dos segundos por delante: así callar es inmediato.
	private static let tope = 44100

	/// Añade sonido y espera si hay de sobra. Devuelve `false` si hay que callar.
	func anadir(_ nuevas: UnsafeBufferPointer<Int16>) -> Bool {
		cambio.lock()
		defer { cambio.unlock() }
		while muestras.count - leidas > Encargo.tope && !callado { cambio.wait() }
		muestras.append(contentsOf: nuevas.lazy.map { Float($0) / 32768 })
		cambio.broadcast()
		return !callado
	}

	func terminar() {
		cambio.lock()
		hecho = true
		cambio.broadcast()
		cambio.unlock()
	}

	func callar() {
		cambio.lock()
		callado = true
		hecho = true
		muestras.removeAll()
		leidas = 0
		cambio.broadcast()
		cambio.unlock()
	}

	/// Llena el hueco, esperando al motor si hace falta: un silencio a mitad se
	/// oiría como un corte. Devuelve cuántas muestras ha puesto y si es el final.
	func sacar(_ hueco: UnsafeMutableBufferPointer<Float>) -> (Int, Bool) {
		cambio.lock()
		defer { cambio.unlock() }
		let limite = Date().addingTimeInterval(1)
		while muestras.count - leidas < hueco.count && !hecho {
			if !cambio.wait(until: limite) { break }
		}
		let n = min(hueco.count, muestras.count - leidas)
		for i in 0..<n { hueco[i] = muestras[leidas + i] }
		leidas += n
		if leidas > 16384 {
			muestras.removeFirst(leidas)
			leidas = 0
		}
		cambio.broadcast()
		return (n, hecho && leidas == muestras.count)
	}
}

public final class VozTiresias: AVSpeechSynthesisProviderAudioUnit {
	private let salida: AUAudioUnitBus
	private var salidas: AUAudioUnitBusArray!
	private let formato: AVAudioFormat
	/// Las frases se hacen de una en una y por orden.
	private let cola = DispatchQueue(label: "es.tiresias.voz", qos: .userInteractive)
	private let cerrojo = NSLock()
	private var actual: Encargo?

	@objc override init(componentDescription: AudioComponentDescription, options: AudioComponentInstantiationOptions) throws {
		guard let f = AVAudioFormat(standardFormatWithSampleRate: 22050, channels: 1) else {
			throw NSError(domain: NSOSStatusErrorDomain, code: Int(kAudioUnitErr_FormatNotSupported))
		}
		formato = f
		salida = try AUAudioUnitBus(format: f)
		try super.init(componentDescription: componentDescription, options: options)
		salidas = AUAudioUnitBusArray(audioUnit: self, busType: .output, busses: [salida])
	}

	public override var outputBusses: AUAudioUnitBusArray { salidas }

	/// Ninguna entrada y una salida mono.
	public override var channelCapabilities: [NSNumber]? { [0, 1] }

	public override var speechVoices: [AVSpeechSynthesisProviderVoice] {
		get {
			Voz.todas.map { v in
				let nombre = v.dialecto ? "Tiresias \(v.nombre) (\(v.etiqueta))" : "Tiresias \(v.nombre)"
				let voz = AVSpeechSynthesisProviderVoice(name: nombre, identifier: v.identificador, primaryLanguages: [v.sistema], supportedLanguages: [v.sistema])
				voz.gender = v.genero == 1 ? .female : .male
				return voz
			}
		}
		set {}
	}

	private func cambiar(_ nuevo: Encargo?) {
		cerrojo.lock()
		let viejo = actual
		actual = nuevo
		cerrojo.unlock()
		viejo?.callar()
	}

	public override func synthesizeSpeechRequest(_ peticion: AVSpeechSynthesisProviderRequest) {
		let encargo = Encargo()
		cambiar(encargo)
		let ssml = peticion.ssmlRepresentation
		let v = Voz.todas.first { $0.identificador == peticion.voice.identifier }
		cola.async {
			let recibe: tap_recibe = { dato, muestras, n, _ in
				guard let dato, let muestras, n > 0 else { return true }
				return Unmanaged<Encargo>.fromOpaque(dato).takeUnretainedValue().anadir(UnsafeBufferPointer(start: muestras, count: n))
			}
			_ = tap_hablar(ssml, v?.id ?? "", v?.idioma ?? "", carpetaDeAjustes, recibe, Unmanaged.passUnretained(encargo).toOpaque())
			encargo.terminar()
		}
	}

	public override func cancelSpeechRequest() {
		cambiar(nil)
	}

	public override var internalRenderBlock: AUInternalRenderBlock {
		{ [weak self] modo, _, cuadros, _, salida, _, _ in
			let memorias = UnsafeMutableAudioBufferListPointer(salida)
			guard let self, let datos = memorias[0].mData else { return kAudioUnitErr_NoConnection }
			let hueco = UnsafeMutableBufferPointer(start: datos.assumingMemoryBound(to: Float.self), count: Int(cuadros))
			self.cerrojo.lock()
			let encargo = self.actual
			self.cerrojo.unlock()
			let (n, fin) = encargo?.sacar(hueco) ?? (0, true)
			for i in n..<hueco.count { hueco[i] = 0 }
			memorias[0].mDataByteSize = cuadros * 4
			if fin {
				modo.pointee = .offlineUnitRenderAction_Complete
				self.cerrojo.lock()
				if self.actual === encargo { self.actual = nil }
				self.cerrojo.unlock()
			}
			return noErr
		}
	}
}
