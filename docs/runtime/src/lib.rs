// The player discovers this export before compiling the first App.tsx.
#[cfg(target_arch = "wasm32")]
nsh_platform_web::ui_set!(nsh_ui_set_astryx_nsh_native, astryx_nsh::registry());
