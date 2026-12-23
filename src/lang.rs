//! On-screen text in English, Spanish and Korean. The English text is the key.
use std::{fmt::Display, sync::atomic::{AtomicUsize, Ordering}};

pub const LANGS: [&str; 3] = ["en", "es", "ko"];
static LANG: AtomicUsize = AtomicUsize::new(0);

const TABLE: [(&str, &str, &str); 58] = [
    // Claude
    ("Needs you", "Te necesita", "확인 필요"), ("With helpers", "Con ayudantes", "도우미와 작업 중"), ("Running", "Ejecutando", "실행 중"),
    ("Coding", "Programando", "코딩 중"), ("Reading", "Leyendo", "읽는 중"), ("Working", "Trabajando", "작업 중"), ("On the web", "En la web", "웹 검색 중"),
    ("Thinking", "Pensando", "생각 중"), ("Summarizing", "Resumiendo", "요약 중"), ("Error", "Error", "오류"), ("Done", "Terminado", "완료"),
    ("Ready", "Listo", "준비됨"), ("Sleeping", "Durmiendo", "자는 중"),
    // music
    ("No music", "Sin música", "음악 없음"), ("Paused", "En pausa", "일시정지"), ("Browser", "Navegador", "브라우저"),
    // weather
    ("No data", "Sin datos", "데이터 없음"), ("{} min ago", "Hace {} min", "{}분 전"), ("{} h ago", "Hace {} h", "{}시간 전"),
    ("Sunny", "Soleado", "맑음"), ("Clear", "Despejado", "맑음"), ("Partly cloudy", "Algo nublado", "구름 조금"), ("Cloudy", "Nublado", "흐림"),
    ("Fog", "Niebla", "안개"), ("Drizzle", "Llovizna", "이슬비"), ("Rain", "Lluvia", "비"), ("Thunderstorm", "Tormenta", "뇌우"), ("Snow", "Nieve", "눈"),
    // messages
    ("No messages", "Sin mensajes", "메시지 없음"), ("New message", "Mensaje nuevo", "새 메시지"),
    ("now", "ahora", "방금"), ("{} min", "{} min", "{}분"), ("{} h", "{} h", "{}시간"), ("{} d", "{} d", "{}일"),
    // PC
    ("{} of {} GB", "{} de {} GB", "{} / {} GB"), ("PC offline", "PC sin conexión", "PC 연결 안 됨"),
    // pet
    ("Dancing", "Bailando", "춤추는 중"), ("Under the umbrella", "Bajo el paraguas", "우산 쓰는 중"), ("Strolling", "Paseando", "산책 중"), ("Resting", "Descansando", "쉬는 중"),
    // terminal
    ("Enlarge the window", "Agranda la ventana", "창을 키워 주세요"),
    ("Open the dock in a terminal (over SSH, use ssh -t)", "Abre el dock en una terminal (por SSH, usa ssh -t)", "터미널에서 도크를 여세요 (SSH에서는 ssh -t 사용)"),
    ("Only on Linux", "Solo en Linux", "리눅스에서만 가능합니다"),
    ("Tiles: {}x{}", "Cuadros: {}x{}", "타일: {}x{}"), ("  {}: column {}, row {}", "  {}: columna {}, fila {}", "  {}: {}열 {}행"), ("  {}: not shown", "  {}: no se muestra", "  {}: 표시 안 함"),
    ("{} mm wide", "{} mm de ancho", "너비 {} mm"), ("unknown physical size", "sin medida física", "실제 크기 알 수 없음"),
    ("{}: {}x{}, {} bits, {}, rotation {}, scale {}", "{}: {}x{}, {} bits, {}, giro {}, escala {}", "{}: {}x{}, {}비트, {}, 회전 {}, 배율 {}"),
    // errors
    ("jogakbo.conf: {} = {} does not fit in {}x{}; using auto", "jogakbo.conf: {} = {} no cabe en {}x{}; se usa auto", "jogakbo.conf: {} = {} 값은 {}x{}에 맞지 않아 auto를 사용합니다"),
    ("jogakbo.conf: {} = {} is not valid; using auto", "jogakbo.conf: {} = {} no vale; se usa auto", "jogakbo.conf: {} = {} 값이 잘못되어 auto를 사용합니다"),
    ("Cannot open {}: {}", "No se puede abrir {}: {}", "{}을(를) 열 수 없음: {}"), ("Cannot use {}: {}", "No se puede usar {}: {}", "{}을(를) 사용할 수 없음: {}"),
    ("Cannot draw: {}", "No se puede dibujar: {}", "그릴 수 없음: {}"), ("The size is written like 1920x1080", "El tamaño va como 1920x1080", "크기는 1920x1080처럼 입력하세요"),
    ("Unsupported color format: {} bits {}", "Formato de color no admitido: {} bits {}", "지원하지 않는 색상 형식: {}비트 {}"),
    ("Unknown row length of the screen", "No se sabe el ancho de fila de la pantalla", "화면의 행 길이를 알 수 없음"),
    (HELP, "\
jogakbo                    ver el dock en esta terminal (q para salir); --blocks: sin imágenes
jogakbo local              el de esta computadora, aunque haya uno en su pantalla
jogakbo info               qué pantalla se detecta y cómo quedaría el dock
jogakbo service            dibujar en la pantalla (lo arranca el sistema)
jogakbo simulate ANCHOxALTO salida.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=CARPETA]
                           imagen de cómo quedaría en otra pantalla
jogakbo states salida.png  hoja con todos los estados de Claude", "\
jogakbo                    이 터미널에서 도크 보기 (q로 종료); --blocks: 이미지 없이
jogakbo local              화면에 도크가 있어도 이 컴퓨터의 도크 보기
jogakbo info               감지된 화면과 도크 배치 보기
jogakbo service            화면에 그리기 (시스템이 실행)
jogakbo simulate 너비x높이 출력.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=폴더]
                           다른 화면에서의 모습을 이미지로 저장
jogakbo states 출력.png    Claude의 모든 상태를 한 장으로 저장"),
];

pub const HELP: &str = "\
jogakbo                    view the dock in this terminal (q to quit); --blocks: without images
jogakbo local              the one of this computer, even if there is one on its screen
jogakbo info               which screen is detected and how the dock would look
jogakbo service            draw on the screen (started by the system)
jogakbo simulate WIDTHxHEIGHT output.png [rotation=0-3] [scale=N] [mm=N] [language=en|es|ko] [data=FOLDER]
                           image of how it would look on another screen
jogakbo states output.png  sheet with all the states of Claude";

/// Picks the configured language; with auto, the one of the system, or English.
pub fn set(conf: Option<&str>) {
    let find = |t: &str| LANGS.iter().position(|l| t.to_lowercase().starts_with(l));
    let system = || ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).or_else(crate::sys::language).and_then(|v| find(&v));
    LANG.store(conf.filter(|&c| c != "auto").and_then(find).or_else(system).unwrap_or(0), Ordering::Relaxed);
}
pub fn current() -> usize { LANG.load(Ordering::Relaxed) }

fn look(en: &'static str, lang: usize) -> &'static str {
    TABLE.iter().find(|x| x.0 == en).map_or(en, |x| [x.0, x.1, x.2][lang])
}
pub fn tr(en: &'static str) -> &'static str { look(en, current()) }

/// Translates and replaces each {} with the next value.
pub fn fill(en: &'static str, values: &[&dyn Display]) -> String {
    let mut parts = tr(en).split("{}"); let mut r = parts.next().unwrap_or("").to_string();
    for (i, p) in parts.enumerate() { if let Some(v) = values.get(i) { r += &v.to_string(); } r += p; }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_text_is_translated() {
        let code = [include_str!("tiles.rs"), include_str!("dock.rs"), include_str!("mirror.rs"), include_str!("screen.rs"), include_str!("linux.rs"), include_str!("local.rs"), include_str!("sys.rs"), include_str!("main.rs")].concat();
        for call in ["tr(\"", "fill(\""] {
            for (i, _) in code.match_indices(call) {
                if code[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') { continue; }
                let p = &code[i + call.len()..]; let t = p.split('"').next().unwrap(); assert!(TABLE.iter().any(|x| x.0 == t), "{t}"); }
        }
        for s in crate::tiles::STATES { assert!(TABLE.iter().any(|x| x.0 == s.1), "{}", s.1); }
        for (i, x) in TABLE.iter().enumerate() {
            let n = |t: &str| t.matches("{}").count();
            assert!(n(x.0) == n(x.1) && n(x.0) == n(x.2) && TABLE[..i].iter().all(|y| y.0 != x.0), "{}", x.0);
        }
        let f = crate::font::small();
        for x in &TABLE { for t in [x.0, x.1, x.2] { for l in t.lines() { assert!(l.chars().all(|c| f.has(c)), "{l}"); } } }
    }
}
