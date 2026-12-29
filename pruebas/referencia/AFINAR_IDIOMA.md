# Cómo afinar un idioma contra la voz de referencia

Objetivo: que los parámetros que Tiresias entrega a su sintetizador para un idioma se parezcan lo más posible a los de la voz de referencia (`entorno/referencia/bin/evv.exe`), usando solo mediciones de su salida y escribiendo valores y reglas propios en el fichero del idioma. No se copia ningún fichero de la referencia.

Desde la versión 1.1, los sonidos, las duraciones y la melodía de los diez idiomas que habla la referencia no se afinan a mano: se aprenden con las tablas que describe [LEEME.md](LEEME.md) en «Las tablas aprendidas». El método de este documento sigue valiendo para lo que esas tablas no cubren: los fonemas sin árbol, el canto y un idioma nuevo antes de tener sus plantillas.

## Qué se puede cambiar

Solo `nucleo/src/idiomas/<idioma>.rs`:

1. `fn rasgos(&self) -> Rasgos`: devuelve `Rasgos { ..., ..Rasgos::default() }`. Campos (definidos en `nucleo/src/acustica.rs`, struct `Rasgos`): `aspirar`, `tonos`, `ajuste`, `vot` (ms de aspiración tras oclusiva sorda: [ante tónica, ante átona]), `final_tonica` ([sílaba abierta, monosílabo trabado, trabada]), `final_atona`, `proporcion` (duración de vocal [tónica, secundaria, átona]; el español usa [1.0, 0.6, 0.2]), `final_consonante`, `escala_dur` ([vocales, consonantes]), `soplo_final` (ms de soplo al soltar una oclusiva sorda final; 0 = no), `deslizada_final`.
2. Una función `fn ajuste_<idioma>(f: Fon, d: &mut DatosFon)` puesta en `Rasgos::ajuste: Some(ajuste_xx)`, que cambia los datos de cada fonema para ese idioma. Campos de `DatosFon` (en `nucleo/src/fonemas.rs`): vocales `f` (F1,F2,F3 tónica), `fa` (átona), `ff` (objetivo final si la vocal se mueve; ceros = fija), `av` (dB), `dur`, `min`; consonantes `f1` ([llegada, salida]; 0 = lo pone la vocal), `f2v` y `f3v` (F2 y F3 según la vocal vecina: u, o, a, e, i), `f4`, `f5`, `b` (anchos B1..B4), `tr` (ms de transición de entrada), `trs` (ms de la transición con que arranca la vocal siguiente), `coart`, `av`, `tl`, `af`, `g` (ganancias A1..A5 de fricación en dB), `ab`, `fnz`, `tnz`, `dur`, `min`.

No se puede editar `acustica.rs`, `fonemas.rs`, `sintetizador.rs`, `texto.rs`, `motor.rs` ni otros idiomas. Si hace falta un comportamiento que esos campos no permiten expresar, se anota para el informe final (qué, en qué palabras se ve y qué hace la referencia).

## Herramientas (Python 3 con numpy; ejecutar desde `pruebas/referencia`)

Variables de entorno: `IDIOMA=<código de la referencia>,<código de Tiresias>` y `TIRESIAS_CLI=<ruta de tu tiresias-cli.exe>`.

Códigos de la referencia: 0x10000 inglés EE. UU., 0x10001 inglés británico, 0x20000 español de España, 0x20001 español de México, 0x30000 francés, 0x30001 francés de Canadá, 0x40000 alemán, 0x50000 italiano, 0x70000 portugués de Brasil, 0x90000 finés.

- `python seg.py -L 0x10000 palabra...`: lo que hace la referencia, resumido por segmento: para cada parámetro, `inicio+duración:>valor` (rampa hasta ese valor) o `:=valor` (se mantiene). Con `-n 1,2` muestra solo esos segmentos. Es la forma de ver objetivos de formantes, transiciones, duraciones y patrones de voz (`av`), aspiración (`ah`) y fricación (`af`, `a1f`..`a5f`, `ab`).
- `python lado.py palabra` : cada 10 ms, referencia/Tiresias para f0, av, ah, af, f1..f4, etc. Con `-1` delante, cada 5 ms.
- `python desviacion.py ../frases/en.txt 300`: ordena las palabras del fichero por lo que se desvían (alineación temporal de f1, f2, f3, av, af, ah) y da la media. Con `--frases` compara frases enteras. Es la medida que hay que bajar.
- `tiresias-cli -i en-US --fonemas "texto"`: transcripción que usa Tiresias (para comprobar que la diferencia no es de pronunciación; si lo es y está claro que la referencia pronuncia de la forma normal del idioma, se puede corregir la regla de pronunciación en el mismo fichero del idioma).

## Método

1. Compilar con directorio propio: `cargo build --release --target-dir target/<idioma>` y usar `TIRESIAS_CLI=<raíz>/target/<idioma>/release/tiresias-cli.exe`. Si la compilación falla por un fichero ajeno, esperar unos minutos y reintentar.
2. Medir la línea base con `desviacion.py` (media y lista).
3. Medir en la referencia las vocales del idioma (palabras cortas con cada vocal, tónica y átona) y poner `f`, `fa`, `ff`, `av`, `dur`, `min` en el ajuste. Después las consonantes propias del idioma entre vocales (a_a, i_i, u_u): `f1`, `f2v`, `f3v`, `tr`, `trs`, `af`, `g`, `ab`, `av`, `tl`, `dur`, `min`. Después duraciones y finales con los campos de `Rasgos`.
4. Volver a medir tras cada grupo de cambios; conservar solo lo que baja la desviación sin romper pruebas.
5. Al terminar: `cargo test --release --target-dir target/<idioma> -p tiresias` debe pasar entero.
