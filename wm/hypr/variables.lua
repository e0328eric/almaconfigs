local M = {}

local vivaldi = "vivaldi --ozone-platform=wayland"
    .. " --enable-features=VaapiVideoDecoder,AcceleratedVideoDecodeLinuxGL,AcceleratedVideoDecodeLinuxZeroCopyGL"
local shell = "qs -p ~/Github/alma-quickshell"

M.mainmod         = "SUPER"
M.terminal        = "wst"
M.filemanager     = "caja"
M.browser         = vivaldi
M.private_browser = vivaldi .. " --incognito"
M.shell           = shell

-- 실행 중인 quickshell에 보내는 명령. 예: M.ipc("volume up")
function M.ipc(call)
    return "qs ipc -p ~/Github/alma-quickshell call " .. call
end

return M
