-- 정규식은 일부가 아니라 전체가 일치해야 한다.

hl.window_rule({
    name  = "suppress-maximize-events",
    match = { class = ".*" },
    suppress_event = "maximize",
})

-- Wine 창: 띄우고, 포커스를 가져가지 않는다
hl.window_rule({
    name  = "wine",
    match = { class = [[(?i).*\.exe]] },
    float = true,
    no_initial_focus = true,
})

-- Wine을 준비하는 창이 입력을 방해하지 않게 한다
hl.window_rule({
    name  = "wineboot-progress-no-focus",
    match = { class = [[(?i)wineboot\.exe]], title = "Wine" },
    no_focus = true,
    suppress_event = "maximize activate activatefocus",
})

-- Steam(Proton) 게임: 창이 보이지 않아도 계속 그린다. 그러지 않으면 1fps 정도로 멈춘다.
hl.window_rule({
    name  = "steam-games",
    match = { class = "steam_app_.*" },
    render_unfocused = true,
})

-- SUPER+SHIFT+P로 표시한 창 안에 마우스를 가둔다
hl.window_rule({
    name  = "cursorlocked",
    match = { tag = "cursorlocked" },
    confine_pointer = true,
})

-- Vivaldi 알림 창 (class와 title이 모두 비어 있다): 오른쪽 위에 띄운다
hl.window_rule({
    name  = "vivaldi-notifications",
    match = { class = "^$", title = "^$", xwayland = false },
    float = true,
    no_initial_focus = true,
    border_size = 0,
    move = { "monitor_w - window_w - 7", 7 },
})

-- XWayland 앱에서 끌어서 놓기가 안 되는 문제를 피한다
hl.window_rule({
    name  = "fix-xwayland-drags",
    match = { class = "^$", title = "^$", xwayland = true, float = true, fullscreen = false, pin = false },
    no_focus = true,
})
