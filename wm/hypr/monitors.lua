-- 배율은 해상도가 나누어떨어져야 한다. 2560x1600에서 1.5는 쓸 수 없어서 1.6을 쓴다.
--
-- quickshell의 디스플레이 설정에 저장한 값이 있으면 로그인한 뒤 그 값이 다시 적용된다.

hl.monitor({ output = "",      mode = "preferred",         position = "auto", scale = "auto" })
hl.monitor({ output = "eDP-1", mode = "3200x2000@165.001", position = "0x0",  scale = 2 })

-- 집
hl.monitor({ output = "desc:BOE Display", mode = "2560x1600@120", position = "1600x0", scale = 1.6 })

-- 사무실
local SAMSUNG = "Samsung Electric Company S24E450"
hl.monitor({ output = "desc:" .. SAMSUNG, mode = "1920x1080@60", position = "3200x100", scale = 1.2 })

-- 사무실의 2560x1600 두 대는 이름이 같고 꽂을 때마다 DP 번호가 바뀐다.
-- 번호가 큰 쪽을 위에, 작은 쪽을 그 아래에 둔다.
local function stack_office()
    local ports = {}
    for _, m in ipairs(hl.get_monitors()) do
        local port = m.name:match("^DP%-(%d+)$")
        if port and m.width == 2560 and m.height == 1600 then
            table.insert(ports, tonumber(port))
        end
    end
    table.sort(ports, function(a, b) return a > b end)
    for i, port in ipairs(ports) do
        hl.monitor({
            output   = "DP-" .. port,
            mode     = "2560x1600@60",
            position = "1600x" .. (i - 1) * 1000,
            scale    = 1.6,
        })
    end
end

hl.on("monitor.added", stack_office)
stack_office()
