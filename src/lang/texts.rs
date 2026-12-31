//! Every text of the program: in English, Spanish and Korean.

pub const TEXTS: &[(&str, &str, &str)] = &[
    // Claude
    ("Needs you", "Te necesita", "확인 필요"),
    ("With helpers", "Con ayudantes", "도우미와 작업 중"),
    ("Running", "Ejecutando", "실행 중"),
    ("Coding", "Programando", "코딩 중"),
    ("Reading", "Leyendo", "읽는 중"),
    ("Working", "Trabajando", "작업 중"),
    ("On the web", "En la web", "웹 검색 중"),
    ("Thinking", "Pensando", "생각 중"),
    ("Summarizing", "Resumiendo", "요약 중"),
    ("Error", "Error", "오류"),
    ("Done", "Terminado", "완료"),
    ("Ready", "Listo", "준비됨"),
    ("Sleeping", "Durmiendo", "자는 중"),
    // music
    ("No music", "Sin música", "음악 없음"),
    ("Paused", "En pausa", "일시정지"),
    ("Browser", "Navegador", "브라우저"),
    ("Sooner", "Antes", "빠르게"),
    ("Later", "Después", "느리게"),
    ("{} s sooner", "{} s antes", "{}초 빠르게"),
    ("{} s later", "{} s después", "{}초 느리게"),
    ("On time", "A tiempo", "제때"),
    ("Play something on Spotify", "Pon algo en Spotify", "Spotify에서 재생하세요"),
    ("Looking for the lyrics", "Buscando la letra", "가사 찾는 중"),
    ("This song has no lyrics", "Esta canción no tiene letra", "가사가 없는 노래"),
    ("No connection", "Sin conexión", "연결 안 됨"),
    (
        "The title and the artist are sent to lrclib.net",
        "El título y el artista se envían a lrclib.net",
        "제목과 가수를 lrclib.net에 보냅니다",
    ),
    // weather
    ("No data", "Sin datos", "데이터 없음"),
    ("{} min ago", "Hace {} min", "{}분 전"),
    ("{} h ago", "Hace {} h", "{}시간 전"),
    ("Sunny", "Soleado", "맑음"),
    ("Clear", "Despejado", "맑음"),
    ("Partly cloudy", "Algo nublado", "구름 조금"),
    ("Cloudy", "Nublado", "흐림"),
    ("Fog", "Niebla", "안개"),
    ("Drizzle", "Llovizna", "이슬비"),
    ("Rain", "Lluvia", "비"),
    ("Thunderstorm", "Tormenta", "뇌우"),
    ("Snow", "Nieve", "눈"),
    // messages
    ("No messages", "Sin mensajes", "메시지 없음"),
    ("New message", "Mensaje nuevo", "새 메시지"),
    ("now", "ahora", "방금"),
    ("{} min", "{} min", "{}분"),
    ("{} h", "{} h", "{}시간"),
    ("{} d", "{} d", "{}일"),
    // PC
    ("{} of {} GB", "{} de {} GB", "{} / {} GB"),
    ("PC offline", "PC sin conexión", "PC 연결 안 됨"),
    ("Programs", "Programas", "프로그램"),
    ("Asking the PC..", "Preguntando a la PC..", "PC에 묻는 중.."),
    (
        "Update Jogakbo on the PC to see this",
        "Actualiza Jogakbo en la PC para ver esto",
        "PC의 Jogakbo를 업데이트하면 볼 수 있습니다",
    ),
    ("Open the task manager", "Abrir el Administrador de tareas", "작업 관리자 열기"),
    (
        "Left and right: order   Enter: task manager   Esc: back",
        "Izquierda y derecha: orden   Enter: Administrador de tareas   Esc: volver",
        "좌우: 정렬   Enter: 작업 관리자   Esc: 뒤로",
    ),
    // volume
    ("Volume", "Volumen", "음량"),
    ("Muted", "Silenciado", "음소거"),
    // microphone
    ("Mic in use", "Te están oyendo", "마이크 사용 중"),
    ("Mic muted", "Mic silenciado", "마이크 음소거"),
    ("Mic not in use", "Mic sin usar", "마이크 대기 중"),
    // pet
    ("Rock", "Rock", "록"),
    ("Metal", "Metal", "메탈"),
    ("Electronic", "Electrónica", "일렉트로닉"),
    ("Pop", "Pop", "팝"),
    ("K-pop", "K-pop", "케이팝"),
    ("J-pop", "J-pop", "제이팝"),
    ("Hip-hop", "Hip-hop", "힙합"),
    ("Reggaeton", "Reguetón", "레게톤"),
    ("Tropical", "Tropical", "트로피컬"),
    ("Banda", "Banda", "반다"),
    ("Mariachi", "Mariachi", "마리아치"),
    ("Corridos", "Corridos", "코리도"),
    ("Showtime", "Espectáculo", "쇼타임"),
    ("Ballad", "Balada", "발라드"),
    ("Soul", "Soul", "소울"),
    ("Disco", "Disco", "디스코"),
    ("Jazz", "Jazz", "재즈"),
    ("Classical", "Clásica", "클래식"),
    ("Reggae", "Reggae", "레게"),
    ("Country", "Country", "컨트리"),
    ("Christmas", "Navideña", "크리스마스"),
    ("Norteño", "Norteña", "노르테뇨"),
    ("Salsa", "Salsa", "살사"),
    ("Bachata", "Bachata", "바차타"),
    ("Merengue", "Merengue", "메렝게"),
    ("Samba", "Samba", "삼바"),
    ("Tango", "Tango", "탱고"),
    ("Flamenco", "Flamenco", "플라멩코"),
    ("Punk", "Punk", "펑크 록"),
    ("Blues", "Blues", "블루스"),
    ("Funk", "Funk", "펑크"),
    ("Lo-fi", "Lo-fi", "로파이"),
    ("Bollywood", "Bollywood", "발리우드"),
    ("Trot", "Trot", "트로트"),
    ("For children", "Infantil", "동요"),
    ("Happy New Year", "¡Feliz año!", "새해 복 많이"),
    ("Three Kings", "Reyes Magos", "동방 박사"),
    ("Happy Seollal", "Feliz Seollal", "즐거운 설날"),
    ("With love", "Con amor", "사랑해요"),
    ("Children's Day", "Día del Niño", "어린이날"),
    ("Mother's Day", "Día de la Madre", "어머니날"),
    ("Viva Mexico!", "¡Viva México!", "비바 멕시코!"),
    ("Hangul Day", "Día del hangul", "한글날"),
    ("Happy Chuseok", "Feliz Chuseok", "즐거운 추석"),
    ("Boo!", "¡Bu!", "으스스!"),
    ("Day of the Dead", "Día de Muertos", "망자의 날"),
    ("Happy holidays", "Felices fiestas", "즐거운 연말"),
    ("Dancing", "Bailando", "춤추는 중"),
    ("Under the umbrella", "Bajo el paraguas", "우산 쓰는 중"),
    ("Strolling", "Paseando", "산책 중"),
    ("Resting", "Descansando", "쉬는 중"),
    ("My favorite!", "¡Mi favorita!", "내 최애 곡!"),
    ("Combo", "Combo", "콤보"),
    ("Purring", "Ronroneando", "가르랑거리는 중"),
    // tiles made by the person
    ("What do you want here?", "¿Qué quieres poner aquí?", "여기에 무엇을 둘까요?"),
    ("This is how it looks", "Así se ve", "미리 보기"),
    ("It will run when added", "Correrá al agregarlo", "추가하면 실행됩니다"),
    ("Whatever you want", "Lo que tú quieras", "원하는 무엇이든"),
    ("Add", "Agregar", "추가"),
    ("Something is not written yet", "Falta escribir algo", "아직 입력하지 않은 항목이 있습니다"),
    (
        "Arrows: move   Enter: add   Esc: back",
        "Flechas: moverte   Enter: agregar   Esc: volver",
        "화살표: 이동   Enter: 추가   Esc: 뒤로",
    ),
    (
        "Arrows: move   Enter: choose   Esc: back",
        "Flechas: moverte   Enter: elegir   Esc: volver",
        "화살표: 이동   Enter: 선택   Esc: 뒤로",
    ),
    (
        "Up and down: move   Left and right: change   Esc: back",
        "Arriba y abajo: moverte   Izquierda y derecha: cambiar   Esc: volver",
        "위아래: 이동   좌우: 변경   Esc: 뒤로",
    ),
    ("Columns", "Columnas", "열"),
    ("Rows", "Filas", "행"),
    ("Always {} x {}", "Siempre {} x {}", "항상 {} x {}"),
    ("As many as fit", "Los que quepan", "들어가는 만큼"),
    ("The dock", "El dock", "도크"),
    ("Size and theme", "Tamaño y tema", "크기와 테마"),
    (
        "Show lyrics, from lrclib.net",
        "Mostrar letras, de lrclib.net",
        "가사 보기 (lrclib.net)",
    ),
    ("Approximate lyrics", "Letra aproximada", "대략적인 가사"),
    (
        "Dance each style, asking Apple Music",
        "Bailar según el estilo (Apple Music)",
        "장르별 춤 추기 (Apple Music)",
    ),
    (
        "Do not ask for the style of the songs",
        "No consultar el estilo",
        "노래 장르 묻지 않기",
    ),
    ("Hide the lyrics", "Quitar las letras", "가사 숨기기"),
    ("Change the theme", "Cambiar el tema", "테마 바꾸기"),
    ("Theme", "Tema", "테마"),
    ("Choose a theme", "Elige un tema", "테마 선택"),
    ("New theme", "Tema nuevo", "새 테마"),
    ("Change theme", "Cambiar tema", "테마 수정"),
    ("Change {}", "Cambiar {}", "{} 수정"),
    ("The one that follows", "El siguiente", "다음 테마"),
    ("Pixels", "Pixeles", "픽셀"),
    ("Smooth", "Suave", "부드럽게"),
    ("Light", "Claro", "밝게"),
    ("Nord", "Nord", "노르드"),
    ("Candy", "Dulce", "캔디"),
    ("Amber", "Ámbar", "호박색"),
    ("Style", "Estilo", "스타일"),
    ("Corners", "Esquinas", "모서리"),
    ("Font", "Letra", "글꼴"),
    ("Back", "Fondo", "배경"),
    ("Tiles", "Cuadros", "타일"),
    ("Text", "Texto", "글자"),
    ("Numbers", "Números", "숫자"),
    ("Highlight", "Resaltado", "강조"),
    ("Good", "Bien", "좋음"),
    ("Careful", "Cuidado", "주의"),
    ("Bad", "Mal", "나쁨"),
    ("And then", "Y después", "그다음"),
    ("What does it do?", "¿Qué hace?", "무엇을 할까요?"),
    ("You can add more in {}", "Puedes agregar más en {}", "{}에 더 추가할 수 있습니다"),
    ("Louder", "Más fuerte", "크게"),
    ("Quieter", "Más bajo", "작게"),
    ("Mute", "Silenciar", "음소거하기"),
    ("Mute the mic", "Silenciar micrófono", "마이크 끄기"),
    ("Button", "Botón", "버튼"),
    ("Image", "Imagen", "이미지"),
    ("Choose an image", "Elige una imagen", "이미지 선택"),
    ("None", "Ninguna", "없음"),
    ("No image", "Sin imagen", "이미지 없음"),
    (
        "Drop a PNG here, or copy it to {}",
        "Suelta aquí un PNG, o cópialo en {}",
        "PNG를 여기에 놓거나 {}에 복사하세요",
    ),
    ("Frames", "Fotogramas", "프레임"),
    ("Automatic", "Automático", "자동"),
    ("Speed", "Velocidad", "속도"),
    ("Slow", "Lenta", "느리게"),
    ("Normal", "Normal", "보통"),
    ("Fast", "Rápida", "빠르게"),
    ("It moves", "Se mueve", "움직임"),
    ("Always", "Siempre", "항상"),
    ("When touched", "Al tocarlo", "누를 때"),
    ("Pressed image", "Imagen presionada", "눌린 이미지"),
    ("The same one", "La misma", "같은 이미지"),
    ("Nothing", "Nada", "없음"),
    ("Open", "Abrir", "열기"),
    ("What to open", "Qué abrir", "열 대상"),
    ("Pause", "Pausa", "일시정지"),
    ("Next", "Siguiente", "다음"),
    ("Previous", "Anterior", "이전"),
    ("Ask first", "Confirmar", "먼저 확인"),
    ("Yes", "Sí", "예"),
    ("No", "No", "아니요"),
    ("Again to confirm", "Otra vez: confirmar", "확인: 한 번 더"),
    ("It did not work", "No funcionó", "실패했습니다"),
    ("New tile", "Cuadro nuevo", "새 타일"),
    ("Change tile", "Cambiar cuadro", "타일 수정"),
    ("Title", "Título", "제목"),
    ("Time", "Tiempo", "시간"),
    ("Command", "Comando", "명령"),
    ("Folder", "Carpeta", "폴더"),
    ("Every", "Cada", "주기"),
    ("Show", "Mostrar", "표시"),
    ("Number", "Número", "숫자"),
    ("Number and bar", "Número y barra", "숫자와 막대"),
    ("Color", "Color", "색"),
    ("Save", "Guardar", "저장"),
    ("Delete", "Borrar", "삭제"),
    ("Press again to delete it", "Toca otra vez para borrarlo", "삭제하려면 다시 누르세요"),
    ("Cannot save: {}", "No se pudo guardar: {}", "저장할 수 없음: {}"),
    ("{} s", "{} s", "{}초"),
    ("Music", "Música", "음악"),
    ("Weather", "Clima", "날씨"),
    ("Messages", "Mensajes", "메시지"),
    ("Pet", "Mascota", "고양이"),
    ("Microphone", "Micrófono", "마이크"),
    ("Lyrics", "Letra", "가사"),
    ("Clock", "Reloj", "시계"),
    ("Timer", "Temporizador", "타이머"),
    ("Disk", "Disco", "디스크"),
    ("Your command", "Comando propio", "내 명령"),
    ("free of {} GB", "libres de {} GB", "/ {} GB 남음"),
    ("Tap to start", "Toca para empezar", "눌러서 시작"),
    ("Time is up", "Se acabó el tiempo", "시간 종료"),
    ("Failed: code {}", "Falló: código {}", "실패: 코드 {}"),
    ("Took too long", "Tardó demasiado", "시간 초과"),
    ("Sunday", "Domingo", "일요일"),
    ("Monday", "Lunes", "월요일"),
    ("Tuesday", "Martes", "화요일"),
    ("Wednesday", "Miércoles", "수요일"),
    ("Thursday", "Jueves", "목요일"),
    ("Friday", "Viernes", "금요일"),
    ("Saturday", "Sábado", "토요일"),
    // terminal
    ("Enlarge the window", "Agranda la ventana", "창을 키워 주세요"),
    (
        "Open the dock in a terminal (over SSH, use ssh -t)",
        "Abre el dock en una terminal (por SSH, usa ssh -t)",
        "터미널에서 도크를 여세요 (SSH에서는 ssh -t 사용)",
    ),
    ("Already sending", "Ya se están enviando", "이미 보내는 중입니다"),
    ("No device yet: jogakbo connect", "Aún no hay aparato: jogakbo connect", "아직 기기가 없습니다: jogakbo connect"),
    ("Device: {}", "Aparato: {}", "기기: {}"),
    ("Sending now", "Enviando ahora", "지금 보내는 중"),
    ("Not sending now", "Ahora no se envía nada", "지금은 보내지 않음"),
    ("Starts with the PC", "Se inicia con la PC", "PC를 켜면 시작됨"),
    ("Does not start with the PC", "No se inicia con la PC", "PC를 켜도 시작되지 않음"),
    (
        "It does not stop: end jogakbo by hand",
        "No se detiene: cierra jogakbo a mano",
        "멈추지 않습니다: jogakbo를 직접 종료하세요",
    ),
    ("Looking for docks in your network...", "Buscando docks en tu red...", "네트워크에서 독을 찾는 중..."),
    (
        "No dock answers. It must be on, in the same network, with version {} or later. If you know its address: jogakbo connect user@ip",
        "Ningún dock contesta. Debe estar encendido, en la misma red y con la versión {} o posterior. Si sabes su dirección: jogakbo connect usuario@ip",
        "응답하는 독이 없습니다. 켜져 있고, 같은 네트워크에 있고, 버전 {} 이상이어야 합니다. 주소를 안다면: jogakbo connect 사용자@ip",
    ),
    ("Found: {}", "Encontrado: {}", "찾음: {}"),
    ("Number: ", "Número: ", "번호: "),
    ("User of {}: ", "Usuario de {}: ", "{}의 사용자: "),
    ("That is not a user name", "Eso no es un nombre de usuario", "사용자 이름이 아닙니다"),
    ("Cancelled", "Cancelado", "취소됨"),
    ("Password of {}, only this time:", "Contraseña de {}, solo esta vez:", "{}의 비밀번호, 이번 한 번만:"),
    (
        "The device did not let this PC in",
        "El aparato no dejó entrar a esta PC",
        "기기가 이 PC의 접속을 허용하지 않았습니다",
    ),
    ("Missing: {}", "Falta: {}", "없음: {}"),
    (
        "{} cannot give data to the dock. In that device: ",
        "{} no puede dar datos al dock. En ese aparato: ",
        "{} 사용자는 독에 데이터를 줄 수 없습니다. 그 기기에서: ",
    ),
    ("Connected: {}", "Conectado: {}", "연결됨: {}"),
    (
        "From now on the data is sent by itself, also when the PC starts.",
        "Desde ahora los datos se envían solos, también al iniciar la PC.",
        "이제부터 데이터가 자동으로 전송되며, PC를 켤 때도 마찬가지입니다.",
    ),
    ("To stop it: jogakbo auto off", "Para detenerlo: jogakbo auto off", "멈추려면: jogakbo auto off"),
    ("Only on Windows and Linux", "Solo en Windows y Linux", "Windows와 리눅스에서만 가능합니다"),
    ("Only on Linux", "Solo en Linux", "리눅스에서만 가능합니다"),
    ("Tiles: {}x{}", "Cuadros: {}x{}", "타일: {}x{}"),
    ("  {}: column {}, row {}", "  {}: columna {}, fila {}", "  {}: {}열 {}행"),
    ("  {}: not shown", "  {}: no se muestra", "  {}: 표시 안 함"),
    ("{} mm wide", "{} mm de ancho", "너비 {} mm"),
    ("unknown physical size", "sin medida física", "실제 크기 알 수 없음"),
    (
        "{}: {}x{}, {} bits, {}, rotation {}, scale {}",
        "{}: {}x{}, {} bits, {}, giro {}, escala {}",
        "{}: {}x{}, {}비트, {}, 회전 {}, 배율 {}",
    ),
    // new versions
    ("New version {}: jogakbo update", "Versión nueva {}: jogakbo update", "새 버전 {}: jogakbo update"),
    (
        "Jogakbo {} is the latest version",
        "Jogakbo {} es la versión más nueva",
        "Jogakbo {}은(는) 최신 버전입니다",
    ),
    ("Cannot check for new versions", "No se pudo buscar versiones nuevas", "새 버전을 확인할 수 없음"),
    ("The new version was not installed", "No se instaló la versión nueva", "새 버전을 설치하지 못했습니다"),
    // Claude Code
    ("Add this to {}:", "Agrega esto a {}:", "다음을 {}에 추가하세요:"),
    ("With their own hooks: {}", "Con hooks propios: {}", "자체 훅 지원: {}"),
    (
        "Any other program can say what it is doing with this command:",
        "Cualquier otro programa puede decir qué hace con este comando:",
        "다른 프로그램은 이 명령으로 작업 상태를 알릴 수 있습니다:",
    ),
    // errors
    (
        "jogakbo.conf: {} = {} does not fit in {}x{}; using auto",
        "jogakbo.conf: {} = {} no cabe en {}x{}; se usa auto",
        "jogakbo.conf: {} = {} 값은 {}x{}에 맞지 않아 auto를 사용합니다",
    ),
    (
        "jogakbo.conf: {} = {} is not valid; using auto",
        "jogakbo.conf: {} = {} no vale; se usa auto",
        "jogakbo.conf: {} = {} 값이 잘못되어 auto를 사용합니다",
    ),
    ("Cannot open {}: {}", "No se puede abrir {}: {}", "{}을(를) 열 수 없음: {}"),
    ("Cannot use {}: {}", "No se puede usar {}: {}", "{}을(를) 사용할 수 없음: {}"),
    ("Cannot draw: {}", "No se puede dibujar: {}", "그릴 수 없음: {}"),
    ("The size is written like 1920x1080", "El tamaño va como 1920x1080", "크기는 1920x1080처럼 입력하세요"),
    (
        "Unsupported color format: {} bits {}",
        "Formato de color no admitido: {} bits {}",
        "지원하지 않는 색상 형식: {}비트 {}",
    ),
    (
        "Unknown row length of the screen",
        "No se sabe el ancho de fila de la pantalla",
        "화면의 행 길이를 알 수 없음",
    ),
    (
        HELP,
        "\
jogakbo                    ver el dock en esta terminal (q para salir); --blocks: sin imágenes
                           volumen: flechas o + y -; m silencia. Música: espacio, n, b
                           con el mouse o el dedo: toca un cuadro, arrástralo para moverlo
                           o déjalo presionado sin mover para cambiar su tamaño o quitarlo;
                           toca un lugar vacío, o la tecla a, para agregar otro;
                           g: cuántos cuadros hay; t: el tema
                           l: letras de Spotify, de lrclib.net
jogakbo local              el de esta computadora, aunque haya uno en su pantalla
jogakbo info               qué pantalla se detecta y cómo quedaría el dock
jogakbo service            dibujar en la pantalla (lo arranca el sistema)
jogakbo connect            buscar un dock en tu red y enviarle siempre los datos de esta PC
jogakbo auto [on|off]      ver si se envían solos, encenderlo o apagarlo
jogakbo send usuario@ip    enviarlos solo mientras esta terminal esté abierta
jogakbo hooks IA           qué poner en claude, codex, gemini, copilot, cursor, qwen u otra
                           para que salga en el dock
jogakbo update             instalar la versión más nueva
jogakbo simulate ANCHOxALTO salida.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=CARPETA] [home=CARPETA]
                           imagen de cómo quedaría en otra pantalla
jogakbo states salida.png  hoja con todos los estados de Claude
jogakbo dances salida.png  hoja con todos los bailes del gato",
        "\
jogakbo                    이 터미널에서 도크 보기 (q로 종료); --blocks: 이미지 없이
                           음량: 화살표 또는 + 와 -, m은 음소거. 음악: 스페이스, n, b
                           마우스나 손가락으로 타일 누르기, 끌어서 옮기기,
                           움직이지 않고 길게 눌러 크기를 바꾸거나 없애기,
                           빈 곳을 누르거나 a 키로 타일 추가,
                           g: 타일 개수; t: 테마
                           l: Spotify 가사 (lrclib.net)
jogakbo local              화면에 도크가 있어도 이 컴퓨터의 도크 보기
jogakbo info               감지된 화면과 도크 배치 보기
jogakbo service            화면에 그리기 (시스템이 실행)
jogakbo connect            네트워크에서 독을 찾아 이 PC의 데이터를 항상 보내기
jogakbo auto [on|off]      자동 전송 상태 보기, 켜기, 끄기
jogakbo send 사용자@ip     이 터미널이 열려 있는 동안에만 보내기
jogakbo hooks AI           claude, codex, gemini, copilot, cursor, qwen 등을
                           도크에 표시하기 위한 설정 보기
jogakbo update             최신 버전 설치
jogakbo simulate 너비x높이 출력.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=폴더] [home=폴더]
                           다른 화면에서의 모습을 이미지로 저장
jogakbo states 출력.png    Claude의 모든 상태를 한 장으로 저장
jogakbo dances 출력.png    고양이의 모든 춤을 한 장으로 저장",
    ),
];

pub const HELP: &str = "\
jogakbo                    view the dock in this terminal (q to quit); --blocks: without images
                           volume: arrows or + and -; m mutes. Music: space, n, b
                           with the mouse or a finger: tap a tile, drag it to move it,
                           or hold it still to change its size or remove it;
                           tap an empty place, or press a, to add another one;
                           g: how many tiles there are; t: the theme
                           l: lyrics of Spotify, from lrclib.net
jogakbo local              the one of this computer, even if there is one on its screen
jogakbo info               which screen is detected and how the dock would look
jogakbo service            draw on the screen (started by the system)
jogakbo connect            find a dock in your network and always send it the data of this PC
jogakbo auto [on|off]      see whether it is sent by itself, or turn it on or off
jogakbo send user@ip       send it only while this terminal is open
jogakbo hooks AI           what to add to claude, codex, gemini, copilot, cursor, qwen
                           or another one for it to appear in the dock
jogakbo update             install the latest version
jogakbo simulate WIDTHxHEIGHT output.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=FOLDER] [home=FOLDER]
                           image of how it would look on another screen
jogakbo states output.png  sheet with all the states of Claude
jogakbo dances output.png  sheet with all the dances of the cat";
