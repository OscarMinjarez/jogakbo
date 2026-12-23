# Dock de cuadros para la pantalla de cualquier Linux

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md)

Convierte una tablet, un celular, una Raspberry Pi o una laptop vieja con Linux en un dock
de escritorio que muestra lo que pasa en la PC. Es un solo ejecutable de alrededor de 1 MB,
escrito en Rust, que dibuja directo en la pantalla: no necesita escritorio ni otros programas.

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
| Sistema | Linux con `/dev/fb0`, con systemd u OpenRC |
| Pantalla | Cualquier tamaño y giro, de 16, 24 o 32 bits. La música necesita 380×410 |
| Idiomas | Inglés, español y coreano |
| PC que envía | Claude: Windows y Linux. Lo demás: solo Windows |

En uso en una Huawei MediaPad T3 8. La versión 0.2 se probó en máquinas virtuales con
Debian 13 y Alpine 3.22; de los paquetes 0.3 solo se probó instalarlos y quitarlos en
contenedores. El envío desde Linux está sin probar. Android no sirve: el aparato tiene que
tener Linux, por ejemplo [postmarketOS](https://postmarketos.org).

## Instalar en el aparato

Con el paquete de `dist/` (ver «Compilar»):

```
sudo apt install ./dock-tiles_0.3.0_arm64.deb && sudo sh /opt/dock/configure.sh USUARIO   # Debian, Ubuntu, Raspberry Pi OS
tar xzf dock-0.3.0.tar.gz && sudo sh dock-0.3.0/install-local.sh USUARIO                  # cualquier otra
```

`USUARIO` es con quien la PC entrará por SSH; se añade al grupo `dock`. Si hay un escritorio
en marcha, el dock se instala pero no se enciende.

El tamaño, el giro y el lugar de cada cuadro se detectan solos. Se cambian en
`/etc/dock.conf`. Para quitarlo: `sudo apt remove dock-tiles`, o `install-local.sh --remove`.

| | |
|---|---|
| `dock` | verlo en la terminal (por ejemplo `ssh -t usuario@ip dock`); se sale con `q` |
| `dock info` | qué pantalla se detecta y dónde queda cada cuadro |
| `dock simulate 1920x1080 salida.png` | imagen de cómo quedaría en otra pantalla |

En una terminal con sixel (Windows Terminal 1.22 o posterior) se ve una **copia exacta** de la
pantalla si la ventana es bastante grande: 128×42 para 1280×800. Si no, sale una versión con
bloques de color.

### Idioma

Pon `language = en`, `es` o `ko` en `/etc/dock.conf` y reinicia el servicio `dock`. Con `auto`
usa el idioma del sistema, o inglés. El clima, las canciones y los nombres llegan en el idioma
de la PC; el clima se traduce si no es el mismo del dock. Para añadir un idioma, mira
`src/lang.rs`.

## Enviar datos desde la PC

Hace falta entrar por SSH con clave, sin contraseña.

1. Copia `dock/tablet.example.txt` a `dock/tablet.txt` y pon `usuario@ip`.
2. Claude: añade `dock/hooks.example.json` a `~/.claude/settings.json`, con tu ruta.
3. Lo demás (Windows): `powershell -ExecutionPolicy Bypass -WindowStyle Hidden -File dock\sender.ps1`.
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
sh package.sh           # .tar.gz y .deb, en dist/
cargo test
bash dock/install.sh    # desde la PC: instala en el equipo de tablet.txt, entrando como root
```

Letras: Terminus Font para el alfabeto latino y GNU Unifont para el coreano, las dos con licencia
SIL Open Font License (`fonts/OFL.txt`). `fonts/hangul.py` genera la coreana.
