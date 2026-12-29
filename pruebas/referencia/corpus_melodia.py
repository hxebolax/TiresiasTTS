"""Frases para aprender la melodía de lo que en los textos corrientes sale poco.

Uso: python corpus_melodia.py es-ES salida.txt [textos.txt] [--cortas]

Preguntas cortas («¿Qué es esto?»; con `--cortas`, solo ellas), preguntas con y
sin palabra interrogativa, alternativas («¿café o té?»), exclamaciones, puntos suspensivos, vocativos y remates («…, por favor»,
«¿verdad?»), listas, dos puntos y punto y coma. Se forman combinando las piezas
de abajo; con `textos.txt` se añaden sus frases cortas cambiándoles el signo del
final. En las piezas, {n} y {m} son nombres con su artículo y {v}, a quien se habla.
"""
import random, sys

ES = dict(
    n="el perro|la casa|tu hermana|el archivo|la niña pequeña|mi abuela|el tren de Madrid|la reunión|el médico|la llave|tu padre|el botón de enviar|la carta|un vaso de agua|el mensaje de Ana|la puerta|el café|una canción bonita|los niños|las ventanas abiertas|el teléfono nuevo|la respuesta correcta|el coche rojo|la estación",
    v="María|abuela|señor|Juan|amigo|por favor|gracias|doctora|chicos|cariño",
    p="""¿Dónde está {n}?|¿Cuándo llega {n}?|¿Quién ha visto {n}?|¿Qué hace {n}?|¿Cómo es {n}?|¿Cuánto cuesta {n}?|¿Por qué no funciona {n}?|¿Cuál es {n}?|¿De quién es {n}?
        |¿A qué hora sale {n}?|¿Para qué sirve {n}?|¿Con quién va {n}?|¿Qué quieres hacer con {n}?|¿Qué tal está {n}?|¿En qué piso vive {n}?|¿Desde cuándo tienes {n}?|¿Y dónde has puesto {n}?
        |¿Está {n}?|¿Quieres ver {n}?|¿Has visto {n}?|¿Te gusta {n}?|¿Puedes traer {n}?|¿Conoces {n}?|¿Es esta {n}?|¿Tienes {n}?|¿Viene también {n}?|¿Se ha roto {n}?|¿Ya está aquí {n}?|¿Y {n}?|¿Seguro que quieres borrar {n}?
        |¿Prefieres {n} o {m}?|¿Es {n} o {m}?|¿Compramos {n} o {m}?|¿{n} o {m}?|Es {n}, ¿verdad?|Ya ha llegado {n}, ¿no?
        |¡Qué grande es {n}!|¡Cuidado con {n}!|¡Mira {n}!|¡Viva {n}!|¡Cuánto me gusta {n}!|¡No encuentro {n}!|¡Se ha caído {n}!|¡Otra vez {n}!|¡Ha llegado {n}!|¡Dame {n}!|¡No toques {n}!
        |No sé dónde está {n}...|Quizá {n}...|Bueno, {n}...|Si llega {n}...|Y entonces {n}...|Pues {n} no...|Tengo {n}, {m}...
        |Hola, {v}.|Cierra {n}, {v}.|¿Me traes {n}, {v}?|¡Trae {n}, {v}!|Buenos días, {v}.|{v}, mira {n}.|Quiero {n}, {v}.|Ven aquí, {v}.|¿Estás ahí, {v}?|¡Feliz cumpleaños, {v}!
        |{n}, {m} y la mesa.|Quiero {n}, {m} y pan.|Falta esto: {n}.|{n}: {m}.|Ha venido {n}; {m} no.|{n} ({m}) está aquí.|{n}, que es de todos, no está.|Cuando llegue {n}, me avisas.|Si no está {n}, no voy.""",
    s="""¿Café o té?|¿Sí o no?|¿Vienes o no?|¿Hoy o mañana?|¿Es grande o pequeño?|¿Quieres salir o prefieres quedarte?|¿Quieres café o té?|¿Carne o pescado?|¿Te quedas o te vas?|¿Viene Pedro o viene Luis?|¿Ha llamado Pedro o ha sido Luis?|¿Lo quieres con leche o solo?|¿Vamos andando o en coche?|¿Uno u otro?
        |¿Izquierda o derecha?|¿Abrir o guardar el archivo?|¿Desea guardar los cambios o descartarlos?|¿Vienes hoy o mañana por la tarde?|¿Quieres pan, queso o fruta?|¿Sabes qué hora es?|¿Sabes dónde está la llave?|¿Me dices cómo te llamas?|¿Puedes decirme cuánto cuesta?|¿Te acuerdas de cuándo llegó?|Por favor, ¿puedes cerrar la puerta?|¿Puedes cerrar la puerta, por favor?|¿Me pasas la sal, por favor?|¿No te parece bien?
        |¿No es bonito?|¿Pero qué haces?|¿Y tú?|¿Y ahora qué?|¿De verdad?|¿Desea continuar?|¿Está seguro de que desea salir?|¿Eliminar el elemento seleccionado?|¿Cerrar sin guardar?|¿Qué tal?|¿Qué más quieres?|¿Lloverá mañana?|¿Has oído eso?
        |¿Qué hora es?|¿Cómo te llamas?|¿Quién es?|¿Qué quieres?|¿Por qué?|¿Dónde?|¿Cuándo?|¿Cómo?|¿Qué?|¿Quién?|¿Cuántos años tienes?|¿Qué te pasa?|¿De dónde eres?|¿Adónde vas tan deprisa?|¿Qué vas a hacer esta tarde?|¿Cómo has dicho que te llamas?
        |¿Vienes?|¿Sí?|¿No?|¿Seguro?|¿Estás bien?|¿Me oyes?|¿Vamos al cine esta noche?|¿Has comido ya?|¿Puedo pasar?|¿Lo sabías?|¿Quieres guardar los cambios?|¿Te vienes con nosotros a la playa?|¿Hablas inglés?|¿Hay alguien en casa?|¿Me puedes ayudar un momento?
        |¡Ven aquí!|¡Ven aquí ahora mismo!|¡Hola!|¡Adiós!|¡Socorro!|¡Ayuda!|¡Bien!|¡No!|¡Sí!|¡Basta!|¡Silencio!|¡Qué bonito!|¡Qué bien!|¡Qué alegría verte por aquí!|¡Qué día tan largo!|¡Qué susto me has dado!|¡No me lo puedo creer!|¡Muchas gracias!|¡Enhorabuena!|¡Buenas noches a todos!|¡Hasta mañana!|¡Vamos!|¡Date prisa!|¡Déjame en paz!|¡Ya está!|¡Lo hemos conseguido!|¡Es increíble!|¡Qué va!|¡Claro que sí!|¡Ni hablar!
        |No sé...|Bueno...|Pues...|Si tú lo dices...|Ya veremos...|Bueno, ya veremos...|No sé qué decirte...|Espera un momento...|Cargando...|Buscando actualizaciones...|Érase una vez...|Y así todos los días...|Me parece que no...
        |Sí, claro.|No, gracias.|Bueno, vale.|Oye, espera.|Sí.|No.|Vale.|Gracias.|Hola.|De nada.""",
)
EN = dict(
    n="the dog|the house|your sister|the file|the little girl|my grandmother|the train to London|the meeting|the doctor|the key|your father|the send button|the letter|a glass of water|the message from Anna|the door|the coffee|a beautiful song|the children|the open windows|the new phone|the right answer|the red car|the station",
    v="Mary|grandma|sir|John|my friend|please|thank you|doctor|guys|darling",
    p="""Where is {n}?|Where did you put {n}?|Who has seen {n}?|What is {n} doing?|How is {n}?|How much is {n}?|Why did you take {n}?|Which one is {n}?|Whose is {n}?|What do you want to do with {n}?|When can I see {n}?|What about {n}?|How long have you had {n}?|And where is {n}?|Who is with {n}?
        |Is {n} here?|Do you want {n}?|Have you seen {n}?|Do you like {n}?|Can you bring {n}?|Did you find {n}?|Is this {n}?|Are you looking for {n}?|Would you like to see {n}?|Could I have {n}?|And {n}?|Has {n} changed?|Was that {n}?|Are you sure you want to delete {n}?
        |Do you prefer {n} or {m}?|Is it {n} or {m}?|Should we take {n} or {m}?|{n} or {m}?|It is {n}, isn't it?|You have {n}, right?|You saw {n}, didn't you?
        |What about {n}!|Watch out for {n}!|Look at {n}!|I love {n}!|I can't find {n}!|Don't touch {n}!|Give me {n}!|Here is {n}!|Not {n} again!|How big {n} is!|Bring {n} right now!
        |I don't know where {n} is...|Maybe {n}...|Well, {n}...|If {n}...|And then {n}...|I have {n}, {m}...
        |Hello, {v}.|Close {n}, {v}.|Can you bring {n}, {v}?|Bring {n}, {v}!|Good morning, {v}.|{v}, look at {n}.|I want {n}, {v}.|Come here, {v}.|Are you there, {v}?|Happy birthday, {v}!
        |{n}, {m} and the table.|I want {n}, {m} and bread.|This is missing: {n}.|{n}: {m}.|I saw {n}; {m} was not there.|{n} ({m}) is here.|{n}, which belongs to everyone, is gone.|When you see {n}, call me.|If {n} is not here, I am leaving.""",
    s="""Coffee or tea?|Yes or no?|Are you coming or not?|Today or tomorrow?|Is it big or small?|Do you want to go out or stay at home?|Do you want coffee or tea?|Meat or fish?|Are you staying or leaving?|Was it Peter or Paul who called?|With milk or without?|Shall we walk or take the car?|Left or right?|Open or save this file?
        |Do you want to save or discard your changes?|Are you coming today or tomorrow afternoon?|Would you like bread, cheese or fruit?|Do you know what time it is?|Do you know where the key is?|Can you tell me how much it costs?|Do you remember when she arrived?|Would you please open the window?|Could you please close the door?|Could you close the door, please?|Can you pass me the salt, please?|Please, can you help me?|Don't you like it?|Isn't it beautiful?
        |But what are you doing?|And you?|Now what?|Do you want to continue?|Are you sure you want to exit?|Delete the selected item?|Close without saving?|What else?|So what?|Didn't you hear me?|Won't you come in?|Will it rain tomorrow?|Did you hear that?
        |What time is it?|What is your name?|Who is it?|What do you want?|Why?|Where?|When?|How?|What?|Who?|How old are you?|What happened?|Where are you from?|Where are you going?|What are you going to do this afternoon?|What did you say your name was?|Why not?|How are you?|How do you do?|What's new?
        |Are you coming?|Yes?|No?|Really?|Are you sure?|Are you okay?|Can you hear me?|Shall we go to the movies tonight?|Have you eaten?|May I come in?|Did you know that?|Do you want to save the changes?|Would you like to come to the beach with us?|Do you speak English?|Is anybody home?|Could you help me for a moment?|Ready?
        |Come here!|Come here right now!|Hello!|Goodbye!|Help!|Great!|No!|Yes!|Stop!|Silence!|How beautiful!|How nice!|What a surprise!|What a beautiful day!|What a mess!|You scared me!|I can't believe it!|Thank you very much!|Congratulations!|Good night, everybody!|See you tomorrow!|Let's go!|Hurry up!|Leave me alone!|That's it!|We did it!|It's incredible!|No way!|Of course!|Not at all!
        |I don't know...|Well...|So...|If you say so...|We will see...|Well, we will see...|I don't know what to say...|Wait a moment...|Loading...|Checking for updates...|Once upon a time...|And so on, every day...|I don't think so...
        |Yes, of course.|No, thanks.|Well, okay.|Hey, wait.|Yes.|No.|Okay.|Thanks.|Hello.|You're welcome.""",
)
FR = dict(
    n="le chien|la maison|ta sœur|le fichier|la petite fille|ma grand-mère|le train de Paris|la réunion|le médecin|la clé|ton père|le bouton envoyer|la lettre|un verre d'eau|le message d'Anne|la porte|le café|une belle chanson|les enfants|les fenêtres ouvertes|le nouveau téléphone|la bonne réponse|la voiture rouge|la gare",
    v="Marie|mamie|monsieur|Jean|mon ami|s'il vous plaît|merci|docteur|les gars|chérie",
    p="""Où est {n} ?|Quand arrive {n} ?|Qui a vu {n} ?|Que fait {n} ?|Comment va {n} ?|Combien coûte {n} ?|Pourquoi avez-vous pris {n} ?|Quel est {n} ?|À qui est {n} ?|À quelle heure part {n} ?|À quoi sert {n} ?|Avec qui est {n} ?|Qu'est-ce que tu fais avec {n} ?|Depuis quand as-tu {n} ?|Et où as-tu mis {n} ?
        |Est-ce que tu as {n} ?|Tu veux voir {n} ?|As-tu vu {n} ?|Tu aimes {n} ?|Peux-tu apporter {n} ?|Connaissez-vous {n} ?|C'est {n} ?|Vous avez {n} ?|Est-ce que {n} est là ?|Et {n} ?|Voulez-vous vraiment supprimer {n} ?
        |Tu préfères {n} ou {m} ?|C'est {n} ou {m} ?|On prend {n} ou {m} ?|{n} ou {m} ?|C'est {n}, n'est-ce pas ?|Tu as vu {n}, non ?
        |Comme {n} est grand !|Attention, {n} !|Regarde {n} !|Vive {n} !|J'adore {n} !|Je ne trouve pas {n} !|Encore {n} !|Voilà {n} !|Donne-moi {n} !|Ne touche pas {n} !
        |Je ne sais pas où est {n}...|Peut-être {n}...|Bon, {n}...|Si {n} arrive...|Et puis {n}...|J'ai {n}, {m}...
        |Bonjour, {v}.|Fermez {n}, {v}.|Tu m'apportes {n}, {v} ?|Apportez {n}, {v} !|Bonsoir, {v}.|{v}, regarde {n}.|Je voudrais {n}, {v}.|Viens ici, {v}.|Tu es là, {v} ?|Joyeux anniversaire, {v} !
        |{n}, {m} et la table.|Je veux {n}, {m} et du pain.|Il manque ceci : {n}.|{n} : {m}.|J'ai vu {n} ; {m} n'était pas là.|{n} ({m}) est ici.|{n}, qui est à tout le monde, a disparu.|Quand {n} arrive, tu m'appelles.|Si {n} n'est pas là, je pars.""",
    s="""Café ou thé ?|Oui ou non ?|Tu viens ou pas ?|Aujourd'hui ou demain ?|C'est grand ou petit ?|Tu veux sortir ou rester à la maison ?|Vous voulez du café ou du thé ?|Viande ou poisson ?|Tu restes ou tu pars ?|C'est Pierre ou Paul qui a appelé ?|Avec ou sans lait ?|On y va à pied ou en voiture ?|À gauche ou à droite ?|Ouvrir ou enregistrer le fichier ?
        |Voulez-vous enregistrer ou annuler les modifications ?|Tu viens aujourd'hui ou demain après-midi ?|Vous voulez du pain, du fromage ou des fruits ?|Tu sais quelle heure il est ?|Savez-vous où est la clé ?|Pouvez-vous me dire combien ça coûte ?|Te souviens-tu quand elle est arrivée ?|Pouvez-vous fermer la porte, s'il vous plaît ?|Est-ce que vous pouvez m'aider ?|Est-ce que tu viens demain ?|Est-ce que c'est loin ?|Est-ce qu'il pleut ?|Ce n'est pas joli ?|Mais qu'est-ce que tu fais ?
        |Et toi ?|Et maintenant ?|Voulez-vous continuer ?|Voulez-vous vraiment quitter ?|Supprimer l'élément sélectionné ?|Fermer sans enregistrer ?|Quoi d'autre ?|Qu'est-ce que c'est ?|Est-ce vrai ?|Vous êtes prêts ?|Combien de temps faut-il ?|Quel jour sommes-nous ?|Tu as entendu ça ?
        |Quelle heure est-il ?|Comment tu t'appelles ?|Qui est-ce ?|Que voulez-vous ?|Pourquoi ?|Où ?|Quand ?|Comment ?|Quoi ?|Qui ?|Quel âge as-tu ?|Qu'est-ce qui se passe ?|D'où viens-tu ?|Où vas-tu si vite ?|Qu'est-ce que tu fais cet après-midi ?|Comment ça va ?|Pourquoi pas ?
        |Tu viens ?|Oui ?|Non ?|C'est sûr ?|Ça va ?|Tu m'entends ?|On va au cinéma ce soir ?|Tu as déjà mangé ?|Je peux entrer ?|Tu le savais ?|Voulez-vous enregistrer les modifications ?|Tu viens avec nous à la plage ?|Vous parlez anglais ?|Il y a quelqu'un ?|Pouvez-vous m'aider un instant ?
        |Viens ici !|Viens ici tout de suite !|Bonjour !|Au revoir !|Au secours !|À l'aide !|Bien !|Non !|Oui !|Assez !|Silence !|Que c'est beau !|C'est bien !|Quelle surprise !|Quelle belle journée !|Tu m'as fait peur !|Je n'arrive pas à y croire !|Merci beaucoup !|Félicitations !|Bonne nuit à tous !|À demain !|Allons-y !|Dépêche-toi !|Laisse-moi tranquille !|Ça y est !|On a réussi !|C'est incroyable !|Pas question !|Bien sûr !|Pas du tout !
        |Je ne sais pas...|Bon...|Alors...|Si tu le dis...|On verra...|Bon, on verra bien...|Je ne sais pas quoi dire...|Attendez un instant...|Chargement...|Recherche de mises à jour...|Il était une fois...|Et ainsi de suite...|Je ne crois pas...
        |Oui, bien sûr.|Non, merci.|Bon, d'accord.|Hé, attends.|Oui.|Non.|D'accord.|Merci.|Bonjour.|De rien.""",
)
DE = dict(
    n="die Katze|das Haus|deine Schwester|die Datei|das kleine Mädchen|meine Großmutter|die Bahn nach Berlin|die Besprechung|die Ärztin|das Buch|deine Mutter|die Schaltfläche|das Fenster|ein Glas Wasser|die Nachricht von Anna|die Tür|das Essen|ein schönes Lied|die Kinder|die offenen Fenster|das neue Telefon|die richtige Antwort|das rote Auto|die Haltestelle",
    v="Maria|Oma|mein Herr|Johann|mein Freund|bitte|danke|Frau Doktor|Leute|Schatz",
    p="""Wo ist {n}?|Wann kommt {n}?|Wer hat {n} gesehen?|Was macht {n}?|Wie ist {n}?|Wie viel kostet {n}?|Warum nimmst du {n}?|Welche ist {n}?|Wem gehört {n}?|Um wie viel Uhr kommt {n}?|Wozu braucht man {n}?|Wer holt {n}?|Was willst du damit, {v}?|Seit wann hast du {n}?|Und wo ist {n}?
        |Ist {n} da?|Willst du {n} sehen?|Hast du {n} gesehen?|Magst du {n}?|Kannst du {n} bringen?|Kennst du {n}?|Ist das {n}?|Hast du {n}?|Kommt {n} auch?|Und {n}?|Möchten Sie {n} wirklich löschen?
        |Möchtest du {n} oder {m}?|Ist es {n} oder {m}?|Nehmen wir {n} oder {m}?|{n} oder {m}?|Das ist {n}, nicht wahr?|Du hast {n}, oder?
        |Wie groß {n} ist!|Vorsicht, {n}!|Schau, {n}!|Ich liebe {n}!|Ich finde {n} nicht!|Schon wieder {n}!|Da ist {n}!|Gib mir {n}!|Nimm {n} mit!
        |Ich weiß nicht, wo {n} ist...|Vielleicht {n}...|Na ja, {n}...|Wenn {n} kommt...|Und dann {n}...|Ich habe {n}, {m}...
        |Hallo, {v}.|Hol {n}, {v}.|Bringst du mir {n}, {v}?|Bring {n}, {v}!|Guten Morgen, {v}.|{v}, schau {n} an.|Ich möchte {n}, {v}.|Komm her, {v}.|Bist du da, {v}?|Alles Gute zum Geburtstag, {v}!
        |{n}, {m} und die Lampe.|Ich will {n}, {m} und Brot.|Es fehlt noch etwas: {n}.|{n}: {m}.|Ich sah {n}; {m} war nicht da.|{n} ({m}) ist hier.|{n}, wie immer, ist weg.|Wenn {n} kommt, rufst du mich an.|Wenn {n} nicht da ist, gehe ich.""",
    s="""Kaffee oder Tee?|Ja oder nein?|Kommst du oder nicht?|Heute oder morgen?|Ist es groß oder klein?|Willst du ausgehen oder zu Hause bleiben?|Möchten Sie Kaffee oder Tee?|Fleisch oder Fisch?|Bleibst du oder gehst du?|Hat Peter oder Paul angerufen?|Mit Milch oder ohne?|Gehen wir zu Fuß oder fahren wir mit dem Auto?|Links oder rechts?|Datei öffnen oder speichern?
        |Möchten Sie die Änderungen speichern oder verwerfen?|Kommst du heute oder morgen Nachmittag?|Möchten Sie Brot, Käse oder Obst?|Weißt du, wie spät es ist?|Wissen Sie, wo der Schlüssel ist?|Können Sie mir sagen, wie viel das kostet?|Weißt du noch, wann sie gekommen ist?|Könnten Sie bitte das Fenster öffnen?|Kannst du bitte die Tür schließen?|Kannst du mir helfen, bitte?|Gefällt es dir nicht?|Ist das nicht schön?|Aber was machst du da?|Und du?
        |Und jetzt?|Möchten Sie fortfahren?|Möchten Sie das Programm wirklich beenden?|Ausgewähltes Element löschen?|Ohne Speichern schließen?|Was noch?|Na und?|Willst du mitkommen?|Wollen wir anfangen?|Hast du das gehört?|Regnet es morgen?|Warum denn nicht?|Willst du das Buch lesen?|Willst du die Kinder abholen?
        |Bringst du mir das Buch?
        |Wie spät ist es?|Wie heißt du?|Wer ist da?|Was willst du?|Warum?|Wo?|Wann?|Wie?|Was?|Wer?|Wie alt bist du?|Was ist passiert?|Woher kommst du?|Wohin gehst du so schnell?|Was machst du heute Nachmittag?|Wie geht es dir?|Warum nicht?
        |Kommst du?|Ja?|Nein?|Wirklich?|Bist du sicher?|Alles in Ordnung?|Hörst du mich?|Gehen wir heute Abend ins Kino?|Hast du schon gegessen?|Darf ich reinkommen?|Wusstest du das?|Möchten Sie die Änderungen speichern?|Kommst du mit uns an den Strand?|Sprechen Sie Englisch?|Ist jemand zu Hause?|Können Sie mir kurz helfen?
        |Komm her!|Komm sofort her!|Hallo!|Tschüss!|Hilfe!|Gut!|Nein!|Ja!|Halt!|Ruhe!|Wie schön!|Sehr gut!|Was für eine Überraschung!|Was für ein schöner Tag!|Du hast mich erschreckt!|Ich kann es nicht glauben!|Vielen Dank!|Herzlichen Glückwunsch!|Gute Nacht zusammen!|Bis morgen!|Los geht's!|Beeil dich!|Lass mich in Ruhe!|Das war's!|Wir haben es geschafft!|Das ist unglaublich!|Auf keinen Fall!|Natürlich!|Überhaupt nicht!
        |Ich weiß nicht...|Na ja...|Also...|Wenn du meinst...|Wir werden sehen...|Na gut, wir werden sehen...|Ich weiß nicht, was ich sagen soll...|Einen Moment bitte...|Wird geladen...|Suche nach Aktualisierungen...|Es war einmal...|Und so weiter...|Ich glaube nicht...
        |Ja, natürlich.|Nein, danke.|Na gut.|He, warte.|Ja.|Nein.|In Ordnung.|Danke.|Hallo.|Gern geschehen.""",
)
IT = dict(
    n="il cane|la casa|tua sorella|il documento|la bambina piccola|mia nonna|il treno per Roma|la riunione|il medico|la chiave|tuo padre|il pulsante invia|la lettera|un bicchiere d'acqua|il messaggio di Anna|la porta|il caffè|una bella canzone|i bambini|le finestre aperte|il telefono nuovo|la risposta giusta|la macchina rossa|la stazione",
    v="Maria|nonna|signore|Giovanni|amico mio|per favore|grazie|dottoressa|ragazzi|tesoro",
    p="""Dov'è {n}?|Quando arriva {n}?|Chi ha visto {n}?|Che cosa fa {n}?|Com'è {n}?|Quanto costa {n}?|Perché non funziona {n}?|Qual è {n}?|Di chi è {n}?|A che ora parte {n}?|A cosa serve {n}?|Con chi va {n}?|Che cosa vuoi fare con {n}?|Da quanto tempo hai {n}?|E dove hai messo {n}?
        |C'è {n}?|Vuoi vedere {n}?|Hai visto {n}?|Ti piace {n}?|Puoi portare {n}?|Conosci {n}?|È questa {n}?|Hai {n}?|Viene anche {n}?|E {n}?|Vuoi davvero eliminare {n}?
        |Preferisci {n} o {m}?|È {n} o {m}?|Prendiamo {n} o {m}?|{n} o {m}?|È {n}, vero?|Hai visto {n}, no?
        |Quanto è grande {n}!|Attento, {n}!|Guarda {n}!|Viva {n}!|Quanto mi piace {n}!|Non trovo {n}!|Ancora {n}!|Ecco {n}!|Dammi {n}!|Non toccare {n}!
        |Non so dove sia {n}...|Forse {n}...|Beh, {n}...|Se arriva {n}...|E poi {n}...|Ho {n}, {m}...
        |Ciao, {v}.|Chiudi {n}, {v}.|Mi porti {n}, {v}?|Porta {n}, {v}!|Buongiorno, {v}.|{v}, guarda {n}.|Vorrei {n}, {v}.|Vieni qui, {v}.|Sei lì, {v}?|Buon compleanno, {v}!
        |{n}, {m} e il tavolo.|Voglio {n}, {m} e il pane.|Manca questo: {n}.|{n}: {m}.|Ho visto {n}; {m} non c'era.|{n} ({m}) è qui.|{n}, che è di tutti, non c'è.|Quando arriva {n}, mi chiami.|Se non c'è {n}, non vado.""",
    s="""Caffè o tè?|Sì o no?|Vieni o no?|Oggi o domani?|È grande o piccolo?|Vuoi uscire o restare a casa?|Vuole un caffè o un tè?|Carne o pesce?|Resti o te ne vai?|Ha chiamato Pietro o Paolo?|Con il latte o senza?|Andiamo a piedi o in macchina?|A destra o a sinistra?|Aprire o salvare il documento?
        |Vuoi salvare le modifiche o annullarle?|Vieni oggi o domani pomeriggio?|Vuoi pane, formaggio o frutta?|Sai che ore sono?|Sai dov'è la chiave?|Mi può dire quanto costa?|Ti ricordi quando è arrivata?|Puoi chiudere la porta, per favore?|Per favore, puoi aiutarmi?|Non ti piace?|Non è bello?|Ma che cosa fai?|E tu?|E adesso?
        |Vuoi continuare?|Vuoi davvero uscire?|Eliminare l'elemento selezionato?|Chiudere senza salvare?|Che altro?|E allora?|Vuoi che venga con te?|Pioverà domani?|Hai sentito?
        |Che ore sono?|Come ti chiami?|Chi è?|Che cosa vuoi?|Perché?|Dove?|Quando?|Come?|Cosa?|Chi?|Quanti anni hai?|Che cosa è successo?|Di dove sei?|Dove vai così in fretta?|Che cosa fai questo pomeriggio?|Come stai?|Perché no?
        |Vieni?|Sì?|No?|Davvero?|Sei sicuro?|Stai bene?|Mi senti?|Andiamo al cinema stasera?|Hai già mangiato?|Posso entrare?|Lo sapevi?|Vuoi salvare le modifiche?|Vieni con noi al mare?|Parli inglese?|C'è qualcuno in casa?|Mi puoi aiutare un momento?
        |Vieni qui!|Vieni subito qui!|Ciao!|Arrivederci!|Aiuto!|Bene!|No!|Sì!|Basta!|Silenzio!|Che bello!|Molto bene!|Che sorpresa!|Che bella giornata!|Mi hai spaventato!|Non ci posso credere!|Grazie mille!|Congratulazioni!|Buonanotte a tutti!|A domani!|Andiamo!|Sbrigati!|Lasciami in pace!|Ecco fatto!|Ce l'abbiamo fatta!|È incredibile!|Neanche per sogno!|Certo!|Per niente!
        |Non lo so...|Beh...|Allora...|Se lo dici tu...|Vedremo...|Beh, vedremo...|Non so che cosa dire...|Aspetta un momento...|Caricamento...|Ricerca di aggiornamenti...|C'era una volta...|E così via...|Non credo...
        |Sì, certo.|No, grazie.|Va bene.|Ehi, aspetta.|Sì.|No.|D'accordo.|Grazie.|Ciao.|Prego.""",
)
PT = dict(
    n="o cachorro|a casa|sua irmã|o arquivo|a menina pequena|minha avó|o trem de São Paulo|a reunião|o médico|a chave|seu pai|o botão enviar|a carta|um copo de água|a mensagem da Ana|a porta|o café|uma música bonita|as crianças|as janelas abertas|o telefone novo|a resposta certa|o carro vermelho|a estação",
    v="Maria|vovó|senhor|João|meu amigo|por favor|obrigado|doutora|pessoal|querida",
    p="""Onde está {n}?|Quando chega {n}?|Quem viu {n}?|O que faz {n}?|Como é {n}?|Quanto custa {n}?|Por que não funciona {n}?|Qual é {n}?|De quem é {n}?|A que horas sai {n}?|Para que serve {n}?|Com quem vai {n}?|O que você quer fazer com {n}?|Desde quando você tem {n}?|E onde você pôs {n}?
        |{n} está aí?|Você quer ver {n}?|Você viu {n}?|Você gosta disso, {v}?|Você pode trazer {n}?|Você conhece {n}?|É esta {n}?|Você tem {n}?|Também vem {n}?|E {n}?|Tem certeza de que quer excluir {n}?
        |Você prefere {n} ou {m}?|É {n} ou {m}?|Compramos {n} ou {m}?|{n} ou {m}?|É {n}, não é?|Você viu {n}, né?
        |Como é grande {n}!|Cuidado com isso, {v}!|Olha {n}!|Viva {n}!|Adoro {n}!|Não acho {n}!|Outra vez {n}!|Chegou {n}!|Me dá {n}!|Não toque nisso, {v}!
        |Não sei onde está {n}...|Talvez {n}...|Bom, {n}...|Se chegar {n}...|E então {n}...|Tenho {n}, {m}...
        |Oi, {v}.|Feche {n}, {v}.|Você me traz {n}, {v}?|Traga {n}, {v}!|Bom dia, {v}.|{v}, olhe {n}.|Quero {n}, {v}.|Venha aqui, {v}.|Você está aí, {v}?|Feliz aniversário, {v}!
        |{n}, {m} e a mesa.|Quero {n}, {m} e pão.|Falta isto: {n}.|{n}: {m}.|Vi {n}; {m} não estava.|{n} ({m}) está aqui.|{n}, que é de todos, não está.|Quando chegar {n}, me avise.|Se não estiver {n}, não vou.""",
    s="""Café ou chá?|Sim ou não?|Você vem ou não?|Hoje ou amanhã?|É grande ou pequeno?|Você quer sair ou ficar em casa?|Você quer café ou chá?|Carne ou peixe?|Você fica ou vai embora?|Foi o Pedro ou o Paulo que ligou?|Com leite ou sem leite?|Vamos a pé ou de carro?|Direita ou esquerda?|Abrir ou salvar o arquivo?
        |Deseja salvar ou descartar as alterações?|Você vem hoje ou amanhã à tarde?|Você quer pão, queijo ou fruta?|Você sabe que horas são?|Você sabe onde está a chave?|Pode me dizer quanto custa?|Você se lembra de quando ela chegou?|Você pode fechar a porta, por favor?|Por favor, pode me ajudar?|Você não gosta?|Não é bonito?|Mas o que você está fazendo?|E você?|E agora?
        |Deseja continuar?|Deseja realmente sair?|Excluir o item selecionado?|Fechar sem salvar?|O que mais?|E daí?|Será que ele vem?|Será que vai chover amanhã?|Você ouviu isso?
        |Que horas são?|Como você se chama?|Quem é?|O que você quer?|Por quê?|Onde?|Quando?|Como?|O quê?|Quem?|Quantos anos você tem?|O que aconteceu?|De onde você é?|Aonde você vai com tanta pressa?|O que você vai fazer hoje à tarde?|Como vai?|Por que não?
        |Você vem?|Sim?|Não?|É mesmo?|Tem certeza?|Você está bem?|Está me ouvindo?|Vamos ao cinema hoje à noite?|Você já comeu?|Posso entrar?|Você sabia disso?|Deseja salvar as alterações?|Você vem com a gente à praia?|Você fala inglês?|Tem alguém em casa?|Pode me ajudar um momento?
        |Venha aqui!|Venha aqui agora mesmo!|Oi!|Tchau!|Socorro!|Muito bem!|Não!|Sim!|Chega!|Silêncio!|Que bonito!|Que bom!|Que surpresa!|Que dia lindo!|Você me assustou!|Não posso acreditar!|Muito obrigado!|Parabéns!|Boa noite a todos!|Até amanhã!|Vamos!|Depressa!|Me deixe em paz!|Pronto!|Conseguimos!|É incrível!|De jeito nenhum!|Claro que sim!|Nem pensar!
        |Não sei...|Bom...|Então...|Se você diz...|Vamos ver...|Bom, vamos ver...|Não sei o que dizer...|Espere um momento...|Carregando...|Procurando atualizações...|Era uma vez...|E assim por diante...|Acho que não...
        |Sim, claro.|Não, obrigado.|Tudo bem.|Ei, espere.|Sim.|Não.|Certo.|Obrigado.|Oi.|De nada.""",
)
FI = dict(
    n="koira|talo|siskosi|tiedosto|pieni tyttö|isoäitini|Helsingin juna|kokous|lääkäri|avain|isäsi|lähetä-painike|kirje|lasi vettä|Annan viesti|ovi|kahvi|kaunis laulu|lapset|avoimet ikkunat|uusi puhelin|oikea vastaus|punainen auto|asema",
    v="Maria|mummo|herra|Juhani|ystäväni|kiitos|ole hyvä|tohtori|pojat|kulta",
    p="""Missä {n} on?|Milloin {n} tulee?|Kuka on {n}?|Mitä {n} tekee?|Millainen {n} on?|Paljonko {n} maksaa?|Miksi {n} ei toimi?|Mikä on {n}?|Kenen on {n}?|Mihin aikaan {n} lähtee?|Kenen kanssa {n} menee?|Ja missä {n} on?|Kuinka vanha {n} on?|Miltä {n} näyttää?
        |Onko {n} täällä?|Tuleeko {n}?|Onko tämä {n}?|Tuleeko myös {n}?|Entä {n}?|Lähtikö {n} jo?|Onko {n} valmis?|Poistetaanko {n}?|Menikö {n} rikki?
        |Onko se {n} vai {m}?|Tuleeko {n} vai {m}?|{n} vai {m}?|Tämä on {n}, eikö niin?|Siellä on {n}, vai mitä?
        |Kuinka suuri {n} on!|Varo, {n}!|Katso, {n}!|Eläköön {n}!|Taas {n}!|Tässä on {n}!|{n} tuli!|Nyt lähtee {n}!
        |En tiedä, missä {n} on...|Ehkä {n}...|No, {n}...|Jos {n} tulee...|Ja sitten {n}...|Minulla on {n}, {m}...
        |Hei, {v}.|Tässä on {n}, {v}.|Tuleeko {n}, {v}?|Hyvää huomenta, {v}.|{v}, katso tätä.|Tule tänne, {v}.|Oletko siellä, {v}?|Hyvää syntymäpäivää, {v}!
        |{n}, {m} ja pöytä.|Täällä on {n}, {m} ja leipä.|Tämä puuttuu: {n}.|{n}: {m}.|Tänne tuli {n}; {m} ei tullut.|{n} ({m}) on täällä.|{n}, joka on kaikkien, puuttuu.|Kun {n} tulee, soita minulle.|Jos {n} ei ole täällä, lähden.""",
    s="""Kahvia vai teetä?|Kyllä vai ei?|Tuletko vai et?|Tänään vai huomenna?|Onko se iso vai pieni?|Haluatko lähteä ulos vai jäädä kotiin?|Haluatko kahvia vai teetä?|Lihaa vai kalaa?|Jäätkö vai lähdetkö?|Soittiko Pekka vai Paavo?|Maidolla vai ilman?|Mennäänkö kävellen vai autolla?|Vasemmalle vai oikealle?|Avataanko vai tallennetaanko tiedosto?
        |Haluatko tallentaa vai hylätä muutokset?|Tuletko tänään vai huomenna iltapäivällä?|Tiedätkö, mitä kello on?|Tiedätkö, missä avain on?|Voitko kertoa, paljonko se maksaa?|Muistatko, milloin hän tuli?|Voisitko sulkea oven?|Etkö pidä siitä?|Eikö olekin kaunista?|Mutta mitä sinä teet?|Entä sinä?|Entä nyt?|Haluatko jatkaa?|Haluatko varmasti lopettaa?
        |Poistetaanko valittu kohde?|Suljetaanko tallentamatta?|Mitä muuta?|Entä sitten?|Sataako huomenna?|Kuulitko sen?
        |Mitä kello on?|Mikä sinun nimesi on?|Kuka siellä?|Mitä haluat?|Miksi?|Missä?|Milloin?|Miten?|Mitä?|Kuka?|Kuinka vanha olet?|Mitä tapahtui?|Mistä olet kotoisin?|Minne menet noin nopeasti?|Mitä teet tänään iltapäivällä?|Mitä kuuluu?|Miksi ei?
        |Tuletko?|Niinkö?|Ihanko totta?|Oletko varma?|Oletko kunnossa?|Kuuletko minua?|Mennäänkö tänä iltana elokuviin?|Oletko jo syönyt?|Saanko tulla sisään?|Tiesitkö sen?|Haluatko tallentaa muutokset?|Tuletko kanssamme rannalle?|Puhutko englantia?|Onko ketään kotona?|Voitko auttaa minua hetken?
        |Tule tänne!|Tule heti tänne!|Hei!|Näkemiin!|Apua!|Hyvä!|Ei!|Kyllä!|Seis!|Hiljaa!|Kuinka kaunista!|Oikein hyvä!|Mikä yllätys!|Mikä kaunis päivä!|Säikäytit minut!|En voi uskoa sitä!|Kiitos paljon!|Onneksi olkoon!|Hyvää yötä kaikille!|Huomiseen!|Mennään!|Pidä kiirettä!|Anna minun olla!|Siinä se!|Me onnistuimme!|Se on uskomatonta!|Ei missään tapauksessa!|Tietenkin!|Ei ollenkaan!
        |En tiedä...|No...|Siis...|Jos niin sanot...|Saa nähdä...|No, saa nähdä...|En tiedä, mitä sanoa...|Odota hetki...|Ladataan...|Etsitään päivityksiä...|Olipa kerran...|Ja niin edelleen...|En usko...
        |Kyllä, tietysti.|Ei, kiitos.|No, hyvä on.|Hei, odota.|Kyllä.|Ei.|Selvä.|Kiitos.|Hei.|Ole hyvä.""",
)
# Parejas para las preguntas que dan a elegir y las que solo suman, que son sus contrarias.
PARES = {
    "es": ("agua vino|pan queso|rojo azul|Ana Luis|norte sur|abrir cerrar|perros gatos|lunes martes|dentro fuera|arriba abajo",
           "¿Quieres {a} o {b}?|¿Prefieres {a} o {b}?|¿{a} o {b}?|¿Es {a} o es {b}?|¿Será {a} o {b}, abuela?|¿Hay {a} y {b}?|¿Quieres {a} y {b}?"),
    "en": ("water wine|bread cheese|red blue|Anna Luke|north south|open close|dogs cats|Monday Tuesday|inside outside|up down",
           "Do you want {a} or {b}?|Do you prefer {a} or {b}?|{a} or {b}?|Is it {a} or is it {b}?|Will it be {a} or {b}, John?|Is there {a} and {b}?|Do you want {a} and {b}?"),
    "fr": ("eau vin|pain fromage|rouge bleu|Anne Luc|nord sud|ouvrir fermer|chiens chats|lundi mardi|dedans dehors|haut bas",
           "Tu veux {a} ou {b} ?|Vous préférez {a} ou {b} ?|{a} ou {b} ?|C'est {a} ou c'est {b} ?|Ce sera {a} ou {b}, Jean ?|Il y a {a} et {b} ?|Est-ce que tu veux {a} et {b} ?"),
    "de": ("Wasser Wein|Brot Käse|rot blau|Anna Lukas|Norden Süden|öffnen schließen|Hunde Katzen|Montag Dienstag|drinnen draußen|oben unten",
           "Willst du {a} oder {b}?|Möchtest du {a} oder {b}?|{a} oder {b}?|Ist es {a} oder ist es {b}?|Wird es {a} oder {b}, Johann?|Gibt es {a} und {b}?|Willst du {a} und {b}?"),
    "it": ("acqua vino|pane formaggio|rosso blu|Anna Luca|nord sud|aprire chiudere|cani gatti|lunedì martedì|dentro fuori|sopra sotto",
           "Vuoi {a} o {b}?|Preferisci {a} o {b}?|{a} o {b}?|È {a} o è {b}?|Sarà {a} o {b}, Giovanni?|Ci sono {a} e {b}?|Vuoi {a} e {b}?"),
    "pt": ("água vinho|pão queijo|vermelho azul|Ana Lucas|norte sul|abrir fechar|cachorros gatos|segunda terça|dentro fora|acima abaixo",
           "Você quer {a} ou {b}?|Você prefere {a} ou {b}?|{a} ou {b}?|É {a} ou é {b}?|Será {a} ou {b}, João?|Tem {a} e {b}?|Você quer {a} e {b}?"),
    "fi": ("vettä viiniä|leipää juustoa|punainen sininen|Anna Luukas|pohjoinen etelä|avata sulkea|koiria kissoja|maanantai tiistai|sisällä ulkona|ylös alas",
           "Onko se {a} vai {b}?|Haluatko {a} vai {b}?|{a} vai {b}?|Onko se {a} vai onko se {b}?|Tuleeko {a} vai {b}, Juhani?|Onko siellä {a} ja {b}?|Haluatko {a} ja {b}?"),
}
PIEZAS = {"es": ES, "en": EN, "fr": FR, "de": DE, "it": IT, "pt": PT, "fi": FI}


# Preguntas cortas, que son las de los diálogos: ahí la palabra que pregunta puede
# llevar el acento más alto o quedarse sin él. En cada renglón, el comienzo y sus finales.
CORTAS = {
    "es": """¿Qué: es esto|es eso|haces|quieres|pasa|hay|significa|te pasa|hora es|día es hoy|dice|buscas|ves|más|tal|tal estás|has dicho|archivo es|color es|número es|son|vas a hacer|comes|lees|le digo|tiempo hace|idioma habla|tecla pulso|botón es|versión tienes|hacemos|falta|prefieres
¿Quién: es|eres|viene|llama|ha sido|lo sabe|está ahí|habla|falta|gana|es ese|lo dice|quiere más|ha llamado|manda aquí
¿Dónde: está|estás|vives|es|trabajas|lo has visto|vamos|se guarda|hay uno|está el archivo|quedamos|lo pongo|nació
¿Cómo: estás|está|es|te llamas|se llama|se hace|se escribe|lo sabes|va todo|funciona|ha ido|abro un archivo|se dice|llego
¿Cuándo: vienes|es|llega|empieza|sale|termina|vuelves|nos vemos|naciste|lo hiciste|abre
¿Cuánto: cuesta|es|vale|mide|pesa|dura|tiempo queda|falta|te debo|hay
¿Cuántos: son|quieres|hay|años tienes|archivos hay|vienen|días faltan
¿Cuál: es|quieres|prefieres|te gusta|es el problema|es mejor|falta|era
¿Por qué: no|lloras|lo dices|no viene|tardas tanto|te vas|no funciona|sí
¿Para qué: sirve|es|lo quieres|vienes|la usas
¿A quién: buscas|llamas|se lo digo|esperas|ves
¿De quién: es|es esto|hablas|son
¿Con quién: vas|hablas|vienes|vives
¿De dónde: eres|vienes|sale|llamas
¿Adónde: vas|vamos|lleva
¿A qué hora: sales|es|llega|abre|empieza
¿En qué: piensas|piso vives|puedo ayudarle|año estamos
¿Es: correcto|usted|verdad|tuyo|nuevo|aquí|eso|todo
¿Está: seguro|listo|abierto|vacío|ahí|bien
¿Desea: continuar|guardar los cambios|salir|cancelar|abrirlo|eliminarlo
¿Quiere: reiniciar ahora|guardar|continuar|ver más|probar otra vez
¿Tienes: tiempo|hambre|un minuto|las llaves|correo
¿Puedes: venir|ayudarme|oírme|abrir|repetirlo
¿Has: terminado|comido|visto eso|llamado|dormido bien
¿Te: gusta|vas|ayudo|duele|acuerdas
¿Lo: sabes|tienes|ves|quieres|has visto
¿Y: tú|ahora|si llueve|los demás|eso|entonces""",
    "en": """What: is this|is it|is that|are you doing|do you want|do you think|did you say|does it mean|does it do|time is it|day is it|day is today|color is it|happened|happens next|else|now|next|file is this|are they|was that|can I do|would you like|if it fails|if I do|version is it|kind of file|about you|is new|do we need|should I do|makes you say that
What's: new|this|that|your name|the time|wrong|next|the problem|going on|in it|up|for dinner|it called|the password
Who: is it|is there|are you|is that|did this|knows|cares|called|wants more|said that|was it|wrote it|is next|did you see|do you know
Who's: there|that|next|calling|this|coming
Whose: is this|is it|car is that|turn is it|are these
Where: is it|are you|are we|is the file|do you live|did it go|is everybody|are my keys|to|was it|can I find it|do I go from here|did you get that
Where's: the file|my phone|the door|everybody|he now
When: is it|are you coming|does it start|did you arrive|do we leave|was that|can I go|will it end|did it happen
Why: not|me|are you crying|did you go|is it slow|is that|do you ask|now|are you here|would I do that|didn't you call
How: are you|is it|does it work|do you do|do I open it|did it go|can I help|come|about you|about tomorrow|old are you|much is it|much does it cost|many files|many are there|long is it|far is it|often does it run|was the film|do you spell it
Which: one|file is it|one is yours|way is it|one do you want|of these|file do you want to open|is better|day
Is: it you|this right|that all|it new|he there|this yours|it open|there more|it late|everything okay
Are: you sure|you there|you okay|they here|we there yet|you ready|you coming|these yours
Do: you know|you like it|you want to continue|you want to save changes|you see it|we have time|I know you|you mind
Does: it work|he know|it matter|that help|she live here
Did: you see it|it work|you call me|he go|they win|you sleep well
Can: you hear me|I go|you help me|we start|you see it|I come in
Will: it work|you come|he know|you be there|it rain
Have: you finished|you eaten|we met|you seen it|you got a minute
Would: you like to restart now|you like some tea|you mind|that be okay
Should: I go|we wait|I save it|it be open
And: you|now|then what|what about me|why not
Delete: this file|it|all items
Save: changes|this file|before closing""",
    "fr": """Que: fais-tu|veux-tu|dis-tu|voulez-vous|se passe-t-il|faire|cherches-tu|vois-tu|faut-il faire|mange-t-il|signifie ce mot|pensez-vous
Qu'est-ce que: c'est|tu fais|tu veux|ça veut dire|vous dites|tu lis|c'est que ça|vous cherchez|je dois faire|tu as
Qu'est-ce qui: se passe|ne va pas|est arrivé|manque|te fait rire
Qui: est là|êtes-vous|est-ce|a fait ça|appelle|le sait|vient avec nous|parle|a gagné|est-ce qui parle|veut du pain
Où: es-tu|est-il|vas-tu|êtes-vous|est le fichier|est-ce|sont les clés|habitez-vous|allons-nous|est la gare|as-tu mis ça
Quand: viens-tu|est-ce|part le train|commence-t-on|partez-vous|est-il né|finit le film|êtes-vous arrivé
Comment: vas-tu|allez-vous|t'appelles-tu|ça va|ça marche|faire|est-ce|dit-on cela|ouvrir un fichier|le sais-tu|va ta mère
Pourquoi: pas|moi|pleures-tu|partez-vous|est-ce lent|faire ça|tu ris|n'est-il pas là
Combien: ça coûte|êtes-vous|de fichiers|de temps|en voulez-vous|ça fait|de jours reste-t-il|est-ce que je vous dois
Quel: âge as-tu|jour est-ce|est ton nom|est le problème|fichier voulez-vous ouvrir|temps fait-il|dommage|numéro
Quelle: heure est-il|est la date|est ta couleur préférée|porte|idée|est la différence
Quoi: de neuf|d'autre|encore
À quoi: ça sert|penses-tu|joues-tu
À qui: est-ce|le tour|parlez-vous|est ce livre
De quoi: parles-tu|as-tu besoin|s'agit-il
Avec qui: viens-tu|parles-tu|travaillez-vous
D'où: viens-tu|venez-vous|sort-il
Est-ce: correct|que tu viens|que c'est vrai|tout|bien vous
Êtes-vous: sûr|prêt|là|d'accord|français
Voulez-vous: continuer|enregistrer les modifications|du café|essayer|redémarrer maintenant
Pouvez-vous: m'aider|répéter|venir demain|ouvrir la porte
As-tu: fini|mangé|vu ça|le temps|bien dormi
Tu: viens|es là|veux du thé|m'entends|as compris|le savais
C'est: vrai|toi|fini|ici|tout|loin
Et: toi|maintenant|alors|si je veux|les autres|après""",
    "de": """Was: ist das|machst du|willst du|gibt es Neues|bedeutet das|ist los|sagst du|suchst du|siehst du|nun|noch|kostet das|ist passiert|soll ich tun|liest du|fehlt|isst du|heißt das|war das|denkst du
Wer: ist da|ist das|bist du|kommt mit|weiß das|hat das gemacht|ruft an|war es|spricht|will mehr|hat gewonnen
Wo: bist du|ist es|ist die Datei|wohnst du|sind wir|war das|liegt der Schlüssel|arbeiten Sie|steht das|finde ich das
Wie: geht es dir|heißt du|heißen Sie|alt bist du|spät ist es|viel kostet das|viele Dateien|bitte|geht das|war es|lange noch|weit ist es|schreibt man das|öffne ich eine Datei|oft läuft es|kommst du nach Hause
Wann: kommst du|ist das|beginnt es|fährt der Zug|gehst du|war das|bist du geboren|sind wir da
Warum: nicht|weinst du|ich|kommst du nicht|ist es so langsam|fragst du|gehst du|gerade jetzt
Welche: Datei ist es|Datei möchten Sie öffnen|Farbe hat es|Sprache ist das|Taste|Nummer
Welcher: Tag ist heute|Bus fährt|ist besser|Name
Welches: ist es|Jahr haben wir|Buch liest du
Wohin: gehst du|fahren wir|damit
Woher: kommst du|weißt du das|stammt er
Wem: gehört das|sagst du es|hilfst du
Wen: suchst du|meinst du|siehst du
Mit wem: sprichst du|gehst du|arbeitest du
Für wen: ist das|machst du das
Um wie viel Uhr: kommst du|ist es|geht es los
Wofür: ist das|brauchst du das
Ist: das richtig|er da|alles gut|das neu|es spät|das dein Buch|jemand da
Sind: Sie sicher|wir da|sie hier|das alle
Bist: du da|du müde|du fertig|du sicher
Hast: du Zeit|du Hunger|du das gesehen|du geschlafen
Haben: Sie Zeit|wir Brot|Sie noch Fragen
Möchten: Sie fortfahren|Sie die Änderungen speichern|Sie jetzt neu starten|Sie Kaffee
Kannst: du mir helfen|du mich hören|du kommen|du das lesen
Willst: du mit|du Tee|du das wirklich löschen
Darf: ich|ich rein|er das
Kommst: du|du mit|du morgen
Und: du|jetzt|dann|wenn es regnet|die anderen""",
    "it": """Che: cosa vuoi|cosa fai|cosa è|cosa significa|ore sono|giorno è oggi|fai|vuoi|succede|tempo fa|file è|colore è|cosa hai detto|cosa c'è|tasto premo|ne dici|lavoro fa
Cosa: fai|vuoi|è|è questo|succede|dici|cerchi|vedi|c'è|significa|devo fare|leggi|hai detto|manca|mangi
Chi: è|sei|viene|chiama|lo sa|è stato|parla|vince|ha chiamato|è quello|vuole il pane
Dove: sei|è|vai|abiti|siamo|è il file|lavora|lo metto|sono le chiavi|andiamo|si trova|l'hai visto
Come: stai|sta|va|ti chiami|si chiama|si fa|si scrive|funziona|è andata|lo sai|apro un file|mai|si dice
Quando: arrivi|vieni|parti|è|inizia|arriva il treno|torni|finisce il film|ci vediamo|sei nato|apre
Perché: no|piangi|io|lo dici|non viene|è lento|ridi|non funziona|te ne vai
Quale: file vuoi|vuoi|è|preferisci|ti piace|file vuoi aprire|porta|manca
Qual: è|è il problema|è la data|è il tuo nome|è meglio
Quanto: costa|è|manca|pesa|dura|tempo resta|ti devo|vale
Quanti: sono|anni hai|file ci sono|ne vuoi|giorni mancano|siete
Quante: sono|volte|ne vuoi|persone ci sono
A che ora: parte|arrivi|apre|è
Con chi: parli|vai|vivi|vieni
Di chi: è|parli|è questo
Da dove: vieni|chiami|arriva
A cosa: serve|pensi|giochi
È: corretto|vero|tardi|tuo|nuovo|qui|tutto|aperto
Sei: sicuro|pronto|tu|a casa|stanco
Vuoi: continuare|salvare le modifiche|un caffè|venire|riavviare adesso
Puoi: aiutarmi|venire|sentirmi|ripetere|aprire
Hai: finito|mangiato|tempo|visto|dormito bene
Ti: piace|ricordi|aiuto|chiami Anna
Lo: sai|vedi|vuoi|hai visto
E: tu|adesso|allora|se piove|gli altri""",
    "pt": """O que: é isso|é isto|você quer|você faz|foi|aconteceu|acontece|há|significa|você disse|ele quer|falta|você está lendo|eu faço|você quer fazer|tem aqui|mais|você acha
Que: horas são|dia é hoje|arquivo é esse|cor é|isso|tal|tempo faz|número é|tecla eu aperto|bom|música é essa|idade você tem
Quem: é|é você|está aí|chegou|sabe|foi|ligou|fala|ganhou|quer mais|é ele|falta
Onde: está|fica|você mora|está o arquivo|é|estamos|você está|eu coloco|foi isso|tem um|trabalha
Como: vai|você está|é|se chama|funciona|se escreve|foi|abrir um arquivo|você sabe|se faz|está a família|se diz
Quando: você vem|é|começa|chega o trem|foi|termina|abre|você volta|saímos|ele nasceu
Por que: não|você chora|eu|é lento|você não vem|ele foi|isso|não funciona|você diz isso
Por quê: mesmo
Qual: é|é o problema|é a data|arquivo|você quer|é o seu nome|prefere|é melhor|deles|falta
Quais: são|você quer|arquivos|faltam
Quanto: custa|é|falta|pesa|tempo falta|eu devo|vale|dura
Quantos: anos você tem|são|arquivos há|dias faltam|você quer|vieram
Quantas: são|vezes|pessoas há
Para que: serve|é|você quer isso
Com quem: você fala|você mora|ele vai
De quem: é|é isso|você fala
De onde: você é|vem|ele saiu
A que horas: sai|chega|abre|você vem
Cadê: o arquivo|você|minha chave
É: isso|verdade|você|novo|aqui|tarde|correto|tudo
Está: pronto|aí|aberto|bem|certo|vazio
Você: vem|tem certeza|sabe|quer café|viu|está aí|terminou|me ouve
Deseja: continuar|salvar as alterações|sair|reiniciar agora|abrir
Pode: me ajudar|vir|repetir|ser|entrar
Tem: tempo|alguém aí|certeza|mais
Já: acabou|comeu|chegou|viu isso
E: você|agora|se chover|os outros|depois""",
    "fi": """Mitä: kuuluu|sinä teet|haluat|tämä on|se tarkoittaa|sanoit|tapahtui|etsit|näet|nyt|muuta|luet|syöt|täällä on|minun pitää tehdä|kello on
Mikä: tämä on|se on|sinun nimesi on|päivä tänään on|on vikana|on uutta|tiedosto|tuo on|väri se on|puuttuu
Kuka: siellä on|sinä olet|se on|tulee|soitti|tietää|puhuu|voitti|teki tämän|haluaa lisää
Missä: se on|sinä olet|tiedosto on|asut|avaimet ovat|me olemme|olet töissä|se oli|on juna-asema
Miten: menee|se toimii|avaan tiedoston|voit|se meni|tämä tehdään|niin|se kirjoitetaan
Milloin: tulet|se alkaa|juna lähtee|se oli|lähdet|elokuva loppuu|synnyit|nähdään
Miksi: ei|minä|itket|et tule|se on hidas|kysyt|lähdet|juuri nyt
Paljonko: tämä maksaa|kello on|se painaa|niitä on|olen velkaa
Montako: tiedostoa|niitä on|päivää jäljellä|haluat
Kuinka: vanha olet|paljon se maksaa|kaukana se on|monta|kauan vielä|voit
Minkä: tiedoston haluat avata|värin haluat|ikäinen olet
Kenen: tämä on|vuoro on|auto tuo on|kanssa menet
Kenelle: tämä on|soitat|puhut
Mistä: tulet|puhut|tiedät|se johtuu|olet kotoisin
Minne: menet|matka|me menemme
Mihin: aikaan tulet|se jäi|menet
Onko: tämä oikein|se uusi|siellä ketään|kaikki hyvin|se totta|kiire|se auki
Oletko: varma|siellä|valmis|väsynyt|kotona
Haluatko: jatkaa|tallentaa muutokset|kahvia|käynnistää uudelleen nyt|tulla mukaan
Voitko: auttaa minua|tulla|toistaa|kuulla minut|avata
Tuletko: sinä|mukaan|huomenna|kotiin
Pidätkö: siitä|kahvista|minusta
Entä: sinä|nyt|jos sataa|muut
Ja: sinä|sitten|nyt""",
}


def cortas(idioma):
    """Las preguntas cortas, ya completas."""
    abre, hueco = idioma.startswith("es"), " " if idioma == "fr-FR" else ""
    for l in CORTAS[idioma[:2]].split("\n"):
        ini, fines = l.split(":", 1)
        if abre and not ini.startswith("¿"): ini = "¿" + ini
        for f in fines.split("|"): yield f"{ini} {f.strip()}{hueco}?"


def frases(idioma, textos=(), n=1700, cambiadas=900):
    r = random.Random(11); D = PIEZAS[idioma[:2]]
    lista = lambda k: [x.strip() for x in D[k].split("|") if x.strip()]
    N, V, P = lista("n"), lista("v"), lista("p")
    if idioma == "es-MX": N = [x.replace("coche", "carro").replace("Madrid", "Puebla") for x in N]
    mayus = lambda t: t[0].upper() + t[1:] if t[0].isalpha() else t[0] + t[1].upper() + t[2:] if t[0] in "¿¡" else t
    salen = dict.fromkeys(lista("s"))
    parejas, moldes = PARES[idioma[:2]]
    for f in moldes.split("|"):
        for a, b in map(str.split, parejas.split("|")): salen[mayus(f.format(a=a, b=b))] = None
    while len(salen) < n:
        a, b = r.sample(N, 2)
        salen[mayus(r.choice(P).format(n=a, m=b, v=r.choice(V)))] = None
    # Frases corrientes con otro final: así la melodía depende del signo y no de estas palabras.
    cortas = [t[:-1] for t in dict.fromkeys(x.strip() for x in textos) if t.endswith(".") and 2 <= len(t.split()) <= 11 and not set(t[:-1]) & set("?!:;…()\"«».") and not t.isupper()]
    r.shuffle(cortas); abre = idioma.startswith("es"); hueco = " " if idioma == "fr-FR" else ""
    for k, t in enumerate(cortas[:cambiadas]):
        signo = "?!?!?.!?…;"[k % 10]
        if signo == ".": salen[t + "."] = None
        elif signo == "…": salen[t + "..."] = None
        elif signo == ";": salen[t + "; " + r.choice(cortas) + "."] = None
        else: salen[("¿" if signo == "?" else "¡") * abre + t + hueco + signo] = None
    return list(salen)


if __name__ == "__main__":
    solo = "--cortas" in sys.argv
    if solo: sys.argv.remove("--cortas")
    T = open(sys.argv[3], encoding="utf-8").read().split("\n") if len(sys.argv) > 3 else []
    L = list(cortas(sys.argv[1])) + ([] if solo else frases(sys.argv[1], T))
    open(sys.argv[2], "w", encoding="utf-8", newline="\n").write("\n".join(L) + "\n")
    print(f"{sys.argv[1]}: {len(L)} frases")
