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
                           o déjalo presionado sin mover para cambiar su tamaño
jogakbo local              el de esta computadora, aunque haya uno en su pantalla
jogakbo info               qué pantalla se detecta y cómo quedaría el dock
jogakbo service            dibujar en la pantalla (lo arranca el sistema)
jogakbo send usuario@ip    enviar los datos de esta PC a otro aparato
jogakbo hooks IA           qué poner en claude, codex, gemini, copilot, cursor, qwen u otra
                           para que salga en el dock
jogakbo update             instalar la versión más nueva
jogakbo simulate ANCHOxALTO salida.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=CARPETA]
                           imagen de cómo quedaría en otra pantalla
jogakbo states salida.png  hoja con todos los estados de Claude",
        "\
jogakbo                    이 터미널에서 도크 보기 (q로 종료); --blocks: 이미지 없이
                           음량: 화살표 또는 + 와 -, m은 음소거. 음악: 스페이스, n, b
                           마우스나 손가락으로 타일 누르기, 끌어서 옮기기,
                           움직이지 않고 길게 눌러 크기 바꾸기
jogakbo local              화면에 도크가 있어도 이 컴퓨터의 도크 보기
jogakbo info               감지된 화면과 도크 배치 보기
jogakbo service            화면에 그리기 (시스템이 실행)
jogakbo send 사용자@ip     이 PC의 데이터를 다른 기기로 보내기
jogakbo hooks AI           claude, codex, gemini, copilot, cursor, qwen 등을
                           도크에 표시하기 위한 설정 보기
jogakbo update             최신 버전 설치
jogakbo simulate 너비x높이 출력.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=폴더]
                           다른 화면에서의 모습을 이미지로 저장
jogakbo states 출력.png    Claude의 모든 상태를 한 장으로 저장",
    ),
];

pub const HELP: &str = "\
jogakbo                    view the dock in this terminal (q to quit); --blocks: without images
                           volume: arrows or + and -; m mutes. Music: space, n, b
                           with the mouse or a finger: tap a tile, drag it to move it,
                           or hold it still to change its size
jogakbo local              the one of this computer, even if there is one on its screen
jogakbo info               which screen is detected and how the dock would look
jogakbo service            draw on the screen (started by the system)
jogakbo send user@ip       send the data of this PC to another device
jogakbo hooks AI           what to add to claude, codex, gemini, copilot, cursor, qwen
                           or another one for it to appear in the dock
jogakbo update             install the latest version
jogakbo simulate WIDTHxHEIGHT output.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=FOLDER]
                           image of how it would look on another screen
jogakbo states output.png  sheet with all the states of Claude";
