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
    // volume
    ("Volume", "Volumen", "음량"),
    ("Muted", "Silenciado", "음소거"),
    // microphone
    ("Mic in use", "Te están oyendo", "마이크 사용 중"),
    ("Mic muted", "Mic silenciado", "마이크 음소거"),
    ("Mic not in use", "Mic sin usar", "마이크 대기 중"),
    // pet
    ("Dancing", "Bailando", "춤추는 중"),
    ("Under the umbrella", "Bajo el paraguas", "우산 쓰는 중"),
    ("Strolling", "Paseando", "산책 중"),
    ("Resting", "Descansando", "쉬는 중"),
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
    ("Drawings", "Dibujos", "그림"),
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
jogakbo local              el de esta computadora, aunque haya uno en su pantalla
jogakbo info               qué pantalla se detecta y cómo quedaría el dock
jogakbo service            dibujar en la pantalla (lo arranca el sistema)
jogakbo send usuario@ip    enviar los datos de esta PC a otro aparato
jogakbo hooks IA           qué poner en claude, codex, gemini, copilot, cursor, qwen u otra
                           para que salga en el dock
jogakbo update             instalar la versión más nueva
jogakbo simulate ANCHOxALTO salida.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=CARPETA] [home=CARPETA]
                           imagen de cómo quedaría en otra pantalla
jogakbo states salida.png  hoja con todos los estados de Claude",
        "\
jogakbo                    이 터미널에서 도크 보기 (q로 종료); --blocks: 이미지 없이
                           음량: 화살표 또는 + 와 -, m은 음소거. 음악: 스페이스, n, b
                           마우스나 손가락으로 타일 누르기, 끌어서 옮기기,
                           움직이지 않고 길게 눌러 크기를 바꾸거나 없애기,
                           빈 곳을 누르거나 a 키로 타일 추가,
                           g: 타일 개수; t: 테마
jogakbo local              화면에 도크가 있어도 이 컴퓨터의 도크 보기
jogakbo info               감지된 화면과 도크 배치 보기
jogakbo service            화면에 그리기 (시스템이 실행)
jogakbo send 사용자@ip     이 PC의 데이터를 다른 기기로 보내기
jogakbo hooks AI           claude, codex, gemini, copilot, cursor, qwen 등을
                           도크에 표시하기 위한 설정 보기
jogakbo update             최신 버전 설치
jogakbo simulate 너비x높이 출력.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=폴더] [home=폴더]
                           다른 화면에서의 모습을 이미지로 저장
jogakbo states 출력.png    Claude의 모든 상태를 한 장으로 저장",
    ),
];

pub const HELP: &str = "\
jogakbo                    view the dock in this terminal (q to quit); --blocks: without images
                           volume: arrows or + and -; m mutes. Music: space, n, b
                           with the mouse or a finger: tap a tile, drag it to move it,
                           or hold it still to change its size or remove it;
                           tap an empty place, or press a, to add another one;
                           g: how many tiles there are; t: the theme
jogakbo local              the one of this computer, even if there is one on its screen
jogakbo info               which screen is detected and how the dock would look
jogakbo service            draw on the screen (started by the system)
jogakbo send user@ip       send the data of this PC to another device
jogakbo hooks AI           what to add to claude, codex, gemini, copilot, cursor, qwen
                           or another one for it to appear in the dock
jogakbo update             install the latest version
jogakbo simulate WIDTHxHEIGHT output.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=FOLDER] [home=FOLDER]
                           image of how it would look on another screen
jogakbo states output.png  sheet with all the states of Claude";
