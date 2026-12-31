# Jogakbo: un dock de cuadros para tu terminal

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md)

![El dock: se mueve un cuadro y cambia el tema. Los datos son inventados](docs/demo.gif)

Muestra de un vistazo lo que pasa en tu PC. El nombre viene del
[jogakbo](https://en.wikipedia.org/wiki/Jogakbo) (조각보), la tela coreana hecha de retazos. Es un
solo programa de alrededor de 3 MB, escrito en Rust, y se puede usar de dos maneras:

- **En una terminal**, en la misma PC. Para verlo en otra pantalla, como una tablet usada de
  monitor extra, arrastra la ventana hasta ahí y ponla en pantalla completa.
- **En toda la pantalla de otro aparato** con Linux: una tablet, un teléfono, una Raspberry Pi
  o una laptop vieja. Dibuja directo en la pantalla, sin escritorio.

![Dock en 1280×800](docs/dock-es.png)

- **Claude** (1 cuadro): qué está haciendo Claude Code, [u otra IA](#claude-y-otras-ia), en la PC.
- **Música** (2×2): la portada, en pixeles o nítida según el [tema](#temas), de lo que suena en Spotify o el navegador.
- **Clima** (1 cuadro): la temperatura y el estado que muestra la barra de tareas de Windows,
  con icono animado, sin consultar ningún otro servicio. En Linux, el de [tu ciudad](#en-linux).
- **Mensajes** (1 cuadro): el aviso más reciente de WhatsApp o Discord: la app, de
  quién es y cuántos hay.
- **PC** (1 cuadro): procesador y memoria en uso. Tócalo para ver qué programas consumen más; la PC solo
  los busca, y envía sus nombres a tu dock, mientras los estás viendo.
- **Volumen** (2×1): una barra para la PC y otra para el programa que suena: Spotify, o el
  navegador con YouTube o Netflix.
- **Micrófono** (1 cuadro): si algún programa te está oyendo y si está silenciado. Le salen ondas
  solo mientras hablas.
- **Mascota** (2×1): un gato que [baila cada estilo de música a su manera](#el-gato), duerme de 22 a 7 h y saca el
  paraguas si llueve.
- **Lo que quieras**: relojes, temporizadores, discos, [tus propios botones](#tus-propios-botones), scripts y
  [plugins](#plugins), sin tocar el código.

![Estados de Claude](docs/claude.png)

![Estados del clima](docs/weather.png)

![Cuadro de mensajes, con nombres inventados](docs/messages.png)

![Mascota y PC](docs/pet.png)

## Dónde funciona

| | |
|---|---|
| Procesador | ARM de 64 bits, ARMv7 de 32 bits o PC de 64 bits |
| En una terminal | Windows y Linux: todo. macOS: abre, pero solo funciona Claude; sin probar |
| En toda la pantalla | Linux con `/dev/fb0`, con systemd u OpenRC |
| Pantalla | Cualquier tamaño y giro, de 16, 24 o 32 bits. La música necesita 380×410 |
| Idiomas | Inglés, español y coreano |
| PC que envía | Windows o Linux |

En uso en una Huawei MediaPad T3 8. La versión 0.2 se probó en máquinas virtuales con
Debian 13 y Alpine 3.22; de los paquetes 0.6 solo se probó instalarlos, actualizarlos y quitarlos en
contenedores. En Linux, los datos del escritorio se probaron en Ubuntu 26.04 con KDE Plasma
y PipeWire; el envío a otro aparato, solo con una conexión simulada. Android no sirve: el aparato tiene que
tener Linux, por ejemplo [postmarketOS](https://postmarketos.org).

## Instalar

En Windows, en PowerShell:

```
irm https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.ps1 | iex
```

En Linux y macOS, para verlo en la terminal:

```
curl -fsSL https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.sh | sh
```

Para toda la pantalla de otro aparato, mira [más abajo](#instalar-en-otro-aparato).

**Versiones nuevas.** Una vez al día el dock le pregunta a GitHub cuál es la última y, si hay una
nueva, lo dice arriba de los cuadros. `jogakbo update` la instala (`sudo jogakbo update` en un
aparato). Nada se instala solo ni se envía nada sobre ti. Para que no busque: `updates = no` en
`jogakbo.conf`.

## En una terminal

```
jogakbo          # q para salir
```

En Windows y Linux, el propio dock lee la música, el clima, los mensajes y el uso mientras está abierto.
Necesitas una terminal con sixel, como Windows Terminal 1.22 o posterior, o Konsole; con 130×44 se ven todos
los cuadros y en ventanas más chicas solo los que quepan. En otras terminales sale una versión
solo con música y Claude, hecha de bloques de color.

Para Claude, `jogakbo hooks claude` muestra qué agregar a `~/.claude/settings.json`; necesita bash, que en
Windows viene con Git. Los ajustes van en `%LOCALAPPDATA%\jogakbo\jogakbo.conf` en Windows y en
`~/.local/state/jogakbo/jogakbo.conf` en Linux; `scripts/jogakbo.conf` es un ejemplo.

### Claude y otras IA

`jogakbo hooks NOMBRE` muestra qué agregar, y en qué archivo, para `claude`, `codex`, `gemini`, `copilot`, `cursor` y
`qwen`. Codex además pide aprobarlos, con `/hooks`. Cada una tiene la mascota de su color; si hay varias a la vez,
va primero la que te necesita.

Cualquier otro programa puede decir qué hace con un comando; `jogakbo hooks` lo muestra. Por ejemplo, con Aider:

```
aider --notifications-command "bash ~/.local/state/jogakbo/claude-hook.sh aider waiting"
```

Solo el de Claude Code se probó con el propio programa; los demás siguen su documentación.

### En Linux

No hay que configurar nada, salvo el clima:

- **Música**: cualquier reproductor que el escritorio pueda controlar (MPRIS), también los navegadores.
  Las portadas que están en Internet, como las de Spotify, se descargan de ahí.
- **Volumen y micrófono**: con `pactl`, que sirve con PipeWire y PulseAudio. Si falta, instala
  `pulseaudio-utils` (`libpulse` en Arch). Para moverse con tu voz, el dock mide el volumen del micrófono,
  solo mientras otro programa ya lo está usando y no está silenciado. El sonido no se guarda ni se envía.
- **Mensajes**: los avisos que llegan mientras el dock está abierto, de los programas o de sus páginas
  en Chrome, Brave y navegadores parecidos. Para encontrarlos, el dock ve todos los avisos del
  escritorio, y solo guarda la app, el nombre y la hora.
- **Clima**: escribe `city = Guadalajara`, o `city = 20.67,-103.35`, en `jogakbo.conf`. Viene de
  [Open-Meteo](https://open-meteo.com), así que se le envía la ciudad; sin ella no se pregunta nada.
  Para grados Fahrenheit, `fahrenheit = yes`.

### Letras

Pulsa `l`, o elige **Tamaño y tema** en un lugar vacío, para verlas o quitarlas (`lyrics = yes` en `jogakbo.conf`). La letra de las canciones de Spotify sale sobre
la portada, línea por línea, si el cuadro tiene al menos dos filas de alto. Viene de
[LRCLIB](https://lrclib.net), así que se le envían el título, el artista y la duración de cada
canción; por eso está apagado hasta que lo enciendas. Lo que suena en el navegador nunca se envía.
Si no tienen los tiempos de una canción, se ven varias líneas a la vez, bajo "Letra aproximada".

También pueden tener **su propio cuadro**, con más líneas y el color principal de la portada de fondo: toca un lugar
vacío y elige **Letra**, o escribe su lugar, como `lyrics_tile = 3,3 3x2`.
Toca ese cuadro para que las letras salgan un poco antes o después (`lyrics_offset`, en segundos).

Con `lyrics_backup = yes`, las canciones de las que LRCLIB no tiene los tiempos se buscan también en
[lrcmux](https://lrcmux.dev) (Deezer, KuGou y YouTube Music), [lrc.red](https://lrc.red) y NetEase Cloud Music, así que también se les envían.

### El gato

Tiene 37 formas de bailar, con su ropa y su escenario: rock, punk, banda, norteña, mariachi, corridos, baladas, salsa, bachata,
reguetón, samba, flamenco, tango, Bollywood, disco, funk, jazz, lo-fi, canciones infantiles... Los grupos de K-pop de hombres y los de mujeres también bailan distinto.

| K-pop | Banda | Disco |
|:---:|:---:|:---:|
| ![El gato baila K-pop con moño y falda rosas, entre corazones](docs/cat-kpop.gif) | ![El gato baila banda con tejana blanca y saco rojo](docs/cat-banda.gif) | ![El gato baila disco con afro, bajo una bola de espejos](docs/cat-disco.gif) |

| Norteña | Flamenco | Bollywood |
|:---:|:---:|:---:|
| ![El gato toca el acordeón con texana negra, bajo una tira de focos](docs/cat-norteno.gif) | ![El gato baila flamenco en un teatro, con vestido rojo y abanico](docs/cat-flamenco.gif) | ![El gato baila con turbante frente a un palacio, entre flores que caen](docs/cat-bollywood.gif) |

![Los bailes y las fiestas del gato](docs/cat.png)

Baila al ritmo: sus pasos caen en el golpe, en las partes suaves solo se mece y en las más fuertes lo da todo. Las barras
sobre la portada también se mueven con la canción. Para eso, en Windows el dock lee qué tan fuerte suena el reproductor, el
mismo número que muestra el mezclador de volumen; el sonido nunca se escucha, se graba ni se envía. En los demás sistemas,
ambos siguen la velocidad habitual del estilo.

Con la [letra](#letras) encendida también canta: su boca se mueve con las sílabas de cada línea, y en las partes sin voz baja
el micrófono o toca la trompeta o la armónica. Si la letra no trae tiempos, canta sin seguirla.

Reacciona a la canción y a ti:

- Cuando la canción sube de golpe, salta entre luces y confeti; cuando termina, hace una reverencia; y sostiene las notas largas con la cabeza hacia atrás.
- En los duetos hay dos gatos que se turnan para cantar, y en los grupos de K-pop hay tres si el cuadro mide al menos dos lugares de ancho.
- Tócalo al ritmo mientras baila: da una vuelta, y después de cuatro veces seguidas se pone sus lentes de sol.
- Algunas canciones tienen su propio paso famoso, justo cuando se canta su frase si la letra trae tiempos: What is Love?, TT, Cheer Up, Gee, Sorry Sorry, DDU-DU DDU-DU, Gangnam Style, Macarena, Payaso de Rodeo, Aserejé, Y.M.C.A., Thriller, Stayin' Alive, Billie Jean, Smooth Criminal y Single Ladies. «What is Love?» sigue su coreografía completa, del primer golpe al último, también con el video del baile.
- Recibe con gusto tus canciones favoritas, las que más has escuchado. Los títulos solo se guardan en este dispositivo, en `songs.json`, junto a `jogakbo.conf`; `favorites = no` lo apaga.

Conoce a más de 600 artistas sin preguntarle a nadie. Para los demás, elige **Tamaño y tema** en un lugar vacío y enciende los
bailes según el estilo (`style_search = yes` en `jogakbo.conf`): el título y el artista de las canciones de Spotify que no conoce se
envían al buscador de Apple Music. Por eso está apagado hasta que lo enciendas. Lo que suena en el navegador nunca se envía.

El lugar donde vive cambia con las cuatro estaciones (`hemisphere = south` las invierte) y con los días festivos: los de casi todo el
mundo y los del idioma, México con el español y Corea con el coreano. `holidays = mx, kr` los elige, y `holidays = no` los quita.

## Tocarlo

Con el dedo en una pantalla táctil, o con el mouse en una terminal que muestre imágenes:

| | |
|---|---|
| Un toque | El gato, el clima y Claude reaccionan. Música: los botones van a la canción anterior, pausan o pasan a la siguiente, y la portada abre Spotify (o pausa el navegador). Mensajes: abre WhatsApp o Discord. PC: muestra los programas que más memoria o procesador usan, con un botón que abre el Administrador de tareas. Volumen: el porcentaje silencia. Micrófono: lo silencia para todos los programas, o lo abre |
| Deslizar en una barra de volumen | Cambia el volumen |
| Arrastrar un cuadro | Lo mueve; los que estorban le hacen lugar |
| Dejarlo presionado medio segundo sin mover | Sale un borde: arrastra un lado o una esquina para cambiar su tamaño, o toca la X para ocultarlo. El lápiz de tus cuadros cambia sus opciones. Toca fuera para terminar |
| Tocar un lugar vacío | Eliges qué va ahí: un cuadro que quitaste o [uno tuyo](#tus-propios-cuadros) |

Teclas en la terminal: `a` agrega un cuadro, `g` elige cuántos hay, `t` cambia el tema, `l` muestra las letras, flechas o `+` y `-` para el volumen, `m` silencia, espacio pausa, `n` y `b`
cambian de canción. Los lugares y tamaños se guardan en `jogakbo.conf`. La música, el volumen
y abrir programas necesitan una PC con Windows o Linux.

### Cuántos cuadros

Normalmente salen los que quepan. Para tener siempre los mismos, pulsa `g`, o deja presionado un cuadro y
toca la cuadrícula de su esquina, y elige las columnas y filas: el dock crece o se encoge para llenar la
ventana o la pantalla. Se guarda como `grid = 7x4` (columnas x filas) en `jogakbo.conf`. Con menos lugares,
los cuadros que no caben se ocultan, y vuelven cuando hay sitio.

### Temas

![Cuatro temas](docs/themes.png)

Pulsa `t`, o elige **Tamaño y tema** en un lugar vacío. Hay seis: Pixeles (el de siempre), Suave, Claro, Nord, Dulce y
Ámbar. **Tema nuevo** empieza como copia del actual, y muestra cómo se ve mientras cambias sus colores,
esquinas, letra (cualquier `.ttf` u `.otf`) y estilo: suave o de pixeles.

Cada uno es un archivo de la carpeta `themes`, junto a `jogakbo.conf`. Lo que falta sale de lo demás:

```
title = Bosque
style = smooth
corners = 20
font = /usr/share/fonts/MiLetra.ttf
page = #0b120d
background = #16211a
text = #c5d1c4
accent = #e0a458
```

Los otros colores son `empty`, `ground`, `border`, `gray`, `bright`, `green`, `yellow` y `red`. Si editas el archivo, el dock
cambia al momento. Con el estilo suave, el reproductor, el clima, los mensajes, el micrófono y los iconos de
tus botones se dibujan con curvas, y la portada sale nítida; Claude y el gato siempre son de pixeles, y tus imágenes se quedan como son.

### Tus propios cuadros

Toca un lugar vacío, o la tecla `a`, y elige un reloj, un temporizador, el espacio libre de un disco o un comando
propio: se agrega al momento, y su lápiz cambia sus opciones. Al dejar presionado el cuadro, el lápiz vuelve a salir. La X solo
oculta el cuadro: se puede volver a poner desde cualquier lugar vacío. Cada uno es un archivo de la carpeta
`tiles`, junto a `jogakbo.conf`, que también se puede escribir a mano; el dock lo nota solo:

```
title = Disk
source = disk /
show = bar
color = green
every = 60
```

`source` es `clock` (reloj), `timer MINUTOS`, `disk CARPETA`, `button`, `script COMANDO` o uno de tus [plugins](#plugins); `show` es `number` o `bar`; los
colores son `white`, `accent`, `green`, `yellow`, `orange`, `red`, `pink` y `blue`, o cualquier otro como `#rrggbb`; `every` va en segundos y solo es para scripts y plugins.

Un **script** es cualquier comando: lo que escribe es lo que muestra el cuadro. Basta una línea de texto
(`echo 42`), y una segunda va abajo. Con JSON puede decir más, y todo es opcional:

```
{"value": "3/3", "detail": "All good", "bar": 100, "color": "green", "title": "Tests"}
```

Empieza en la carpeta `tiles`, y al tocar su cuadro se ejecuta otra vez. Solo corre mientras su cuadro se ve,
10 segundos como máximo y nunca dos veces a la vez. Los scripts corren con tus permisos: lee los de
otras personas antes de usarlos. [`scripts/tiles/github.sh`](scripts/tiles/github.sh) es un ejemplo.

En la pantalla de otro aparato no hay scripts ni botones que abran o ejecuten algo, ni se pueden escribir títulos; lo demás funciona.

### Tus propios botones

Elige **Botón** en un lugar vacío: una imagen, y lo que pasa al tocarla.

- **Imagen**: uno de los iconos, o un PNG tuyo. Suelta el archivo sobre la terminal mientras eliges, o cópialo en
  `tiles/images`. Una tira de cuadrados se toma como animación, que se mueve siempre o solo al tocarla.
- **Imagen presionada**: otra mientras lo tocas y hasta que termina lo que hace. Sin ella, el botón se hunde.
- **Al tocarlo**: elige una o varias acciones, una tras otra: cada una empieza cuando la anterior terminó bien. El borde se
  pone verde si salió bien y rojo si falló. **Confirmar** pide tocarlo otra vez, para cosas como apagar la PC.

```
title =
source = button
image = lampara.png
pressed = lampara-on.png
tap = run ~/bin/lampara.sh
```

`image` es un archivo o `icon NOMBRE`; `frames`, cuántos fotogramas hay (`8`, o `4x2` en columnas y filas); `speed`, de 1 a
5 por segundo; `play` es `always` o `touch`; y `confirm = yes`.
Sin título, la imagen llena el cuadro. `tap` es una de estas, y de `tap2` a `tap5` va lo que sigue:

| | |
|---|---|
| `open DIRECCIÓN` | una página, un archivo o un programa |
| `run COMANDO` | cualquier comando |
| `music play`, `next` o `previous` | la música |
| `volume up`, `down` o `mute` | el volumen de la PC |
| `mic` | silencia el micrófono, o lo abre |
| `theme NOMBRE` | otro tema; sin nombre, el siguiente |
| el nombre de un plugin | lo que haga |

Otros cuadros también pueden tener `tap`, menos los temporizadores. Un script puede además elegir su imagen, por ejemplo para mostrar si una lámpara
está encendida: `{"value": "Encendida", "image": "lampara.png", "frame": 1}`. Se ejecuta de nuevo cuando termina el `tap`.

### Plugins

Un plugin es un nuevo tipo de cuadro, una nueva acción, o las dos cosas, con sus propias opciones en los menús. Es un
archivo de la carpeta `plugins`, junto a `jogakbo.conf`, y no hay nada que compilar. Por ejemplo, `plugins/lampara.conf`:

```
title = Lámpara
icon = drop
show = ./lampara.sh estado "$cuarto"
run = ./lampara.sh cambiar "$cuarto"
every = 30
ask = cuarto
cuarto = Cuarto
cuarto.options = cocina, sala
```

- `show` es lo que muestra el cuadro, con las mismas reglas que un script; `run`, lo que se hace al tocar un cuadro. Con los
  dos, tocar el cuadro lo hace.
- `ask` tiene los nombres de lo que se elige en cada cuadro. De cada uno: `NOMBRE` es cómo se llama en pantalla,
  `NOMBRE.example`, `NOMBRE.usual` y, para elegir en vez de escribir, `NOMBRE.options`.
- Lo que se elige llega como variables (`$cuarto`, o `%cuarto%` en Windows). En `sh`, escríbelas entre comillas dobles.
- Los comandos empiezan en la carpeta `plugins`. `icon` es uno de los iconos o un PNG de `tiles/images`.

En [`scripts/plugins`](scripts/plugins) hay dos: un servicio de Linux y la temperatura de una ciudad. Corren con tus
permisos: lee los de otras personas antes de usarlos.

## Instalar en otro aparato

En ese aparato, que debe tener Linux:

```
curl -fsSL https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.sh | sudo sh -s -- --screen USUARIO
```

`USUARIO` es con quien la PC entrará por SSH; se añade al grupo `jogakbo`. Si hay un escritorio
en marcha, el dock se instala pero no se enciende.

El tamaño, el giro y el lugar de cada cuadro se detectan solos. Se cambian en
`/etc/jogakbo.conf`. Para quitarlo:
`sudo sh /opt/jogakbo/install-local.sh --remove`, o `sudo apt remove jogakbo` si vino de un `.deb`.

| | |
|---|---|
| `jogakbo` | verlo en la terminal (por ejemplo `ssh -t usuario@ip jogakbo`); se sale con `q` |
| `jogakbo info` | qué pantalla se detecta y dónde queda cada cuadro |
| `jogakbo simulate 1920x1080 salida.png` | imagen de cómo quedaría en otra pantalla |

### Brillo

La luz de la pantalla gasta mucho más que el dock. En `/etc/jogakbo.conf`, por ejemplo:

```
brightness = 30
night_brightness = 8
```

Van de 1 a 100; la noche es de 22 a 7. Sin estas líneas, la luz no se cambia. El dock nunca apaga la pantalla: de eso se encarga
el sistema. Si el sistema la apaga, el dock la deja así y dibuja menos.

### En una terminal

En una terminal con sixel (Windows Terminal 1.22 o posterior) se ve una **copia exacta** de la
pantalla si la ventana es bastante grande: 128×42 para 1280×800. Si no, sale una versión con
bloques de color.

### Idioma

Pon `language = en`, `es` o `ko` en `/etc/jogakbo.conf` y reinicia el servicio `jogakbo`. Con `auto`
usa el idioma del sistema, o inglés. El clima, las canciones y los nombres llegan en el idioma
de la PC; el clima se traduce si no es el mismo del dock. Para añadir un idioma, mira
`src/lang/texts.rs`.

## Enviar datos desde la PC al aparato

El aparato debe aceptar conexiones SSH.

1. En la PC, una sola vez: `jogakbo connect`. Busca los docks de tu red (versión 0.8.1 o posterior) y
   conecta el que elijas. La primera vez pide su usuario y su contraseña, que recibe `ssh` y no se guarda:
   para entrar después se usa tu clave SSH, que se crea si no tienes.
2. No hay más que hacer: los datos se envían solos, sin ventana, también al iniciar la PC y después de
   actualizar. También vuelve lo que se toca allá. Si el aparato cambia de dirección, se busca de nuevo, y solo
   recibe datos si tiene la misma clave de antes.
3. Claude y otras IA: [lo mismo](#claude-y-otras-ia) que en una terminal.

`jogakbo auto` dice si se está enviando, y `jogakbo auto off` lo apaga. En Windows también aparece en Configuración >
Aplicaciones > Inicio. Si el dock no se encuentra, usa `jogakbo connect usuario@ip`; el aparato contesta en el puerto 48651/udp,
que el instalador abre donde hay `/etc/nftables.d`, como en postmarketOS. En otros cortafuegos hay que abrirlo a mano.

En Windows, para el clima debe estar visible el botón de widgets en la barra. Para los mensajes, la app debe mostrar avisos.

Los datos viajan por SSH. De Claude y otras IA solo se envían su nombre, un código de sesión, el tipo de actividad y
la hora: nunca mensajes, comandos ni archivos. De la música se envían título, artista, avance y
portada de **cualquier** audio del navegador, no solo de YouTube. De los mensajes, la app,
cuántos hay, y el nombre y la hora del último: nunca el texto.

## Compilar

¿Quieres ayudar? [`CONTRIBUTING.md`](CONTRIBUTING.md) (en inglés) dice cómo; para un tema o un plugin no hace falta saber Rust. Puedes escribir en español.

```
sh build.sh             # un ejecutable por procesador, en bin/
sh build.sh x86_64-pc-windows-gnu   # bin/jogakbo.exe
sh package.sh           # todo lo que lleva una versión publicada, en dist/
cargo test
bash scripts/install.sh    # desde la PC: instala en el equipo de tablet.txt, entrando como root
```

Para añadir una pieza al programa mismo: lo que muestra un cuadro es un tipo con el trait `Source` en `src/tiles/custom/sources`,
y lo que hace, uno con el trait `Action` en `src/tiles/custom/actions`. Cada uno declara sus opciones y va en la lista de su
`mod.rs`; los menús, los archivos y las imágenes salen de ahí. Un tema es un archivo de `themes` y su línea en
`src/graphics/theme.rs`.

Para publicar una versión, cámbiala en `Cargo.toml` y sube una etiqueta con el mismo número, como
`v0.6.0`: GitHub la compila y a quien tenga una anterior le sale el aviso.

Licencia: MIT. Letras: Terminus Font para el alfabeto latino, GNU Unifont para el coreano e Inter para los temas suaves, todas con licencia
SIL Open Font License (`fonts/OFL.txt`). `fonts/hangul.py` genera la coreana. Iconos de los temas suaves: Phosphor Icons, MIT (`fonts/PHOSPHOR.txt`).
