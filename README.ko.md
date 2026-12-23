# 모든 리눅스 기기 화면을 위한 타일 도크

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md)

리눅스가 설치된 태블릿, 휴대폰, 라즈베리 파이, 오래된 노트북을 PC의 상태를 보여 주는
탁상용 도크로 만들어 줍니다. Rust로 작성된 약 1MB짜리 실행 파일 하나가 화면에 직접
그리므로 데스크톱 환경이나 다른 프로그램이 필요 없습니다.

![1280×800 화면의 도크](docs/dock-ko.png)

- **Claude** (타일 1개): PC에서 Claude Code가 하고 있는 작업.
- **음악** (2×2): Spotify나 브라우저에서 재생 중인 곡의 픽셀 커버.
- **날씨** (타일 1개): Windows 작업 표시줄에 나오는 기온과 날씨를 움직이는 아이콘으로 표시.
  다른 서비스에는 접속하지 않습니다.
- **메시지** (타일 1개): Windows에 온 가장 최근의 WhatsApp 또는 Discord 알림(앱, 보낸 사람, 개수).
- **PC** (타일 1개): CPU와 메모리 사용량.
- **고양이** (2×1): 음악에 맞춰 춤추고, 22시부터 7시까지 자고, 비가 오면 우산을 씁니다.

![Claude 상태](docs/claude.png)

![날씨 상태](docs/weather.png)

![메시지 타일(이름은 지어낸 것)](docs/messages.png)

![고양이와 PC](docs/pet.png)

## 지원 환경

| | |
|---|---|
| 프로세서 | 64비트 ARM, 32비트 ARMv7, 64비트 PC |
| 시스템 | `/dev/fb0`이 있는 리눅스, systemd 또는 OpenRC |
| 화면 | 모든 크기와 회전, 16·24·32비트. 음악 타일은 380×410 필요 |
| 언어 | 영어, 스페인어, 한국어 |
| 데이터를 보내는 PC | Claude: Windows와 리눅스. 나머지: Windows만 |

Huawei MediaPad T3 8에서 사용 중입니다. 0.2 버전은 Debian 13과 Alpine 3.22 가상 머신에서
시험했고, 0.3 패키지는 컨테이너에서 설치와 제거만 시험했습니다. 리눅스에서 보내는 기능은
시험하지 않았습니다. 안드로이드에서는 동작하지 않으며, [postmarketOS](https://postmarketos.org)
같은 리눅스가 설치되어 있어야 합니다.

## 기기에 설치하기

`dist/`의 패키지를 사용합니다(“빌드” 참고).

```
sudo apt install ./dock-tiles_0.3.0_arm64.deb && sudo sh /opt/dock/configure.sh USER   # Debian, Ubuntu, Raspberry Pi OS
tar xzf dock-0.3.0.tar.gz && sudo sh dock-0.3.0/install-local.sh USER                  # 그 밖의 배포판
```

`USER`는 PC가 SSH로 접속할 사용자이며 `dock` 그룹에 추가됩니다. 데스크톱 환경이 실행 중이면
도크는 설치만 되고 시작되지 않습니다.

크기, 회전, 타일 위치는 자동으로 정해집니다. `/etc/dock.conf`에서 바꿀 수 있습니다.
제거: `sudo apt remove dock-tiles` 또는 `install-local.sh --remove`.

| | |
|---|---|
| `dock` | 터미널에서 보기(예: `ssh -t user@ip dock`), `q`로 종료 |
| `dock info` | 감지된 화면과 각 타일의 위치 |
| `dock simulate 1920x1080 output.png` | 다른 화면에서의 모습을 이미지로 저장 |

sixel을 지원하는 터미널(Windows Terminal 1.22 이상)에서는 창이 충분히 크면 화면과 **똑같은
모습**이 보입니다(1280×800은 128×42 필요). 그렇지 않으면 색 블록으로 된 버전이 나옵니다.

### 언어

`/etc/dock.conf`에서 `language = en`, `es`, `ko` 중 하나로 설정하고 `dock` 서비스를 다시
시작하세요. `auto`는 시스템 언어를 따르며, 없으면 영어입니다. 날씨, 곡 제목, 이름은 PC의
언어로 들어오고, 날씨는 도크의 언어와 다르면 번역됩니다. 언어를 추가하려면 `src/lang.rs`를
참고하세요.

## PC에서 데이터 보내기

비밀번호 없이 키로 SSH 접속이 되어야 합니다.

1. `dock/tablet.example.txt`를 `dock/tablet.txt`로 복사하고 `user@ip`를 적습니다.
2. Claude: `dock/hooks.example.json`의 내용을 경로를 고쳐 `~/.claude/settings.json`에 추가합니다.
3. 나머지(Windows): `powershell -ExecutionPolicy Bypass -WindowStyle Hidden -File dock\sender.ps1`.
   날씨는 작업 표시줄에 위젯 버튼이 보여야 하고, 메시지는 앱이 Windows 알림을 띄워야 합니다.
   `-Messages whatsapp`은 앱을 제한하고(`''`는 끄기), `-NoNames`는 보낸 사람을 전송하지 않습니다.

데이터는 SSH로 전송됩니다. Claude는 세션 코드, 활동 종류, 시각만 보내며 메시지, 명령, 파일은
절대 보내지 않습니다. 음악은 YouTube뿐 아니라 브라우저의 **모든** 오디오의 제목, 아티스트, 진행
상황, 커버를 보냅니다. 메시지는 앱, 개수, 마지막 메시지의 이름과 시각만 보내며 내용은 절대
보내지 않습니다.

## 빌드

```
sh build.sh             # 프로세서별 실행 파일, bin/
sh package.sh           # .tar.gz와 .deb, dist/
cargo test
bash dock/install.sh    # PC에서 tablet.txt의 기기에 root로 접속해 설치
```

글꼴: 라틴 문자는 Terminus Font, 한글은 GNU Unifont이며 둘 다 SIL Open Font License입니다
(`fonts/OFL.txt`). 한글 글꼴은 `fonts/hangul.py`로 만듭니다.
