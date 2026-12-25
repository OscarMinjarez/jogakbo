# Jogakbo(조각보): 터미널을 위한 타일 도크

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md)

PC에서 일어나는 일을 한눈에 보여 줍니다. 이름은 조각보에서 따왔습니다.
Rust로 만든 약 2MB짜리 프로그램 하나이며, 두 가지 방법으로 쓸 수 있습니다.

- **터미널에서**: 같은 PC에서 실행합니다. 보조 모니터로 쓰는 태블릿 같은 다른 화면에서 보려면
  창을 그 화면으로 옮겨 전체 화면으로 만드세요.
- **다른 리눅스 기기의 전체 화면에서**: 태블릿, 휴대폰, 라즈베리 파이, 오래된 노트북 등.
  데스크톱 없이 화면에 직접 그립니다.

![1280×800 화면의 도크](docs/dock-ko.png)

- **Claude** (타일 1개): PC에서 Claude Code나 [다른 AI](#claude와-다른-ai)가 하고 있는 작업.
- **음악** (2×2): Spotify나 브라우저에서 재생 중인 곡의 픽셀 커버.
- **날씨** (타일 1개): Windows 작업 표시줄에 나오는 기온과 날씨를 움직이는 아이콘으로 표시.
  다른 서비스에는 접속하지 않습니다. 리눅스에서는 [설정한 도시](#리눅스에서)의 날씨.
- **메시지** (타일 1개): 가장 최근의 WhatsApp 또는 Discord 알림(앱, 보낸 사람, 개수).
- **PC** (타일 1개): CPU와 메모리 사용량.
- **음량** (2×1): PC 음량과 재생 중인 프로그램(Spotify, 또는 YouTube나 Netflix를 튼 브라우저)의 음량.
- **마이크** (타일 1개): 프로그램이 듣고 있는지, 음소거 상태인지 표시합니다. 리눅스에서는 목소리에 맞춰 움직입니다.
- **고양이** (2×1): 음악에 맞춰 춤추고, 22시부터 7시까지 자고, 비가 오면 우산을 씁니다.

![Claude 상태](docs/claude.png)

![날씨 상태](docs/weather.png)

![메시지 타일(이름은 지어낸 것)](docs/messages.png)

![고양이와 PC](docs/pet.png)

## 지원 환경

| | |
|---|---|
| 프로세서 | 64비트 ARM, 32비트 ARMv7, 64비트 PC |
| 터미널에서 | Windows와 리눅스: 모두 지원. macOS: 열리지만 Claude만 작동, 시험하지 않음 |
| 전체 화면에서 | `/dev/fb0`이 있는 리눅스, systemd 또는 OpenRC |
| 화면 | 모든 크기와 회전, 16·24·32비트. 음악 타일은 380×410 필요 |
| 언어 | 영어, 스페인어, 한국어 |
| 데이터를 보내는 PC | Windows 또는 리눅스 |

Huawei MediaPad T3 8에서 사용 중입니다. 0.2 버전은 Debian 13과 Alpine 3.22 가상 머신에서
시험했고, 0.6 패키지는 컨테이너에서 설치, 업데이트, 제거만 시험했습니다. 리눅스 데스크톱의
데이터는 KDE Plasma와 PipeWire를 쓰는 Ubuntu 26.04에서 시험했고, 다른 기기로 보내는 기능은 모의
연결로만 시험했습니다. 안드로이드에서는 동작하지 않으며, [postmarketOS](https://postmarketos.org)
같은 리눅스가 설치되어 있어야 합니다.

## 설치

Windows에서는 PowerShell에서:

```
irm https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.ps1 | iex
```

리눅스와 macOS에서 터미널로 보려면:

```
curl -fsSL https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.sh | sh
```

다른 기기의 전체 화면에 설치하려면 [아래](#다른-기기에-설치하기)를 보세요.

**새 버전.** 도크는 하루에 한 번 GitHub에서 최신 버전을 확인하고, 새 버전이 있으면 타일 위에
알려 줍니다. `jogakbo update`로 설치합니다(기기에서는 `sudo jogakbo update`). 저절로 설치되지
않으며 사용자에 관한 정보는 보내지 않습니다. 확인하지 않으려면 `jogakbo.conf`에 `updates = no`를
적으세요.

## 터미널에서 사용하기

```
jogakbo          # q로 종료
```

Windows와 리눅스에서는 도크가 열려 있는 동안 음악, 날씨, 메시지, 사용량을 직접 읽습니다. Windows Terminal
1.22 이상이나 Konsole처럼 sixel을 지원하는 터미널이 필요합니다. 130×44이면 모든 타일이 보이고, 더 작은 창에서는
들어가는 타일만 보입니다. 다른 터미널에서는 음악과 Claude만 색 블록으로 표시됩니다.

Claude 타일을 쓰려면 `jogakbo hooks claude`가 보여 주는 내용을 `~/.claude/settings.json`에 추가하세요.
bash가 필요하며, Windows에서는 Git에 들어 있습니다. 설정 파일은 Windows에서는 `%LOCALAPPDATA%\jogakbo\jogakbo.conf`, 리눅스에서는
`~/.local/state/jogakbo/jogakbo.conf`이며, `scripts/jogakbo.conf`가 예시입니다.

### Claude와 다른 AI

`jogakbo hooks 이름`은 `claude`, `codex`, `gemini`, `copilot`, `cursor`, `qwen`에 무엇을 어느 파일에 추가할지 보여
줍니다. Codex는 `/hooks`로 승인도 해야 합니다. AI마다 마스코트 색이 다르고, 여러 개가 동시에 있으면 확인이
필요한 것이 먼저 나옵니다.

다른 프로그램도 명령 하나로 작업 상태를 알릴 수 있으며, `jogakbo hooks`가 그 명령을 보여 줍니다. 예를 들어 Aider:

```
aider --notifications-command "bash ~/.local/state/jogakbo/claude-hook.sh aider waiting"
```

실제 프로그램으로 시험한 것은 Claude Code뿐이며, 나머지는 각 문서를 따랐습니다.

### 리눅스에서

날씨 말고는 설정할 것이 없습니다.

- **음악**: 브라우저를 포함해 데스크톱에서 제어할 수 있는(MPRIS) 모든 플레이어. Spotify처럼 인터넷에
  있는 커버는 그곳에서 내려받습니다.
- **음량과 마이크**: PipeWire와 PulseAudio에서 모두 되는 `pactl`을 씁니다. 없으면
  `pulseaudio-utils`(Arch는 `libpulse`)를 설치하세요. 목소리에 맞춰 움직이도록 마이크 음량을 재지만, 다른
  프로그램이 이미 듣고 있고 음소거가 아닐 때만 잽니다. 소리는 저장하거나 보내지 않습니다.
- **메시지**: 도크가 열려 있는 동안 프로그램이나 Chrome, Brave 같은 브라우저의 웹 페이지에서 온 알림.
  이를 찾으려고 데스크톱의 모든 알림을 보지만, 앱, 이름, 시각만 저장합니다.
- **날씨**: `jogakbo.conf`에 `city = Seoul` 또는 `city = 37.57,126.98`을 적습니다.
  [Open-Meteo](https://open-meteo.com)에서 가져오며 이때 도시를 보냅니다. 적지 않으면 아무것도 묻지
  않습니다. 화씨는 `fahrenheit = yes`.

### 가사

`jogakbo.conf`에 `lyrics = yes`를 적으면 Spotify 노래의 가사가 커버 위에 한 줄씩
나옵니다. 타일 높이가 두 칸 이상이어야 합니다. 가사는 [LRCLIB](https://lrclib.net)에서 가져오며, 이때
노래의 제목, 가수, 길이를 보냅니다. 그래서 직접 켜기 전에는 꺼져 있습니다. 브라우저에서 재생하는
내용은 보내지 않습니다.

## 터치와 마우스

터치스크린에서는 손가락으로, 이미지를 표시하는 터미널에서는 마우스로 조작합니다.

| | |
|---|---|
| 누르기 | 고양이, 날씨, Claude가 반응합니다. 음악: 버튼으로 이전 곡, 일시정지, 다음 곡, 커버를 누르면 Spotify 열기(브라우저는 일시정지). 메시지: WhatsApp이나 Discord 열기. PC: 작업 관리자 열기. 음량: 퍼센트를 누르면 음소거. 마이크: 모든 프로그램에서 음소거하거나 다시 켜기 |
| 음량 막대 밀기 | 음량 조절 |
| 타일 끌기 | 타일 이동. 자리에 있던 타일은 비켜납니다 |
| 움직이지 않고 0.5초 누르기 | 테두리가 나타납니다. 변이나 모서리를 끌어 크기를 바꾸고, 바깥을 누르면 끝납니다 |

터미널 키: 화살표 또는 `+`와 `-`는 음량, `m`은 음소거, 스페이스는 일시정지, `n`과 `b`는 곡 변경.
위치와 크기는 `jogakbo.conf`에 저장됩니다. 음악, 음량, 프로그램 열기는 Windows나 리눅스 PC가 필요합니다.

## 다른 기기에 설치하기

리눅스가 설치된 그 기기에서:

```
curl -fsSL https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.sh | sudo sh -s -- --screen USER
```

`USER`는 PC가 SSH로 접속할 사용자이며 `jogakbo` 그룹에 추가됩니다. 데스크톱 환경이 실행 중이면
도크는 설치만 되고 시작되지 않습니다.

크기, 회전, 타일 위치는 자동으로 정해집니다. `/etc/jogakbo.conf`에서 바꿀 수 있습니다.
제거: `sudo sh /opt/jogakbo/install-local.sh --remove`, `.deb`로 설치했다면 `sudo apt remove jogakbo`.

| | |
|---|---|
| `jogakbo` | 터미널에서 보기(예: `ssh -t user@ip jogakbo`), `q`로 종료 |
| `jogakbo info` | 감지된 화면과 각 타일의 위치 |
| `jogakbo simulate 1920x1080 output.png` | 다른 화면에서의 모습을 이미지로 저장 |

sixel을 지원하는 터미널(Windows Terminal 1.22 이상)에서는 창이 충분히 크면 화면과 **똑같은
모습**이 보입니다(1280×800은 128×42 필요). 그렇지 않으면 색 블록으로 된 버전이 나옵니다.

### 언어

`/etc/jogakbo.conf`에서 `language = en`, `es`, `ko` 중 하나로 설정하고 `jogakbo` 서비스를 다시
시작하세요. `auto`는 시스템 언어를 따르며, 없으면 영어입니다. 날씨, 곡 제목, 이름은 PC의
언어로 들어오고, 날씨는 도크의 언어와 다르면 번역됩니다. 언어를 추가하려면 `src/lang/texts.rs`를
참고하세요.

## PC에서 기기로 데이터 보내기

비밀번호 없이 키로 SSH 접속이 되어야 합니다.

1. `~/.local/state/jogakbo/device.txt`(Windows는 `%LOCALAPPDATA%\jogakbo`)에 `user@ip`를 적습니다.
   2번이 대신 해 줍니다.
2. `jogakbo send user@ip`(다음부터는 `jogakbo send`만). 닫을 때까지 실행되며,
   기기에서 누른 것도 PC로 전달합니다. Windows에서 날씨를 보내려면 작업 표시줄에 위젯 버튼이 보여야 하고, 메시지는 앱이 알림을 띄워야 합니다.
3. Claude와 다른 AI: 터미널에서와 [같습니다](#claude와-다른-ai).

데이터는 SSH로 전송됩니다. Claude와 다른 AI는 이름, 세션 코드, 활동 종류, 시각만 보내며 메시지, 명령, 파일은
절대 보내지 않습니다. 음악은 YouTube뿐 아니라 브라우저의 **모든** 오디오의 제목, 아티스트, 진행
상황, 커버를 보냅니다. 메시지는 앱, 개수, 마지막 메시지의 이름과 시각만 보내며 내용은 절대
보내지 않습니다.

## 빌드

```
sh build.sh             # 프로세서별 실행 파일, bin/
sh build.sh x86_64-pc-windows-gnu   # bin/jogakbo.exe
sh package.sh           # 배포에 들어가는 모든 파일, dist/
cargo test
bash scripts/install.sh    # PC에서 tablet.txt의 기기에 root로 접속해 설치
```

새 버전을 내려면 `Cargo.toml`의 버전을 바꾸고 `v0.6.0`처럼 같은 번호의 태그를 올리세요. GitHub가
빌드하고, 이전 버전을 쓰는 사람에게 알림이 나타납니다.

라이선스: MIT. 글꼴: 라틴 문자는 Terminus Font, 한글은 GNU Unifont이며 둘 다 SIL Open Font License입니다
(`fonts/OFL.txt`). 한글 글꼴은 `fonts/hangul.py`로 만듭니다.
