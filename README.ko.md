# Jogakbo(조각보): 터미널을 위한 타일 도크

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md)

![도크: 타일을 옮기고 테마를 바꾸는 모습(데이터는 지어낸 것)](docs/demo.gif)

PC에서 일어나는 일을 한눈에 보여 줍니다. 이름은 조각보에서 따왔습니다.
Rust로 만든 약 3MB짜리 프로그램 하나이며, 두 가지 방법으로 쓸 수 있습니다.

- **터미널에서**: 같은 PC에서 실행합니다. 보조 모니터로 쓰는 태블릿 같은 다른 화면에서 보려면
  창을 그 화면으로 옮겨 전체 화면으로 만드세요.
- **다른 리눅스 기기의 전체 화면에서**: 태블릿, 휴대폰, 라즈베리 파이, 오래된 노트북 등.
  데스크톱 없이 화면에 직접 그립니다.

![1280×800 화면의 도크](docs/dock-ko.png)

- **Claude** (타일 1개): PC에서 Claude Code나 [다른 AI](#claude와-다른-ai)가 하고 있는 작업.
- **음악** (2×2): Spotify나 브라우저에서 재생 중인 곡의 커버. [테마](#테마)에 따라 픽셀 또는 선명한 그림으로 표시합니다.
- **날씨** (타일 1개): Windows 작업 표시줄에 나오는 기온과 날씨를 움직이는 아이콘으로 표시.
  다른 서비스에는 접속하지 않습니다. 리눅스에서는 [설정한 도시](#리눅스에서)의 날씨.
- **메시지** (타일 1개): 가장 최근의 WhatsApp 또는 Discord 알림(앱, 보낸 사람, 개수).
- **PC** (타일 1개): CPU와 메모리 사용량. 누르면 가장 많이 쓰는 프로그램이 보입니다. PC는 그 화면이 열려 있는 동안에만
  프로그램을 찾아 이름을 도크로 보냅니다.
- **음량** (2×1): PC 음량과 재생 중인 프로그램(Spotify, 또는 YouTube나 Netflix를 튼 브라우저)의 음량.
- **마이크** (타일 1개): 프로그램이 듣고 있는지, 음소거 상태인지 표시합니다. 말하는 동안에만 물결이 나옵니다.
- **고양이** (2×1): [장르마다 다르게 춤추고](#고양이), 22시부터 7시까지 자고, 비가 오면 우산을 씁니다.
- **원하는 것**: 시계, 타이머, 디스크, [나만의 버튼](#나만의-버튼), 스크립트, [플러그인](#플러그인)을 코드 수정 없이 추가합니다.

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

`l` 키를 누르거나 빈 곳에서 **크기와 테마**를 고르면 켜고 끌 수 있습니다(`jogakbo.conf`의 `lyrics = yes`). Spotify 노래의 가사가 커버 위에 한 줄씩
나옵니다. 타일 높이가 두 칸 이상이어야 합니다. 가사는 [LRCLIB](https://lrclib.net)에서 가져오며, 이때
노래의 제목, 가수, 길이를 보냅니다. 그래서 직접 켜기 전에는 꺼져 있습니다. 브라우저에서 재생하는
내용은 보내지 않습니다. 시간 정보가 없는 노래는 "대략적인 가사"로 여러 줄을 한꺼번에 보여 줍니다.

가사만 보여 주는 **타일**도 있습니다. 빈 곳을 눌러 **가사**를 고르거나 `lyrics_tile = 3,3 3x2`처럼 위치를 적으세요.
그 타일을 누르면 가사를 조금 빠르게 또는 느리게 할 수 있습니다(`lyrics_offset`, 초).

`lyrics_backup = yes`를 적으면 LRCLIB에 시간 정보가 없는 노래를 [lrcmux](https://lrcmux.dev)(Deezer, KuGou, YouTube Music),
[lrc.red](https://lrc.red), NetEase Cloud Music에서도 찾으며, 그 노래의 정보도 그곳으로 보냅니다.

### 고양이

의상과 무대까지 갖춘 37가지 춤을 춥니다. 록, 펑크 록, 트로트, 반다, 마리아치, 발라드, 살사, 레게톤, 삼바, 플라멩코, 탱고, 발리우드, 디스코, 재즈, 로파이, 동요 등이 있고, 케이팝은
보이 그룹과 걸 그룹의 춤도 다릅니다.

| 케이팝 | 반다 | 디스코 |
|:---:|:---:|:---:|
| ![분홍 리본과 치마를 입고 하트 사이에서 케이팝을 추는 고양이](docs/cat-kpop.gif) | ![흰 모자와 빨간 재킷 차림으로 반다를 추는 고양이](docs/cat-banda.gif) | ![아프로 머리로 미러볼 아래에서 디스코를 추는 고양이](docs/cat-disco.gif) |

| 노르테뇨 | 플라멩코 | 발리우드 |
|:---:|:---:|:---:|
| ![검은 모자를 쓰고 전구 아래에서 아코디언을 켜는 고양이](docs/cat-norteno.gif) | ![빨간 드레스와 부채로 극장에서 플라멩코를 추는 고양이](docs/cat-flamenco.gif) | ![터번을 쓰고 꽃이 떨어지는 궁전 앞에서 춤추는 고양이](docs/cat-bollywood.gif) |

![고양이의 춤과 기념일](docs/cat.png)

박자에 맞춰 춤을 춥니다. 걸음이 박자에 맞고, 조용한 부분에서는 살랑거리기만 하며, 가장 큰 부분에서는 온 힘을 다합니다. 표지 위의
막대도 노래에 따라 움직입니다. 이를 위해 Windows에서는 플레이어의 소리 크기, 즉 볼륨 믹서에 보이는 것과 같은 숫자만 읽습니다. 소리
자체는 절대 듣거나 녹음하거나 보내지 않습니다. 다른 시스템에서는 둘 다 그 장르의 일반적인 빠르기를 따릅니다.

[가사](#가사)를 켜면 노래도 부릅니다. 입이 각 줄의 음절에 맞춰 움직이고, 목소리가 없는 부분에서는 마이크를 내리거나 트럼펫이나 하모니카를 붑니다. 가사에 시간이
없으면 맞추지 않고 부릅니다.

노래와 손길에 반응합니다.

- 노래가 갑자기 커지면 조명과 색종이 사이에서 뛰어오르고, 끝나면 인사하며, 긴 음은 고개를 젖히고 길게 부릅니다.
- 듀엣에서는 고양이 두 마리가 번갈아 부르고, K-pop 그룹은 타일이 두 칸 이상 넓으면 세 마리가 춤춥니다.
- 춤출 때 박자에 맞춰 누르면 한 바퀴 돌고, 네 번 연속 맞추면 선글라스를 씁니다.
- 유명한 안무가 있는 노래는 그 동작을 춥니다. 가사에 시간이 있으면 그 구절을 부를 때 춥니다: What is Love?, TT, Cheer Up, Gee, 쏘리 쏘리, 뚜두뚜두, 강남스타일, Macarena, Payaso de Rodeo, Aserejé, Y.M.C.A., Thriller, Stayin' Alive, Billie Jean, Smooth Criminal, Single Ladies. “What is Love?”은 첫 박자부터 마지막 박자까지 안무 전체를 따라 하며, 안무 영상으로 들어도 마찬가지입니다.
- 가장 많이 들은 노래를 반겨 줍니다. 제목은 이 기기의 `songs.json`(`jogakbo.conf` 옆)에만 저장되며, `favorites = no`로 끌 수 있습니다.

600명이 넘는 가수는 아무 곳에도 묻지 않고 알아봅니다. 나머지는 빈 곳에서 **크기와 테마**를 골라 장르별 춤을 켜면(`jogakbo.conf`의
`style_search = yes`) 모르는 Spotify 노래의 제목과 가수를 Apple Music 검색에 보냅니다. 그래서 직접 켜기 전에는 꺼져 있습니다.
브라우저에서 재생되는 것은 절대 보내지 않습니다.

사는 곳은 사계절(`hemisphere = south`이면 반대)과 기념일에 따라 바뀝니다. 세계 공통 기념일과 언어에 따른 기념일(스페인어는 멕시코,
한국어는 한국)이 있습니다. `holidays = mx, kr`로 고르고 `holidays = no`로 끕니다.

## 터치와 마우스

터치스크린에서는 손가락으로, 이미지를 표시하는 터미널에서는 마우스로 조작합니다.

| | |
|---|---|
| 누르기 | 고양이, 날씨, Claude가 반응합니다. 음악: 버튼으로 이전 곡, 일시정지, 다음 곡, 커버를 누르면 Spotify 열기(브라우저는 일시정지). 메시지: WhatsApp이나 Discord 열기. PC: 메모리나 CPU를 가장 많이 쓰는 프로그램 보기, 작업 관리자를 여는 버튼도 있습니다. 음량: 퍼센트를 누르면 음소거. 마이크: 모든 프로그램에서 음소거하거나 다시 켜기 |
| 음량 막대 밀기 | 음량 조절 |
| 타일 끌기 | 타일 이동. 자리에 있던 타일은 비켜납니다 |
| 움직이지 않고 0.5초 누르기 | 테두리가 나타납니다. 변이나 모서리를 끌어 크기를 바꾸거나 X를 눌러 숨깁니다. 직접 만든 타일은 연필로 옵션을 바꿉니다. 바깥을 누르면 끝납니다 |
| 빈 곳 누르기 | 그 자리에 둘 타일을 고릅니다. 없앤 타일이나 [직접 만든 타일](#나만의-타일) |

터미널 키: `a`는 타일 추가, `g`는 타일 개수, `t`는 테마, `l`은 가사, 화살표 또는 `+`와 `-`는 음량, `m`은 음소거, 스페이스는 일시정지, `n`과 `b`는 곡 변경.
위치와 크기는 `jogakbo.conf`에 저장됩니다. 음악, 음량, 프로그램 열기는 Windows나 리눅스 PC가 필요합니다.

### 타일 개수

기본값은 들어가는 만큼입니다. 항상 같은 개수로 두려면 `g` 키를 누르거나, 타일을 길게 누른 뒤 모서리의
격자를 눌러 열과 행을 고르세요. 도크가 창이나 화면에 맞게 커지거나 작아집니다. `jogakbo.conf`에
`grid = 7x4`(열 x 행)로 저장됩니다. 자리가 줄면 들어가지 않는 타일은 숨겨지고, 자리가 생기면 돌아옵니다.

### 테마

![네 가지 테마](docs/themes.png)

`t` 키를 누르거나 빈 곳에서 **크기와 테마**를 고르세요. 픽셀(기본), 부드럽게, 밝게, 노르드, 캔디, 호박색이 있습니다.
**새 테마**는 현재 테마의 복사본에서 시작하며, 색, 모서리, 글꼴(`.ttf`, `.otf`), 스타일(부드럽게 또는 픽셀)을 바꾸는 동안 미리 볼 수 있습니다.

각 테마는 `jogakbo.conf` 옆 `themes` 폴더의 파일입니다. 빠진 색은 나머지 색에서 만들어집니다:

```
title = Forest
style = smooth
corners = 20
font = /usr/share/fonts/MyFont.ttf
page = #0b120d
background = #16211a
text = #c5d1c4
accent = #e0a458
```

그 밖의 색은 `empty`, `ground`, `border`, `gray`, `bright`, `green`, `yellow`, `red`입니다. 파일을 고치면 바로 반영됩니다.
부드러운 스타일에서는 음악, 날씨, 메시지, 마이크와 버튼 아이콘이 곡선으로 그려지고, 커버는 선명하게 나옵니다. Claude와 고양이는 항상 픽셀이고 직접 넣은 이미지는 그대로입니다.

### 나만의 타일

빈 곳을 누르거나 `a` 키를 눌러 시계, 타이머, 디스크 남은 공간, 내 명령 중에서 고르면 바로 추가됩니다. 설정은
연필로 바꾸며, 타일을 길게 누르면 연필이 다시 나타납니다. X는 타일을 숨기기만 하며, 빈 곳에서 다시 넣을 수 있습니다.
각 타일은 `jogakbo.conf` 옆 `tiles` 폴더의 파일이고, 직접 작성해도 도크가 알아서 반영합니다:

```
title = Disk
source = disk /
show = bar
color = green
every = 60
```

`source`는 `clock`, `timer 분`, `disk 폴더`, `button`, `script 명령`, [플러그인](#플러그인) 중 하나, `show`는 `number` 또는 `bar`, 색은
`white`, `accent`, `green`, `yellow`, `orange`, `red`, `pink`, `blue` 또는 `#rrggbb`입니다. `every`는 초 단위이며 스크립트와 플러그인에만 쓰입니다.

**스크립트**는 어떤 명령이든 됩니다. 출력한 내용이 타일에 표시됩니다. 텍스트 한 줄(`echo 42`)이면 충분하고
둘째 줄은 아래에 나옵니다. JSON으로 더 자세히 쓸 수 있으며 모든 항목은 선택입니다:

```
{"value": "3/3", "detail": "All good", "bar": 100, "color": "green", "title": "Tests"}
```

`tiles` 폴더에서 실행되고, 타일을 누르면 다시 실행됩니다. 타일이 보일 때만, 최대 10초 동안, 동시에 두 번
실행되지 않습니다. 스크립트는 사용자 권한으로 실행되니 남의 것은 먼저 읽어 보세요.
예: [`scripts/tiles/github.sh`](scripts/tiles/github.sh)

다른 기기의 화면에서는 스크립트, 무언가를 열거나 실행하는 버튼, 제목 입력을 쓸 수 없고 나머지는 됩니다.

### 나만의 버튼

빈 자리에서 **버튼**을 고르고 이미지와 누를 때 할 일을 정합니다.

- **이미지**: 내장 아이콘 또는 직접 만든 PNG. 고르는 동안 파일을 터미널에 놓거나 `tiles/images`에 복사하세요.
  정사각형이 이어진 띠는 애니메이션이 되며, 항상 또는 누를 때만 움직입니다.
- **눌린 이미지**: 누르는 동안, 그리고 작업이 끝날 때까지 보입니다. 없으면 버튼이 눌려 들어갑니다.
- **누를 때**: 동작을 하나 이상 차례로 고릅니다. 앞의 동작이 성공하면 다음이 시작됩니다. 성공하면 테두리가 초록색,
  실패하면 빨간색이 됩니다. **먼저 확인**은 PC 끄기 같은 작업을 위해 한 번 더 눌러야 합니다.

```
title =
source = button
image = lamp.png
pressed = lamp-on.png
tap = run ~/bin/lamp.sh
```

`image`는 파일 또는 `icon 이름`, `frames`는 프레임 수(`8`, 또는 열과 행으로 `4x2`), `speed`는 초당 1~5,
`play`는 `always` 또는 `touch`, 그리고 `confirm = yes`입니다.
제목이 없으면 이미지가 타일을 채웁니다. `tap`은 다음 중 하나이고, `tap2`부터 `tap5`까지는 그다음 동작입니다:

| | |
|---|---|
| `open 주소` | 웹 페이지, 파일, 프로그램 |
| `run 명령` | 모든 명령 |
| `music play`, `next`, `previous` | 음악 |
| `volume up`, `down`, `mute` | PC 음량 |
| `mic` | 마이크 끄기/켜기 |
| `theme 이름` | 다른 테마. 이름이 없으면 다음 테마 |
| 플러그인 이름 | 플러그인의 동작 |

타이머를 제외한 다른 타일에도 `tap`을 쓸 수 있습니다. 스크립트가 이미지를 고를 수도 있습니다. 예: 전등이 켜졌는지 표시
`{"value": "켜짐", "image": "lamp.png", "frame": 1}`. `tap`이 끝나면 다시 실행됩니다.

### 플러그인

플러그인은 새로운 종류의 타일이나 동작(또는 둘 다)이며, 메뉴에 자기 설정이 나타납니다. `jogakbo.conf` 옆 `plugins`
폴더의 파일이고 컴파일할 필요가 없습니다. 예: `plugins/lamp.conf`

```
title = Lamp
icon = drop
show = ./lamp.sh state "$room"
run = ./lamp.sh toggle "$room"
every = 30
ask = room
room = Room
room.options = kitchen, bedroom
```

- `show`는 타일에 표시할 내용(스크립트와 같은 규칙), `run`은 누를 때 할 일입니다. 둘 다 있으면 타일을 누를 때 실행됩니다.
- `ask`는 타일마다 고르는 항목의 이름입니다. 항목마다 `이름`은 화면에 보이는 이름이고, `이름.example`, `이름.usual`,
  그리고 입력 대신 고르게 하려면 `이름.options`를 씁니다. 이름은 영문자로 쓰세요.
- 고른 값은 변수로 전달됩니다(`$room`, Windows에서는 `%room%`). `sh`에서는 큰따옴표로 감싸세요.
- 명령은 `plugins` 폴더에서 시작됩니다. `icon`은 내장 아이콘 또는 `tiles/images`의 PNG입니다.

[`scripts/plugins`](scripts/plugins)에 예제가 두 개 있습니다: 리눅스 서비스와 도시의 기온. 사용자 권한으로 실행되니
남의 것은 먼저 읽어 보세요.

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

### 밝기

화면 밝기가 독보다 전력을 훨씬 많이 씁니다. `/etc/jogakbo.conf` 예:

```
brightness = 30
night_brightness = 8
```

1에서 100까지이며, 밤은 22시부터 7시까지입니다. 이 줄이 없으면 밝기를 바꾸지 않습니다. 독은 화면을 끄지 않습니다. 화면을 끄는 것은
시스템이 맡습니다. 시스템이 끄면 독은 그대로 두고 덜 그립니다.

### 터미널에서

sixel을 지원하는 터미널(Windows Terminal 1.22 이상)에서는 창이 충분히 크면 화면과 **똑같은
모습**이 보입니다(1280×800은 128×42 필요). 그렇지 않으면 색 블록으로 된 버전이 나옵니다.

### 언어

`/etc/jogakbo.conf`에서 `language = en`, `es`, `ko` 중 하나로 설정하고 `jogakbo` 서비스를 다시
시작하세요. `auto`는 시스템 언어를 따르며, 없으면 영어입니다. 날씨, 곡 제목, 이름은 PC의
언어로 들어오고, 날씨는 도크의 언어와 다르면 번역됩니다. 언어를 추가하려면 `src/lang/texts.rs`를
참고하세요.

## PC에서 기기로 데이터 보내기

기기가 SSH 접속을 받아야 합니다.

1. PC에서 한 번만: `jogakbo connect`. 네트워크에서 독(버전 0.8.1 이상)을 찾아 고른 것에 연결합니다.
   처음에는 기기의 사용자와 비밀번호를 묻는데, 비밀번호는 `ssh`가 직접 받으며 저장되지 않습니다. 다음부터는
   SSH 키로 접속하고, 키가 없으면 만듭니다.
2. 더 할 일은 없습니다. 데이터는 창 없이 자동으로 전송되며, PC를 켤 때와 업데이트한 뒤에도 계속됩니다. 기기에서
   누른 것도 PC로 전달합니다. 기기의 주소가 바뀌면 다시 찾고, 전과 같은 키를 가진 기기에만 데이터를 보냅니다.
3. Claude와 다른 AI: 터미널에서와 [같습니다](#claude와-다른-ai).

`jogakbo auto`는 전송 중인지 알려 주고, `jogakbo auto off`는 끕니다. Windows에서는 설정 > 앱 > 시작 프로그램에도 나옵니다.
독을 찾지 못하면 `jogakbo connect 사용자@ip`를 쓰세요. 기기는 48651/udp 포트로 응답하며, postmarketOS처럼 `/etc/nftables.d`가
있으면 설치할 때 자동으로 열립니다. 다른 방화벽에서는 직접 열어야 합니다.

Windows에서 날씨를 보내려면 작업 표시줄에 위젯 버튼이 보여야 하고, 메시지는 앱이 알림을 띄워야 합니다.

데이터는 SSH로 전송됩니다. Claude와 다른 AI는 이름, 세션 코드, 활동 종류, 시각만 보내며 메시지, 명령, 파일은
절대 보내지 않습니다. 음악은 YouTube뿐 아니라 브라우저의 **모든** 오디오의 제목, 아티스트, 진행
상황, 커버를 보냅니다. 메시지는 앱, 개수, 마지막 메시지의 이름과 시각만 보내며 내용은 절대
보내지 않습니다.

## 빌드

도움을 주고 싶다면 [`CONTRIBUTING.md`](CONTRIBUTING.md)(영어)를 보세요. 테마나 플러그인은 Rust를 몰라도 만들 수 있습니다.

```
sh build.sh             # 프로세서별 실행 파일, bin/
sh build.sh x86_64-pc-windows-gnu   # bin/jogakbo.exe
sh package.sh           # 배포에 들어가는 모든 파일, dist/
cargo test
bash scripts/install.sh    # PC에서 tablet.txt의 기기에 root로 접속해 설치
```

프로그램 자체에 추가하려면: 타일이 보여 주는 것은 `src/tiles/custom/sources`의 `Source` 트레이트, 하는 일은
`src/tiles/custom/actions`의 `Action` 트레이트입니다. 각각 자기 설정을 선언하고 해당 `mod.rs`의 목록에 넣으면 메뉴와 파일은
자동으로 만들어집니다. 테마는 `themes`의 파일과 `src/graphics/theme.rs`의 한 줄입니다.

새 버전을 내려면 `Cargo.toml`의 버전을 바꾸고 `v0.6.0`처럼 같은 번호의 태그를 올리세요. GitHub가
빌드하고, 이전 버전을 쓰는 사람에게 알림이 나타납니다.

라이선스: MIT. 글꼴: 라틴 문자는 Terminus Font, 한글은 GNU Unifont, 부드러운 테마는 Inter이며 모두 SIL Open Font License입니다
(`fonts/OFL.txt`). 한글 글꼴은 `fonts/hangul.py`로 만듭니다. 부드러운 테마의 아이콘: Phosphor Icons, MIT(`fonts/PHOSPHOR.txt`).
