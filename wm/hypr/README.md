# Hyprland 설정

Hyprland 0.57.2에서 확인했다. Gentoo에는 `alma-portage`의 hyproverlay로 설치한다.

```sh
ln -s ~/Github/almaconfigs/wm/hypr ~/.config/hypr
```

| 파일 | 내용 |
|---|---|
| `hyprland.lua` | 레이아웃, 모양, 입력, 애니메이션 |
| `variables.lua` | 프로그램 |
| `keybindings.lua` | 단축키, 마우스, 터치패드 |
| `monitors.lua` | 모니터 배치 |
| `rules.lua` | 창 규칙 |
| `env.lua` | 환경 변수 |
| `autostart.lua` | 로그인할 때 실행할 프로그램 |

저장하면 바로 반영된다. 적용하지 않고 오류만 검사하려면 다음을 실행한다.

```sh
Hyprland --verify-config --config ~/Github/almaconfigs/wm/hypr/hyprland.lua
```
