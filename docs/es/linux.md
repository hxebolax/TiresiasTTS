# Tiresias en Linux

En Linux los programas hablan a través de Speech Dispatcher, el servicio de voz que usan Orca, los navegadores y muchos otros. Este paquete le añade las voces de Tiresias.

English version: [docs/en/linux.md](../en/linux.md).

## Requisitos

- Speech Dispatcher 0.11 o posterior. Para saber su versión: `speech-dispatcher --version`.
- PC de 64 bits (x86_64) o ARM de 64 bits (aarch64).

Los programas no dependen de ninguna biblioteca del sistema, así que valen para cualquier distribución.

## Instalar

### Debian, Ubuntu y derivadas

```
sudo apt install ./tiresias-tts_1.3.9_amd64.deb
```

En ARM, el fichero es `tiresias-tts_1.3.9_arm64.deb`.

### Fedora, Arch, openSUSE y las demás

```
tar xzf tiresias-tts-1.3.9-linux-x86_64.tar.gz
```

```
cd tiresias-tts-1.3.9-linux-x86_64
```

```
sudo ./instalar.sh
```

El guion busca la carpeta de módulos de su distribución. Si no la encuentra, indíquela así:

```
sudo MODULOS=/ruta/de/los/modulos ./instalar.sh
```

### Después de instalar

Cierre la sesión y vuelva a entrar, o reinicie el servicio:

```
killall speech-dispatcher
```

Compruebe que habla:

```
spd-say -o tiresias -l es "Hola, soy Tiresias"
```

## Usarla en Orca

1. Abra las preferencias de Orca con Insert+Espacio.
2. Vaya a la pestaña «Voz».
3. En «Sintetizador», elija «tiresias».
4. En «Persona», elija la voz.

Las voces se llaman con el personaje y el idioma, por ejemplo `Manto-es-ES`.

## Que sea la voz de todo el sistema

En `/etc/speech-dispatcher/speechd.conf`, o en `~/.config/speech-dispatcher/speechd.conf` para una sola persona:

```
DefaultModule tiresias
```

Si ese fichero tiene líneas `AddModule` sin almohadilla delante, el servicio no busca los módulos por su cuenta. Añada esta:

```
AddModule "tiresias" "sd_tiresias" "tiresias.conf"
```

## Ajustes

No hay ventana de ajustes: se escriben en un fichero de texto.

- Para una persona: `~/.config/tiresias/ajustes.txt`.
- Para todo el equipo: `/etc/tiresias/ajustes.txt`. Los de cada persona mandan sobre estos.

Cada línea es `clave=valor`. Ejemplo:

```
velocidad_maxima=8
brillo=60
claridad=70
abreviaturas=0
```

- `velocidad_maxima`: cuántas veces más deprisa que la normal habla con la velocidad de Orca a tope. De 3 a 12; al principio, 6.
- `voz` e `idioma`: los que se usan si el programa no pide otros.
- Las demás claves están en [Parámetros y voces](parametros.md) y salen con `tiresias-cli --parametros`.

Los cambios se oyen en la frase siguiente, sin reiniciar nada.

El diccionario es `~/.config/tiresias/diccionario.txt`, con líneas como `nvda=ene uve de a`.

## Desinstalar

Con el paquete .deb:

```
sudo apt remove tiresias-tts
```

Con el guion:

```
sudo ./instalar.sh quitar
```

## Solución de problemas

- `spd-say -O` no enseña «tiresias»: reinicie el servicio con `killall speech-dispatcher` y mire si su `speechd.conf` tiene líneas `AddModule`.
- Aparece pero no suena: su Speech Dispatcher puede ser anterior a la 0.11. El módulo le entrega el sonido al servicio, y las versiones antiguas no saben recibirlo.
- Otra voz habla en lugar de Tiresias: el servicio cambia de módulo cuando uno falla. Mire el registro en `~/.cache/speech-dispatcher/log`, o en `$XDG_RUNTIME_DIR/speech-dispatcher/log`.

## Para quien desarrolla

- `linux/src/main.rs`: el módulo `sd_tiresias`. Habla el protocolo de Speech Dispatcher por la entrada y la salida estándar y entrega el sonido al servicio.
- `linux/src/mensaje.rs`: cómo se traduce lo que pide el servicio a los ajustes del motor.
- `linux/paquete/empaquetar.sh`: hace el .deb y el .tar.gz.
- `linux/paquete/probar.sh`: prueba el módulo con un servicio aparte, que no suena ni toca el del equipo.

La velocidad, de -100 a 100, se convierte en un multiplicador: 0 es el ritmo configurado, 100 la velocidad máxima y -100 un tercio. El tono sube una octava a 100 y baja una a -100.

Cómo se compila: [Compilación](compilacion.md#compilar-el-módulo-de-linux).
