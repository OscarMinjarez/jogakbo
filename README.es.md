# Jogakbo: un dock de cuadros para tu terminal

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md)

Muestra de un vistazo lo que pasa en tu PC. El nombre viene del
[jogakbo](https://en.wikipedia.org/wiki/Jogakbo) (조각보), la tela coreana hecha de retazos. Es un
solo programa de alrededor de 1 MB, escrito en Rust, y se puede usar de dos maneras:

- **En una terminal**, en la misma PC. Para verlo en otra pantalla, como una tablet usada de
  monitor extra, arrastra la ventana hasta ahí y ponla en pantalla completa.
- **En toda la pantalla de otro aparato** con Linux: una tablet, un teléfono, una Raspberry Pi
  o una laptop vieja. Dibuja directo en la pantalla, sin escritorio.

![Dock en 1280×800](docs/dock-es.png)

- **Claude** (1 cuadro): qué está haciendo Claude Code en la PC.
- **Música** (2×2): portada en píxeles de lo que suena en Spotify o el navegador.
- **Clima** (1 cuadro): la temperatura y el estado que muestra la barra de tareas de Windows,
  con icono animado. No se consulta ningún otro servicio.
- **Mensajes** (1 cuadro): el aviso más reciente de WhatsApp o Discord en Windows: la app, de
  quién es y cuántos hay.
- **PC** (1 cuadro): procesador y memoria en uso.
- **Mascota** (2×1): un gato que baila con la música, duerme de 22 a 7 h y saca el paraguas
  si llueve.

![Estados de Claude](docs/claude.png)

![Estados del clima](docs/weather.png)

![Cuadro de mensajes, con nombres inventados](docs/messages.png)

![Mascota y PC](docs/pet.png)

## Dónde funciona

| | |
|---|---|
| Procesador | ARM de 64 bits, ARMv7 de 32 bits o PC de 64 bits |
| En una terminal | Windows: todo. Linux: abre, pero por ahora solo funciona Claude. macOS: sin probar |
| En toda la pantalla | Linux con `/dev/fb0`, con systemd u OpenRC |
| Pantalla | Cualquier tamaño y giro, de 16, 24 o 32 bits. La música necesita 380×410 |
| Idiomas | Inglés, español y coreano |
| PC que envía | Claude: Windows y Linux. Lo demás: solo Windows |

En uso en una Huawei MediaPad T3 8. La versión 0.2 se probó en máquinas virtuales con
Debian 13 y Alpine 3.22; de los paquetes 0.4 solo se probó instalarlos y quitarlos en
contenedores. El envío desde Linux está sin probar. Android no sirve: el aparato tiene que
tener Linux, por ejemplo [postmarketOS](https://postmarketos.org).

## En una terminal

```
jogakbo          # q para salir
```

En Windows, el propio dock lee la música, el clima, los mensajes y el uso mientras está abierto.
Necesitas una terminal con sixel, como Windows Terminal 1.22 o posterior; con 130×44 se ven todos
los cuadros y en ventanas más chicas solo los que quepan. En otras terminales sale una versión
solo con música y Claude, hecha de bloques de color.

Para Claude, agrega `scripts/hooks.example.json` a `~/.claude/settings.json`, con tu ruta. Los
ajustes van en `%LOCALAPPDATA%\jogakbo\jogakbo.conf` en Windows y en
`~/.local/state/jogakbo/jogakbo.conf` en Linux; `scripts/jogakbo.conf` es un ejemplo.

## Instalar en otro aparato

Con el paquete de `dist/` (ver «Compilar»):

```
sudo apt install ./jogakbo_0.4.0_arm64.deb && sudo sh /opt/jogakbo/configure.sh USUARIO   # Debian, Ubuntu, Raspberry Pi OS
tar xzf jogakbo-0.4.0.tar.gz && sudo sh jogakbo-0.4.0/install-local.sh USUARIO                  # cualquier otra
```

`USUARIO` es con quien la PC entrará por SSH; se añade al grupo `jogakbo`. Si hay un escritorio
en marcha, el dock se instala pero no se enciende.

El tamaño, el giro y el lugar de cada cuadro se detectan solos. Se cambian en
`/etc/jogakbo.conf`. Para quitarlo: `sudo apt remove jogakbo`, o `install-local.sh --remove`.

| | |
|---|---|
| `jogakbo` | verlo en la terminal (por ejemplo `ssh -t usuario@ip jogakbo`); se sale con `q` |
| `jogakbo info` | qué pantalla se detecta y dónde queda cada cuadro |
| `jogakbo simulate 1920x1080 salida.png` | imagen de cómo quedaría en otra pantalla |

En una terminal con sixel (Windows Terminal 1.22 o posterior) se ve una **copia exacta** de la
pantalla si la ventana es bastante grande: 128×42 para 1280×800. Si no, sale una versión con
bloques de color.

### Idioma

Pon `language = en`, `es` o `ko` en `/etc/jogakbo.conf` y reinicia el servicio `jogakbo`. Con `auto`
usa el idioma del sistema, o inglés. El clima, las canciones y los nombres llegan en el idioma
de la PC; el clima se traduce si no es el mismo del dock. Para añadir un idioma, mira
`src/lang.rs`.

## Enviar datos desde la PC al aparato

Hace falta entrar por SSH con clave, sin contraseña.

1. Copia `scripts/tablet.example.txt` a `scripts/tablet.txt` y pon `usuario@ip`.
2. Claude: añade `scripts/hooks.example.json` a `~/.claude/settings.json`, con tu ruta.
3. Lo demás (Windows): `powershell -ExecutionPolicy Bypass -WindowStyle Hidden -File scripts\sender.ps1`.
   Para el clima debe estar visible el botón de widgets en la barra. Para los mensajes, la app
   debe avisar en Windows. `-Messages whatsapp` limita las apps (`''` las quita) y `-NoNames`
   no envía de quién son.

Los datos viajan por SSH. De Claude solo se envían un código de sesión, el tipo de actividad y
la hora: nunca mensajes, comandos ni archivos. De la música se envían título, artista, avance y
portada de **cualquier** audio del navegador, no solo de YouTube. De los mensajes, la app,
cuántos hay, y el nombre y la hora del último: nunca el texto.

## Compilar

```
sh build.sh             # un ejecutable por procesador, en bin/
sh build.sh x86_64-pc-windows-gnu   # bin/jogakbo.exe
sh package.sh           # .tar.gz y .deb, en dist/
cargo test
bash scripts/install.sh    # desde la PC: instala en el equipo de tablet.txt, entrando como root
```

Letras: Terminus Font para el alfabeto latino y GNU Unifont para el coreano, las dos con licencia
SIL Open Font License (`fonts/OFL.txt`). `fonts/hangul.py` genera la coreana.
