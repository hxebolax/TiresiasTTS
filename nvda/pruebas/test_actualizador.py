"""El actualizador del complemento, el de traducciones y manuales, la firma y el borrado al desinstalar.

Ninguna prueba sale a la red: «GitHub» es aquí un diccionario en memoria que
contesta lo que cada prueba publica en él. Tampoco se usa la clave del autor
(no está en el repositorio): cada sesión de pruebas hace un par de claves de
usar y tirar y le dice al complemento que, solo aquí, se fíe de él.
"""

from __future__ import annotations

import base64
import email.message
import email.utils
import hashlib
import importlib.util
import io
import json
import os
import sys
import threading
import time
import types
import urllib.error
import urllib.request
import zipfile

import pytest

import construir
import firmar
import nvda_falso

wx = pytest.importorskip("wx")

REPOSITORIO = firmar.repositorio()
API = f"https://api.github.com/repos/{REPOSITORIO}"
WEB = f"https://github.com/{REPOSITORIO}"
ULTIMA = f"{API}/releases/latest"
NOMBRE = "tiresiasTTS"


# ── Un GitHub de mentira ────────────────────────────────────────────────────

class Respuesta:
	"""Lo que devuelve ``abrir``: se lee a trozos y se cierra con ``with``."""

	def __init__(self, datos: bytes):
		self._flujo = io.BytesIO(datos)

	def read(self, cuantos: int = -1) -> bytes:
		return self._flujo.read(cuantos)

	def __enter__(self):
		return self

	def __exit__(self, *_error):
		return False


class GitHubFalso:
	"""Dirección → contenido (o la excepción que daría la red). Lo que no está publicado da 404."""

	def __init__(self, estado):
		self.contenidos: dict[str, object] = {}
		self.pedidas = estado.peticiones
		#: Hilos desde los que se ha tocado «la red».
		self.hilos: set[str] = set()

	def abrir(self, url, espera=None):
		self.pedidas.append(url)
		self.hilos.add(threading.current_thread().name)
		assert url.startswith("https://") and espera and espera <= 60, "siempre HTTPS y con tiempo máximo"
		respuesta = self.contenidos.get(url)
		if respuesta is None:
			raise urllib.error.HTTPError(url, 404, "Not Found", None, None)
		if isinstance(respuesta, Exception):
			raise respuesta
		if callable(respuesta):
			return respuesta()
		return Respuesta(respuesta)


def paquete_falso(version: str = "9.9.9", nombre: str = NOMBRE, minimo: str = "2026.1", probado: str = "2027.1") -> bytes:
	"""Un ``.nvda-addon`` mínimo: su manifiesto y relleno para que la descarga tenga varios bloques."""
	memoria = io.BytesIO()
	with zipfile.ZipFile(memoria, "w") as comprimido:
		comprimido.writestr(
			"manifest.ini",
			f'name = {nombre}\nversion = {version}\nminimumNVDAVersion = {minimo}\nlastTestedNVDAVersion = {probado}\n',
		)
		comprimido.writestr("relleno.bin", bytes(range(256)) * 700)
	return memoria.getvalue()


def publicar_version(github, clave, version, paquete: bytes, *, cambios=None, novedades=None, etiqueta=None, direccion_manifiesto=None):
	"""Publica en el GitHub falso una versión con su paquete y su manifiesto firmado. Devuelve el manifiesto."""
	etiqueta = etiqueta or f"v{version}"
	info = {
		"addon": NOMBRE,
		"version": version,
		"url": f"{WEB}/releases/download/v{version}/{NOMBRE}-{version}.nvda-addon",
		"tamano": len(paquete),
		"sha256": hashlib.sha256(paquete).hexdigest(),
		"nvdaMinimo": "2026.1",
	}
	if novedades:
		info["novedades"] = novedades
	info.update(cambios or {})
	firmado = firmar.firmar(info, clave)
	manifiesto = f"{WEB}/releases/download/{etiqueta}/{NOMBRE}-actualizacion.json"
	github.contenidos[ULTIMA] = json.dumps({
		"tag_name": etiqueta,
		"draft": False,
		"prerelease": False,
		"assets": [
			{"name": f"{NOMBRE}-{version}.nvda-addon", "browser_download_url": info["url"]},
			{"name": f"{NOMBRE}-actualizacion.json", "browser_download_url": direccion_manifiesto or manifiesto},
		],
	}).encode("utf-8")
	github.contenidos[manifiesto] = json.dumps(firmado).encode("utf-8")
	if isinstance(info["url"], str):
		github.contenidos[info["url"]] = paquete
	return firmado


def esperar(condicion, segundos: float = 10.0) -> bool:
	"""Deja trabajar a los hilos del complemento y despacha sus ``wx.CallAfter`` hasta que se cumpla la condición."""
	limite = time.monotonic() + segundos
	while time.monotonic() < limite:
		nvda_falso.procesar_eventos()
		if condicion():
			return True
		time.sleep(0.005)
	return False


@pytest.fixture(scope="session")
def clave():
	"""Par de claves RSA de usar y tirar (módulo, exponente público, exponente privado)."""
	nueva = firmar.generar_clave(2048)
	return int(nueva["n"]), int(nueva["e"]), int(nueva["d"])


@pytest.fixture
def entorno(monkeypatch, tmp_path, aplicacion, clave):
	estado = nvda_falso.instalar(monkeypatch, tmp_path / "config")
	complemento = nvda_falso.instalar_gui(monkeypatch, estado)
	modulos = {
		nombre: sys.modules[f"globalPlugins.tiresias.{nombre}"]
		for nombre in ("actualizador", "recursos", "firma", "opciones", "comun", "panel")
	}
	# Los recursos se instalan en una carpeta de complemento de mentira, NUNCA en las fuentes.
	carpeta = tmp_path / "complemento"
	carpeta.mkdir()
	(carpeta / "recursos_info.json").write_text('{"revision": 1}\n', encoding="utf-8")
	estado.carpeta_complemento = str(carpeta)
	# Solo en estas pruebas, el complemento se fía de la clave de usar y tirar.
	publica = firmar.clave_publica_en_base64(clave[0])
	autentica = modulos["firma"].firma_valida
	for nombre in ("actualizador", "recursos"):
		monkeypatch.setattr(modulos[nombre], "firma_valida", lambda info: autentica(info, publica))
		# Hay un actualizador por sesión de NVDA: cada prueba estrena los suyos.
		monkeypatch.setattr(modulos[nombre], "_actualizador", None)
	github = GitHubFalso(estado)
	monkeypatch.setattr(modulos["actualizador"], "abrir", github.abrir)
	# El diálogo de versión nueva no se muestra nunca: se apunta que se habría abierto.
	mostrados: list[tuple] = []
	monkeypatch.setattr(
		modulos["actualizador"].DialogoNuevaVersion,
		"mostrar",
		classmethod(lambda cls, actualizador, info, instalada: mostrados.append((info, instalada))),
	)
	fuentes = (nvda_falso.CARPETA_COMPLEMENTO / "recursos_info.json").read_bytes()
	yield types.SimpleNamespace(
		estado=estado, complemento=complemento, github=github, clave=clave, publica=publica,
		mostrados=mostrados, carpeta=carpeta, config=tmp_path / "config", marco=aplicacion, **modulos,
	)
	for nombre in ("actualizador", "recursos"):
		modulos[nombre].obtener().detener()
	nvda_falso.cerrar_ventanas(estado)
	assert (nvda_falso.CARPETA_COMPLEMENTO / "recursos_info.json").read_bytes() == fuentes, "una prueba ha escrito en las fuentes"


def _busqueda_automatica(entorno, buscador) -> None:
	"""Arranca un buscador y dispara su temporizador, como haría el paso del tiempo."""
	buscador.iniciar()
	entorno.estado.temporizadores[-1].disparar()
	assert esperar(lambda: not buscador._ocupado)
	nvda_falso.procesar_eventos()


def _ya_toca(entorno, buscador) -> None:
	"""Como si ya hubiera pasado la espera: la búsqueda automática siguiente toca ahora."""
	entorno.opciones.guardar_estado(**{buscador.clave_estado: 0, buscador.clave_proxima: 0})
	buscador._proxima = None


def _busqueda_manual(buscador) -> None:
	buscador.comprobar(manual=True)
	assert esperar(lambda: not buscador._ocupado)
	nvda_falso.procesar_eventos()


# ── Firma ───────────────────────────────────────────────────────────────────

def test_la_firma_solo_vale_con_la_clave_del_autor_y_el_contenido_exacto(entorno, clave):
	firma = entorno.firma
	info = firmar.firmar({"addon": NOMBRE, "version": "9.9.9", "tamano": 10}, clave)
	assert firma.firma_valida(info, entorno.publica)
	assert firma.firma_valida(dict(reversed(list(info.items()))), entorno.publica), "el orden de los campos no importa"
	assert not firma.firma_valida(info), "la clave de pruebas no es la del autor: el complemento de verdad no la acepta"
	assert not firmar.la_acepta_el_complemento(info)
	for cambio in ({"version": "9.9.8"}, {"tamano": 11}, {"otro": 1}, {"addon": "tiresiastts"}):
		assert not firma.firma_valida({**info, **cambio}, entorno.publica), cambio
	sin_firma = {campo: valor for campo, valor in info.items() if campo != "firma"}
	assert not firma.firma_valida(sin_firma, entorno.publica)
	ceros = base64.b64encode(bytes(256)).decode("ascii")
	for basura in ("", "AAAA", "esto no es base64", None, 7, ceros, info["firma"][:-8] + "AAAAAAA="):
		assert not firma.firma_valida({**info, "firma": basura}, entorno.publica), basura
	assert not firma.firma_valida(info, "clave que no es base64")
	# La clave que lleva el complemento es de 3072 bits; una de menos de 2048 no vale ni con la firma bien hecha.
	assert int.from_bytes(base64.b64decode(firma.CLAVE_PUBLICA), "big").bit_length() == 3072 and firma.EXPONENTE == 65537
	corta = firmar.generar_clave(1024)
	with pytest.raises(firmar.ErrorFirma):
		firmar.firmar(sin_firma, (int(corta["n"]), int(corta["e"]), int(corta["d"])))


def test_manifiesto_firmado_de_sapi(tmp_path, clave):
	instalador = tmp_path / "TiresiasTTS-9.8.7-SAPI5.exe"
	instalador.write_bytes(b"MZ prueba")
	texto = firmar.manifiesto_de_sapi(instalador, {"es": "Una\nlínea.", "en": ""}, clave)
	primera, firmado = texto.split("\n", 1)
	assert primera == "firma=" + firmar._firma(firmado.encode("utf-8"), clave)
	suma = hashlib.sha256(b"MZ prueba").hexdigest()
	assert firmado == f"programa=TiresiasTTS-SAPI5\nversion=9.8.7\ntamano=9\nsha256={suma}\nes=Una línea.\nen=\n"
	otro = tmp_path / "otro.exe"
	otro.write_bytes(b"MZ")
	with pytest.raises(firmar.ErrorFirma):
		firmar.manifiesto_de_sapi(otro, {}, clave)


def test_firmar_lee_y_rechaza_los_ficheros_de_clave(tmp_path, clave):
	ruta = tmp_path / "clave.json"
	# Los números pueden venir como texto o como enteros (así los guarda el otro complemento del autor).
	for datos in ({"n": str(clave[0]), "e": "65537", "d": str(clave[2])}, {"n": clave[0], "e": 65537, "d": clave[2]}):
		ruta.write_text(json.dumps(datos), encoding="utf-8")
		assert firmar.leer_clave(ruta) == clave
	for malo in ("{}", "no es json", json.dumps({"n": "12", "e": "65537", "d": "5"}), json.dumps({"n": str(clave[0]), "e": "3", "d": "5"})):
		ruta.write_text(malo, encoding="utf-8")
		with pytest.raises(firmar.ErrorFirma):
			firmar.leer_clave(ruta)
	with pytest.raises(firmar.ErrorFirma):
		firmar.leer_clave(tmp_path / "no_existe.json")
	raiz = nvda_falso.CARPETA_NVDA.parent
	assert firmar.CLAVE_POR_DEFECTO.parent == raiz / "firma"
	assert "/firma/" in (raiz / ".gitignore").read_text(encoding="utf-8").split(), "la clave privada no se sube nunca"
	assert not list(nvda_falso.CARPETA_NVDA.rglob("clave_firma*")), "ni está en la carpeta del complemento"


# ── La red ──────────────────────────────────────────────────────────────────

def test_solo_https_solo_el_repositorio_y_ningun_dato_personal(entorno):
	act = entorno.actualizador
	# Las comprobaciones previas de la función auténtica saltan antes de tocar la red.
	for direccion in ("http://github.com/x", "ftp://github.com/x", "file:///c:/windows/win.ini", "github.com/x"):
		with pytest.raises(act.ErrorActualizacion):
			entorno.estado.abrir_de_verdad(direccion, 1)
	peticion = urllib.request.Request(f"{WEB}/releases/download/v1/x")
	with pytest.raises(urllib.error.HTTPError):
		act._SoloHttps().redirect_request(peticion, None, 302, "Found", {}, "http://otro.example/x")
	assert act._SoloHttps().redirect_request(peticion, None, 302, "Found", {}, "https://objects.githubusercontent.com/x") is not None
	assert set(act.CABECERAS) == {"User-Agent", "Accept"}
	assert not any(dato in " ".join(act.CABECERAS.values()).lower() for dato in ("@", "hxebolax", "tiresias", "windows", "nvda/"))
	# La dirección del proyecto está escrita una sola vez; todo lo demás sale de ella.
	assert act.REPOSITORIO == REPOSITORIO == construir.repositorio() and act.URL_PROYECTO == WEB == construir.url_del_proyecto()
	assert act.URL_API == ULTIMA
	usuario = REPOSITORIO.split("/")[0]
	menciones = [
		ruta.name
		for ruta in [*nvda_falso.CARPETA_NVDA.glob("*.py"), *nvda_falso.CARPETA_NVDA.glob("*.ini"), *nvda_falso.CARPETA_COMPLEMENTO.rglob("*.py")]
		if usuario in ruta.read_text(encoding="utf-8")
	]
	assert menciones == ["actualizador.py"]


def test_buscar_sin_versiones_publicadas_o_sin_manifiesto_no_ofrece_nada(entorno):
	act, github = entorno.actualizador, entorno.github
	assert act.buscar() is None, "404: el repositorio aún no tiene versiones"
	assert github.pedidas == [ULTIMA]
	for datos in (
		{"tag_name": "v9.9.9", "draft": True, "assets": []},
		{"tag_name": "v9.9.9", "prerelease": True, "assets": []},
		{"tag_name": "v9.9.9", "assets": []},
		{"tag_name": "v9.9.9", "assets": [{"name": "otro.zip", "browser_download_url": f"{WEB}/x"}, "basura"]},
		{"tag_name": "v9.9.9"},
		["no", "es", "un", "objeto"],
	):
		github.contenidos[ULTIMA] = json.dumps(datos).encode("utf-8")
		assert act.buscar() is None, datos
	github.contenidos[ULTIMA] = OSError("sin conexión")
	with pytest.raises(OSError):
		act.buscar()
	github.contenidos[ULTIMA] = urllib.error.HTTPError(ULTIMA, 403, "rate limit", None, None)
	with pytest.raises(urllib.error.HTTPError):
		act.buscar()
	github.contenidos[ULTIMA] = b"x" * (act.MAX_METADATOS + 1)
	with pytest.raises(act.ErrorActualizacion, match="too large"):
		act.buscar()


def test_buscar_devuelve_el_manifiesto_firmado(entorno, clave):
	paquete = paquete_falso("9.9.9")
	firmado = publicar_version(entorno.github, clave, "9.9.9", paquete, novedades={"es": "Cosas nuevas.", "en": "New things."})
	info = entorno.actualizador.buscar()
	assert info == firmado and info["version"] == "9.9.9" and info["tamano"] == len(paquete)
	assert entorno.github.pedidas == [ULTIMA, f"{WEB}/releases/download/v9.9.9/{NOMBRE}-actualizacion.json"], "el paquete no se descarga al buscar"
	assert entorno.actualizador.novedades_en_idioma(info) == "Cosas nuevas.", "NVDA está en español"
	entorno.estado.idioma = "fr_FR"
	assert entorno.actualizador.novedades_en_idioma(info) == "New things."
	assert entorno.actualizador.novedades_en_idioma({"novedades": {"de": "x"}}) == "This version has no release notes."


@pytest.mark.parametrize(
	("cambios", "publicacion", "texto"),
	[
		({"addon": "otroComplemento"}, {}, "not for Tiresias TTS"),
		({"version": "nueve"}, {}, "not for Tiresias TTS"),
		({"version": "9.9.8"}, {"etiqueta": "v9.9.9"}, "does not match the published one"),
		({"url": "https://github.com/otra/cosa/releases/download/v9.9.9/tiresiasTTS-9.9.9.nvda-addon"}, {}, "address of the package"),
		({"url": f"http://github.com/{REPOSITORIO}/releases/download/v9.9.9/tiresiasTTS-9.9.9.nvda-addon"}, {}, "address of the package"),
		({"tamano": 0}, {}, "size of the package"),
		({"tamano": "100"}, {}, "size of the package"),
		({"tamano": True}, {}, "size of the package"),
		({"tamano": 65 * 1024 * 1024}, {}, "size of the package"),
		({"sha256": "abc"}, {}, "SHA-256 of the package"),
		({"sha256": "A" * 64}, {}, "SHA-256 of the package"),
		({}, {"direccion_manifiesto": "https://github.com/otra/cosa/releases/download/v9.9.9/tiresiasTTS-actualizacion.json"}, "does not come from the expected version"),
	],
)
def test_buscar_rechaza_un_manifiesto_que_no_cuadra(entorno, clave, cambios, publicacion, texto):
	publicar_version(entorno.github, clave, "9.9.9", paquete_falso("9.9.9"), cambios=cambios, **publicacion)
	with pytest.raises(entorno.actualizador.ErrorActualizacion, match=texto):
		entorno.actualizador.buscar()


def test_buscar_rechaza_lo_firmado_con_otra_clave_o_sin_firmar(entorno, clave):
	otra = firmar.generar_clave(2048)
	publicar_version(entorno.github, (int(otra["n"]), int(otra["e"]), int(otra["d"])), "9.9.9", paquete_falso("9.9.9"))
	with pytest.raises(entorno.actualizador.ErrorActualizacion, match="signature of the update is not valid"):
		entorno.actualizador.buscar()
	firmado = publicar_version(entorno.github, clave, "9.9.9", paquete_falso("9.9.9"))
	direccion = f"{WEB}/releases/download/v9.9.9/{NOMBRE}-actualizacion.json"
	for retocado in ({**firmado, "sha256": "0" * 64}, {c: v for c, v in firmado.items() if c != "firma"}, [firmado], "texto"):
		entorno.github.contenidos[direccion] = json.dumps(retocado).encode("utf-8")
		with pytest.raises(entorno.actualizador.ErrorActualizacion, match="signature of the update is not valid"):
			entorno.actualizador.buscar()


def test_descargar_comprueba_el_tamano_y_el_sha256_firmados(entorno, clave, tmp_path):
	act = entorno.actualizador
	paquete = paquete_falso("9.9.9")
	info = publicar_version(entorno.github, clave, "9.9.9", paquete)
	destino = tmp_path / "descarga.nvda-addon"
	avances: list[int] = []
	assert act.descargar(info, str(destino), avances.append, threading.Event()) is True
	assert destino.read_bytes() == paquete
	assert len(avances) >= 3 and avances == sorted(avances) and avances[-1] == 100, "avisa del avance bloque a bloque"
	cancelado = threading.Event()
	cancelado.set()
	assert act.descargar(info, str(destino), avances.append, cancelado) is False, "cancelada antes del primer bloque"
	for contenido, texto in (
		(paquete[:-1] + bytes([paquete[-1] ^ 1]), "does not match the signed one"),
		(paquete + b"x", "larger than the signed size"),
		(paquete[:-10], "does not match the signed one"),
		(b"", "does not match the signed one"),
	):
		entorno.github.contenidos[info["url"]] = contenido
		with pytest.raises(act.ErrorActualizacion, match=texto):
			act.descargar(info, str(destino), avances.append, threading.Event())


# ── Instalación con el mecanismo de NVDA ────────────────────────────────────

def _complemento_instalado(estado, **campos):
	pedidos: list[str] = []
	instalado = types.SimpleNamespace(
		name=NOMBRE, isPendingInstall=False, isPendingRemove=False, requestRemove=lambda: pedidos.append("quitar"),
	)
	vars(instalado).update(campos)
	estado.complementos.append(instalado)
	return pedidos


def test_instalar_usa_el_mecanismo_de_nvda_y_retira_la_version_anterior(entorno, tmp_path):
	estado = entorno.estado
	pedidos = _complemento_instalado(estado)
	estado.complementos.append(types.SimpleNamespace(name="otro", isPendingInstall=True, isPendingRemove=False, requestRemove=lambda: pedidos.append("otro")))
	ruta = tmp_path / f"{NOMBRE}-9.9.9.nvda-addon"
	ruta.write_bytes(paquete_falso("9.9.9"))
	entorno.actualizador.instalar(str(ruta), {"version": "9.9.9"})
	assert [(i.name, i.manifest["version"]) for i in estado.instalaciones] == [(NOMBRE, "9.9.9")]
	assert pedidos == ["quitar"], "la versión anterior se retira al reiniciar; los demás complementos ni se tocan"
	assert estado.cache_de_tienda_borrada == [NOMBRE]
	assert estado.instalaciones[0].importaciones_limpiadas == 1


@pytest.mark.parametrize(
	("paquete", "preparar", "texto"),
	[
		({"nombre": "otroComplemento"}, None, "not the expected version"),
		({"version": "9.9.8"}, None, "not the expected version"),
		({"minimo": "2099.1"}, None, "needs a newer version of NVDA"),
		({"probado": "2025.1"}, None, "not marked as compatible"),
		({}, lambda estado: _complemento_instalado(estado, isPendingInstall=True), "Restart NVDA"),
		({}, lambda estado: _complemento_instalado(estado, isPendingRemove=True), "Restart NVDA"),
		({}, lambda estado: setattr(estado, "fallo_al_instalar", OSError("disco lleno")), "could not install"),
	],
)
def test_instalar_rechaza_lo_que_nvda_no_instalaria_bien(entorno, tmp_path, paquete, preparar, texto):
	estado = entorno.estado
	if preparar is not None:
		preparar(estado)
	ruta = tmp_path / f"{NOMBRE}-9.9.9.nvda-addon"
	ruta.write_bytes(paquete_falso(**{"version": "9.9.9", **paquete}))
	with pytest.raises(entorno.actualizador.ErrorActualizacion, match=texto):
		entorno.actualizador.instalar(str(ruta), {"version": "9.9.9"})
	assert estado.instalaciones == [] and estado.cache_de_tienda_borrada == []


# ── Cuándo se busca y qué se dice ───────────────────────────────────────────

def test_busqueda_manual_sin_nada_nuevo_lo_dice(entorno):
	buscador = entorno.actualizador.obtener()
	assert buscador is entorno.actualizador.obtener()
	buscador.comprobar(manual=True)
	assert entorno.estado.dichos == ["Checking for updates..."]
	buscador.comprobar(manual=True)
	assert entorno.estado.dichos[-1] == "Already checking for updates.", "no se lanzan dos búsquedas a la vez"
	assert esperar(lambda: not buscador._ocupado)
	assert len(entorno.estado.mensajes) == 1 and entorno.github.pedidas == [ULTIMA]
	texto, titulo, _estilo = entorno.estado.mensajes[0]
	assert texto == "You have the latest version of Tiresias TTS (1.3.9)." and titulo == "Tiresias TTS updates"
	assert entorno.github.hilos == {"tiresias.actualizador"}, "la red no se toca nunca desde el hilo principal"
	assert entorno.opciones.estado()["ultimaComprobacion"] == pytest.approx(time.time(), abs=30)
	assert entorno.mostrados == [] and entorno.estado.temporizadores == []


def test_busqueda_manual_con_version_nueva_la_ofrece(entorno, clave):
	firmado = publicar_version(entorno.github, clave, "9.9.9", paquete_falso("9.9.9"))
	buscador = entorno.actualizador.obtener()
	_busqueda_manual(buscador)
	assert entorno.mostrados == [(firmado, "1.3.9")] and entorno.estado.mensajes == []
	# La misma versión, o una anterior, no se ofrece.
	for publicada in ("1.3.9", "1.0.9", "1.3"):
		entorno.mostrados.clear()
		entorno.estado.mensajes.clear()
		publicar_version(entorno.github, clave, publicada, paquete_falso(publicada))
		_busqueda_manual(buscador)
		assert entorno.mostrados == [] and "latest version" in entorno.estado.mensajes[0][0], publicada
	assert [entorno.actualizador.version_tupla(v) for v in ("1.2", "1.10.3", "v2", "")] == [(1, 2, 0, 0), (1, 10, 3, 0), (2, 0, 0, 0), (0, 0, 0, 0)]
	assert entorno.actualizador.version_tupla("1.10.0") > entorno.actualizador.version_tupla("1.9.9")


def test_version_nueva_que_pide_una_nvda_mas_moderna(entorno, clave):
	publicar_version(entorno.github, clave, "9.9.9", paquete_falso("9.9.9"), cambios={"nvdaMinimo": "2099.1"})
	buscador = entorno.actualizador.obtener()
	_busqueda_manual(buscador)
	assert entorno.mostrados == []
	assert entorno.estado.mensajes[0][0] == "Tiresias TTS 9.9.9 is available, but it needs NVDA 2099.1 or later."
	entorno.estado.mensajes.clear()
	_busqueda_automatica(entorno, buscador)
	assert entorno.mostrados == [] and entorno.estado.mensajes == [] and entorno.estado.dichos == ["Checking for updates..."]


def test_busqueda_automatica_calla_los_fallos_y_reintenta_a_la_hora(entorno, clave):
	act, estado = entorno.actualizador, entorno.estado
	buscador = act.obtener()
	entorno.github.contenidos[ULTIMA] = OSError("sin conexión")
	_busqueda_automatica(entorno, buscador)
	assert estado.mensajes == [] and estado.dichos == [] and entorno.mostrados == [], "sin conexión no se molesta a nadie"
	assert any("no se pudo buscar actualizaciones" in linea for linea in estado.registro.de_nivel("info"))
	assert estado.registro.de_nivel("error") == []
	assert "ultimaComprobacion" not in entorno.opciones.estado(), "una búsqueda fallida no cuenta como hecha"
	assert estado.temporizadores[-1].retraso == pytest.approx(3600000, abs=5000), "y no se insiste cada minuto"
	# La misma avería, pedida a mano, sí se explica.
	_busqueda_manual(buscador)
	assert estado.mensajes[-1][0] == "Could not connect to GitHub. Check your connection and try again later."
	# Un manifiesto mal firmado se explica con su motivo.
	otra = firmar.generar_clave(2048)
	publicar_version(entorno.github, (int(otra["n"]), int(otra["e"]), int(otra["d"])), "9.9.9", paquete_falso("9.9.9"))
	_busqueda_manual(buscador)
	assert estado.mensajes[-1][0] == "The signature of the update is not valid." and entorno.mostrados == []


def test_busqueda_automatica_ofrece_la_version_nueva_salvo_la_omitida(entorno, clave):
	act, estado = entorno.actualizador, entorno.estado
	buscador = act.obtener()
	firmado = publicar_version(entorno.github, clave, "9.9.9", paquete_falso("9.9.9"))
	_busqueda_automatica(entorno, buscador)
	assert entorno.mostrados == [(firmado, "1.3.9")] and estado.dichos == [] and estado.mensajes == []
	assert estado.temporizadores[-1].retraso == pytest.approx(act.INTERVALO_S * 1000, abs=5000), "la siguiente, al día siguiente"
	# Si el temporizador salta antes de tiempo (el equipo estuvo suspendido), no se vuelve a preguntar a GitHub.
	pedidas = len(entorno.github.pedidas)
	estado.temporizadores[-1].disparar()
	assert len(entorno.github.pedidas) == pedidas and not buscador._ocupado
	# «Omitir esta versión»: no se vuelve a ofrecer sola, pero sí a mano; y las posteriores, siempre.
	buscador.omitir("9.9.9")
	entorno.mostrados.clear()
	_ya_toca(entorno, buscador)
	estado.temporizadores[-1].disparar()
	assert esperar(lambda: not buscador._ocupado)
	assert entorno.mostrados == [] and estado.mensajes == []
	_busqueda_manual(buscador)
	assert [info["version"] for info, _instalada in entorno.mostrados] == ["9.9.9"]
	publicar_version(entorno.github, clave, "9.9.10", paquete_falso("9.9.10"))
	entorno.mostrados.clear()
	_ya_toca(entorno, buscador)
	estado.temporizadores[-1].disparar()
	assert esperar(lambda: entorno.mostrados)
	assert entorno.mostrados[0][0]["version"] == "9.9.10"


# ── Las esperas entre búsquedas automáticas ─────────────────────────────────

HORA, DIA = 3600, 86400


def _error_http(codigo: int, **cabeceras) -> urllib.error.HTTPError:
	mensaje = email.message.Message()
	for nombre, valor in cabeceras.items():
		mensaje[nombre.replace("_", "-")] = valor
	return urllib.error.HTTPError(ULTIMA, codigo, "error", mensaje, None)


class Simulacion:
	"""Un buscador con el reloj y la red simulados: apunta a qué hora se consulta."""

	def __init__(self, entorno, monkeypatch, cual: str):
		self.entorno, self.monkeypatch = entorno, monkeypatch
		self.modulo = getattr(entorno, cual)
		self.ahora = 1_800_000_000.0
		self.consultas: list[float] = []
		self.respuesta: Exception | None = None
		monkeypatch.setattr(entorno.actualizador, "time", types.SimpleNamespace(time=lambda: self.ahora))
		monkeypatch.setattr(self.modulo, "buscar", self._buscar)
		programar = sys.modules["core"].callLater

		def call_later(retraso, *argumentos):
			temporizador = programar(retraso, *argumentos)
			temporizador.vence = self.ahora + retraso / 1000
			return temporizador

		monkeypatch.setattr(sys.modules["core"], "callLater", call_later)
		self.reiniciar()

	def _buscar(self, *_version):
		self.consultas.append(self.ahora)
		if self.respuesta is not None:
			raise self.respuesta

	def reiniciar(self) -> None:
		"""Como reiniciar NVDA: un buscador nuevo, sin nada en memoria."""
		if self.modulo._actualizador is not None:
			self.modulo._actualizador.detener()
		self.monkeypatch.setattr(self.modulo, "_actualizador", None)
		self.buscador = self.modulo.obtener()
		self.buscador.iniciar()

	def pasar(self, segundos: float) -> list[float]:
		"""Deja correr el reloj y devuelve cuántos segundos después se ha hecho cada consulta."""
		empieza, antes = self.ahora, len(self.consultas)
		for _vez in range(200):
			temporizador = self.buscador._temporizador
			if temporizador is None or temporizador.vence > empieza + segundos:
				break
			self.ahora = max(self.ahora, temporizador.vence)
			temporizador.disparar()
			assert esperar(lambda: not self.buscador._ocupado)
		else:
			pytest.fail("el temporizador se repite sin fin")
		self.ahora = empieza + segundos
		return [hora - empieza for hora in self.consultas[antes:]]

	def estado(self) -> dict:
		return self.entorno.opciones.estado()


@pytest.fixture(params=["actualizador", "recursos"])
def simulacion(entorno, monkeypatch, request):
	return Simulacion(entorno, monkeypatch, request.param)


def _separaciones(horas: list[float]) -> list[int]:
	return [round(b - a) for a, b in zip(horas, horas[1:])]


def test_la_espera_se_dobla_con_cada_fallo_hasta_un_dia_y_un_acierto_la_reinicia(simulacion):
	for error in (OSError("sin conexión"), _error_http(500), _error_http(403)):
		simulacion.respuesta = error
		horas = simulacion.pasar(4 * DIA)
		assert _separaciones(horas)[:6] == [HORA, 2 * HORA, 4 * HORA, 8 * HORA, 16 * HORA, DIA], error
		simulacion.respuesta = None
		simulacion.pasar(DIA)
		assert simulacion.estado()[simulacion.buscador.clave_fallos] == 0
	assert simulacion.entorno.estado.mensajes == [] and simulacion.entorno.estado.dichos == []


def test_lo_no_valido_espera_un_dia(simulacion):
	for error in (simulacion.entorno.actualizador.ErrorActualizacion("firma"), ValueError("no es JSON")):
		simulacion.respuesta = error
		assert set(_separaciones(simulacion.pasar(4 * DIA))) == {DIA}, error


@pytest.mark.parametrize(
	("codigo", "cabeceras", "espera"),
	[
		(403, {"Retry_After": "7200"}, 7260),
		(429, {"Retry_After": "7200"}, 7260),
		(429, {}, HORA),
		(429, {"Retry_After": "30"}, HORA),
		(403, {"Retry_After": "9999999"}, DIA),
		(403, {"Retry_After": "9" * 400}, DIA),
		(429, {"Retry_After": "fecha"}, 3 * HORA + 60),
		(429, {"Retry_After": "mañana"}, HORA),
		(403, {"X_RateLimit_Remaining": "0", "X_RateLimit_Reset": "+10800"}, 3 * HORA + 60),
		(403, {"X_RateLimit_Remaining": "0", "X_RateLimit_Reset": "-50"}, HORA),
		(403, {"X_RateLimit_Remaining": "0", "X_RateLimit_Reset": "nada"}, HORA),
		(403, {"X_RateLimit_Remaining": "0"}, HORA),
		(403, {"X_RateLimit_Remaining": "12", "X_RateLimit_Reset": "+10800"}, HORA),
	],
)
def test_se_respeta_el_limite_de_github(entorno, monkeypatch, codigo, cabeceras, espera):
	simulacion = Simulacion(entorno, monkeypatch, "actualizador")
	consulta = simulacion.ahora + 20
	cabeceras = dict(cabeceras)
	if cabeceras.get("Retry_After") == "fecha":
		cabeceras["Retry_After"] = email.utils.formatdate(consulta + 3 * HORA, usegmt=True)
	reinicio = cabeceras.get("X_RateLimit_Reset", "")
	if reinicio[:1] in ("+", "-"):
		cabeceras["X_RateLimit_Reset"] = str(int(consulta) + int(reinicio))
	simulacion.respuesta = _error_http(codigo, **cabeceras)
	assert simulacion.pasar(60) == [20]
	assert simulacion.estado()["proximaComprobacion"] == pytest.approx(consulta + espera, abs=1)


def test_la_espera_sigue_tras_reiniciar_y_tras_quitar_y_poner_la_opcion(simulacion):
	opciones = simulacion.entorno.opciones
	simulacion.respuesta = OSError("sin conexión")
	assert len(simulacion.pasar(60)) == 1
	for _vez in range(5):
		simulacion.reiniciar()
		assert simulacion.pasar(120) == []
	for _vez in range(5):
		for valor in (False, True):
			opciones.guardar_opciones({simulacion.buscador.opcion: valor})
			simulacion.buscador.al_cambiar_opciones()
		assert simulacion.pasar(120) == []
	assert len(simulacion.pasar(HORA)) == 1
	# Los fallos seguidos también se recuerdan: el siguiente intento es a las dos horas.
	simulacion.reiniciar()
	assert simulacion.estado()[simulacion.buscador.clave_fallos] == 2
	assert simulacion.pasar(HORA) == [] and len(simulacion.pasar(HORA)) == 1


@pytest.mark.parametrize("fecha", [None, "ayer", [1], True, -5, 10**400, float("nan"), float("inf"), 1_800_000_000 + 10 * 365 * DIA], ids=lambda fecha: str(fecha)[:12])
@pytest.mark.parametrize("se_escribe", [True, False])
def test_una_fecha_danada_o_un_disco_sin_escritura_ni_bloquean_ni_repiten(simulacion, monkeypatch, fecha, se_escribe):
	opciones, buscador = simulacion.entorno.opciones, simulacion.buscador
	guardado = {clave: fecha for clave in (buscador.clave_estado, buscador.clave_proxima, buscador.clave_fallos)}
	assert opciones.escribir_json(opciones.FICHERO_ESTADO, guardado)
	if not se_escribe:
		monkeypatch.setattr(opciones, "escribir_json", lambda *_datos: False)
	horas = simulacion.pasar(3 * DIA)
	assert len(horas) == 3 and set(_separaciones(horas)) == {DIA}
	simulacion.respuesta = OSError("sin conexión")
	assert _separaciones(simulacion.pasar(DIA))[:3] == [HORA, 2 * HORA, 4 * HORA]


def test_corregir_un_reloj_adelantado_no_deja_de_buscar(simulacion):
	bien = simulacion.ahora
	simulacion.ahora += 365 * DIA
	assert len(simulacion.pasar(60)) == 1
	simulacion.ahora = bien
	simulacion.buscador._temporizador.disparar()
	assert esperar(lambda: not simulacion.buscador._ocupado)
	assert len(simulacion.consultas) == 2
	assert _separaciones(simulacion.pasar(3 * DIA)) == [DIA, DIA]


def test_lo_guardado_por_versiones_anteriores_sigue_valiendo(simulacion):
	opciones, buscador = simulacion.entorno.opciones, simulacion.buscador
	viejo = {buscador.clave_estado: simulacion.ahora - 20 * HORA, "omitida": "9.9.9"}
	assert opciones.escribir_json(opciones.FICHERO_ESTADO, viejo)
	assert simulacion.pasar(5 * HORA) == [pytest.approx(4 * HORA, abs=1)]
	assert simulacion.estado()["omitida"] == "9.9.9"


def test_la_busqueda_manual_no_espera_y_explica_el_limite_de_github(simulacion):
	estado = simulacion.entorno.estado
	simulacion.respuesta = _error_http(403, Retry_After="7200")
	assert len(simulacion.pasar(60)) == 1 and estado.mensajes == []
	for veces in (2, 3):
		_busqueda_manual(simulacion.buscador)
		assert len(simulacion.consultas) == veces, "lo pedido a mano consulta siempre"
		assert estado.mensajes[-1][0] == "GitHub has temporarily limited the requests that come from your connection. Try again later."
	simulacion.respuesta = _error_http(403)
	_busqueda_manual(simulacion.buscador)
	assert estado.mensajes[-1][0] == "Could not connect to GitHub. Check your connection and try again later."


def test_cuando_arrancan_y_cuando_no_las_busquedas_automaticas(entorno):
	act, rec, estado = entorno.actualizador, entorno.recursos, entorno.estado
	extension = entorno.complemento.GlobalPlugin()
	try:
		assert [t.retraso for t in estado.temporizadores] == [20000, 35000], "un rato después de arrancar, y no a la vez"
		assert estado.peticiones == [], "al arrancar NVDA no se toca la red"
		versiones, idiomas = estado.temporizadores
		# Desmarcar una casilla la para al momento; volver a marcarla la reanuda.
		entorno.opciones.guardar_opciones({"buscarActualizaciones": False})
		act.obtener().al_cambiar_opciones()
		rec.obtener().al_cambiar_opciones()
		assert versiones.parado and not idiomas.parado and len(estado.temporizadores) == 2
		entorno.opciones.guardar_opciones({"buscarActualizaciones": True})
		act.obtener().al_cambiar_opciones()
		assert len(estado.temporizadores) == 3 and not estado.temporizadores[-1].parado
		# Con la hora de la última búsqueda en el futuro (reloj cambiado) no se queda esperando para siempre.
		entorno.opciones.guardar_estado(ultimaComprobacion=time.time() + 10 * 365 * 86400)
		assert act.obtener()._faltan() == 0.0
	finally:
		extension.terminate()
	assert all(t.parado for t in estado.temporizadores), "al descargar el complemento no queda nada programado"
	assert estado.peticiones == []


@pytest.mark.parametrize("caso", ["desactivadas", "tienda", "sin_escritura"])
def test_no_se_busca_nada_donde_no_se_debe(entorno, monkeypatch, caso):
	estado = entorno.estado
	if caso == "desactivadas":
		entorno.opciones.guardar_opciones({"buscarActualizaciones": False, "actualizarRecursos": False})
	elif caso == "tienda":
		monkeypatch.setattr(sys.modules["config"], "isAppX", True)
	else:
		estado.puede_escribir = False
	extension = entorno.complemento.GlobalPlugin()
	try:
		assert estado.temporizadores == []
		if caso != "desactivadas":
			for buscador in (entorno.actualizador.obtener(), entorno.recursos.obtener()):
				buscador.comprobar(manual=True)
				buscador.al_cambiar_opciones()
			assert estado.dichos == [] and estado.temporizadores == []
	finally:
		extension.terminate()
	nvda_falso.procesar_eventos()
	assert estado.peticiones == []


# ── El diálogo de versión nueva (se crea, pero no se muestra nunca) ─────────

def _letra(etiqueta: str) -> str | None:
	posicion = etiqueta.replace("&&", "").find("&")
	return etiqueta.replace("&&", "")[posicion + 1].lower() if posicion >= 0 else None


def _control_h(ventana):
	evento = wx.KeyEvent(wx.wxEVT_CHAR_HOOK)
	evento.SetKeyCode(ord("H"))
	evento.SetControlDown(True)
	return ventana.GetEventHandler().ProcessEvent(evento), evento


def _dialogo(entorno, info):
	clase = entorno.actualizador.DialogoNuevaVersion
	clase._abierto = None
	dialogo = clase(entorno.marco, entorno.actualizador.obtener(), info, "1.3.9")
	entorno.estado.ventanas.append(dialogo)
	return dialogo


def test_dialogo_de_version_nueva_etiquetas_teclas_y_ayuda(entorno, clave, monkeypatch):
	info = publicar_version(entorno.github, clave, "9.9.9", paquete_falso("9.9.9"), novedades={"es": "Voz más clara.", "en": "Clearer voice."})
	dialogo = _dialogo(entorno, info)
	assert dialogo.GetTitle() == "New version of Tiresias TTS"
	hijos = list(dialogo.GetChildren())
	assert [type(h).__name__.replace("WxCtrlWithEnableEvnt", "TextCtrl") for h in hijos] == [
		"StaticText", "TextCtrl", "StaticText", "TextCtrl", "StaticText", "TextCtrl", "StaticText", "Gauge", "Button", "Button", "Button",
	], "cada campo va justo detrás de su etiqueta"
	assert [h.GetLabel() for h in hijos if isinstance(h, (wx.StaticText, wx.Button))] == [
		"&Version:", "What's &new:", "&Status:", "Download progress:", "&Download and install", "Remind me &later", "S&kip this version",
	]
	letras = [_letra(h.GetLabel()) for h in hijos if isinstance(h, (wx.StaticText, wx.Button)) and h is not dialogo.etiquetaBarra]
	assert None not in letras and len(set(letras)) == len(letras) == 6
	assert not dialogo.barra.AcceptsFocusFromKeyboard(), "el avance se lee en el campo Estado, no en la barra"
	assert dialogo.campoVersion.GetValue() == f"Tiresias TTS 9.9.9 is available. You have 1.3.9. Download size: {info['tamano'] / 1048576:.1f} MB."
	assert dialogo.campoNovedades.GetValue() == "Voz más clara." and dialogo.campoEstado.GetValue() == "Ready to download."
	for campo in (dialogo.campoVersion, dialogo.campoNovedades, dialogo.campoEstado):
		assert campo.GetWindowStyle() & wx.TE_READONLY
	assert dialogo.botonMasTarde.GetId() == wx.ID_CANCEL, "Escape hace lo mismo que «Recordar más tarde»"
	assert dialogo.GetDefaultItem() is dialogo.botonInstalar
	# Control+H en cada control; las demás teclas siguen su camino.
	ayudas = set()
	for control in (dialogo.campoVersion, dialogo.campoNovedades, dialogo.campoEstado, dialogo.botonInstalar, dialogo.botonMasTarde, dialogo.botonOmitir):
		monkeypatch.setattr(wx.Window, "FindFocus", staticmethod(lambda c=control: c))
		entorno.estado.dichos.clear()
		_control_h(dialogo)
		nombre, _dos, ayuda = entorno.estado.dichos[0].partition(": ")
		assert len(entorno.estado.dichos) == 1 and nombre and "&" not in nombre and len(ayuda) > 20
		ayudas.add(entorno.estado.dichos[0])
	assert len(ayudas) == 6
	otra = wx.KeyEvent(wx.wxEVT_CHAR_HOOK)
	otra.SetKeyCode(ord("A"))
	dialogo.GetEventHandler().ProcessEvent(otra)
	assert otra.GetSkipped()
	assert not dialogo.IsShown(), "las pruebas no muestran ninguna ventana"
	# Escape llega al diálogo, que pulsa por nosotros «Recordar más tarde»: se cierra sin omitir nada.
	escape = wx.KeyEvent(wx.wxEVT_CHAR_HOOK)
	escape.SetKeyCode(wx.WXK_ESCAPE)
	assert entorno.actualizador.DialogoNuevaVersion._abierto is dialogo
	dialogo.GetEventHandler().ProcessEvent(escape)
	assert entorno.actualizador.DialogoNuevaVersion._abierto is None and "omitida" not in entorno.opciones.estado()


def test_dialogo_descarga_comprueba_instala_y_pide_reiniciar(entorno, clave):
	estado = entorno.estado
	pedidos = _complemento_instalado(estado)
	info = publicar_version(entorno.github, clave, "9.9.9", paquete_falso("9.9.9"))
	dialogo = _dialogo(entorno, info)
	dialogo._alInstalar(None)
	assert not dialogo.botonInstalar.IsEnabled() and not dialogo.botonOmitir.IsEnabled()
	assert estado.dichos == ["Downloading the new version..."]
	dialogo._alInstalar(None)
	assert esperar(lambda: estado.reinicios_pedidos == 1)
	assert entorno.github.hilos == {"tiresias.descarga"}, "la descarga no bloquea NVDA"
	assert [(i.name, i.manifest["version"]) for i in estado.instalaciones] == [(NOMBRE, "9.9.9")] and pedidos == ["quitar"]
	assert estado.dichos == ["Downloading the new version...", "Checked. Installing..."]
	assert entorno.actualizador.DialogoNuevaVersion._abierto is None
	assert not [f for f in os.listdir(entorno.opciones.carpeta()) if f.endswith(".nvda-addon")], "el paquete descargado no se guarda"
	assert estado.registro.de_nivel("error") == []


def test_dialogo_un_paquete_cambiado_no_se_instala(entorno, clave):
	estado = entorno.estado
	paquete = paquete_falso("9.9.9")
	info = publicar_version(entorno.github, clave, "9.9.9", paquete)
	entorno.github.contenidos[info["url"]] = paquete[:-1] + bytes([paquete[-1] ^ 1])
	dialogo = _dialogo(entorno, info)
	dialogo._alInstalar(None)
	assert esperar(lambda: dialogo.botonInstalar.IsEnabled())
	texto = "The downloaded package does not match the signed one (size or SHA-256)."
	assert dialogo.campoEstado.GetValue() == texto and estado.dichos[-1] == texto
	assert dialogo.botonOmitir.IsEnabled() and dialogo.barra.GetValue() == 0
	assert estado.instalaciones == [] and estado.reinicios_pedidos == 0
	assert not [f for f in os.listdir(entorno.opciones.carpeta()) if f.endswith(".nvda-addon")]
	# Sin conexión a media descarga: mensaje general, y se puede volver a intentar.
	entorno.github.contenidos[info["url"]] = OSError("se cortó la conexión")
	dialogo._alInstalar(None)
	assert esperar(lambda: dialogo.botonInstalar.IsEnabled())
	assert dialogo.campoEstado.GetValue() == "The download failed. Check your connection and try again."
	entorno.github.contenidos[info["url"]] = paquete
	dialogo._alInstalar(None)
	assert esperar(lambda: estado.reinicios_pedidos == 1) and len(estado.instalaciones) == 1


def test_dialogo_cancelar_a_media_descarga_y_omitir(entorno, clave):
	estado = entorno.estado
	paquete = paquete_falso("9.9.9")
	info = publicar_version(entorno.github, clave, "9.9.9", paquete)
	puerta = threading.Event()

	class Lenta(Respuesta):
		def read(self, cuantos: int = -1) -> bytes:
			puerta.wait(10)
			return super().read(cuantos)

	entorno.github.contenidos[info["url"]] = lambda: Lenta(paquete)
	dialogo = _dialogo(entorno, info)
	dialogo._alInstalar(None)
	assert esperar(lambda: info["url"] in entorno.github.pedidas)
	dialogo._alCerrar(None)
	assert dialogo.campoEstado.GetValue() == "Cancelling the download..." and entorno.actualizador.DialogoNuevaVersion._abierto is dialogo
	puerta.set()
	assert esperar(lambda: entorno.actualizador.DialogoNuevaVersion._abierto is None)
	assert estado.instalaciones == [] and estado.reinicios_pedidos == 0
	assert not [f for f in os.listdir(entorno.opciones.carpeta()) if f.endswith(".nvda-addon")]
	# «Omitir esta versión» lo apunta y cierra.
	otro = _dialogo(entorno, info)
	otro._alOmitir(None)
	assert entorno.opciones.estado()["omitida"] == "9.9.9" and entorno.actualizador.DialogoNuevaVersion._abierto is None


# ── Traducciones y manuales nuevos ──────────────────────────────────────────

MO = b"\xde\x12\x04\x95" + bytes(24)
REVISION = 202612281200


def recursos_de_prueba() -> dict[str, bytes]:
	return {
		"locale/fr/LC_MESSAGES/nvda.mo": MO,
		"locale/fr/manifest.ini": 'summary = "Tiresias TTS"\n'.encode("utf-8"),
		"doc/fr/readme.html": "<h1>Tiresias TTS</h1>".encode("utf-8"),
		"doc/style.css": b"body { margin: 1em; }",
	}


def paquete_de_recursos(revision=REVISION, ficheros: dict[str, bytes] | None = None, con_info: bool = True) -> bytes:
	memoria = io.BytesIO()
	with zipfile.ZipFile(memoria, "w", zipfile.ZIP_DEFLATED) as comprimido:
		for nombre, datos in (recursos_de_prueba() if ficheros is None else ficheros).items():
			comprimido.writestr(nombre, datos)
		if con_info:
			comprimido.writestr("recursos_info.json", json.dumps({"revision": revision}))
	return memoria.getvalue()


def publicar_recursos(github, clave, paquete: bytes, revision=REVISION, *, serie: str = "1.3", cambios=None, direccion_manifiesto=None):
	marca = f"recursos_{serie}"
	info = {
		"addon": NOMBRE,
		"tipo": "recursos",
		"serie": serie,
		"url": f"{WEB}/releases/download/{marca}/{NOMBRE}_recursos.zip",
		"revision": revision,
		"tamano": len(paquete),
		"sha256": hashlib.sha256(paquete).hexdigest(),
	}
	info.update(cambios or {})
	firmado = firmar.firmar(info, clave)
	manifiesto = f"{WEB}/releases/download/{marca}/{NOMBRE}-recursos.json"
	github.contenidos[f"{API}/releases/tags/{marca}"] = json.dumps({
		"tag_name": marca,
		"assets": [
			{"name": f"{NOMBRE}_recursos.zip", "browser_download_url": info["url"]},
			{"name": f"{NOMBRE}-recursos.json", "browser_download_url": direccion_manifiesto or manifiesto},
		],
	}).encode("utf-8")
	github.contenidos[manifiesto] = json.dumps(firmado).encode("utf-8")
	if isinstance(info["url"], str):
		github.contenidos[info["url"]] = paquete
	return firmado


def _arbol(carpeta) -> dict[str, bytes]:
	return {
		str(ruta.relative_to(carpeta)).replace(os.sep, "/"): ruta.read_bytes()
		for ruta in sorted(carpeta.rglob("*")) if ruta.is_file()
	}


def test_recursos_solo_admite_traducciones_y_manuales(entorno):
	rec = entorno.recursos
	assert (rec.serie("1.3.9"), rec.etiqueta("1.3.9"), rec.etiqueta("2.0")) == ("1.3", "recursos_1.3", "recursos_2.0")
	assert rec.direccion_del_paquete("1.3.9") == f"{WEB}/releases/download/recursos_1.3/{NOMBRE}_recursos.zip"
	for nombre, idioma in (
		("locale/es/LC_MESSAGES/nvda.mo", "es"), ("locale/pt_BR/LC_MESSAGES/nvda.mo", "pt_BR"), ("locale/fr/manifest.ini", "fr"),
		("doc/de/readme.html", "de"), ("doc/zh_CN/readme.html", "zh_CN"), ("doc/style.css", ""),
	):
		assert rec.idioma_de(nombre) == idioma, nombre
	for nombre in (
		"synthDrivers/tiresias.py", "globalPlugins/tiresias/__init__.py", "installTasks.py", "manifest.ini", "tiresias.dll",
		"locale/es/LC_MESSAGES/otro.mo", "locale/es/LC_MESSAGES/nvda.po", "locale/../installTasks.py", "../locale/es/manifest.ini",
		"locale/es/../../installTasks.py", "/locale/es/manifest.ini", "locale\\es\\manifest.ini", "C:/locale/es/manifest.ini",
		"doc/es/readme.js", "doc/es/sub/readme.html", "doc/es/readme.html/..", "doc/otra.css", "doc/es/leeme .html", "locale/español/manifest.ini",
		"LOCALE/es/manifest.ini", "",
	):
		assert rec.idioma_de(nombre) is None, nombre
	assert rec.revision_instalada(str(entorno.carpeta)) == 1
	for contenido in ("", "[]", '{"revision": "7"}', '{"revision": -3}', '{"revision": true}', "{"):
		(entorno.carpeta / "recursos_info.json").write_text(contenido, encoding="utf-8")
		assert rec.revision_instalada() == 0, contenido
	assert rec.revision_instalada(str(entorno.carpeta / "no_existe")) == 0


def test_recursos_un_paquete_valido_y_los_que_se_rechazan(entorno, monkeypatch):
	rec = entorno.recursos
	assert rec.leer_paquete(paquete_de_recursos(), REVISION) == recursos_de_prueba()
	buenos = recursos_de_prueba()
	malos = {
		"otra revisión que la firmada": paquete_de_recursos(REVISION + 1),
		"sin recursos_info.json": paquete_de_recursos(con_info=False),
		"solo la revisión": paquete_de_recursos(ficheros={}),
		"no es un ZIP": b"esto no es un zip",
		"trae código": paquete_de_recursos(ficheros={**buenos, "synthDrivers/tiresias.py": b"import os"}),
		"sale de la carpeta": paquete_de_recursos(ficheros={**buenos, "locale/../../nvda.ini": b"x"}),
		"un .mo que no lo es": paquete_de_recursos(ficheros={**buenos, "locale/fr/LC_MESSAGES/nvda.mo": b"MZ\x90\x00programa"}),
		"un manual que no es texto": paquete_de_recursos(ficheros={**buenos, "doc/fr/readme.html": b"\xff\xfe\x00\x01"}),
		"revisión no numérica": paquete_de_recursos("mañana"),
	}
	for motivo, datos in malos.items():
		with pytest.raises(rec.ErrorActualizacion, match="damaged or has files that are not translations"):
			rec.leer_paquete(datos, REVISION)
		assert motivo
	# Un ZIP que al abrirse ocuparía demasiado, o con demasiados ficheros, tampoco.
	monkeypatch.setattr(rec, "MAX_DESCOMPRIMIDO", 20)
	with pytest.raises(rec.ErrorActualizacion):
		rec.leer_paquete(paquete_de_recursos(), REVISION)
	monkeypatch.setattr(rec, "MAX_DESCOMPRIMIDO", 64 * 1024 * 1024)
	monkeypatch.setattr(rec, "MAX_FICHEROS", 3)
	with pytest.raises(rec.ErrorActualizacion):
		rec.leer_paquete(paquete_de_recursos(), REVISION)


def test_recursos_instalar_solo_escribe_lo_que_cambia(entorno):
	rec = entorno.recursos
	hecho = rec.instalar(recursos_de_prueba(), REVISION)
	assert hecho == {"cambiados": 4, "idiomas": ["fr"], "revision": REVISION}
	assert _arbol(entorno.carpeta) == {**recursos_de_prueba(), "recursos_info.json": (json.dumps({"revision": REVISION}) + "\n").encode("utf-8")}
	assert rec.revision_instalada() == REVISION
	nuevos = {**recursos_de_prueba(), "doc/fr/readme.html": b"<h1>Nouveau</h1>", "locale/it/manifest.ini": b'summary = "Tiresias TTS"\n'}
	antes = (entorno.carpeta / "doc" / "style.css").stat().st_mtime_ns
	hecho = rec.instalar(nuevos, REVISION + 1)
	assert hecho == {"cambiados": 2, "idiomas": ["fr", "it"], "revision": REVISION + 1}
	assert (entorno.carpeta / "doc" / "style.css").stat().st_mtime_ns == antes, "lo que no cambia no se reescribe"
	assert rec.instalar(nuevos, REVISION + 2)["cambiados"] == 0
	assert not [ruta for ruta in entorno.carpeta.rglob("*.tmp")], "no quedan temporales"


def test_recursos_busqueda_manual_instala_y_lo_dice(entorno, clave):
	estado, rec = entorno.estado, entorno.recursos
	publicar_recursos(entorno.github, clave, paquete_de_recursos())
	buscador = rec.obtener()
	buscador.comprobar(manual=True)
	assert estado.dichos == ["Checking for new languages and documentation..."]
	assert esperar(lambda: not buscador._ocupado)
	marca = "recursos_1.3"
	assert entorno.github.pedidas == [
		f"{API}/releases/tags/{marca}",
		f"{WEB}/releases/download/{marca}/{NOMBRE}-recursos.json",
		f"{WEB}/releases/download/{marca}/{NOMBRE}_recursos.zip",
	]
	assert entorno.github.hilos == {"tiresias.recursos"}
	texto, titulo, _estilo = estado.mensajes[0]
	assert texto == "The translations or the user guide of Tiresias TTS have been updated. Restart NVDA to see them."
	assert titulo == "Tiresias TTS languages" and len(estado.mensajes) == 1
	assert rec.revision_instalada() == REVISION and (entorno.carpeta / "locale" / "fr" / "LC_MESSAGES" / "nvda.mo").read_bytes() == MO
	assert entorno.opciones.estado()["ultimaComprobacionRecursos"] > 0
	# Lo ya instalado no se vuelve a descargar.
	entorno.github.pedidas.clear()
	estado.mensajes.clear()
	_busqueda_manual(buscador)
	assert len(entorno.github.pedidas) == 2 and not entorno.github.pedidas[-1].endswith(".zip")
	assert estado.mensajes[0][0] == "There are no new translations or documentation for this version of Tiresias TTS."
	# Un paquete más antiguo que lo instalado nunca pisa lo que hay.
	publicar_recursos(entorno.github, clave, paquete_de_recursos(REVISION - 5, {"doc/fr/readme.html": b"viejo"}), REVISION - 5)
	_busqueda_manual(buscador)
	assert (entorno.carpeta / "doc" / "fr" / "readme.html").read_bytes() == b"<h1>Tiresias TTS</h1>"
	assert estado.registro.de_nivel("error") == []


def test_recursos_busqueda_automatica_no_interrumpe(entorno, clave):
	estado, rec = entorno.estado, entorno.recursos
	buscador = rec.obtener()
	# Sin recursos publicados para esta serie: nada que decir.
	_busqueda_automatica(entorno, buscador)
	assert estado.dichos == [] and estado.mensajes == [] and len(entorno.github.pedidas) == 1
	assert estado.temporizadores[0].retraso == 35000
	# Con recursos nuevos: se instalan y se dice, sin ventana.
	publicar_recursos(entorno.github, clave, paquete_de_recursos())
	_ya_toca(entorno, buscador)
	estado.temporizadores[-1].disparar()
	assert esperar(lambda: estado.dichos)
	assert estado.dichos == ["The translations or the user guide of Tiresias TTS have been updated. Restart NVDA to see them."]
	assert estado.mensajes == [] and rec.revision_instalada() == REVISION
	# Sin conexión: silencio, una línea en el registro y reintento a la hora.
	entorno.github.contenidos[f"{API}/releases/tags/recursos_1.3"] = OSError("sin conexión")
	estado.dichos.clear()
	_ya_toca(entorno, buscador)
	estado.temporizadores[-1].disparar()
	assert esperar(lambda: not buscador._ocupado)
	nvda_falso.procesar_eventos()
	assert estado.dichos == [] and estado.mensajes == []
	assert any("no se pudieron buscar idiomas nuevos" in linea for linea in estado.registro.de_nivel("info"))
	assert estado.temporizadores[-1].retraso == pytest.approx(3600000, abs=5000) and estado.registro.de_nivel("error") == []


@pytest.mark.parametrize(
	("caso", "texto"),
	[
		("otra_clave", "signature of the language package is not valid"),
		("otra_serie", "not for this version of Tiresias TTS"),
		("otro_complemento", "not for this version of Tiresias TTS"),
		("no_es_de_recursos", "not for this version of Tiresias TTS"),
		("otra_direccion", "address of the language package"),
		("revision_mala", "revision of the language package"),
		("tamano_malo", "size of the language package"),
		("sha_malo", "SHA-256 of the language package"),
		("manifiesto_de_otro_sitio", "does not come from the expected place"),
		("paquete_cambiado", "does not match the signed one"),
		("paquete_con_codigo", "damaged or has files that are not translations"),
	],
)
def test_recursos_lo_que_no_cuadra_no_se_instala(entorno, clave, caso, texto):
	estado = entorno.estado
	paquete = paquete_de_recursos()
	publicar = {"github": entorno.github, "clave": clave, "paquete": paquete}
	if caso == "otra_clave":
		otra = firmar.generar_clave(2048)
		publicar["clave"] = (int(otra["n"]), int(otra["e"]), int(otra["d"]))
	elif caso == "otra_serie":
		publicar["cambios"] = {"serie": "1.0"}
	elif caso == "otro_complemento":
		publicar["cambios"] = {"addon": "otroComplemento"}
	elif caso == "no_es_de_recursos":
		publicar["cambios"] = {"tipo": "complemento"}
	elif caso == "otra_direccion":
		publicar["cambios"] = {"url": "https://github.com/otra/cosa/releases/download/recursos_1.3/tiresiasTTS_recursos.zip"}
	elif caso == "revision_mala":
		publicar["cambios"] = {"revision": "202612281200"}
	elif caso == "tamano_malo":
		publicar["cambios"] = {"tamano": 17 * 1024 * 1024}
	elif caso == "sha_malo":
		publicar["cambios"] = {"sha256": "xyz"}
	elif caso == "manifiesto_de_otro_sitio":
		publicar["direccion_manifiesto"] = "https://github.com/otra/cosa/releases/download/recursos_1.3/tiresiasTTS-recursos.json"
	elif caso == "paquete_con_codigo":
		publicar["paquete"] = paquete_de_recursos(ficheros={**recursos_de_prueba(), "globalPlugins/tiresias/__init__.py": b"import os"})
	firmado = publicar_recursos(**publicar)
	if caso == "paquete_cambiado":
		entorno.github.contenidos[firmado["url"]] = paquete_de_recursos(ficheros={**recursos_de_prueba(), "doc/fr/readme.html": b"<h1>otro</h1>"})
	antes = _arbol(entorno.carpeta)
	_busqueda_manual(entorno.recursos.obtener())
	assert len(estado.mensajes) == 1 and texto in estado.mensajes[0][0], estado.mensajes
	assert _arbol(entorno.carpeta) == antes, "no se ha escrito nada en el complemento"
	assert "ultimaComprobacionRecursos" not in entorno.opciones.estado()


# ── Las herramientas del autor y el complemento, de punta a punta ───────────

def _fichero_de_clave(tmp_path, clave):
	ruta = tmp_path / "clave_de_pruebas.json"
	ruta.write_text(json.dumps({"n": str(clave[0]), "e": str(clave[1]), "d": str(clave[2])}), encoding="utf-8")
	return ruta


def test_de_construir_y_firmar_a_instalar_una_version(entorno, clave, tmp_path, capsys):
	"""El paquete que hace construir.py, firmado con firmar.py, es el que el complemento encuentra, comprueba e instala."""
	estado, act = entorno.estado, entorno.actualizador
	salida = tmp_path / "dist"
	paquete = construir.construir(destino=salida).ruta
	assert paquete.name == f"{NOMBRE}-1.3.9.nvda-addon"
	ruta_clave = _fichero_de_clave(tmp_path, clave)
	assert firmar.main(["manifiesto", str(paquete), "--novedades-es", "Pestañas y actualizador.", "--novedades-en", "Tabs and updater.", "--clave", str(ruta_clave)]) == 0
	manifiesto = salida / f"{NOMBRE}-actualizacion.json"
	info = json.loads(manifiesto.read_text(encoding="utf-8"))
	assert sorted(info) == ["addon", "firma", "novedades", "nvdaMinimo", "sha256", "tamano", "url", "version"]
	assert info["url"] == f"{WEB}/releases/download/v1.3.9/{NOMBRE}-1.3.9.nvda-addon" and info["nvdaMinimo"] == "2026.1"
	assert "AVISO" in capsys.readouterr().out, "avisa de que esa clave no es la que lleva el complemento"
	assert firmar.main(["verificar", str(manifiesto)]) == 1, "con la clave de pruebas, el complemento de verdad no lo aceptaría"
	assert firmar.main(["manifiesto", str(paquete), "--clave", str(tmp_path / "no_hay_clave.json")]) == 1
	otro_nombre = salida / "otro-nombre.nvda-addon"
	otro_nombre.write_bytes(paquete.read_bytes())
	assert firmar.main(["manifiesto", str(otro_nombre), "--clave", str(ruta_clave)]) == 1, "el nombre del fichero es el de la descarga"
	capsys.readouterr()
	# Publicado tal cual en GitHub, una instalación con la versión anterior lo encuentra.
	entorno.github.contenidos.update({
		ULTIMA: json.dumps({
			"tag_name": "v1.3.9",
			"assets": [{"name": manifiesto.name, "browser_download_url": f"{WEB}/releases/download/v1.3.9/{manifiesto.name}"}],
		}).encode("utf-8"),
		f"{WEB}/releases/download/v1.3.9/{manifiesto.name}": manifiesto.read_bytes(),
		info["url"]: paquete.read_bytes(),
	})
	estado.version_complemento = "1.0.0"
	_busqueda_manual(act.obtener())
	assert entorno.mostrados == [(info, "1.0.0")]
	assert act.novedades_en_idioma(info) == "Pestañas y actualizador."
	dialogo = _dialogo(entorno, info)
	dialogo._alInstalar(None)
	assert esperar(lambda: estado.reinicios_pedidos == 1, 30)
	assert [(i.name, i.manifest["version"]) for i in estado.instalaciones] == [(NOMBRE, "1.3.9")]
	assert estado.registro.de_nivel("error") == []


def test_de_construir_y_firmar_a_instalar_traducciones_nuevas(entorno, clave, tmp_path, capsys):
	"""El ZIP de construir.py --recursos, firmado con firmar.py, llega a la carpeta del complemento."""
	estado, rec = entorno.estado, entorno.recursos
	salida = tmp_path / "dist"
	with pytest.raises(construir.ErrorComplemento):
		construir.construir_recursos(1, destino=salida)
	assert construir.main(["--recursos", str(REVISION), "--destino", str(salida)]) == 0
	paquete = salida / f"{NOMBRE}_recursos.zip"
	with zipfile.ZipFile(paquete) as comprimido:
		nombres = sorted(comprimido.namelist())
		assert json.loads(comprimido.read("recursos_info.json")) == {"revision": REVISION}
	assert nombres == [
		"doc/en/readme.html", "doc/es/readme.html",
		"locale/es/LC_MESSAGES/nvda.mo", "locale/es/manifest.ini", "recursos_info.json",
	], "solo traducciones y manuales: ni código ni el motor"
	assert all(rec.idioma_de(nombre) is not None for nombre in nombres if nombre != "recursos_info.json")
	ruta_clave = _fichero_de_clave(tmp_path, clave)
	assert firmar.main(["recursos", str(paquete), "--version", "1.3.9", "--clave", str(ruta_clave)]) == 0
	manifiesto = salida / f"{NOMBRE}-recursos.json"
	info = json.loads(manifiesto.read_text(encoding="utf-8"))
	assert sorted(info) == ["addon", "firma", "revision", "serie", "sha256", "tamano", "tipo", "url"]
	assert (info["serie"], info["revision"], info["url"]) == ("1.3", REVISION, rec.direccion_del_paquete("1.3.9"))
	capsys.readouterr()
	entorno.github.contenidos.update({
		f"{API}/releases/tags/recursos_1.3": json.dumps({
			"assets": [{"name": manifiesto.name, "browser_download_url": f"{WEB}/releases/download/recursos_1.3/{manifiesto.name}"}],
		}).encode("utf-8"),
		f"{WEB}/releases/download/recursos_1.3/{manifiesto.name}": manifiesto.read_bytes(),
		info["url"]: paquete.read_bytes(),
	})
	_busqueda_manual(rec.obtener())
	assert "have been updated" in estado.mensajes[0][0]
	instalado = _arbol(entorno.carpeta)
	assert sorted(instalado) == nombres and rec.revision_instalada() == REVISION
	catalogo = construir.leer_po(nvda_falso.CARPETA_COMPLEMENTO / "locale" / "es" / "LC_MESSAGES" / "nvda.po")
	assert instalado["locale/es/LC_MESSAGES/nvda.mo"] == construir.compilar_mo(catalogo)
	assert "<h1" in instalado["doc/es/readme.html"].decode("utf-8")
	assert estado.registro.de_nivel("error") == []


def test_firmar_generar_no_pisa_una_clave_que_ya_existe(tmp_path, capsys):
	ruta = tmp_path / "nueva" / "clave.json"
	assert firmar.main(["generar", "--clave", str(ruta), "--bits", "2048"]) == 0
	salida = capsys.readouterr().out
	clave = firmar.leer_clave(ruta)
	assert clave[0].bit_length() == 2048 and firmar.clave_publica_en_base64(clave[0]) in salida
	contenido = ruta.read_bytes()
	assert firmar.main(["generar", "--clave", str(ruta), "--bits", "2048"]) == 1 and ruta.read_bytes() == contenido
	assert firmar.main(["generar", "--clave", str(tmp_path / "corta.json"), "--bits", "1024"]) == 1
	assert not (tmp_path / "corta.json").exists()
	capsys.readouterr()


# ── Borrado completo al desinstalar (installTasks.py) ───────────────────────

NVDA_INI = """schemaVersion = 22
[general]
	language = es
[speech]
	synth = tiresias
	autoLanguageSwitching = True
	[[tiresias]]
		voice = tiresias
		rate = 50
		pauseMode = 0
	[[espeak]]
		voice = es
		rate = 30
[braille]
	display = noBraille
"""
PERFIL_INI = """[speech]
	[[tiresias]]
		rate = 80
	[[oneCore]]
		rate = 40
[documentFormatting]
	reportPage = False
"""
OTRO_PERFIL_INI = "[speech]\r\n\tsynth = espeak\r\n\t[[espeak]]\r\n\t\trate = 60\r\n"
GESTOS_INI = """[globalCommands.GlobalCommands]
	review_currentLine = kb:nvda+f12
[globalPlugins.tiresias.GlobalPlugin]
	abrirAjustes = kb:nvda+alt+t
[globalPlugins.otro.GlobalPlugin]
	algo = kb:nvda+alt+o
"""


def _cargar_tareas():
	"""Carga installTasks.py suelto, como hace NVDA: no forma parte de ningún paquete."""
	especificacion = importlib.util.spec_from_file_location("installTasks_de_tiresias", nvda_falso.CARPETA_COMPLEMENTO / "installTasks.py")
	modulo = importlib.util.module_from_spec(especificacion)
	especificacion.loader.exec_module(modulo)
	return modulo


def _configuracion_con_rastros(config, borrar) -> None:
	"""Una carpeta de configuración de NVDA con todo lo que Tiresias deja, y cosas de otros que no son suyas."""
	ficheros = {
		"nvda.ini": NVDA_INI,
		"profiles/trabajo.ini": PERFIL_INI,
		"profiles/otro.ini": OTRO_PERFIL_INI,
		"gestures.ini": GESTOS_INI,
		"speechDicts/default.dic": "nvda\tene uve de a\t0\t0\n",
		"speechDicts/tiresias-Tiresias.dic": "a\tb\t0\t0\n",
		"speechDicts/espeak-es.dic": "c\td\t0\t0\n",
		"speechDicts/voiceDicts.v1/tiresias/tiresias-Tiresias.dic": "a\tb\t0\t0\n",
		"speechDicts/voiceDicts.v1/espeak/espeak-es.dic": "c\td\t0\t0\n",
		"tiresias/diccionario.txt": "nvda=ene uve de a\n",
		"tiresias/perfiles.json": "{}",
		"tiresias/actualizacion.json": "{}",
		"addons/tiresiasTTS.json": "{}",
		"addons/otroComplemento.json": "{}",
	}
	if borrar is not None:
		ficheros["tiresias/opciones.json"] = json.dumps({"borrarAlDesinstalar": borrar, "buscarActualizaciones": True})
	for nombre, texto in ficheros.items():
		ruta = config / nombre
		ruta.parent.mkdir(parents=True, exist_ok=True)
		ruta.write_bytes(texto.encode("utf-8"))


def test_desinstalar_con_la_casilla_marcada_borra_todo_rastro_y_nada_mas(entorno):
	config = entorno.config
	_configuracion_con_rastros(config, True)
	(config / "tiresias" / "perfiles.json").chmod(0o444)  # un fichero de solo lectura no lo impide
	antes = _arbol(config)
	tareas = _cargar_tareas()
	tareas.onUninstall()
	despues = _arbol(config)
	assert sorted(set(antes) - set(despues)) == [
		"addons/tiresiasTTS.json",
		"speechDicts/tiresias-Tiresias.dic",
		"speechDicts/voiceDicts.v1/tiresias/tiresias-Tiresias.dic",
		"tiresias/actualizacion.json", "tiresias/diccionario.txt", "tiresias/opciones.json", "tiresias/perfiles.json",
	]
	assert not (config / "tiresias").exists() and not (config / "speechDicts" / "voiceDicts.v1" / "tiresias").exists()
	assert set(despues) < set(antes), "no se crea ningún fichero"
	assert despues["nvda.ini"].decode("utf-8") == NVDA_INI.replace(
		"\tsynth = tiresias\n", "",
	).replace("\t[[tiresias]]\n\t\tvoice = tiresias\n\t\trate = 50\n\t\tpauseMode = 0\n", ""), "el resto de nvda.ini queda igual"
	assert despues["profiles/trabajo.ini"].decode("utf-8") == PERFIL_INI.replace("\t[[tiresias]]\n\t\trate = 80\n", "")
	assert despues["gestures.ini"].decode("utf-8") == GESTOS_INI.replace("[globalPlugins.tiresias.GlobalPlugin]\n\tabrirAjustes = kb:nvda+alt+t\n", "")
	for intacto in ("profiles/otro.ini", "speechDicts/default.dic", "speechDicts/espeak-es.dic", "speechDicts/voiceDicts.v1/espeak/espeak-es.dic", "addons/otroComplemento.json"):
		assert despues[intacto] == antes[intacto], intacto
	assert entorno.estado.registro.de_nivel("error") == []
	assert any("borrado completo" in linea for linea in entorno.estado.registro.de_nivel("info"))


@pytest.mark.parametrize("caso", ["sin_marcar", "sin_opciones", "opciones_danadas", "valor_que_no_es_si", "actualizacion", "actualizacion_en_disco", "modo_seguro"])
def test_desinstalar_sin_pedirlo_o_al_actualizar_no_borra_nada(entorno, caso):
	config, estado = entorno.config, entorno.estado
	_configuracion_con_rastros(config, {"sin_marcar": False, "sin_opciones": None, "valor_que_no_es_si": "sí"}.get(caso, True))
	if caso == "opciones_danadas":
		(config / "tiresias" / "opciones.json").write_text("{esto no es json", encoding="utf-8")
	elif caso == "actualizacion":
		estado.estado_complementos["pendingInstallsSet"].add(NOMBRE)
	elif caso == "actualizacion_en_disco":
		(config / "addons" / f"{NOMBRE}.pendingInstall").mkdir()
	antes = _arbol(config)
	tareas = _cargar_tareas()
	if caso == "modo_seguro":
		sys.modules["globalVars"].appArgs.secure = True
	tareas.onUninstall()
	assert _arbol(config) == antes
	assert estado.registro.de_nivel("error") == []


def test_desinstalar_tambien_limpia_la_configuracion_que_nvda_tiene_en_memoria(entorno, monkeypatch):
	"""NVDA ya ha leído nvda.ini cuando ejecuta la tarea: si no se limpia lo que tiene en memoria, lo volvería a escribir al salir."""
	tareas = _cargar_tareas()
	normal = {"speech": {"synth": "tiresias", "tiresias": {"rate": 50}, "espeak": {"rate": 30}}, "braille": {"display": "noBraille"}}
	trabajo = {"speech": {"tiresias": {"rate": 80}, "oneCore": {"rate": 40}}}
	otro = {"speech": {"synth": "espeak"}, "general": {"language": "es"}}
	sin_habla = {"general": {"language": "es"}}
	vista = types.SimpleNamespace(_cache={"tiresias": object(), "synth": "tiresias", "autoLanguageSwitching": True})
	conf = types.SimpleNamespace(
		_profileCache={None: normal, "trabajo": trabajo, "otro": otro, "vacio": sin_habla},
		profiles=[normal],
		rootSection=types.SimpleNamespace(_cache={"speech": vista}),
	)
	monkeypatch.setattr(sys.modules["config"], "conf", conf)
	assert tareas.limpiar_configuracion_en_memoria() == 2
	assert normal == {"speech": {"espeak": {"rate": 30}}, "braille": {"display": "noBraille"}}
	assert trabajo == {"speech": {"oneCore": {"rate": 40}}}
	assert otro == {"speech": {"synth": "espeak"}, "general": {"language": "es"}} and sin_habla == {"general": {"language": "es"}}
	assert vista._cache == {"autoLanguageSwitching": True}, "NVDA vuelve a mirar el sintetizador en vez de recordar «tiresias»"
	assert tareas.limpiar_configuracion_en_memoria() == 0
	monkeypatch.setattr(sys.modules["config"], "conf", None)
	assert tareas.limpiar_configuracion_en_memoria() == 0


def test_quitar_de_ini_solo_toca_lo_suyo(nvda):
	tareas = _cargar_tareas()
	# Finales de línea de Windows, comillas, comentarios y una sección homónima en otro sitio.
	texto = (
		"# comentario inicial\r\n[speech]\r\n\tsynth = \"tiresias\"  # elegido\r\n\t[[tiresias]]\r\n\t\trate = 50\r\n\t\t[[[sub]]]\r\n\t\t\tx = 1\r\n"
		"\t[[tiresiasPlus]]\r\n\t\trate = 1\r\n[otra]\r\n\tsynth = tiresias\r\n\t[[tiresias]]\r\n\t\tse = queda\r\n"
	)
	esperado = (
		"# comentario inicial\r\n[speech]\r\n\t[[tiresiasPlus]]\r\n\t\trate = 1\r\n[otra]\r\n\tsynth = tiresias\r\n\t[[tiresias]]\r\n\t\tse = queda\r\n"
	)
	assert tareas._quitar_ajustes_del_sintetizador(texto) == esperado
	assert tareas._quitar_ajustes_del_sintetizador(esperado) == esperado, "aplicarlo dos veces no cambia nada más"
	otro_sintetizador = "[speech]\n\tsynth = espeak\n\t[[espeak]]\n\t\trate = 3\n"
	assert tareas._quitar_ajustes_del_sintetizador(otro_sintetizador) == otro_sintetizador
	assert tareas.quitar_de_ini("[a]\n[b]\nx = 1\n[c]\ny = 2\n", ["b"]) == "[a]\n[c]\ny = 2\n"
	assert tareas.quitar_de_ini("", ["b"]) == ""


def test_la_tarea_de_desinstalar_y_el_complemento_hablan_de_lo_mismo(entorno):
	tareas = _cargar_tareas()
	controlador = importlib.import_module("synthDrivers.tiresias")
	assert tareas.NOMBRE_COMPLEMENTO == entorno.comun.NOMBRE_COMPLEMENTO == NOMBRE
	assert tareas.NOMBRE_CONTROLADOR == entorno.comun.NOMBRE_CONTROLADOR == controlador.SynthDriver.name == "tiresias"
	assert tareas.FICHERO_OPCIONES == entorno.opciones.FICHERO_OPCIONES and tareas.CLAVE_BORRAR in entorno.opciones.POR_DEFECTO
	assert os.path.join(str(entorno.config), tareas.CARPETA_DATOS) == entorno.opciones.carpeta()
	plugin = entorno.complemento.GlobalPlugin
	assert tareas.SECCION_GESTOS == f"{plugin.__module__}.{plugin.__name__}"
	assert entorno.opciones.POR_DEFECTO == {"buscarActualizaciones": True, "actualizarRecursos": True, "borrarAlDesinstalar": False}


# ── La pestaña «Actualizaciones» del panel ──────────────────────────────────

def test_la_pestana_actualizaciones_guarda_y_actua_al_momento(entorno):
	estado, config = entorno.estado, entorno.config
	fichero = config / "tiresias" / "opciones.json"
	extension = entorno.complemento.GlobalPlugin()
	panel = entorno.complemento.PanelTiresias(entorno.marco)
	try:
		assert (panel.casillaActualizaciones.GetValue(), panel.casillaRecursos.GetValue(), panel.casillaBorrar.GetValue()) == (True, True, False)
		panel.onSave()
		assert not fichero.exists(), "sin cambios no se escribe nada"
		versiones, idiomas = estado.temporizadores
		panel.casillaActualizaciones.SetValue(False)
		panel.casillaBorrar.SetValue(True)
		panel.onSave()
		assert json.loads(fichero.read_text(encoding="utf-8")) == {"actualizarRecursos": True, "borrarAlDesinstalar": True, "buscarActualizaciones": False}
		assert versiones.parado and not idiomas.parado, "la búsqueda de versiones se para sin reiniciar NVDA"
		# La tarea de desinstalación lee esa misma casilla.
		tareas = _cargar_tareas()
		assert tareas.borrado_pedido(str(config))
		# Un panel abierto después muestra lo guardado.
		otro = entorno.complemento.PanelTiresias(entorno.marco)
		assert (otro.casillaActualizaciones.GetValue(), otro.casillaRecursos.GetValue(), otro.casillaBorrar.GetValue()) == (False, True, True)
		otro.casillaActualizaciones.SetValue(True)
		otro.casillaBorrar.SetValue(False)
		otro.onSave()
		assert not tareas.borrado_pedido(str(config)) and not estado.temporizadores[-1].parado and len(estado.temporizadores) == 3
		otro.Destroy()
		# Los dos botones buscan en el momento y dicen el resultado, aunque la búsqueda automática esté desactivada.
		panel._alBuscarVersion(None)
		assert estado.dichos == ["Checking for updates..."]
		assert esperar(lambda: estado.mensajes)
		assert estado.mensajes[0][0] == "You have the latest version of Tiresias TTS (1.3.9)."
		panel._alBuscarRecursos(None)
		assert estado.dichos[-1] == "Checking for new languages and documentation..."
		assert esperar(lambda: len(estado.mensajes) == 2)
		assert estado.mensajes[1][0] == "There are no new translations or documentation for this version of Tiresias TTS."
		assert entorno.github.hilos == {"tiresias.actualizador", "tiresias.recursos"}
		# Si no se puede escribir, se avisa y la casilla no se da por guardada.
		estado.mensajes.clear()
		estado.puede_escribir = False
		panel.casillaRecursos.SetValue(False)
		panel.onSave()
		nvda_falso.procesar_eventos()
		assert estado.mensajes[0][0] == "The update options could not be saved. See the NVDA log for details."
		assert json.loads(fichero.read_text(encoding="utf-8"))["actualizarRecursos"] is True
	finally:
		estado.puede_escribir = True
		panel.Destroy()
		extension.terminate()
