# WinRust Explorer Glassmorphism Patch

Applied to `plugins/rust-explorer/src/main.rs` (from [WinRust v0.8.5](https://github.com/Lemxy/WinRust/releases/tag/v0.8.5)) right after `let win = CreateWindowExW(...);`:

```rust
// Apply Windows 10/11 glassmorphism (hardware-accelerated, zero-lag dragging)
let dwm = windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
let dark: i32 = 1;
let _ = dwm(win, 20, &dark as *const _ as *const _, 4); // DWMWA_USE_IMMERSIVE_DARK_MODE
let round: i32 = 2;
let _ = dwm(win, 33, &round as *const _ as *const _, 4); // DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND
let border: u32 = 0x0062_4B3E; // subtle frosted slate border (BGR)
let _ = dwm(win, 34, &border as *const _ as *const _, 4); // DWMWA_BORDER_COLOR
let caption: u32 = 0x0020_1612; // dark glass caption rgb(18, 22, 32)
let _ = dwm(win, 35, &caption as *const _ as *const _, 4); // DWMWA_CAPTION_COLOR
let acrylic: i32 = 3;
let _ = dwm(win, 38, &acrylic as *const _ as *const _, 4); // DWMWA_SYSTEMBACKDROP_TYPE

#[repr(C)]
struct AccentPolicy { state: i32, flags: i32, color: u32, anim: i32 }
#[repr(C)]
struct WinCompAttr { attr: i32, data: *mut core::ffi::c_void, size: usize }
type SetWinCompFn = unsafe extern "system" fn(HWND, *mut WinCompAttr) -> i32;

let u32_mod = GetModuleHandleW(w("user32.dll").as_ptr());
if !u32_mod.is_null() {
    if let Some(p) = windows_sys::Win32::System::LibraryLoader::GetProcAddress(
        u32_mod,
        b"SetWindowCompositionAttribute\0".as_ptr(),
    ) {
        let f: SetWinCompFn = std::mem::transmute(p);
        // ACCENT_ENABLE_BLURBEHIND = 3 (fast, zero-lag dragging on Windows 10 & 11)
        let mut policy = AccentPolicy { state: 3, flags: 2, color: 0xB816_120E, anim: 0 };
        let mut attr = WinCompAttr {
            attr: 19, // WCA_ACCENT_POLICY
            data: &mut policy as *mut _ as *mut core::ffi::c_void,
            size: std::mem::size_of::<AccentPolicy>(),
        };
        let _ = f(win, &mut attr);
    }
}
```

## Theme Setting
Written automatically by `WinRustExplorer-Setup.exe`:
- Path: `%ProgramData%\WinRust\style.txt`
- Value: `oxid`
