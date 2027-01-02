local var = require("variables")

hl.on("hyprland.start", function()
    hl.exec_cmd(var.shell)
    hl.exec_cmd("fcitx5 -d")
    hl.exec_cmd("synology-drive")
    hl.exec_cmd("wl-paste --type text --watch cliphist store")
    hl.exec_cmd("wl-paste --type image --watch cliphist store")
end)
