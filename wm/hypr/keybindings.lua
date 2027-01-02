local var = require("variables")
local dsp = hl.dsp

-- bind("SHIFT + Q", ...)는 SUPER + SHIFT + Q에 연결한다
local function bind(keys, action, options)
    hl.bind(var.mainmod .. " + " .. keys, action, options)
end

local function run(command)
    return dsp.exec_cmd(command)
end

-- 프로그램
bind("Return",                run(var.terminal))
bind("SHIFT + Return",        run(var.browser))
bind("CTRL + SHIFT + Return", run(var.private_browser))
bind("E",                     run(var.filemanager))
bind("Space",                 run(var.ipc("launcher toggle")))
bind("SHIFT + X",             run(var.ipc("lock lock")))

bind("SHIFT + Q", dsp.window.close())
bind("SHIFT + R", dsp.reload_config())
bind("SHIFT + Z", dsp.exit()) -- 묻지 않고 바로 로그아웃한다

-- 스크린샷 (~/Pictures/Screenshots)
bind("SHIFT + S",        run(var.ipc("screenshot area")))
bind("CTRL + S",         run(var.ipc("screenshot window")))
bind("ALT + S",          run(var.ipc("screenshot monitor")))
bind("CTRL + SHIFT + S", run(var.ipc("screenshot full")))

-- 창 상태
bind("F",         dsp.window.float())
bind("SHIFT + F", dsp.window.fullscreen())
bind("M",         dsp.window.pin()) -- 모든 작업 공간에 보인다. 떠 있는 창만 된다
bind("P",         dsp.window.pin())
bind("SHIFT + P", dsp.window.tag({ tag = "cursorlocked" })) -- 마우스를 창 안에 가둔다 (rules.lua)

-- 방향키: 포커스, 창 교환, 모니터 포커스, 창을 다른 모니터로, 창 옮기기(열에 쌓기)
for _, dir in ipairs({ "left", "right", "up", "down" }) do
    bind(dir,                    dsp.focus({ direction = dir }))
    bind("SHIFT + " .. dir,        dsp.window.swap({ direction = dir }))
    bind("CTRL + " .. dir,         dsp.focus({ monitor = dir }))
    bind("CTRL + SHIFT + " .. dir, dsp.window.move({ monitor = dir }))
    bind("ALT + " .. dir,          dsp.window.move({ direction = dir }))
end

-- 창 크기
for dir, by in pairs({ left = { -10, 0 }, right = { 10, 0 }, up = { 0, -10 }, down = { 0, 10 } }) do
    bind("ALT + SHIFT + " .. dir, dsp.window.resize({ x = by[1], y = by[2], relative = true }), { repeating = true })
end
bind("SHIFT + E",        dsp.layout("colresize +conf"))
bind("CTRL + E",         dsp.layout("colresize 0.75"))
bind("CTRL + SHIFT + E", dsp.layout("colresize 0.25"))

-- 열의 순서
bind("Tab",         dsp.layout("swapcol l"))
bind("SHIFT + Tab", dsp.layout("swapcol r"))

-- 작업 공간 번호는 모든 모니터가 함께 쓴다.
-- 1~10은 SUPER, 11~20은 SUPER + CTRL. SHIFT를 더하면 창을 그 번호로 옮긴다.
for i = 1, 10 do
    local key = i % 10
    bind(key,                      dsp.focus({ workspace = i }))
    bind("SHIFT + " .. key,        dsp.window.move({ workspace = i }))
    bind("CTRL + " .. key,         dsp.focus({ workspace = i + 10 }))
    bind("CTRL + SHIFT + " .. key, dsp.window.move({ workspace = i + 10 }))
end
bind("mouse_down", dsp.focus({ workspace = "e+1" }))
bind("mouse_up",   dsp.focus({ workspace = "e-1" }))

-- 지금 작업 공간의 레이아웃만 바꾼다
local LAYOUTS = { "scrolling", "master", "dwindle", "monocle" }

local function set_layout(layout)
    local workspace = hl.get_active_workspace()
    if workspace then
        hl.workspace_rule({ workspace = workspace.addressable_name, layout = layout })
        hl.dispatch(dsp.event("layout")) -- quickshell 바의 레이아웃 아이콘을 바꾼다
    end
end

local function next_layout()
    local workspace = hl.get_active_workspace()
    for i, layout in ipairs(LAYOUTS) do
        if workspace and workspace.tiled_layout == layout then
            return set_layout(LAYOUTS[i % #LAYOUTS + 1])
        end
    end
    set_layout(LAYOUTS[1])
end

bind("S", function() set_layout("scrolling") end)
bind("T", function() set_layout("master") end)
hl.bind("CTRL + ALT + Space", next_layout)

-- 마우스
bind("mouse:272",         dsp.window.drag(),   { mouse = true })
bind("SHIFT + mouse:272", dsp.window.resize(), { mouse = true })

-- 터치패드: 세 손가락이나 네 손가락으로 작업 공간을 넘긴다. SUPER를 누르면 창도 함께 옮긴다.
for _, fingers in ipairs({ 3, 4 }) do
    hl.gesture({ fingers = fingers, direction = "horizontal", action = "workspace" })
    for dir, workspace in pairs({ left = "r+1", right = "r-1" }) do
        hl.gesture({
            fingers   = fingers,
            direction = dir,
            mods      = var.mainmod,
            action    = function() hl.dispatch(dsp.window.move({ workspace = workspace })) end,
        })
    end
end

-- 음량, 밝기, 재생. 잠금 화면에서도 동작한다.
local function media(key, call, repeating)
    hl.bind("XF86" .. key, run(var.ipc(call)), { locked = true, repeating = repeating })
end

media("AudioRaiseVolume",  "volume up",       true)
media("AudioLowerVolume",  "volume down",     true)
media("MonBrightnessUp",   "brightness up",   true)
media("MonBrightnessDown", "brightness down", true)
media("AudioMute",    "volume mute")
media("AudioMicMute", "volume muteMicrophone")
media("AudioPrev",    "media previous")
media("AudioNext",    "media next")
media("AudioPlay",    "media playPause")
media("AudioPause",   "media playPause")
