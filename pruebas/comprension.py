"""Mide cuánto le cuesta a un reconocedor de voz entender a Tiresias.

`inteligibilidad.py` cuenta palabras mal reconocidas: con pocas frases, la
cifra baila varios puntos. Esta herramienta mide algo más fino: con qué
seguridad reconoce el programa el texto que de verdad se ha dicho. A cada
palabra le corresponde la probabilidad que le da el reconocedor (Whisper) al
oír el sonido; la nota de una voz es la media de los logaritmos, en
«centésimas perdidas por palabra»: 0 es perfecto, y cuanto más alta, peor se
entiende.

Las frases son gramaticales pero sin sentido («El humo verde abre la mesa
corta»), como en los estudios de inteligibilidad de voz sintética: así el
reconocedor no puede adivinar una palabra por las que la rodean.

Uso, desde la raíz del proyecto:

    python pruebas/comprension.py es-ES referencia "" "claridad=80"
    python pruebas/comprension.py es-ES -s 50,95,110 -n 60 referencia ""
    python pruebas/comprension.py en-US --palabras referencia ""

Cada configuración es «referencia» (la voz de referencia, si está) o los
parámetros de Tiresias separados por comas (vacío = valores iniciales). Con
`--palabras` escribe además las palabras en que Tiresias pierde más que la
primera configuración, y con `--cli ruta` usa otro ejecutable (puede ponerse
delante de los parámetros de una configuración: «cli:ruta;claridad=80»).

Un reconocedor no es una persona ciega entrenada: la cifra sirve para
comparar dos versiones de la voz, no para decidir cuál gusta más.
"""

from __future__ import annotations

import argparse
import math
import os
import random
import subprocess
import sys
import tempfile
import warnings
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import inteligibilidad as I  # noqa: E402

warnings.filterwarnings("ignore")
RAIZ = I.RAIZ
# Palabras corrientes con las que se arman las frases. Las listas procuran
# que cada consonante salga al principio, en medio y en grupo.
LEXICO = {
	"es": {
		"plantillas": [
			"El {sm} {am} {v} la {sf} {af}.",
			"La {sf} {af} {v} el {sm} {am}.",
			"Un {sm} {v} una {sf} {af} con el {sm2}.",
			"Una {sf} {v} el {sm} {am} sin la {sf2}.",
		],
		"sm": "perro gato libro coche árbol jardín zapato queso chico humo barco dedo fuego globo hombro jefe lápiz martillo niño ojo pan ratón sombrero teatro vaso yeso ajo búho codo diente espejo frasco guante hielo techo trigo pueblo clavo plato brazo tren fresno grillo cristal dragón cacho jabón lazo caballo cerdo rey buey".split(),
		"sf": "mesa casa silla puerta calle luna playa ciudad zanja hoja cuchara lluvia noche bruja cabra dama flor gallina hija jaula leche manzana nube oveja piedra radio sopa taza uva ventana yegua zorra abeja boca cruz deuda escuela fresa guerra iglesia llave madre niebla olla pluma rueda sangre tierra voz cebra trucha".split(),
		"am": "rojo verde corto largo viejo joven dulce frío grande pequeño ciego fuerte gris hondo limpio negro oscuro pobre rico seco tibio útil vacío blanco azul claro duro fino gordo ancho amargo breve cruel digno feliz triste".split(),
		"af": "roja verde corta larga vieja joven dulce fría grande pequeña ciega fuerte gris honda limpia negra oscura pobre rica seca tibia útil vacía blanca azul clara dura fina gorda ancha amarga breve cruel digna feliz triste".split(),
		"v": "abre busca come deja empuja gana hace guarda lleva mira nombra pide quiere rompe sigue toca vende besa cierra dobla escribe forma golpea junta limpia mueve odia pinta recoge salva teje une vigila cruza choca grita".split(),
	},
	"en": {
		"plantillas": [
			"The {a} {n} {v} the {a2} {n2}.",
			"A {n} {v} the {n2} with a {a} {n3}.",
			"The {n} {v} a {a} {n2} near the {n3}.",
		],
		"n": "dog cat book car tree garden shoe cheese child smoke boat finger fire globe judge pencil hammer eye bread mouse hat theatre glass yard thumb owl elbow tooth mirror flask glove ice roof wheat village nail plate arm train cricket crystal dragon soap ribbon horse pig king queen house chair street moon beach city leaf spoon rain night witch goat flower hen daughter cage milk apple cloud sheep stone soup cup grape window bee mouth cross school war church key".split(),
		"a": "red green short long old young sweet cold large small blind strong grey deep clean black dark poor rich dry warm useful empty white blue clear hard thin thick wide bitter brief cruel happy sad quiet".split(),
		"v": "opens seeks eats leaves pushes wins makes keeps takes watches names asks wants breaks follows touches sells kisses closes folds writes shapes hits joins cleans moves hates paints gathers saves weaves guards crosses throws shouts chews".split(),
	},
	"de": {
		"plantillas": [
			"Der {am} {sm} {v} die {af} {sf}.",
			"Die {sf} {v} den {sm} ohne die {sf2}.",
			"Die {af} {sf} {v} das {sn}.",
		],
		"sm": "Hund Baum Garten Schuh Käse Rauch Finger Ofen Richter Hammer Zahn Spiegel Handschuh Weizen Nagel Teller Arm Zug Drache König Mond Strand Löffel Regen Stein Fluss Berg Vogel Fisch Apfel Schlüssel Korb Tisch Stuhl Wald Kopf Pfeffer Zucker Schrank Brief".split(),
		"sf": "Katze Straße Stadt Nacht Hexe Ziege Blume Henne Tochter Milch Wolke Suppe Tasse Traube Biene Schule Kirche Brücke Küche Glocke Tür Wand Hand Feder Jacke Pflanze Schlange Zeitung Quelle Lampe Farbe Reise Wiese Mütze Schwester Zunge Kiste Frage Sprache Uhr".split(),
		"sn": "Buch Auto Glas Dorf Haus Kind Feuer Boot Brot Auge Ohr Pferd Schwein Blatt Fenster Schaf Herz Schloss Hemd Tuch Rad Messer Bild Tier Wasser Licht Zimmer Dach Spiel Jahr".split(),
		"am": "rote grüne kurze lange alte junge süße kalte große kleine blinde starke graue tiefe schwarze arme reiche warme leere weiße blaue klare harte dünne breite bittere stille schöne".split(),
		"af": "rote grüne kurze lange alte junge süße kalte große kleine blinde starke graue tiefe schwarze arme reiche warme leere weiße blaue klare harte dünne breite bittere stille schöne".split(),
		"v": "öffnet sucht frisst verlässt schiebt gewinnt macht hält nimmt sieht nennt fragt will bricht berührt verkauft küsst schließt faltet schreibt formt schlägt putzt bewegt hasst malt sammelt rettet webt bewacht wirft kaut".split(),
	},
	"fr": {
		"plantillas": [
			"Le {sm} {am} {v} la {sf} {af}.",
			"La {sf} {af} {v} le {sm} {am}.",
			"Un {sm} {v} une {sf} {af} avec le {sm2}.",
		],
		"sm": "chien chat livre jardin fromage bateau doigt feu juge crayon marteau pain chapeau verre pouce coude miroir gant toit village clou plat bras train cristal dragon savon ruban cheval cochon roi feu lapin soleil fleuve pont jouet couteau panier mur champ vent bois sac gâteau nuage poisson oiseau".split(),
		"sf": "table maison chaise porte rue lune plage ville feuille cuillère pluie nuit chèvre fleur poule fille cage pomme pierre soupe tasse fenêtre bouche croix guerre clé reine tour montagne rivière lampe voiture gorge jambe main robe bague poche neige forêt vache brosse plume chambre cloche".split(),
		"am": "rouge vert court long jeune doux froid grand petit aveugle fort gris propre noir pauvre riche sec utile vide blanc bleu clair dur fin large triste calme sombre rapide jaune".split(),
		"af": "rouge verte courte longue jeune douce froide grande petite aveugle forte grise propre noire pauvre riche sèche utile vide blanche bleue claire dure fine large triste calme sombre rapide jaune".split(),
		"v": "ouvre cherche mange laisse pousse gagne garde porte regarde nomme demande casse suit touche vend embrasse ferme plie forme frappe joint lave bouge déteste peint sauve croise lance crie mâche brise tourne".split(),
	},
	"it": {
		"plantillas": [
			"Il {sm} {am} {v} la {sf} {af}.",
			"La {sf} {af} {v} il {sm} {am}.",
			"Un {sm} {v} una {sf} {af} con il {sm2}.",
		],
		"sm": "cane gatto libro giardino formaggio fumo dito fuoco giudice martello pane topo cappello teatro bicchiere gufo gomito dente guanto ghiaccio tetto grano chiodo piatto braccio treno grillo cristallo drago sapone nastro cavallo maiale re ponte vento bosco sacco coltello cestino muro campo pesce coniglio".split(),
		"sf": "tavola casa sedia porta strada luna spiaggia foglia pioggia notte strega capra gallina figlia gabbia mela nuvola pecora pietra zuppa tazza finestra bocca croce guerra chiesa chiave regina torre montagna lampada macchina gola gamba mano gonna tasca neve foresta mucca piuma campana lingua".split(),
		"am": "rosso verde corto lungo vecchio giovane dolce freddo grande piccolo cieco forte grigio profondo pulito nero scuro povero ricco secco tiepido utile vuoto bianco blu chiaro duro sottile largo amaro breve crudele felice triste".split(),
		"af": "rossa verde corta lunga vecchia giovane dolce fredda grande piccola cieca forte grigia profonda pulita nera scura povera ricca secca tiepida utile vuota bianca blu chiara dura sottile larga amara breve crudele felice triste".split(),
		"v": "apre cerca mangia lascia spinge vince guarda porta chiama chiede vuole rompe segue tocca vende bacia chiude piega scrive forma colpisce unisce pulisce muove odia dipinge raccoglie salva incrocia lancia grida mastica".split(),
	},
	"pt": {
		"plantillas": [
			"O {sm} {am} {v} a {sf} {af}.",
			"A {sf} {af} {v} o {sm} {am}.",
			"Um {sm} {v} uma {sf} {af} com o {sm2}.",
		],
		"sm": "gato livro carro jardim sapato queijo barco dedo fogo juiz lápis martelo olho pão rato chapéu teatro copo cotovelo dente espelho frasco gelo teto trigo povo prego prato braço trem grilo cristal dragão sabão laço cavalo porco rei vento bosque saco muro campo peixe coelho".split(),
		"sf": "mesa casa cadeira porta rua lua praia cidade folha colher chuva noite bruxa cabra flor galinha filha gaiola maçã nuvem ovelha pedra sopa janela abelha boca cruz escola guerra igreja chave rainha torre montanha lâmpada garganta perna mão saia neve floresta vaca pluma língua".split(),
		"am": "vermelho verde curto longo velho jovem doce frio grande pequeno cego forte cinzento fundo limpo preto escuro pobre rico seco morno útil vazio branco azul claro duro fino gordo largo amargo breve cruel feliz triste".split(),
		"af": "vermelha verde curta longa velha jovem doce fria grande pequena cega forte cinzenta funda limpa preta escura pobre rica seca morna útil vazia branca azul clara dura fina gorda larga amarga breve cruel feliz triste".split(),
		"v": "abre busca come deixa empurra ganha guarda leva olha chama pede quer quebra segue toca vende beija fecha dobra escreve forma bate junta limpa move odeia pinta salva tece cruza joga grita".split(),
	},
	"ca": {
		"plantillas": [
			"El {sm} {am} {v} la {sf} {af}.",
			"La {sf} {af} {v} el {sm} {am}.",
			"Un {sm} {v} una {sf} {af} amb el {sm2}.",
		],
		"sm": "gos gat llibre cotxe jardí peix formatge noi fum vaixell dit foc globus jutge llapis martell nen pa ratolí barret teatre got colze mirall gel sostre blat poble clau plat braç tren grill vidre drac sabó cavall porc rei vent bosc sac mur camp conill".split(),
		"sf": "taula casa cadira porta lluna platja ciutat fulla cullera pluja nit bruixa cabra dama flor gallina filla gàbia llet poma ovella pedra sopa tassa finestra guineu abella boca creu escola guerra església reina torre muntanya llengua cama mà neu vaca ploma".split(),
		"am": "vermell verd curt llarg vell jove dolç fred petit cec fort gris fosc net negre pobre ric sec tebi buit blanc blau clar dur prim gros ample amarg breu cruel feliç trist".split(),
		"af": "vermella verda curta llarga vella jove dolça freda petita cega forta grisa fosca neta negra pobra rica seca tèbia buida blanca blava clara dura prima grossa ampla amarga breu cruel feliç trista".split(),
		"v": "obre busca menja deixa empeny guanya guarda porta mira demana vol trenca segueix toca ven besa tanca dobla escriu forma colpeja neteja mou odia pinta recull salva teixeix vigila creua crida".split(),
	},
	"gl": {
		"plantillas": [
			"O {sm} {am} {v} a {sf} {af}.",
			"A {sf} {af} {v} o {sm} {am}.",
			"Un {sm} {v} unha {sf} {af} co {sm2}.",
		],
		"sm": "can gato libro coche xardín zapato queixo rapaz fume barco dedo lume globo ombro xefe lapis martelo neno ollo pan rato sombreiro teatro vaso allo dente espello frasco xeo teito trigo pobo cravo prato brazo tren grilo cristal dragón xabón cabalo porco rei vento bosque saco muro campo peixe coello".split(),
		"sf": "mesa casa cadeira porta rúa lúa praia cidade folla culler chuvia noite bruxa cabra dama flor galiña filla gaiola mazá nube ovella pedra sopa cunca uva xanela egua abella boca cruz escola guerra igrexa chave nai néboa pluma roda terra voz".split(),
		"am": "vermello verde curto longo vello novo doce frío grande pequeno cego forte gris fondo limpo negro escuro pobre rico seco morno útil baleiro branco azul claro duro fino gordo ancho amargo breve cruel feliz triste".split(),
		"af": "vermella verde curta longa vella nova doce fría grande pequena cega forte gris fonda limpa negra escura pobre rica seca morna útil baleira branca azul clara dura fina gorda ancha amarga breve cruel feliz triste".split(),
		"v": "abre busca come deixa empurra gaña garda leva mira chama pide quere rompe segue toca vende bica pecha dobra escribe forma golpea xunta limpa move odia pinta recolle salva tece vixía cruza berra".split(),
	},
	"eu": {
		"plantillas": [
			"{s} {a}ak {s2} {a2}a {v} du.",
			"{s} {a}a {s2} {a2}aren ondoan dago.",
			"{s} {a}ak ez du {s2} {a2}a {v}.",
		],
		"s": "zakur etxe mendi liburu mahai katu ate kale ilargi hiri hosto euri gau sorgin ahuntz lore oilo kaiola esne sagar hodei ardi harri zopa leiho azeri erle aho gurutze eskola gerra eliza giltza erregina dorre zaldi txerri errege haize baso zaku horma zelai arrain untxi itsaso ibai zubi ogi gazta".split(),
		"a": "gorri berde labur luze zahar gazte gozo hotz handi txiki itsu gogor gris sakon garbi beltz ilun pobre aberats lehor epel huts zuri urdin argi mehe lodi zabal mingots triste alai".split(),
		"v": "ireki bilatu jan utzi bultzatu irabazi gorde eraman begiratu deitu eskatu nahi hautsi jarraitu ukitu saldu itxi tolestu idatzi garbitu mugitu gorrotatu margotu jaso salbatu zaindu gurutzatu ikusi hartu ekarri".split(),
	},
	"fi": {
		"plantillas": [
			"{a} {s} {v} {ap} {sp}.",
			"{s} {v} {ap} {sp} ja {sp2}.",
			"{a} {s} on {a2} {s2}.",
		],
		"s": "koira kissa kirja puutarha pöytä talo tuoli ovi katu kuu ranta kaupunki lehti lusikka sade yö noita vuohi kukka kana tytär häkki omena pilvi lammas kivi keitto kuppi ikkuna kettu mehiläinen suu risti koulu sota kirkko avain kuningas torni vuori hevonen sika tuuli metsä säkki seinä pelto kala jänis".split(),
		"a": "punainen vihreä lyhyt pitkä vanha nuori makea kylmä iso pieni sokea vahva harmaa syvä puhdas musta tumma köyhä rikas kuiva lämmin tyhjä valkoinen sininen kirkas kova ohut paksu leveä julma onnellinen surullinen".split(),
		"ap": "punaista vihreää lyhyttä pitkää vanhaa nuorta makeaa kylmää isoa pientä sokeaa vahvaa harmaata syvää puhdasta mustaa tummaa köyhää rikasta kuivaa lämmintä tyhjää valkoista sinistä kirkasta kovaa ohutta paksua leveää julmaa".split(),
		"sp": "koiraa kissaa kirjaa puutarhaa pöytää taloa tuolia ovea katua kuuta rantaa kaupunkia lehteä lusikkaa sadetta yötä noitaa vuohta kukkaa kanaa tytärtä häkkiä omenaa pilveä lammasta kiveä keittoa kuppia ikkunaa kettua mehiläistä suuta ristiä koulua sotaa kirkkoa avainta kuningasta tornia vuorta hevosta sikaa tuulta metsää säkkiä seinää peltoa kalaa jänistä".split(),
		"v": "avaa etsii syö jättää työntää voittaa vartioi kantaa katsoo kutsuu pyytää haluaa rikkoo seuraa koskee myy sulkee taittaa kirjoittaa muodostaa lyö puhdistaa siirtää vihaa maalaa kerää pelastaa kutoo ylittää".split(),
	},
}


def frases_sin_sentido(idioma: str, n: int, semilla: int = 7) -> list[str]:
	"""`n` frases gramaticales sin sentido, siempre las mismas."""
	lex = LEXICO[idioma.split("-")[0]]
	rng = random.Random(semilla)
	mazos: dict[str, list[str]] = {}

	def saca(clase: str) -> str:
		# Baraja sin reposición: todas las palabras salen antes de repetirse.
		if not mazos.get(clase):
			mazos[clase] = lex[clase][:]
			rng.shuffle(mazos[clase])
		return mazos[clase].pop()

	class Hueco(dict):
		def __missing__(self, clave):
			self[clave] = saca(clave.rstrip("0123456789"))
			return self[clave]

	salen = [lex["plantillas"][k % len(lex["plantillas"])].format_map(Hueco()) for k in range(n)]
	return [f[0].upper() + f[1:] for f in salen]


class Puntuador:
	"""Reconocedor que dice con qué probabilidad oye un texto dado."""

	def __init__(self, idioma: str, modelo: str = "small", obreros: int = 10, hilos: int = 2):
		from faster_whisper import WhisperModel
		from faster_whisper.tokenizer import Tokenizer

		if os.name == "nt":
			# Prioridad baja: que el lector de pantalla siga respondiendo.
			import ctypes

			ctypes.windll.kernel32.SetPriorityClass(ctypes.windll.kernel32.GetCurrentProcess(), 0x4000)

		self.m = WhisperModel(modelo, device="cpu", compute_type="int8", local_files_only=True, cpu_threads=hilos, num_workers=obreros)
		self.obreros = obreros
		self.tok = Tokenizer(self.m.hf_tokenizer, self.m.model.is_multilingual, task="transcribe", language=idioma.split("-")[0])

	def palabras(self, ruta: Path, texto: str) -> list[tuple[str, float]]:
		"""Cada palabra del texto con el logaritmo de su probabilidad."""
		audio = I.leer_wav(ruta)
		rasgos = self.m.feature_extractor(audio)
		cuadros = rasgos.shape[-1]
		# Ventana corta (6 s en vez de 30): da la misma nota (correlación 0,99)
		# seis veces más deprisa.
		ventana = next(v for v in (600, 1000, 1500, 3000) if cuadros <= v - 30 or v == 3000)
		import numpy as np

		if cuadros < ventana:
			relleno = np.full((rasgos.shape[0], ventana - cuadros), rasgos.min(), dtype=rasgos.dtype)
			rasgos = np.concatenate([rasgos, relleno], axis=1)
		cod = self.m.encode(rasgos[:, :ventana])
		fichas = self.tok.encode(" " + texto.strip())
		r = self.m.model.align(cod, self.tok.sot_sequence, [fichas], min(cuadros, ventana) // 2, median_filter_width=7)[0]
		probs = list(r.text_token_probs)[: len(fichas)]
		pal, grupos = self.tok.split_to_word_tokens(fichas + [self.tok.eot])
		salida, k = [], 0
		for p, g in zip(pal[:-1], grupos[:-1]):
			ll = sum(math.log(max(x, 1e-6)) for x in probs[k : k + len(g)])
			k += len(g)
			if any(c.isalnum() for c in p):
				salida.append((p.strip(" .,;:!?¿¡"), max(ll, -8.0)))
		return salida


def sintetiza(config: str, idioma: str, velocidad: int, texto: str, wav: str, cli: str) -> None:
	if config == "referencia":
		orden = I.orden_referencia(idioma, texto, wav, velocidad, "-R", "2")
	else:
		if config.startswith("cli:"):
			cli, _, config = config[4:].partition(";")
		orden = [cli, "-i", idioma, "-p", f"velocidad={velocidad}", "-o", wav]
		for p in filter(None, config.split(",")):
			orden += ["-p", p]
		orden.append(texto)
	subprocess.run(orden, capture_output=True, check=True)


def nota(pals: list[tuple[str, float]]) -> float:
	"""Centésimas perdidas por palabra: 0 = reconocida con toda seguridad."""
	return -100.0 * sum(x for _, x in pals) / max(1, len(pals))


def principal() -> int:
	p = argparse.ArgumentParser(description="Mide cuánto le cuesta a un reconocedor entender la voz")
	p.add_argument("idioma")
	p.add_argument("configs", nargs="*", default=[""])
	p.add_argument("-s", "--velocidades", default="50")
	p.add_argument("-n", "--numero", type=int, default=150, help="frases sin sentido")
	p.add_argument("--semilla", type=int, default=7, help="cambia las frases inventadas")
	p.add_argument("--frases", help="fichero de frases en lugar de las inventadas")
	p.add_argument("--palabras", action="store_true", help="detalla las palabras en que se pierde más que la primera configuración")
	p.add_argument("--cli", default=os.environ.get("TIRESIAS_CLI", str(I.CLI)))
	p.add_argument("--modelo", default="small")
	a = p.parse_args()
	if a.frases:
		frases = [l.strip() for l in open(a.frases, encoding="utf-8") if l.strip() and not l.startswith("#") and "|" not in l][: a.numero]
	else:
		frases = frases_sin_sentido(a.idioma, a.numero, a.semilla)
	juez = Puntuador(a.idioma, a.modelo)
	with tempfile.TemporaryDirectory() as w, ThreadPoolExecutor(juez.obreros) as ex:
		for v in [int(x) for x in a.velocidades.split(",")]:
			primera = None
			for k, c in enumerate(a.configs):

				def hacer(n: int):
					wav = os.path.join(w, f"{v}_{k}_{n}.wav")
					sintetiza(c, a.idioma, v, frases[n], wav, a.cli)
					return juez.palabras(Path(wav), frases[n])

				res = list(ex.map(hacer, range(len(frases))))
				notas = [nota(r) for r in res]
				media = sum(notas) / len(notas)
				extra = ""
				if primera is None:
					primera = (res, notas)
				else:
					dif = [x - y for x, y in zip(notas, primera[1])]
					m = sum(dif) / len(dif)
					s = (sum((x - m) ** 2 for x in dif) / max(1, len(dif) - 1)) ** 0.5 / len(dif) ** 0.5
					extra = f"  diferencia con la primera {m:+6.1f} ± {s:.1f}"
				print(f"{a.idioma} velocidad {v:3d}  {c or 'inicial':34s} nota {media:6.1f}{extra}", flush=True)
				if a.palabras and k:
					peor = []
					for f, r, r0 in zip(frases, res, primera[0]):
						peor += [(y[1] - x[1], x[0], x[1], y[1], f) for x, y in zip(r, r0)]
					peor.sort(reverse=True)
					for d, pal, x, y, f in peor[:40]:
						if d > 0.5:
							print(f"    {pal:14s} {x:6.2f} frente a {y:6.2f}   {f}")
	return 0


if __name__ == "__main__":
	sys.exit(principal())
