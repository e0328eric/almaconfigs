local runtime = os.getenv("XDG_RUNTIME_DIR") or "/run/user/1000"

local env = {
    -- 이 값이 있어야 Vivaldi에서 미디어 키가 동작한다
    DBUS_SESSION_BUS_ADDRESS = "unix:path=" .. runtime .. "/bus",

    -- 한글 입력
    QT_IM_MODULE  = "fcitx",
    XMODIFIERS    = "@im=fcitx",
    SDL_IM_MODULE = "fcitx",

    -- 모양
    XCURSOR_THEME     = "LilpaTheme",
    XCURSOR_SIZE      = "32",
    QT_CURSOR_SIZE    = "32",
    GDK_SCALE         = "1.0",
    GDK_DPI_SCALE     = "0.8",
    GTK_THEME         = "Adwaita:dark",
    QT_STYLE_OVERRIDE = "Adwaita-Dark",

    -- NVIDIA
    LIBVA_DRIVER_NAME         = "nvidia",
    __GLX_VENDOR_LIBRARY_NAME = "nvidia",

    -- Wayland로 실행
    SDL_VIDEODRIVER              = "wayland",
    ELECTRON_OZONE_PLATFORM_HINT = "auto",
    MOZ_ENABLE_WAYLAND           = "1",
    MOZ_DISABLE_RDD_SANDBOX      = "1",

    GRIM_DEFAULT_DIR = os.getenv("HOME") .. "/Documents/Screenshots",
}

for name, value in pairs(env) do
    hl.env(name, value)
end
