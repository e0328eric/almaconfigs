require("env")
require("monitors")
require("autostart")
require("keybindings")
require("rules")

-- 옵션 목록: https://wiki.hypr.land/Configuring/Core/Config-Options/
hl.config({
    general = {
        layout      = "scrolling",
        -- 창 사이 간격은 양쪽 창의 gaps_in을 더한 값이다
        gaps_in     = 4,
        gaps_out    = 7,
        border_size = 3,
        col = {
            active_border   = "rgb(01ccff)",
            inactive_border = "rgb(182545)",
        },
    },

    scrolling = {
        direction                = "right",
        column_width             = 0.5,
        explicit_column_widths   = "0.5, 1.0", -- SUPER+SHIFT+E로 바꾸는 너비
        fullscreen_on_one_column = true,
        focus_fit_method         = 1, -- 창이 화면에 들어올 만큼만 민다
    },

    master = {
        new_status = "master",
    },

    decoration = {
        rounding = 0,
        shadow = {
            enabled      = true,
            range        = 4,
            render_power = 3,
            color        = "rgba(1a1a1aee)",
        },
        blur = {
            enabled  = true,
            size     = 3,
            passes   = 1,
            vibrancy = 0.1696,
        },
    },

    input = {
        kb_layout    = "us",
        follow_mouse = 0, -- 마우스를 올려도 포커스가 바뀌지 않는다
        touchpad = {
            natural_scroll = true,
        },
    },

    cursor = {
        -- LilpaTheme은 XCursor 테마만 설치되어 있다
        enable_hyprcursor = false,
    },

    xwayland = {
        -- X11 앱(Proton 게임)이 배율을 적용하지 않은 실제 해상도를 쓴다
        force_zero_scaling = true,
    },

    render = {
        -- 전체 화면 영상에서 HDR로 바뀌면 BOE HDMI 모니터가 꺼졌다 켜지고 어두워진다
        cm_auto_hdr = 0,
    },

    misc = {
        force_default_wallpaper = 0,
        disable_hyprland_logo   = true,
        render_unfocused_fps    = 60, -- rules.lua의 render_unfocused 창에 적용된다
        -- 잠긴 동안 quickshell이 죽어도 다시 켜지면 비밀번호를 넣을 수 있게 한다
        allow_session_lock_restore = true,
    },
})

-- 애니메이션
hl.curve("my_bezier", { type = "bezier", points = { { 0.05, 0.9 }, { 0.1, 1.05 } } })

hl.animation({ leaf = "windows",    enabled = true, speed = 7, bezier = "my_bezier" })
hl.animation({ leaf = "windowsIn",  enabled = true, speed = 7, bezier = "my_bezier", style = "slide" })
hl.animation({ leaf = "windowsOut", enabled = true, speed = 7, bezier = "my_bezier", style = "slide" })
hl.animation({ leaf = "fade",       enabled = true, speed = 7, spring = "default" })
hl.animation({ leaf = "workspaces", enabled = true, speed = 6, bezier = "my_bezier", style = "slide" })
