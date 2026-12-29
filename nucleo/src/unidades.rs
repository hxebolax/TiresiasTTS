//! Unidades de medida: «80 m²», «120 km/h», «5 kWh», «0,5 µg», «20 €/m²».
//!
//! Cada fila lleva las abreviaturas y, por idiomas, el nombre en singular y en
//! plural («metro/metros»), con «/f» si es femenino. En portugués, «br~pt» si
//! no se dice igual en Brasil y en Portugal. Una abreviatura con `=` delante
//! solo vale escrita así («mA» no es «MA»); con `!`, además, solo si el número
//! lleva decimales o viene tras «de»: «5 A» puede ser un piso, «1,5 A» no.

/// Orden de las columnas.
const IDIOMAS: [&str; 10] = ["es", "gl", "ca", "pt", "it", "fr", "de", "en", "eu", "fi"];

// En catalán, «mil·límetre» se escribe aquí «mil límetre»: suena igual y evita
// que el punto volado se nombre.
#[rustfmt::skip]
const FILAS: &[(&str, &str)] = &[
    // Longitud y superficie.
    ("km", "kilómetro/kilómetros|quilómetro/quilómetros|quilòmetre/quilòmetres|quilômetro/quilômetros~quilómetro/quilómetros|chilometro/chilometri|kilomètre/kilomètres|Kilometer/Kilometer|kilometer/kilometers|kilometro|kilometri/kilometriä"),
    ("hm", "hectómetro/hectómetros|hectómetro/hectómetros|hectòmetre/hectòmetres|hectômetro/hectômetros~hectómetro/hectómetros|ettometro/ettometri|hectomètre/hectomètres|Hektometer/Hektometer|hectometer/hectometers|hektometro|hehtometri/hehtometriä"),
    ("m", "metro/metros|metro/metros|metre/metres|metro/metros|metro/metri|mètre/mètres|Meter/Meter|meter/meters|metro|metri/metriä"),
    ("dm", "decímetro/decímetros|decímetro/decímetros|decímetre/decímetres|decímetro/decímetros|decimetro/decimetri|décimètre/décimètres|Dezimeter/Dezimeter|decimeter/decimeters|dezimetro|desimetri/desimetriä"),
    ("cm", "centímetro/centímetros|centímetro/centímetros|centímetre/centímetres|centímetro/centímetros|centimetro/centimetri|centimètre/centimètres|Zentimeter/Zentimeter|centimeter/centimeters|zentimetro|senttimetri/senttimetriä"),
    ("mm", "milímetro/milímetros|milímetro/milímetros|mil límetre/mil límetres|milímetro/milímetros|millimetro/millimetri|millimètre/millimètres|Millimeter/Millimeter|millimeter/millimeters|milimetro|millimetri/millimetriä"),
    ("=µm =um", "micrómetro/micrómetros|micrómetro/micrómetros|micròmetre/micròmetres|micrômetro/micrômetros~micrómetro/micrómetros|micrometro/micrometri|micromètre/micromètres|Mikrometer/Mikrometer|micrometer/micrometers|mikrometro|mikrometri/mikrometriä"),
    ("=nm", "nanómetro/nanómetros|nanómetro/nanómetros|nanòmetre/nanòmetres|nanômetro/nanômetros~nanómetro/nanómetros|nanometro/nanometri|nanomètre/nanomètres|Nanometer/Nanometer|nanometer/nanometers|nanometro|nanometri/nanometriä"),
    ("=ha", "hectárea/hectáreas/f|hectárea/hectáreas/f|hectàrea/hectàrees/f|hectare/hectares|ettaro/ettari|hectare/hectares|Hektar/Hektar|hectare/hectares|hektarea|hehtaari/hehtaaria"),
    ("=mi", "milla/millas/f|milla/millas/f|milla/milles/f|milha/milhas/f|miglio/miglia|mille/milles|Meile/Meilen/f|mile/miles|milia|maili/mailia"),
    ("=ft", "pie/pies|pé/pés|peu/peus|pé/pés|piede/piedi|pied/pieds|Fuß/Fuß|foot/feet|oin|jalka/jalkaa"),
    ("=yd =yds", "yarda/yardas/f|iarda/iardas/f|iarda/iardes/f|jarda/jardas/f|iarda/iarde/f|yard/yards|Yard/Yards|yard/yards|yarda|jaardi/jaardia"),
    ("in.", "|||||||inch/inches||"),
    // Peso.
    ("kg", "kilogramo/kilogramos|quilogramo/quilogramos|quilogram/quilograms|quilograma/quilogramas|chilogrammo/chilogrammi|kilogramme/kilogrammes|Kilogramm/Kilogramm|kilogram/kilograms|kilogramo|kilogramma/kilogrammaa"),
    ("g", "gramo/gramos|gramo/gramos|gram/grams|grama/gramas|grammo/grammi|gramme/grammes|Gramm/Gramm|gram/grams|gramo|gramma/grammaa"),
    ("mg", "miligramo/miligramos|miligramo/miligramos|mil ligram/mil ligrams|miligrama/miligramas|milligrammo/milligrammi|milligramme/milligrammes|Milligramm/Milligramm|milligram/milligrams|miligramo|milligramma/milligrammaa"),
    ("=µg =ug =mcg", "microgramo/microgramos|microgramo/microgramos|microgram/micrograms|micrograma/microgramas|microgrammo/microgrammi|microgramme/microgrammes|Mikrogramm/Mikrogramm|microgram/micrograms|mikrogramo|mikrogramma/mikrogrammaa"),
    ("=ng", "nanogramo/nanogramos|nanogramo/nanogramos|nanogram/nanograms|nanograma/nanogramas|nanogrammo/nanogrammi|nanogramme/nanogrammes|Nanogramm/Nanogramm|nanogram/nanograms|nanogramo|nanogramma/nanogrammaa"),
    ("=t", "tonelada/toneladas/f|tonelada/toneladas/f|tona/tones/f|tonelada/toneladas/f|tonnellata/tonnellate/f|tonne/tonnes/f|Tonne/Tonnen/f|ton/tons|tona|tonni/tonnia"),
    ("=lb =lbs", "libra/libras/f|libra/libras/f|lliura/lliures/f|libra/libras/f|libbra/libbre/f|livre/livres/f|Pfund/Pfund|pound/pounds|libera|pauna/paunaa"),
    ("=oz", "onza/onzas/f|onza/onzas/f|unça/unces/f|onça/onças/f|oncia/once/f|once/onces/f|Unze/Unzen/f|ounce/ounces|ontza|unssi/unssia"),
    // Capacidad.
    ("=l =L", "litro/litros|litro/litros|litre/litres|litro/litros|litro/litri|litre/litres|Liter/Liter|liter/liters|litro|litra/litraa"),
    ("=hl =hL", "hectolitro/hectolitros|hectolitro/hectolitros|hectolitre/hectolitres|hectolitro/hectolitros|ettolitro/ettolitri|hectolitre/hectolitres|Hektoliter/Hektoliter|hectoliter/hectoliters|hektolitro|hehtolitra/hehtolitraa"),
    ("=dl =dL", "decilitro/decilitros|decilitro/decilitros|decilitre/decilitres|decilitro/decilitros|decilitro/decilitri|décilitre/décilitres|Deziliter/Deziliter|deciliter/deciliters|dezilitro|desilitra/desilitraa"),
    ("=cl =cL", "centilitro/centilitros|centilitro/centilitros|centilitre/centilitres|centilitro/centilitros|centilitro/centilitri|centilitre/centilitres|Zentiliter/Zentiliter|centiliter/centiliters|zentilitro|senttilitra/senttilitraa"),
    ("ml", "mililitro/mililitros|mililitro/mililitros|mil lilitre/mil lilitres|mililitro/mililitros|millilitro/millilitri|millilitre/millilitres|Milliliter/Milliliter|milliliter/milliliters|mililitro|millilitra/millilitraa"),
    ("=µl =µL =ul", "microlitro/microlitros|microlitro/microlitros|microlitre/microlitres|microlitro/microlitros|microlitro/microlitri|microlitre/microlitres|Mikroliter/Mikroliter|microliter/microliters|mikrolitro|mikrolitra/mikrolitraa"),
    // Tiempo.
    ("h", "hora/horas/f|hora/horas/f|hora/hores/f|hora/horas/f|ora/ore/f|heure/heures/f|Stunde/Stunden/f|hour/hours|ordu|tunti/tuntia"),
    ("=hr =hrs =Hrs", "hora/horas/f|hora/horas/f|hora/hores/f|hora/horas/f|ora/ore/f|heure/heures/f|Stunde/Stunden/f|hour/hours|ordu|tunti/tuntia"),
    ("min", "minuto/minutos|minuto/minutos|minut/minuts|minuto/minutos|minuto/minuti|minute/minutes/f|Minute/Minuten/f|minute/minutes|minutu|minuutti/minuuttia"),
    ("=mins", "minuto/minutos|minuto/minutos|minut/minuts|minuto/minutos|minuto/minuti|minute/minutes/f|Minute/Minuten/f|minute/minutes|minutu|minuutti/minuuttia"),
    ("s =sec =secs =seg =sek", "segundo/segundos|segundo/segundos|segon/segons|segundo/segundos|secondo/secondi|seconde/secondes/f|Sekunde/Sekunden/f|second/seconds|segundo|sekunti/sekuntia"),
    ("ms", "milisegundo/milisegundos|milisegundo/milisegundos|mil lisegon/mil lisegons|milissegundo/milissegundos|millisecondo/millisecondi|milliseconde/millisecondes/f|Millisekunde/Millisekunden/f|millisecond/milliseconds|milisegundo|millisekunti/millisekuntia"),
    ("=µs =us", "microsegundo/microsegundos|microsegundo/microsegundos|microsegon/microsegons|microssegundo/microssegundos|microsecondo/microsecondi|microseconde/microsecondes/f|Mikrosekunde/Mikrosekunden/f|microsecond/microseconds|mikrosegundo|mikrosekunti/mikrosekuntia"),
    ("=ns", "nanosegundo/nanosegundos|nanosegundo/nanosegundos|nanosegon/nanosegons|nanossegundo/nanossegundos|nanosecondo/nanosecondi|nanoseconde/nanosecondes/f|Nanosekunde/Nanosekunden/f|nanosecond/nanoseconds|nanosegundo|nanosekunti/nanosekuntia"),
    // Datos.
    ("kb ko kt", "kilobyte/kilobytes|kilobyte/kilobytes|quilobyte/quilobytes|quilobyte/quilobytes|kilobyte/kilobyte|kilo-octet/kilo-octets|Kilobyte/Kilobyte|kilobyte/kilobytes|kilobyte|kilotavu/kilotavua"),
    ("mos mo", "|||||||month/months||"),
    ("mb mo =Mt", "megabyte/megabytes|megabyte/megabytes|megabyte/megabytes|megabyte/megabytes|megabyte/megabyte|méga-octet/méga-octets|Megabyte/Megabyte|megabyte/megabytes|megabyte|megatavu/megatavua"),
    ("gb go gt", "gigabyte/gigabytes|gigabyte/gigabytes|gigabyte/gigabytes|gigabyte/gigabytes|gigabyte/gigabyte|giga-octet/giga-octets|Gigabyte/Gigabyte|gigabyte/gigabytes|gigabyte|gigatavu/gigatavua"),
    ("tb =To =Tt", "terabyte/terabytes|terabyte/terabytes|terabyte/terabytes|terabyte/terabytes|terabyte/terabyte|téra-octet/téra-octets|Terabyte/Terabyte|terabyte/terabytes|terabyte|teratavu/teratavua"),
    ("=PB =Po", "petabyte/petabytes|petabyte/petabytes|petabyte/petabytes|petabyte/petabytes|petabyte/petabyte|péta-octet/péta-octets|Petabyte/Petabyte|petabyte/petabytes|petabyte|petatavu/petatavua"),
    ("=KiB =kiB =Kio", "kibibyte/kibibytes|kibibyte/kibibytes|kibibyte/kibibytes|kibibyte/kibibytes|kibibyte/kibibyte|kibi-octet/kibi-octets|Kibibyte/Kibibyte|kibibyte/kibibytes|kibibyte|kibitavu/kibitavua"),
    ("=MiB =Mio", "mebibyte/mebibytes|mebibyte/mebibytes|mebibyte/mebibytes|mebibyte/mebibytes|mebibyte/mebibyte|mébi-octet/mébi-octets|Mebibyte/Mebibyte|mebibyte/mebibytes|mebibyte|mebitavu/mebitavua"),
    ("=GiB =Gio", "gibibyte/gibibytes|gibibyte/gibibytes|gibibyte/gibibytes|gibibyte/gibibytes|gibibyte/gibibyte|gibi-octet/gibi-octets|Gibibyte/Gibibyte|gibibyte/gibibytes|gibibyte|gibitavu/gibitavua"),
    ("=TiB =Tio", "tebibyte/tebibytes|tebibyte/tebibytes|tebibyte/tebibytes|tebibyte/tebibytes|tebibyte/tebibyte|tébi-octet/tébi-octets|Tebibyte/Tebibyte|tebibyte/tebibytes|tebibyte|tebitavu/tebitavua"),
    ("=kbit =Kbit", "kilobit/kilobits|kilobit/kilobits|quilobit/quilobits|quilobit/quilobits|kilobit/kilobit|kilobit/kilobits|Kilobit/Kilobit|kilobit/kilobits|kilobit|kilobitti/kilobittiä"),
    ("=Mbit", "megabit/megabits|megabit/megabits|megabit/megabits|megabit/megabits|megabit/megabit|mégabit/mégabits|Megabit/Megabit|megabit/megabits|megabit|megabitti/megabittiä"),
    ("=Gbit", "gigabit/gigabits|gigabit/gigabits|gigabit/gigabits|gigabit/gigabits|gigabit/gigabit|gigabit/gigabits|Gigabit/Gigabit|gigabit/gigabits|gigabit|gigabitti/gigabittiä"),
    // Electricidad, energía y fuerza.
    ("hz", "hercio/hercios|hercio/hercios|hertz/hertz|hertz/hertz|hertz/hertz|hertz/hertz|Hertz/Hertz|hertz/hertz|hertz|hertsi/hertsiä"),
    ("khz", "kilohercio/kilohercios|quilohercio/quilohercios|quilohertz/quilohertz|quilohertz/quilohertz|chilohertz/chilohertz|kilohertz/kilohertz|Kilohertz/Kilohertz|kilohertz/kilohertz|kilohertz|kilohertsi/kilohertsiä"),
    ("mhz", "megahercio/megahercios|megahercio/megahercios|megahertz/megahertz|megahertz/megahertz|megahertz/megahertz|mégahertz/mégahertz|Megahertz/Megahertz|megahertz/megahertz|megahertz|megahertsi/megahertsiä"),
    ("ghz", "gigahercio/gigahercios|gigahercio/gigahercios|gigahertz/gigahertz|gigahertz/gigahertz|gigahertz/gigahertz|gigahertz/gigahertz|Gigahertz/Gigahertz|gigahertz/gigahertz|gigahertz|gigahertsi/gigahertsiä"),
    ("=W w", "vatio/vatios|vatio/vatios|watt/watts|watt/watts|watt/watt|watt/watts|Watt/Watt|watt/watts|watt|watti/wattia"),
    ("=mW", "milivatio/milivatios|milivatio/milivatios|mil liwatt/mil liwatts|miliwatt/miliwatts|milliwatt/milliwatt|milliwatt/milliwatts|Milliwatt/Milliwatt|milliwatt/milliwatts|miliwatt|milliwatti/milliwattia"),
    ("kw", "kilovatio/kilovatios|quilovatio/quilovatios|quilowatt/quilowatts|quilowatt/quilowatts|chilowatt/chilowatt|kilowatt/kilowatts|Kilowatt/Kilowatt|kilowatt/kilowatts|kilowatt|kilowatti/kilowattia"),
    ("mw", "megavatio/megavatios|megavatio/megavatios|megawatt/megawatts|megawatt/megawatts|megawatt/megawatt|mégawatt/mégawatts|Megawatt/Megawatt|megawatt/megawatts|megawatt|megawatti/megawattia"),
    ("gw", "gigavatio/gigavatios|gigavatio/gigavatios|gigawatt/gigawatts|gigawatt/gigawatts|gigawatt/gigawatt|gigawatt/gigawatts|Gigawatt/Gigawatt|gigawatt/gigawatts|gigawatt|gigawatti/gigawattia"),
    ("wh", "vatio hora/vatios hora|vatio hora/vatios hora|watt hora/watts hora|watt-hora/watts-hora|wattora/wattora|wattheure/wattheures|Wattstunde/Wattstunden/f|watt hour/watt hours|watt ordu|wattitunti/wattituntia"),
    ("kwh", "kilovatio hora/kilovatios hora|quilovatio hora/quilovatios hora|quilowatt hora/quilowatts hora|quilowatt-hora/quilowatts-hora|chilowattora/chilowattora|kilowattheure/kilowattheures|Kilowattstunde/Kilowattstunden/f|kilowatt hour/kilowatt hours|kilowatt ordu|kilowattitunti/kilowattituntia"),
    ("mwh", "megavatio hora/megavatios hora|megavatio hora/megavatios hora|megawatt hora/megawatts hora|megawatt-hora/megawatts-hora|megawattora/megawattora|mégawattheure/mégawattheures|Megawattstunde/Megawattstunden/f|megawatt hour/megawatt hours|megawatt ordu|megawattitunti/megawattituntia"),
    ("gwh", "gigavatio hora/gigavatios hora|gigavatio hora/gigavatios hora|gigawatt hora/gigawatts hora|gigawatt-hora/gigawatts-hora|gigawattora/gigawattora|gigawattheure/gigawattheures|Gigawattstunde/Gigawattstunden/f|gigawatt hour/gigawatt hours|gigawatt ordu|gigawattitunti/gigawattituntia"),
    ("=V =v", "voltio/voltios|voltio/voltios|volt/volts|volt/volts|volt/volt|volt/volts|Volt/Volt|volt/volts|volt|voltti/volttia"),
    ("=mV", "milivoltio/milivoltios|milivoltio/milivoltios|mil livolt/mil livolts|milivolt/milivolts|millivolt/millivolt|millivolt/millivolts|Millivolt/Millivolt|millivolt/millivolts|milivolt|millivoltti/millivolttia"),
    ("=kV =KV", "kilovoltio/kilovoltios|quilovoltio/quilovoltios|quilovolt/quilovolts|quilovolt/quilovolts|chilovolt/chilovolt|kilovolt/kilovolts|Kilovolt/Kilovolt|kilovolt/kilovolts|kilovolt|kilovoltti/kilovolttia"),
    ("!A", "amperio/amperios|amperio/amperios|ampere/amperes|ampere/amperes|ampere/ampere|ampère/ampères|Ampere/Ampere|amp/amps|ampere|ampeeri/ampeeria"),
    ("=mA", "miliamperio/miliamperios|miliamperio/miliamperios|mil liampere/mil liamperes|miliampere/miliamperes|milliampere/milliampere|milliampère/milliampères|Milliampere/Milliampere|milliamp/milliamps|miliampere|milliampeeri/milliampeeria"),
    ("=Ah", "amperio hora/amperios hora|amperio hora/amperios hora|ampere hora/amperes hora|ampere-hora/amperes-hora|amperora/amperora|ampèreheure/ampèreheures|Amperestunde/Amperestunden/f|amp hour/amp hours|ampere ordu|ampeeritunti/ampeerituntia"),
    ("mah", "miliamperio hora/miliamperios hora|miliamperio hora/miliamperios hora|mil liampere hora/mil liamperes hora|miliampere-hora/miliamperes-hora|milliamperora/milliamperora|milliampèreheure/milliampèreheures|Milliamperestunde/Milliamperestunden/f|milliamp hour/milliamp hours|miliampere ordu|milliampeeritunti/milliampeerituntia"),
    ("=Ω", "ohmio/ohmios|ohmio/ohmios|ohm/ohms|ohm/ohms|ohm/ohm|ohm/ohms|Ohm/Ohm|ohm/ohms|ohm|ohmi/ohmia"),
    ("=kΩ =KΩ", "kiloohmio/kiloohmios|quiloohmio/quiloohmios|quiloohm/quiloohms|quilo-ohm/quilo-ohms|chiloohm/chiloohm|kilo-ohm/kilo-ohms|Kiloohm/Kiloohm|kilohm/kilohms|kiloohm|kilo-ohmi/kilo-ohmia"),
    ("=MΩ", "megaohmio/megaohmios|megaohmio/megaohmios|megaohm/megaohms|mega-ohm/mega-ohms|megaohm/megaohm|mégaohm/mégaohms|Megaohm/Megaohm|megohm/megohms|megaohm|megaohmi/megaohmia"),
    ("!J", "julio/julios|xulio/xulios|joule/joules|joule/joules|joule/joule|joule/joules|Joule/Joule|joule/joules|joule|joule/joulea"),
    ("=kJ =KJ", "kilojulio/kilojulios|quiloxulio/quiloxulios|quilojoule/quilojoules|quilojoule/quilojoules|chilojoule/chilojoule|kilojoule/kilojoules|Kilojoule/Kilojoule|kilojoule/kilojoules|kilojoule|kilojoule/kilojoulea"),
    ("=cal", "caloría/calorías/f|caloría/calorías/f|caloria/calories/f|caloria/calorias/f|caloria/calorie/f|calorie/calories/f|Kalorie/Kalorien/f|calorie/calories|kaloria|kalori/kaloria"),
    ("kcal", "kilocaloría/kilocalorías/f|quilocaloría/quilocalorías/f|quilocaloria/quilocalories/f|quilocaloria/quilocalorias/f|chilocaloria/chilocalorie/f|kilocalorie/kilocalories/f|Kilokalorie/Kilokalorien/f|kilocalorie/kilocalories|kilokaloria|kilokalori/kilokaloria"),
    ("!N", "newton/newtons|newton/newtons|newton/newtons|newton/newtons|newton/newton|newton/newtons|Newton/Newton|newton/newtons|newton|newton/newtonia"),
    ("=Nm", "newton metro/newtons metro|newton metro/newtons metro|newton metre/newtons metre|newton-metro/newtons-metro|newton metro/newton metro|newton-mètre/newtons-mètres|Newtonmeter/Newtonmeter|newton meter/newton meters|newton metro|newtonmetri/newtonmetriä"),
    ("=kN", "kilonewton/kilonewtons|quilonewton/quilonewtons|quilonewton/quilonewtons|quilonewton/quilonewtons|chilonewton/chilonewton|kilonewton/kilonewtons|Kilonewton/Kilonewton|kilonewton/kilonewtons|kilonewton|kilonewton/kilonewtonia"),
    ("=Pa", "pascal/pascales|pascal/pascais|pascal/pascals|pascal/pascais|pascal/pascal|pascal/pascals|Pascal/Pascal|pascal/pascals|pascal|pascal/pascalia"),
    ("=hPa", "hectopascal/hectopascales|hectopascal/hectopascais|hectopascal/hectopascals|hectopascal/hectopascais|ettopascal/ettopascal|hectopascal/hectopascals|Hektopascal/Hektopascal|hectopascal/hectopascals|hektopascal|hehtopascal/hehtopascalia"),
    ("=kPa =KPa", "kilopascal/kilopascales|quilopascal/quilopascais|quilopascal/quilopascals|quilopascal/quilopascais|chilopascal/chilopascal|kilopascal/kilopascals|Kilopascal/Kilopascal|kilopascal/kilopascals|kilopascal|kilopascal/kilopascalia"),
    ("=MPa", "megapascal/megapascales|megapascal/megapascais|megapascal/megapascals|megapascal/megapascais|megapascal/megapascal|mégapascal/mégapascals|Megapascal/Megapascal|megapascal/megapascals|megapascal|megapascal/megapascalia"),
    ("=bar", "bar/bares|bar/bares|bar/bars|bar/bars|bar/bar|bar/bars|Bar/Bar|bar/bars|bar|baari/baaria"),
    ("=mbar", "milibar/milibares|milibar/milibares|mil libar/mil libars|milibar/milibars|millibar/millibar|millibar/millibars|Millibar/Millibar|millibar/millibars|milibar|millibaari/millibaaria"),
    ("=mmHg", "milímetro de mercurio/milímetros de mercurio|milímetro de mercurio/milímetros de mercurio|mil límetre de mercuri/mil límetres de mercuri|milímetro de mercúrio/milímetros de mercúrio|millimetro di mercurio/millimetri di mercurio|millimètre de mercure/millimètres de mercure|Millimeter Quecksilbersäule/Millimeter Quecksilbersäule|millimeter of mercury/millimeters of mercury|merkurio milimetro|elohopeamillimetri/elohopeamillimetriä"),
    // Cosas que se cuentan: «3 uds.», «5 pzas.», «2 Stk.», «6 mo.», «2 tsp».
    ("ud uds", "unidad/unidades/f|unidade/unidades/f||||||||"),
    ("unid unids und unds", "|||unidade/unidades/f||||||"),
    ("pza pzas", "pieza/piezas/f|||||||||"),
    ("pcs", "pieza/piezas/f|peza/pezas/f|peça/peces/f|peça/peças/f|pezzo/pezzi|pièce/pièces/f|Stück/Stück|piece/pieces|pieza|kappale/kappaletta"),
    ("pz", "||||pezzo/pezzi|||||"),
    ("stk stck", "||||||Stück/Stück|||"),
    ("hab", "habitante/habitantes|habitante/habitantes|habitant/habitants|habitante/habitantes||habitant/habitants||||"),
    ("ab", "||||abitante/abitanti|||||"),
    ("einw", "||||||Einwohner/Einwohner|||"),
    ("biz", "||||||||biztanle|"),
    ("tsp", "|||||||teaspoon/teaspoons||"),
    ("tbsp", "|||||||tablespoon/tablespoons||"),
    ("doz", "|||||||dozen/dozen||"),
    // Sonido, luz e imagen.
    ("db =dBA", "decibelio/decibelios|decibelio/decibelios|decibel/decibels|decibel/decibéis|decibel/decibel|décibel/décibels|Dezibel/Dezibel|decibel/decibels|dezibel|desibeli/desibeliä"),
    ("=lm", "lumen/lúmenes|lumen/lumens|lumen/lúmens|lúmen/lúmens|lumen/lumen|lumen/lumens|Lumen/Lumen|lumen/lumens|lumen|lumen/lumenia"),
    ("=lx", "lux/lux|lux/lux|lux/lux|lux/lux|lux/lux|lux/lux|Lux/Lux|lux/lux|lux|luksi/luksia"),
    ("px", "píxel/píxeles|píxel/píxeles|píxel/píxels|pixel/pixels~píxel/píxeis|pixel/pixel|pixel/pixels|Pixel/Pixel|pixel/pixels|pixel|pikseli/pikseliä"),
    ("=Mpx =MPx =Mpíxeles", "megapíxel/megapíxeles|megapíxel/megapíxeles|megapíxel/megapíxels|megapixel/megapixels~megapíxel/megapíxeis|megapixel/megapixel|mégapixel/mégapixels|Megapixel/Megapixel|megapixel/megapixels|megapixel|megapikseli/megapikseliä"),
    // Coches.
    ("!CV !cv", "caballo/caballos|cabalo/cabalos|cavall/cavalls|cavalo/cavalos|cavallo/cavalli|cheval/chevaux||||"),
    ("=hp =HP", "caballo/caballos|cabalo/cabalos|cavall/cavalls|cavalo/cavalos|cavallo/cavalli|cheval/chevaux|PS/PS|horsepower/horsepower|zaldi|hevosvoima/hevosvoimaa"),
    // Temperatura.
    ("°c ºc", "grado centígrado/grados centígrados|grao centígrado/graos centígrados|grau Celsius/graus Celsius|grau Celsius/graus Celsius|grado centigrado/gradi centigradi|degré Celsius/degrés Celsius|Grad Celsius/Grad Celsius|degree Celsius/degrees Celsius|gradu zentigradu|celsiusaste/celsiusastetta"),
    ("°f ºf", "grado Fahrenheit/grados Fahrenheit|grao Fahrenheit/graos Fahrenheit|grau Fahrenheit/graus Fahrenheit|grau Fahrenheit/graus Fahrenheit|grado Fahrenheit/gradi Fahrenheit|degré Fahrenheit/degrés Fahrenheit|Grad Fahrenheit/Grad Fahrenheit|degree Fahrenheit/degrees Fahrenheit|gradu Fahrenheit|fahrenheitaste/fahrenheitastetta"),
    // Química.
    ("=mol", "mol/moles|mol/moles|mol/mols|mol/mols|mole/moli|mole/moles|Mol/Mol|mole/moles|mol|mooli/moolia"),
    ("=mmol", "milimol/milimoles|milimol/milimoles|mil limol/mil limols|milimol/milimols|millimole/millimoli|millimole/millimoles|Millimol/Millimol|millimole/millimoles|milimol|millimooli/millimoolia"),
    // Lo que va por minuto, por segundo o por pulgada. «Ppm» se queda en letras
    // en español: también son palabras y pulsaciones por minuto.
    ("rpm", "revolución por minuto/revoluciones por minuto/f|revolución por minuto/revolucións por minuto/f|revolució per minut/revolucions per minut/f|rotação por minuto/rotações por minuto/f|giro al minuto/giri al minuto|tour par minute/tours par minute|Umdrehung pro Minute/Umdrehungen pro Minute/f|revolution per minute/revolutions per minute|bira minutuko|kierros minuutissa/kierrosta minuutissa"),
    ("=bpm =lpm", "pulsación por minuto/pulsaciones por minuto/f|pulsación por minuto/pulsacións por minuto/f|pulsació per minut/pulsacions per minut/f|batimento por minuto/batimentos por minuto|battito al minuto/battiti al minuto|battement par minute/battements par minute|Schlag pro Minute/Schläge pro Minute|beat per minute/beats per minute|taupada minutuko|lyönti minuutissa/lyöntiä minuutissa"),
    ("=fps", "fotograma por segundo/fotogramas por segundo|fotograma por segundo/fotogramas por segundo|fotograma per segon/fotogrames per segon|quadro por segundo/quadros por segundo~fotograma por segundo/fotogramas por segundo|fotogramma al secondo/fotogrammi al secondo|image par seconde/images par seconde/f|Bild pro Sekunde/Bilder pro Sekunde|frame per second/frames per second|fotograma segundoko|kuva sekunnissa/kuvaa sekunnissa"),
    ("=ppm", "||||parte per milione/parti per milione/f|partie par million/parties par million/f|Teil pro Million/Teile pro Million|part per million/parts per million|milioiko parte|miljoonasosa/miljoonasosaa"),
    ("=dpi =ppp =ppi", "punto por pulgada/puntos por pulgada|punto por polgada/puntos por polgada|punt per polzada/punts per polzada|ponto por polegada/pontos por polegada|punto per pollice/punti per pollice|point par pouce/points par pouce|Punkt pro Zoll/Punkte pro Zoll|dot per inch/dots per inch|puntu hazbeteko|piste tuumalla/pistettä tuumalla"),
    ("=mph", "milla por hora/millas por hora/f|milla por hora/millas por hora/f|milla per hora/milles per hora/f|milha por hora/milhas por hora/f|miglio all'ora/miglia all'ora|mille par heure/milles par heure|Meile pro Stunde/Meilen pro Stunde/f|mile per hour/miles per hour|milia orduko|maili tunnissa/mailia tunnissa"),
    ("=kbps =Kbps", "kilobit por segundo/kilobits por segundo|kilobit por segundo/kilobits por segundo|quilobit per segon/quilobits per segon|quilobit por segundo/quilobits por segundo|kilobit al secondo/kilobit al secondo|kilobit par seconde/kilobits par seconde|Kilobit pro Sekunde/Kilobit pro Sekunde|kilobit per second/kilobits per second|kilobit segundoko|kilobitti sekunnissa/kilobittiä sekunnissa"),
    ("=Mbps =mbps", "megabit por segundo/megabits por segundo|megabit por segundo/megabits por segundo|megabit per segon/megabits per segon|megabit por segundo/megabits por segundo|megabit al secondo/megabit al secondo|mégabit par seconde/mégabits par seconde|Megabit pro Sekunde/Megabit pro Sekunde|megabit per second/megabits per second|megabit segundoko|megabitti sekunnissa/megabittiä sekunnissa"),
    ("=Gbps =gbps", "gigabit por segundo/gigabits por segundo|gigabit por segundo/gigabits por segundo|gigabit per segon/gigabits per segon|gigabit por segundo/gigabits por segundo|gigabit al secondo/gigabit al secondo|gigabit par seconde/gigabits par seconde|Gigabit pro Sekunde/Gigabit pro Sekunde|gigabit per second/gigabits per second|gigabit segundoko|gigabitti sekunnissa/gigabittiä sekunnissa"),
];

/// Lo que va detrás de la barra y no es una unidad: «€/mes», «$/month», «€/kk».
#[rustfmt::skip]
const PLAZOS: &[(&str, &str)] = &[
    ("es", "día=al día|semana=a la semana|sem=a la semana|mes=al mes|año=al año|hora=la hora|noche=la noche|persona=por persona|kilo=el kilo|litro=el litro"),
    ("gl", "día=ao día|semana=á semana|mes=ao mes|ano=ao ano|hora=a hora|noite=a noite|persoa=por persoa|quilo=o quilo|litro=o litro"),
    ("ca", "dia=al dia|setmana=a la setmana|mes=al mes|any=l'any|hora=l'hora|nit=la nit|persona=per persona|quilo=el quilo|litre=el litre"),
    ("pt", "dia=por dia|semana=por semana|mês=por mês|ano=por ano|hora=por hora|noite=por noite|pessoa=por pessoa|quilo=o quilo|litro=o litro"),
    ("it", "giorno=al giorno|settimana=alla settimana|mese=al mese|anno=all'anno|ora=all'ora|notte=a notte|persona=a persona|chilo=al chilo|litro=al litro"),
    ("fr", "jour=par jour|semaine=par semaine|mois=par mois|an=par an|année=par an|heure=par heure|nuit=par nuit|personne=par personne|pers=par personne|kilo=le kilo|litre=le litre"),
    ("de", "Tag=pro Tag|Woche=pro Woche|Monat=pro Monat|Mon=pro Monat|Jahr=pro Jahr|Stunde=pro Stunde|Std=pro Stunde|Nacht=pro Nacht|Person=pro Person|Kilo=pro Kilo|Liter=pro Liter"),
    ("en", "day=a day|week=a week|wk=a week|month=a month|mo=a month|year=a year|yr=a year|hour=an hour|hr=an hour|night=a night|person=per person|each=each"),
    ("eu", "egun=eguneko|egunean=eguneko|aste=asteko|hilabete=hilabeteko|hil=hilabeteko|urte=urteko|ordu=orduko|gau=gaueko|pertsona=pertsonako"),
    ("fi", "pv=päivässä|päivä=päivässä|vk=viikossa|viikko=viikossa|kk=kuukaudessa|kuukausi=kuukaudessa|v=vuodessa|vuosi=vuodessa|tunti=tunnissa|yö=yöltä|hlö=henkilöltä|henkilö=henkilöltä"),
];

/// «Litros a los cien kilómetros».
const CADA_CIEN: [&str; 10] = [
    "a los cien kilómetros",
    "aos cen quilómetros",
    "als cent quilòmetres",
    "aos cem quilômetros~aos cem quilómetros",
    "ogni cento chilometri",
    "aux cent kilomètres",
    "auf hundert Kilometer",
    "per hundred kilometers",
    "ehun kilometroko",
    "sadalla kilometrillä",
];

/// Una medida leída en el texto.
pub struct Medida {
    pub uno: String,
    pub varios: String,
    pub femenino: bool,
    /// Dónde acaba.
    pub fin: usize,
}

fn columna(codigo: &str) -> Option<usize> {
    IDIOMAS.iter().position(|x| codigo.starts_with(x))
}

/// «Br~pt»: lo que toca en cada variante del portugués.
fn variante(codigo: &str, celda: &'static str) -> &'static str {
    match celda.split_once('~') {
        Some((br, _)) if codigo.ends_with("BR") => br,
        Some((_, pt)) => pt,
        None => celda,
    }
}

/// ¿Es una unidad con este nombre? `segura`: el número deja claro que mide algo.
fn buscar(codigo: &str, u: &str, segura: bool) -> Option<(&'static str, &'static str, bool)> {
    let k = columna(codigo)?;
    let min = u.to_lowercase();
    // Lo escrito tal cual manda sobre lo que solo coincide en minúsculas:
    // «mW» son milivatios y «MW», megavatios.
    let exacta = |s: &str| match s.strip_prefix('=') {
        Some(x) => x == u,
        None => s.strip_prefix('!').is_some_and(|x| segura && x == u),
    };
    // Una letra mayúscula suelta es otra cosa: «5 H», «5 G», «3 D».
    let inicial = u.chars().count() == 1 && u != min;
    let celda = |f: &(&str, &'static str)| f.1.split('|').nth(k).filter(|x| !x.is_empty());
    let celda = FILAS
        .iter()
        .find(|f| f.0.split(' ').any(exacta) && !de_otro_idioma(codigo, u))
        .or_else(|| FILAS.iter().find(|f| !inicial && f.0.split(' ').any(|s| s == min) && !de_otro_idioma(codigo, &min) && celda(f).is_some()))
        .and_then(celda)?;
    let mut p = variante(codigo, celda).split('/');
    let uno = p.next()?;
    let varios = p.next().unwrap_or(uno);
    Some((uno, varios, p.next() == Some("f")))
}

/// «Go» y «Mo» son francesas, y «Gt» y «Mt», finesas: en los demás idiomas, no.
fn de_otro_idioma(codigo: &str, u: &str) -> bool {
    match u {
        // «6 mo.» son meses en inglés.
        "mo" => !matches!(&codigo[..2], "fr" | "en"),
        "ko" | "go" | "Ko" | "Mo" | "Go" | "To" | "Po" | "Kio" | "Mio" | "Gio" | "Tio" => !codigo.starts_with("fr"),
        "kt" | "gt" | "Mt" | "Gt" | "Tt" => !codigo.starts_with("fi"),
        "lpm" | "ppp" => !matches!(&codigo[..2], "es" | "gl" | "ca" | "pt"),
        _ => false,
    }
}

/// Medidas que se dicen por su nombre también en la lectura clásica. Las demás
/// («GB», «MHz», «W») se deletrean, como en la voz de referencia: qué dice ella
/// en cada idioma lo mide `pruebas/referencia/unidades_leidas.py`.
const CORRIENTES: &str = " km hm m dm cm mm kg g mg t l dl cl ml h hr hrs min mins s sec secs seg sek °c ºc °f ºf \
    ud uds unid unids und unds pza pzas pcs pz stk stck hab ab einw biz in. ";
/// Las que además dice ella por su nombre en un idioma.
const CORRIENTES_EN: &[(&str, &str)] = &[
    ("es", " ha ms ns ng mv kv mmol rpm "),
    ("ca", " ha "),
    ("gl", " ha "),
    ("it", " ha bar "),
    ("fr", " ha bar mol "),
    ("de", " ha bar mol "),
    ("fi", " ha "),
    ("en", " mi ft yd yds lb lbs oz ms kcal tsp tbsp doz db hp mph mo mos "),
];

/// ¿Empieza en `c[k]` una medida que la lectura clásica deletrea? En «MB/s» y en
/// «m/GB» basta con que lo sea una de las dos.
pub fn tecnica(codigo: &str, c: &[char], k: usize) -> bool {
    let una = |k: usize| -> (bool, usize) {
        let largo = c[k.min(c.len())..].iter().take(8).take_while(|&&x| es_letra(x)).count();
        let clave = format!(" {} ", c[k.min(c.len())..k.min(c.len()) + largo].iter().collect::<String>().to_lowercase());
        let propias = CORRIENTES_EN.iter().find(|x| codigo.starts_with(x.0)).map_or("", |x| x.1);
        (largo > 0 && !CORRIENTES.contains(&clave) && !propias.contains(&clave), k + largo)
    };
    let (primera, fin) = una(k);
    primera || c.get(fin) == Some(&'/') && una(fin + 1).0
}

/// ¿Es también una palabra corriente del idioma?
fn es_palabra(codigo: &str, u: &str) -> bool {
    matches!((&codigo[..2], u), ("es" | "ca" | "gl" | "it", "ha" | "mi") | ("pt" | "fr" | "eu", "mi") | ("es" | "gl", "cal" | "bar"))
}

fn es_letra(x: char) -> bool {
    x.is_alphabetic() || matches!(x, '°' | 'º')
}

/// ¿Sigue un número o una letra a la posición `j`?
fn sigue_algo(c: &[char], j: usize) -> bool {
    c.get(j).is_some_and(|x| x.is_alphanumeric())
}

/// «Metro cuadrado», «square meter», «Quadratmeter».
fn elevada(codigo: &str, (uno, varios, fem): (&str, &str, bool), cubo: bool) -> (String, String, bool) {
    let detras = |a: &str, b: &str| (format!("{uno} {a}"), format!("{varios} {b}"), fem);
    let delante = |a: &str| (format!("{a}{}", uno.to_lowercase()), format!("{a}{}", varios.to_lowercase()), fem);
    match (&codigo[..2], cubo) {
        ("es" | "gl" | "pt", true) => detras("cúbico", "cúbicos"),
        ("es", false) => detras("cuadrado", "cuadrados"),
        ("gl", false) => detras("cadrado", "cadrados"),
        ("pt", false) => detras("quadrado", "quadrados"),
        ("ca", true) => detras("cúbic", "cúbics"),
        ("ca", false) => detras("quadrat", "quadrats"),
        ("it", true) => detras("cubo", "cubi"),
        ("it", false) => detras("quadrato", "quadrati"),
        ("fr", true) => detras("cube", "cubes"),
        ("fr", false) => detras("carré", "carrés"),
        ("de", true) => delante("Kubik"),
        ("de", false) => delante("Quadrat"),
        ("eu", true) => detras("kubiko", "kubiko"),
        ("eu", false) => detras("karratu", "karratu"),
        ("fi", true) => delante("kuutio"),
        ("fi", false) => delante("neliö"),
        (_, true) => delante("cubic "),
        (_, false) => delante("square "),
    }
}

/// Una unidad sin barra a partir de `c[k]`: «km», «m²», «cm3».
fn simple(codigo: &str, c: &[char], k: usize, segura: bool) -> Option<(String, String, bool, usize)> {
    let largo = c[k.min(c.len())..].iter().take(8).take_while(|&&x| es_letra(x)).count();
    if largo == 0 || largo > 5 {
        return None;
    }
    let j = k + largo;
    let u: String = c[k..j].iter().collect();
    // En «Mb/s» son bits; en «5 Mb» casi todo el mundo quiere decir bytes.
    let bits = c.get(j) == Some(&'/') && c.get(j + 1) == Some(&'s');
    let u = match u.as_str() {
        "kb" | "Kb" if bits => "kbit".to_string(),
        "Mb" if bits => "Mbit".to_string(),
        "Gb" if bits => "Gbit".to_string(),
        _ => u,
    };
    let datos = buscar(codigo, &u, segura)?;
    // Solo se elevan las longitudes.
    if matches!(u.to_lowercase().as_str(), "km" | "hm" | "m" | "dm" | "cm" | "mm" | "µm") {
        let cubo = match c.get(j) {
            Some('²') => Some(false),
            Some('³') => Some(true),
            Some('2') if !sigue_algo(c, j + 1) => Some(false),
            Some('3') if !sigue_algo(c, j + 1) => Some(true),
            _ => None,
        };
        if let Some(cubo) = cubo {
            let (uno, varios, fem) = elevada(codigo, datos, cubo);
            return Some((uno, varios, fem, j + 1));
        }
    }
    Some((datos.0.to_string(), datos.1.to_string(), datos.2, j))
}

/// Lo que va tras la barra de `c[k]`: «por hora», «al metro quadrato», «al mes».
/// `dinero`: lo de delante es un precio.
pub fn por(codigo: &str, c: &[char], k: usize, dinero: bool) -> Option<(String, usize)> {
    if c.get(k) != Some(&'/') {
        return None;
    }
    let col = columna(codigo)?;
    let cien = ['1', '0', '0'];
    if c.get(k + 1..k + 4) == Some(&cien[..]) {
        let j = k + 4 + (c.get(k + 4) == Some(&' ')) as usize;
        if c.get(j..j + 2) == Some(&['k', 'm'][..]) && !sigue_algo(c, j + 2) {
            return Some((variante(codigo, CADA_CIEN[col]).to_string(), j + 2));
        }
        return None;
    }
    if dinero {
        let largo = c[(k + 1).min(c.len())..].iter().take_while(|x| x.is_alphabetic()).count();
        let p: String = c[(k + 1).min(c.len())..(k + 1 + largo).min(c.len())].iter().collect();
        let plazo = PLAZOS[..].iter().find(|x| codigo.starts_with(x.0)).and_then(|x| {
            x.1.split('|').find_map(|q| q.split_once('=').filter(|q| q.0 == p || q.0 == p.to_lowercase()).map(|q| q.1))
        });
        if let Some(t) = plazo {
            return Some((t.to_string(), k + 1 + largo));
        }
    }
    let (uno, varios, _, fin) = simple(codigo, c, k + 1, true)?;
    if sigue_algo(c, fin) && !matches!(c.get(fin), Some('²' | '³')) {
        return None;
    }
    let t = match IDIOMAS[col] {
        "es" | "gl" | "pt" => format!("por {uno}"),
        "ca" | "en" => format!("per {uno}"),
        "de" => format!("pro {uno}"),
        "fr" => format!("par {uno}"),
        "it" if uno.starts_with(['a', 'e', 'i', 'o', 'u']) => format!("all'{uno}"),
        "it" => format!("al {uno}"),
        "eu" => format!("{uno}{}", if uno.ends_with(['a', 'e', 'i', 'o', 'u']) { "ko" } else { "eko" }),
        _ => match uno.as_str() {
            "tunti" => "tunnissa".into(),
            "minuutti" => "minuutissa".into(),
            "sekunti" => "sekunnissa".into(),
            "litra" => "litrassa".into(),
            _ => format!("{varios} kohti"),
        },
    };
    Some((t, fin))
}

/// La unidad que empieza en `c[k]`, tras un número. `segura`: el número lleva
/// decimales o viene tras «de».
pub fn leer(codigo: &str, c: &[char], k: usize, segura: bool) -> Option<Medida> {
    let (uno, varios, femenino, fin) = simple(codigo, c, k, segura)?;
    let mut m = Medida { uno, varios, femenino, fin };
    // «5 hab./km²»: el punto de la abreviatura no estorba.
    let tras_punto = m.fin + (c.get(m.fin) == Some(&'.') && c.get(m.fin + 1) == Some(&'/')) as usize;
    if let Some((t, fin)) = por(codigo, c, tras_punto, false) {
        m.uno = format!("{} {t}", m.uno);
        m.varios = format!("{} {t}", m.varios);
        m.fin = fin;
    } else if c.get(m.fin) == Some(&'/') && sigue_algo(c, m.fin + 1) {
        // «5 m/z»: no es una medida conocida.
        return None;
    }
    if sigue_algo(c, m.fin) && !matches!(c.get(m.fin), Some('²' | '³')) {
        return None;
    }
    // «El 2 ha llegado» no habla de hectáreas; «2 ha de viña», sí.
    let u: String = c[k..m.fin].iter().collect();
    if es_palabra(codigo, &u) {
        let j = m.fin + (c.get(m.fin) == Some(&' ')) as usize;
        let p: String = c[j.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).collect();
        if !(p.is_empty() || matches!(p.as_str(), "de" | "di" | "d" | "del" | "y" | "e" | "i" | "o" | "u" | "en" | "in" | "a" | "con" | "per" | "por")) {
            return None;
        }
    }
    Some(m)
}

/// Nombre de una unidad y si es femenino: «km» es «kilómetros».
pub fn nombre(codigo: &str, u: &str, plural: bool) -> Option<(&'static str, bool)> {
    buscar(codigo, u, false).map(|x| (if plural { x.1 } else { x.0 }, x.2))
}

/// «5 in.»: solo son pulgadas con el punto.
pub fn pulgadas(codigo: &str, uno: bool) -> Option<&'static str> {
    buscar(codigo, "in.", false).map(|x| if uno { x.0 } else { x.1 })
}

/// Una medida sin número delante: «el m²», «en km/h». Solo las que no pueden
/// ser otra cosa.
pub fn sin_numero(codigo: &str, c: &[char], k: usize) -> Option<(String, usize)> {
    let largo = c[k..].iter().take(6).take_while(|x| x.is_alphabetic()).count();
    let sigue = c.get(k + largo)?;
    if largo == 0 || largo > 4 || !matches!(sigue, '²' | '³' | '/') {
        return None;
    }
    let m = leer(codigo, c, k, false)?;
    let u: String = c[k..m.fin].iter().collect();
    let conocida = matches!(sigue, '²' | '³') || matches!(u.as_str(), "km/h" | "m/s" | "km/s" | "Mb/s" | "MB/s" | "Gb/s" | "GB/s" | "kb/s" | "kB/s" | "KB/s" | "mg/dl" | "mg/dL" | "g/l" | "l/min" | "mg/l");
    if !conocida {
        return None;
    }
    // «En km/h» son varios; «el m²», uno.
    Some((if matches!(sigue, '/') { m.varios } else { m.uno }, m.fin))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn varios(codigo: &str, t: &str) -> String {
        let c: Vec<char> = t.chars().collect();
        leer(codigo, &c, 0, false).map_or("-".into(), |m| {
            let resto: String = c[m.fin..].iter().collect();
            format!("{}{resto}", m.varios)
        })
    }

    #[test]
    fn todas_las_filas_estan_completas() {
        for (u, f) in FILAS {
            let celdas: Vec<&str> = f.split('|').collect();
            assert_eq!(celdas.len(), IDIOMAS.len(), "{u}");
            for x in celdas {
                assert!(x.split('/').count() <= 3 || x.contains('~'), "{u}: {x}");
            }
        }
        for i in crate::idiomas::lista() {
            assert!(columna(i.codigo()).is_some(), "{}", i.codigo());
        }
    }

    #[test]
    fn unidades_compuestas() {
        for (codigo, de, bien) in [
            ("es-ES", "m² de casa", "metros cuadrados de casa"),
            ("es-ES", "m2", "metros cuadrados"),
            ("es-ES", "hm³", "hectómetros cúbicos"),
            ("es-ES", "km/h", "kilómetros por hora"),
            ("es-ES", "kg/m²", "kilogramos por metro cuadrado"),
            ("es-ES", "l/100 km", "litros a los cien kilómetros"),
            ("es-ES", "mg/dl", "miligramos por decilitro"),
            ("es-ES", "Mb/s", "megabits por segundo"),
            ("es-ES", "MB/s", "megabytes por segundo"),
            ("es-ES", "Mb", "megabytes"),
            ("es-ES", "mW", "milivatios"),
            ("es-ES", "MW", "megavatios"),
            ("es-ES", "ha de viña", "hectáreas de viña"),
            ("es-ES", "ha llegado", "-"),
            ("es-ES", "A", "-"),
            ("es-ES", "m/z", "-"),
            ("es-ES", "m/s²", "metros por segundo²"),
            ("it-IT", "km/h", "chilometri all'ora"),
            ("it-IT", "g/m²", "grammi al metro quadrato"),
            ("fr-FR", "Go", "giga-octets"),
            ("en-US", "Go", "-"),
            ("de-DE", "m²", "Quadratmeter"),
            ("de-DE", "km/h", "Kilometer pro Stunde"),
            ("en-GB", "m³/h", "cubic meters per hour"),
            ("eu-ES", "km/h", "kilometro orduko"),
            ("fi-FI", "m²", "neliömetriä"),
            ("fi-FI", "km/h", "kilometriä tunnissa"),
            ("fi-FI", "g/l", "grammaa litrassa"),
            ("pt-BR", "km", "quilômetros"),
            ("pt-PT", "km", "quilómetros"),
        ] {
            assert_eq!(varios(codigo, de), bien, "{codigo} {de}");
        }
    }

    #[test]
    fn precios_y_medidas_sin_numero() {
        let c = |t: &str| t.chars().collect::<Vec<_>>();
        let p = |codigo: &str, t: &str| por(codigo, &c(t), 0, true).map(|x| x.0).unwrap_or_default();
        assert_eq!(p("es-ES", "/mes"), "al mes");
        assert_eq!(p("es-ES", "/m²"), "por metro cuadrado");
        assert_eq!(p("en-US", "/mo"), "a month");
        assert_eq!(p("de-DE", "/Monat"), "pro Monat");
        assert_eq!(p("fi-FI", "/kk"), "kuukaudessa");
        assert_eq!(p("es-ES", "/otro"), "");
        assert_eq!(sin_numero("es-ES", &c("m² útil"), 0).map(|x| x.0), Some("metro cuadrado".into()));
        assert_eq!(sin_numero("es-ES", &c("km/h"), 0).map(|x| x.0), Some("kilómetros por hora".into()));
        assert_eq!(sin_numero("es-ES", &c("m/f"), 0).map(|x| x.0), None);
    }
}
