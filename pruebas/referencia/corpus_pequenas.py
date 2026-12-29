"""Escribe frases cortas hechas sobre todo de palabras pequeñas: «how are you?», «c'est ça», «das ist es».

Uso: python corpus_pequenas.py en|fr|de salida.txt

Son de las más corrientes y la fuerza de sus palabras cambia con muy poco («who
is it?» y «who is it.» no se acentúan igual), pero en los textos apenas salen.
Sirven para `entrenar_fuerza.py`: se leen con `comparar_frases.py --guardar` y se
añaden a las demás. Las de `../frases/cortas_*.txt` se dejan fuera, para comprobar.
"""
import itertools, os, random, re, sys

# Cada molde es una lista de huecos; «|» separa lo que cabe en cada uno y «_» es nada.
MOLDES = {
 "en": """
this|that|it|he|she|there|here;is|was|isn't|wasn't;_|not;it|that|him|her|me|mine|yours|one|so|all|true|right|good|here|there|now|over|on|off|up|done|for you|for me|to him
these|those|they|we|you|there;are|were|aren't;_|not;them|these|those|mine|yours|all|here|there|good|right|on|off|ours|with us|for me
i;am|was|will|can|do|did|have|had|would|could|should|must|may|might;_|not
he|she|it|that|this;is|was|will|can|does|did|has|had|would|could|should|must|may|might;_|not
you|we|they;are|were|will|can|do|did|have|had|would|could|should|must|may|might;_|not
who|what|where|when|how|why|which;is|was;it|that|this|he|she|there|here|the time|my name|your name|her|him|one|next|new|wrong|on
who|what|where|when|how|why;are|were;you|they|we|these|those|the others|you all
who|what|where|when|how|why;do|did|can|will|would|should|could;i|you|we|they|he|she|it;_|do|go|know|say|see|want|do it|do that|get it|get there|need
what|which;one|time|day|page|file|is|was;is|was|_;it|this|that|he|she|_
is|was|isn't|wasn't;this|that|it|he|she|there;it|him|her|me|one|mine|yours|here|there|on|off|so|all|good|ok|right|true|you|for me|for us|in
are|were|aren't;you|they|we|these|those;here|there|in|on|sure|ok|all right|mine|yours|with me|with us|the one|ready|done
do|did|don't|didn't|can|can't|will|won't|would|could|should;i|you|we|they|he|she|it;do|go|know|see|have|want|like|need|hear;it|that|this|me|him|them|one|_|now|to|more
do|did|can|will|has|does|is|was|have|had|are|were;i|you|we|they|he|she|it|this|that;_
_|don't|please|just|now;do|get|see|try|use|take|give|tell|ask|call|let|keep|leave|show|help|find|open|close|read|send|save;it|that|this|me|him|her|them|us|one|these;_|now|here|there|up|in|on|off|out|back|again|to me|for me|go
this|that|the|my|your|his|her|our|their|any|some|no|each|every|another|which|a;one|time|way|day|page|line|file|name|thing;_|here|is|now|only|too
not|so|too|as|very|just|all|only|even|still|then;now|here|there|yet|me|you|him|this|that|one|long|much|far|good|right|done|on|again|many
at|on|in|by|for|from|to|with|of|over|under|up|down|out|off|after|before|about|without;it|that|this|me|him|them|us|you|one|now|here|there|all|last|first|time|home|once more|half past
yes|no|well|ok|so|and|but|or;it|he|she|this|that|i|you|we|they;is|was|did|will|can|do|are|were|does|has;_|not
me|you|him|us|them|this|that|it;too|again|now|first|only|neither|all|or not|and me|or you
all|some|any|none|one|each|both|most|many|few;of;it|them|us|you|this|that|these|those
""",
 "fr": """
c'est|ce n'est pas|c'était|ce sera|est-ce que c'est|ce n'est plus;moi|toi|lui|elle|nous|vous|ça|ici|là|tout|bien|bon|fait|fini|vrai|faux|ouvert|pour moi|pour toi|à moi|à toi|à lui|quoi|qui|où|quand|encore ça|très bien|trop tard|le mien
je|tu|il|elle|on;suis|es|est;_|pas|plus|bien|encore|déjà|toujours;là|ici|prêt|seul|sûr|chez moi|avec toi|en retard|en bas
je|tu|il|elle|on|nous|vous|ils;ne le|le|la|les|en|y;sais|sait|savons|vois|voit|veux|veut|fais|fait|prends|ai|a|avons|ont;_|pas|plus|bien|déjà|encore|aussi
je|tu|il|elle|on|nous|vous|ils;ne;sais|sait|savez|vois|voit|veux|veut|peux|peut|fais|fait|viens|vient|vais|va|dis|dit|dois|doit;pas|plus|rien|jamais|pas encore|pas bien|pas tout|que ça|pas trop
qui|quoi|où|quand|comment|pourquoi|combien;est-ce|c'est|ça|_|d'autre|encore|donc|pas|faire|lui|elle|moi|tout ça
qui|où|quand|comment|que|combien;est|es|va|vas|vient|viens|fait|fais|sait|veut|veux|dit|dis;-tu|-il|-elle|-on|-ce|-t-il
où|comment|quand|qui|que;sommes|êtes|allez|sont|vont|faites|voulez|viennent;-nous|-vous|-ils|-elles
tu|vous|il|elle|on|ils|nous;es|êtes|est|sont|sommes|as|avez|a|ont|avons|vas|va|viens|vient|sais|sait|vois|veux|peux|dois;_|là|ici|bien|tout|ça|où|pas|quoi|encore|déjà|quand|avec moi|avec nous
fais|dis|donne|prends|montre|laisse|mets|lis|garde|passe|rends|ouvre|ferme|regarde|écoute|attends|envoie|demande;-le|-la|-les|-moi|-lui|-nous|ça|tout|-moi ça;_|bien|encore|ici|là|vite|maintenant|pas|donc|aussi
ne;fais|dis|bouge|touche|lis|pars|viens|va|crie;pas|plus|rien|jamais;_|ça|ici|encore|trop|là
pas|plus|très|trop|bien|si|tout|encore|toujours|même|aussi|jamais|déjà|presque;bien|mal|ici|là|moi|toi|ça|tout|vite|tard|loin|seul|encore|toujours|toi|souvent|assez|vrai|trop|plus|maintenant|un peu|ce soir|mieux|bon|vu
avec|sans|pour|chez|par|vers|après|avant|sur|sous|dans|entre|contre|de|à;moi|toi|lui|elle|nous|vous|eux|ça|qui|quoi|tout|rien|tous
et|mais|ou|donc|alors|oui|non|si|puis|car;moi|toi|lui|elle|nous|vous|ça|oui|non|pas moi|encore|après|c'est ça|je sais|il est là|tu viens
il y a|il n'y a pas|il n'y a plus|y a-t-il|voilà|voici;ça|quoi|tout|rien|encore ça|personne|de tout|une page|un fichier|du monde|autre chose
un|une|le|la|les|mon|ma|ton|ta|son|sa|ce|cette|leur|notre|votre|quel|quelle|chaque|aucun|aucune;autre|page|fois|jour|nom|fichier|ligne|suite|même|heure|chose|soir|moment;_|ici|encore|aussi|là|déjà
""",
 "de": """
das|es|dies|er|sie|hier|da;ist|war|wird|ist nicht|war nicht;es|er|sie|das|mir|gut|so|alles|hier|da|nichts|nicht|meins|deins|richtig|falsch|neu|noch da|für dich|für mich|von mir
wer|was|wo|wie|wann|warum|woher|wohin;ist|war|bin|bist|sind|seid|waren;es|das|er|sie|du|ich|wir|ihr|denn das|da|hier|noch da
wer|was|wo|wie|wann|warum;kann|muss|soll|will|darf|hat|habe|hast|haben|machst|macht|geht|kommt|weiß|sagt;ich|du|er|sie|es|wir|das|man|ihr|denn;_|tun|hier|nicht|es|noch|jetzt
ich|du|er|sie|es|wir|man;weiß|weißt|kann|kannst|muss|will|willst|habe|hast|hat|bin|bist|war|darf|soll|mag|sehe|komme|kommt|geht;_|es|das|ihn|sie|nicht|schon|auch|hier|noch|jetzt|gut|alles|nichts|es nicht|das nicht|auch nicht|noch nicht|nicht mehr|da
ist|war|bin|bist|sind|hast|hat|kannst|kann|willst|will|weißt|geht|kommt|kommst|darf|muss;du|er|sie|es|das|ich|wir|man;_|da|hier|es|das|noch|schon|nicht|gut|so|mit|auch|noch da|bereit|fertig
gib|sag|zeig|lass|mach|nimm|hol|lies|schau|hör|komm|geh|tu|such|frag;es|das|mir|ihm|ihr|uns|mich|ihn|sie;_|mal|jetzt|nicht|noch|bitte|an|auf|aus|zu|hier|da|her|es|das
nicht|noch|auch|schon|nur|so|sehr|zu|ganz|immer|gar|fast|wieder|viel|bis;nicht|hier|da|jetzt|mehr|gut|so|ich|du|mir|dir|das|heute|einmal|nichts|viel|lange|schön|bald|kein|morgen|gleich|später|er|wir
mit|von|zu|für|bei|nach|aus|an|auf|in|vor|ohne|über|um|durch|gegen;mir|dir|ihm|ihr|uns|mich|dich|ihn|sie|dem|den|das|es|was|wem|allem|alles|euch|ihnen
und|aber|oder|ja|nein|doch|also|dann|denn|wenn;ich|du|er|sie|es|wir|das|jetzt|nicht|doch|du auch|was ist das|wer ist das|es geht|er kommt
der|die|das|ein|eine|kein|keine|mein|meine|dein|deine|sein|ihr|unser|dieser|diese|welche|welcher|jede|jeder|alle;andere|eine|seite|zeile|tag|datei|name|zeit|frage|erste|letzte;_|hier|da|noch|auch|nicht
"""}
SIGNOS = (".", "?", "!", "")


def main():
    lengua, salida = sys.argv[1:3]
    ruta = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "frases", f"cortas_{lengua}.txt")
    limpia = lambda t: "".join(c for c in t.lower() if c.isalnum() or c in " '").strip()
    aparte = {limpia(l.split("|")[0]) for l in open(ruta, encoding="utf-8")}
    azar = random.Random(1); frases = set()
    for m in MOLDES[lengua].strip().splitlines():
        todas = {" ".join(x for x in c if x != "_").replace(" -", "-") for c in itertools.product(*(h.split("|") for h in m.split(";")))}
        todas = sorted(t for t in todas if " " in t or "-" in t); azar.shuffle(todas)
        frases.update(todas[:700])
    # «I» en mayúscula: en minúscula la referencia la toma por una letra y la acentúa.
    if lengua == "en": frases = {re.sub(r"\bi\b", "I", t) for t in frases}
    lista = sorted(t for t in frases if limpia(t) not in aparte); azar.shuffle(lista)
    with open(salida, "w", encoding="utf-8", newline="\n") as f:
        for i, t in enumerate(lista): f.write(t + SIGNOS[i % 4] + "\n" + t + SIGNOS[(i + 1) % 4] + "\n")
    print(lengua, len(lista), "frases")


if __name__ == "__main__": main()
