use std::ptr;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, CreateFontW, CreateSolidBrush, DeleteObject, FillRect, HBRUSH, HDC, HFONT,
    InvalidateRect, SetBkColor, SetTextColor,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    BST_CHECKED, BST_UNCHECKED, EM_SETSEL, ICC_STANDARD_CLASSES, ICC_UPDOWN_CLASS,
    INITCOMMONCONTROLSEX, InitCommonControlsEx, UDM_SETPOS32, UDM_SETRANGE32, UDS_ALIGNRIGHT,
    UDS_ARROWKEYS, UDS_NOTHOUSANDS, UDS_SETBUDDYINT,
};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, GetKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYEVENTF_KEYUP, MOD_ALT, MOD_CONTROL, MOD_SHIFT, RegisterHotKey, SendInput, SetFocus,
    UnregisterHotKey, VK_CONTROL, VK_ESCAPE, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU,
    VK_RCONTROL, VK_RETURN, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, BM_GETCHECK, BM_SETCHECK, BS_AUTORADIOBUTTON, BS_CHECKBOX, BS_DEFPUSHBUTTON,
    BS_GROUPBOX, BS_PUSHBUTTON, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CallNextHookEx,
    CallWindowProcW, CreatePopupMenu, CreateWindowExW, DLGC_WANTALLKEYS, DefWindowProcW,
    DestroyMenu, DestroyWindow, DispatchMessageW, ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_CENTER,
    ES_MULTILINE, ES_NUMBER, ES_READONLY, ES_WANTRETURN, GetClientRect, GetCursorPos,
    GetForegroundWindow, GetMessageW, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect,
    GetWindowTextLengthW, GetWindowTextW, GWLP_USERDATA, GWLP_WNDPROC, HHOOK, HICON, HMENU,
    IDC_ARROW, IDOK, IsDialogMessageW, IsWindow, KBDLLHOOKSTRUCT, LoadCursorW, LoadIconW,
    MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, MINMAXINFO, MSG, PostMessageW,
    PostQuitMessage, RegisterClassExW, SM_CXSCREEN, SM_CYSCREEN, SW_HIDE, SW_SHOW, SWP_NOZORDER,
    SendMessageW, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, SetWindowTextW,
    SetWindowsHookExW, ShowWindow, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TrackPopupMenu,
    TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_APP, WM_CLOSE, WM_COMMAND,
    WM_CREATE, WM_CTLCOLORBTN, WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC, WM_DESTROY, WM_DPICHANGED,
    WM_ENDSESSION, WM_ERASEBKGND, WM_GETDLGCODE, WM_GETMINMAXINFO, WM_HOTKEY, WM_KEYDOWN,
    WM_KEYUP, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_QUERYENDSESSION, WM_RBUTTONUP, WM_SETFONT,
    WM_SIZE, WM_SYSKEYDOWN, WM_SYSKEYUP, WNDCLASSEXW, WNDPROC, WS_BORDER, WS_CAPTION, WS_CHILD,
    WS_EX_CLIENTEDGE, WS_GROUP, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU, WS_TABSTOP,
    WS_THICKFRAME, WS_VISIBLE, WS_VSCROLL,
};

use crate::clipboard;
use crate::generator::{ContentMode, GenConfig, MAX_COUNT, MIN_COUNT, PovMode, generate};
use crate::langs::LanguageId;
use crate::poem::PoemStyle;
use crate::rng::Rng;
use crate::settings::{AppSettings, HotkeyBinding, HotkeySlot, SLOT_COUNT, apply_startup_registry};

#[link(name = "uxtheme")]
unsafe extern "system" {
    fn SetWindowTheme(hwnd: HWND, psz_sub_app_name: *const u16, psz_sub_id_list: *const u16) -> i32;
}

const CB_ADDSTRING: u32 = 0x0143;
const CB_GETCURSEL: u32 = 0x0147;
const CB_SETCURSEL: u32 = 0x014E;
const CBS_DROPDOWNLIST: u32 = 0x0003;

// Main window control IDs
const ID_MODE_WORDS: i32 = 111;
const ID_MODE_CHARS: i32 = 112;
const ID_MODE_ALL: i32 = 113;
const ID_MODE_POEM: i32 = 114;
const ID_COMBO_POEM: i32 = 115;
const ID_MODE_SMART: i32 = 116;

const ID_EDIT_COUNT: i32 = 121;
const ID_UPDOWN_COUNT: i32 = 122;
const ID_QUICK_5: i32 = 123;
const ID_QUICK_10: i32 = 124;
const ID_QUICK_20: i32 = 125;
const ID_QUICK_50: i32 = 126;
const ID_QUICK_100: i32 = 127;
const ID_CHK_RAND_LEN: i32 = 128;
const ID_EDIT_MAX_LEN: i32 = 129;
const ID_UPDOWN_MAX_LEN: i32 = 130;

const ID_CHK_NUMBERS: i32 = 131;
const ID_CHK_SPECIAL: i32 = 132;
const ID_CHK_TO_ASCII: i32 = 133;
const ID_CHK_CAP_SENTENCE: i32 = 134;
const ID_CHK_PERIOD: i32 = 135;
const ID_CHK_NO_SPACES: i32 = 136;
const ID_CHK_AUTO_COPY: i32 = 137;
const ID_BTN_SETTINGS: i32 = 139;
const ID_CHK_DR_DOOM: i32 = 140;

const ID_BTN_GENERATE: i32 = 141;
const ID_BTN_RANDOM_ALL: i32 = 142;
const ID_BTN_COPY: i32 = 143;

const ID_EDIT_OUTPUT: i32 = 151;
const ID_STATUS_TEXT: i32 = 152;

const ID_CHK_CAP_WORDS: i32 = 155;
const ID_EDIT_CAP_RATE: i32 = 156;
const ID_UPDOWN_CAP_RATE: i32 = 157;
const ID_CHK_EMOJI: i32 = 158;
const ID_EDIT_EMOJI_RATE: i32 = 159;
const ID_UPDOWN_EMOJI_RATE: i32 = 160;

const ID_COMBO_POV: i32 = 161;
const ID_EDIT_POV_RATE: i32 = 162;
const ID_UPDOWN_POV_RATE: i32 = 163;
const ID_EDIT_POV_NAME: i32 = 164;

const HOTKEY_QUICK_PASTE_ID: i32 = 10;
const HOTKEY_TOGGLE_LANG_ID: i32 = 11;
const WM_TRAYICON: u32 = WM_APP + 1;
const WM_MOD_HOTKEY: u32 = WM_APP + 2;
const TRAY_ICON_ID: u32 = 1;

static HOOK_HWND: AtomicIsize = AtomicIsize::new(0);
static HOOK_HANDLE: AtomicIsize = AtomicIsize::new(0);
static HOOK_MOD_SLOTS: [AtomicU32; SLOT_COUNT] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];
static HOOK_PEAK_MODS: AtomicU32 = AtomicU32::new(0);
static HOOK_DIRTY: AtomicU32 = AtomicU32::new(0);

// Tray menu IDs
const ID_TRAY_SHOW: i32 = 201;
const ID_TRAY_TOGGLE_QUICK: i32 = 202;
const ID_TRAY_SETTINGS: i32 = 203;
const ID_TRAY_EXIT: i32 = 204;

// Settings dialog control IDs
const ID_DLG_LANG_BASE: i32 = 400; // 400..417
const ID_DLG_LANG_ALL: i32 = 430;
const ID_DLG_LANG_EN_ONLY: i32 = 431;
const ID_DLG_THEME_LIGHT: i32 = 292;
const ID_DLG_THEME_DARK: i32 = 293;
const ID_DLG_STARTUP: i32 = 294;
const ID_DLG_CHK_BASE: i32 = 300;
const ID_DLG_HK_BASE: i32 = 320;
const ID_DLG_SAVE: i32 = 350;
const ID_DLG_DEFAULT: i32 = 351;
const ID_DLG_CANCEL: i32 = 352;

const BASE_WIN_W: i32 = 584;
const BASE_WIN_H: i32 = 668;
const OUTPUT_Y_BASE: i32 = 446;

const DARK_BG_COLOR: u32 = 0x0020_2020;
const DARK_EDIT_COLOR: u32 = 0x002D_2D2D;
const DARK_TEXT_COLOR: u32 = 0x00F0_F0F0;

#[derive(Clone, Copy)]
enum CtrlKind {
    Static,
    Button,
    GroupOrCheck,
    Edit,
}

struct AppState {
    rng: Rng,
    settings: AppSettings,
    font_ui: HFONT,
    font_output: HFONT,
    dark_bg_brush: HBRUSH,
    dark_edit_brush: HBRUSH,
    icon: HICON,
    grp_mode: HWND,
    mode_words: HWND,
    mode_chars: HWND,
    mode_all: HWND,
    mode_smart: HWND,
    mode_poem: HWND,
    combo_poem: HWND,
    grp_langs: HWND,
    lbl_lang_summary: HWND,
    btn_settings: HWND,
    grp_len: HWND,
    edit_count: HWND,
    updown_count: HWND,
    chk_rand_len: HWND,
    edit_max_len: HWND,
    updown_max_len: HWND,
    grp_opts: HWND,
    chk_numbers: HWND,
    chk_special: HWND,
    chk_to_ascii: HWND,
    chk_cap_sentence: HWND,
    chk_cap_words: HWND,
    edit_cap_rate: HWND,
    updown_cap_rate: HWND,
    chk_emoji: HWND,
    edit_emoji_rate: HWND,
    updown_emoji_rate: HWND,
    chk_dr_doom: HWND,
    combo_pov: HWND,
    edit_pov_rate: HWND,
    updown_pov_rate: HWND,
    edit_pov_name: HWND,
    chk_period: HWND,
    chk_no_spaces: HWND,
    chk_auto_copy: HWND,
    btn_gen: HWND,
    btn_rand: HWND,
    btn_copy: HWND,
    edit_output: HWND,
    status_text: HWND,
    all_controls: Vec<(HWND, i32, i32, i32, i32, CtrlKind)>,
}

struct SettingsDlgState {
    font: HFONT,
    dark: bool,
    bg_brush: HBRUSH,
    edit_brush: HBRUSH,
    lang_chks: [HWND; LanguageId::COUNT],
    theme_light: HWND,
    theme_dark: HWND,
    chk_startup: HWND,
    chks: [HWND; SLOT_COUNT],
    hotkeys: [HWND; SLOT_COUNT],
    bindings: [HotkeyBinding; SLOT_COUNT],
    pending_mods: [u32; SLOT_COUNT],
    pending_combo_used: [bool; SLOT_COUNT],
    orig_edit_proc: WNDPROC,
    controls: Vec<(HWND, CtrlKind)>,
    saved: bool,
    result_lang_mask: u32,
    result_bindings: [HotkeyBinding; SLOT_COUNT],
    result_dark: bool,
    result_startup: bool,
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn set_text(hwnd: HWND, text: &str) {
    let w = to_wide(text);
    unsafe {
        SetWindowTextW(hwnd, w.as_ptr());
    }
}

unsafe fn get_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..copied as usize])
    }
}

unsafe fn is_checked(hwnd: HWND) -> bool {
    unsafe { SendMessageW(hwnd, BM_GETCHECK, 0, 0) == BST_CHECKED as isize }
}

unsafe fn set_checked(hwnd: HWND, checked: bool) {
    let state = if checked { BST_CHECKED } else { BST_UNCHECKED };
    unsafe {
        SendMessageW(hwnd, BM_SETCHECK, state as usize, 0);
    }
}

fn scale(val: i32, dpi: u32) -> i32 {
    (val * dpi as i32 + 48) / 96
}

unsafe fn create_ui_font(pt: i32, dpi: u32, face: &str) -> HFONT {
    let height = -((pt * dpi as i32) / 72);
    let face_w = to_wide(face);
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1, // DEFAULT_CHARSET
            0,
            0,
            5, // CLEARTYPE_QUALITY
            0,
            face_w.as_ptr(),
        )
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn create_ctrl(
    parent: HWND,
    class: &str,
    text: &str,
    style: u32,
    ex_style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: i32,
    dpi: u32,
    kind: CtrlKind,
    list: &mut Vec<(HWND, i32, i32, i32, i32, CtrlKind)>,
) -> HWND {
    let class_w = to_wide(class);
    let text_w = to_wide(text);
    let hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            class_w.as_ptr(),
            text_w.as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            scale(x, dpi),
            scale(y, dpi),
            scale(w, dpi),
            scale(h, dpi),
            parent,
            id as isize as HMENU,
            ptr::null_mut(),
            ptr::null(),
        )
    };
    list.push((hwnd, x, y, w, h, kind));
    hwnd
}

unsafe fn apply_window_theme(hwnd: HWND, dark: bool, controls: &[(HWND, CtrlKind)]) {
    let dark_val: i32 = if dark { 1 } else { 0 };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark_val as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let empty = to_wide("");
        let dark_explorer = to_wide("DarkMode_Explorer");
        for &(ctrl, kind) in controls {
            match kind {
                CtrlKind::GroupOrCheck => {
                    if dark {
                        SetWindowTheme(ctrl, empty.as_ptr(), empty.as_ptr());
                    } else {
                        SetWindowTheme(ctrl, ptr::null(), ptr::null());
                    }
                }
                CtrlKind::Button | CtrlKind::Edit => {
                    if dark {
                        SetWindowTheme(ctrl, dark_explorer.as_ptr(), ptr::null());
                    } else {
                        SetWindowTheme(ctrl, ptr::null(), ptr::null());
                    }
                }
                CtrlKind::Static => {}
            }
        }
        InvalidateRect(hwnd, ptr::null(), 1);
    }
}

fn key_input(vk: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

unsafe fn send_ctrl_v_paste(trigger_vk: u16) {
    let mut release = Vec::with_capacity(6);
    if trigger_vk != 0 {
        release.push(key_input(trigger_vk, KEYEVENTF_KEYUP));
    }
    release.push(key_input(VK_MENU, KEYEVENTF_KEYUP));
    release.push(key_input(VK_SHIFT, KEYEVENTF_KEYUP));
    release.push(key_input(VK_CONTROL, KEYEVENTF_KEYUP));
    release.push(key_input(VK_LWIN, KEYEVENTF_KEYUP));
    release.push(key_input(VK_RWIN, KEYEVENTF_KEYUP));

    unsafe {
        SendInput(
            release.len() as u32,
            release.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }

    std::thread::sleep(std::time::Duration::from_millis(35));

    let paste = [
        key_input(VK_CONTROL, 0),
        key_input(b'V' as u16, 0),
        key_input(b'V' as u16, KEYEVENTF_KEYUP),
        key_input(VK_CONTROL, KEYEVENTF_KEYUP),
    ];
    unsafe {
        SendInput(
            paste.len() as u32,
            paste.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

fn is_modifier_vk(vk: u32) -> bool {
    matches!(
        vk as u16,
        VK_CONTROL
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_SHIFT
            | VK_LSHIFT
            | VK_RSHIFT
            | VK_MENU
            | VK_LMENU
            | VK_RMENU
            | VK_LWIN
            | VK_RWIN
    )
}

unsafe fn current_mod_mask() -> u32 {
    unsafe {
        let mut mods = 0u32;
        if (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0 {
            mods |= MOD_CONTROL;
        }
        if (GetKeyState(VK_MENU as i32) as u16 & 0x8000) != 0 {
            mods |= MOD_ALT;
        }
        if (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0 {
            mods |= MOD_SHIFT;
        }
        mods
    }
}

fn format_mod_preview(mods: u32) -> String {
    let mut parts = Vec::new();
    if (mods & MOD_CONTROL) != 0 {
        parts.push("Ctrl");
    }
    if (mods & MOD_ALT) != 0 {
        parts.push("Alt");
    }
    if (mods & MOD_SHIFT) != 0 {
        parts.push("Shift");
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("{}+...", parts.join("+"))
    }
}

unsafe extern "system" fn ll_keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        if code >= 0 {
            let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
            let vk = kb.vkCode;
            let is_down = matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let is_up = matches!(wparam as u32, WM_KEYUP | WM_SYSKEYUP);

            if is_down {
                if is_modifier_vk(vk) {
                    let mods = current_mod_mask()
                        | match vk as u16 {
                            VK_CONTROL | VK_LCONTROL | VK_RCONTROL => MOD_CONTROL,
                            VK_MENU | VK_LMENU | VK_RMENU => MOD_ALT,
                            VK_SHIFT | VK_LSHIFT | VK_RSHIFT => MOD_SHIFT,
                            _ => 0,
                        };
                    let peak = HOOK_PEAK_MODS.load(Ordering::Relaxed);
                    HOOK_PEAK_MODS.store(peak | mods, Ordering::Relaxed);
                } else {
                    HOOK_DIRTY.store(1, Ordering::Relaxed);
                }
            } else if is_up && is_modifier_vk(vk) {
                let mut remaining = current_mod_mask();
                match vk as u16 {
                    VK_CONTROL | VK_LCONTROL | VK_RCONTROL => remaining &= !MOD_CONTROL,
                    VK_MENU | VK_LMENU | VK_RMENU => remaining &= !MOD_ALT,
                    VK_SHIFT | VK_LSHIFT | VK_RSHIFT => remaining &= !MOD_SHIFT,
                    _ => {}
                }
                if remaining == 0 {
                    let peak = HOOK_PEAK_MODS.swap(0, Ordering::Relaxed);
                    let dirty = HOOK_DIRTY.swap(0, Ordering::Relaxed);
                    if dirty == 0 && peak != 0 {
                        let target_hwnd = HOOK_HWND.load(Ordering::Relaxed) as HWND;
                        if !target_hwnd.is_null() {
                            for (i, slot) in HOOK_MOD_SLOTS.iter().enumerate() {
                                if slot.load(Ordering::Relaxed) == peak {
                                    PostMessageW(target_hwnd, WM_MOD_HOTKEY, i, 0);
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
        let hhook = HOOK_HANDLE.load(Ordering::Relaxed) as HHOOK;
        CallNextHookEx(hhook, code, wparam, lparam)
    }
}

unsafe fn sync_ll_hook(hwnd: HWND, settings: &AppSettings) {
    let mut need_hook = false;
    for (i, &b) in settings.bindings.iter().enumerate() {
        let active = b.enabled
            && b.vk == 0
            && b.modifiers != 0
            && (i != HotkeySlot::QuickPaste as usize || settings.quick_paste_enabled);
        let val = if active { b.modifiers } else { 0 };
        HOOK_MOD_SLOTS[i].store(val, Ordering::Relaxed);
        if active {
            need_hook = true;
        }
    }
    HOOK_HWND.store(hwnd as isize, Ordering::Relaxed);
    let existing = HOOK_HANDLE.load(Ordering::Relaxed) as HHOOK;
    unsafe {
        if need_hook && existing.is_null() {
            let hinst = GetModuleHandleW(ptr::null());
            let h = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), hinst, 0);
            HOOK_HANDLE.store(h as isize, Ordering::Relaxed);
        } else if !need_hook && !existing.is_null() {
            UnhookWindowsHookEx(existing);
            HOOK_HANDLE.store(0, Ordering::Relaxed);
        }
    }
}

unsafe extern "system" fn hotkey_edit_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let dlg_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsDlgState;
        if dlg_ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let st = &mut *dlg_ptr;
        let idx = st.hotkeys.iter().position(|&h| h == hwnd);

        match msg {
            WM_GETDLGCODE => return DLGC_WANTALLKEYS as isize,
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                if let Some(i) = idx {
                    let vk = wparam as u32;
                    if vk == VK_ESCAPE as u32 {
                        st.bindings[i].enabled = false;
                        st.bindings[i].modifiers = 0;
                        st.bindings[i].vk = 0;
                        st.pending_mods[i] = 0;
                        st.pending_combo_used[i] = false;
                        set_checked(st.chks[i], false);
                        set_text(hwnd, &st.bindings[i].format());
                        return 0;
                    }
                    let mods = current_mod_mask();
                    if is_modifier_vk(vk) {
                        st.pending_mods[i] |= mods;
                        st.pending_combo_used[i] = false;
                        let preview = format_mod_preview(st.pending_mods[i]);
                        if !preview.is_empty() {
                            set_text(hwnd, &preview);
                        }
                        return 0;
                    }
                    st.pending_combo_used[i] = true;
                    st.pending_mods[i] = 0;
                    st.bindings[i] = HotkeyBinding {
                        enabled: true,
                        modifiers: mods,
                        vk,
                    };
                    set_checked(st.chks[i], true);
                    set_text(hwnd, &st.bindings[i].format());
                }
                return 0;
            }
            WM_KEYUP | WM_SYSKEYUP => {
                if let Some(i) = idx {
                    let mods = current_mod_mask();
                    if mods == 0 {
                        let p = st.pending_mods[i];
                        if !st.pending_combo_used[i] && p.count_ones() >= 2 {
                            st.bindings[i] = HotkeyBinding {
                                enabled: true,
                                modifiers: p,
                                vk: 0,
                            };
                            set_checked(st.chks[i], true);
                        }
                        st.pending_mods[i] = 0;
                        st.pending_combo_used[i] = false;
                        set_text(hwnd, &st.bindings[i].format());
                    }
                }
                return 0;
            }
            _ => {}
        }

        CallWindowProcW(st.orig_edit_proc, hwnd, msg, wparam, lparam)
    }
}

fn matches_inapp_binding(b: HotkeyBinding, vk: usize, mods: u32) -> bool {
    b.enabled && b.vk != 0 && vk as u32 == b.vk && mods == b.modifiers
}

fn make_tray_data(hwnd: HWND, icon: HICON) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ICON_ID;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAYICON;
    nid.hIcon = icon;
    let tip = "Random Bullshit Generator";
    for (dst, ch) in nid.szTip.iter_mut().zip(tip.encode_utf16()) {
        *dst = ch;
    }
    nid
}

impl AppState {
    unsafe fn read_config(&self) -> GenConfig {
        let mode = unsafe {
            if is_checked(self.mode_chars) {
                ContentMode::RandomChars
            } else if is_checked(self.mode_all) {
                ContentMode::AllRandom
            } else if is_checked(self.mode_smart) {
                ContentMode::SmartRandom
            } else if is_checked(self.mode_poem) {
                ContentMode::Poem
            } else {
                ContentMode::RandomWords
            }
        };

        let poem_style = unsafe {
            match SendMessageW(self.combo_poem, CB_GETCURSEL, 0, 0) {
                1 => PoemStyle::SongThatLucBat,
                2 => PoemStyle::DuongLuat,
                _ => PoemStyle::LucBat,
            }
        };

        let pov_mode = unsafe {
            match SendMessageW(self.combo_pov, CB_GETCURSEL, 0, 0) {
                1 => PovMode::FirstPerson,
                2 => PovMode::ThirdPerson,
                _ => PovMode::Off,
            }
        };

        let raw_count = unsafe { get_text(self.edit_count) };
        let count = raw_count
            .trim()
            .parse::<usize>()
            .unwrap_or(15)
            .clamp(MIN_COUNT, MAX_COUNT);

        let raw_max = unsafe { get_text(self.edit_max_len) };
        let max_random_count = raw_max
            .trim()
            .parse::<usize>()
            .unwrap_or(30)
            .clamp(MIN_COUNT, MAX_COUNT);

        let raw_cap = unsafe { get_text(self.edit_cap_rate) };
        let cap_rate = raw_cap.trim().parse::<u8>().unwrap_or(15).min(100);

        let raw_emoji = unsafe { get_text(self.edit_emoji_rate) };
        let emoji_rate = raw_emoji.trim().parse::<u8>().unwrap_or(15).min(100);

        let raw_pov_rate = unsafe { get_text(self.edit_pov_rate) };
        let pov_rate = raw_pov_rate.trim().parse::<u8>().unwrap_or(25).min(100);

        let third_person_name = unsafe { get_text(self.edit_pov_name) }.trim().to_string();

        unsafe {
            GenConfig {
                lang_mask: if self.settings.gen_cfg.lang_mask == 0 {
                    LanguageId::DEFAULT_MASK
                } else {
                    self.settings.gen_cfg.lang_mask
                },
                mode,
                poem_style,
                count,
                random_count: is_checked(self.chk_rand_len),
                max_random_count,
                include_numbers: is_checked(self.chk_numbers),
                include_special: is_checked(self.chk_special),
                no_spaces: is_checked(self.chk_no_spaces),
                to_ascii: is_checked(self.chk_to_ascii),
                dr_doom: is_checked(self.chk_dr_doom),
                pov_mode,
                pov_rate,
                third_person_name,
                capitalize_sentence: is_checked(self.chk_cap_sentence),
                capitalize_words: is_checked(self.chk_cap_words),
                cap_rate,
                include_emoji: is_checked(self.chk_emoji),
                emoji_rate,
                trailing_period: is_checked(self.chk_period),
            }
        }
    }

    unsafe fn apply_config(&mut self, cfg: &GenConfig) {
        self.settings.gen_cfg.lang_mask = if cfg.lang_mask == 0 {
            LanguageId::DEFAULT_MASK
        } else {
            cfg.lang_mask
        };
        unsafe {
            set_checked(self.mode_words, cfg.mode == ContentMode::RandomWords);
            set_checked(self.mode_chars, cfg.mode == ContentMode::RandomChars);
            set_checked(self.mode_all, cfg.mode == ContentMode::AllRandom);
            set_checked(self.mode_smart, cfg.mode == ContentMode::SmartRandom);
            set_checked(self.mode_poem, cfg.mode == ContentMode::Poem);
            let poem_idx = match cfg.poem_style {
                PoemStyle::LucBat => 0,
                PoemStyle::SongThatLucBat => 1,
                PoemStyle::DuongLuat => 2,
            };
            SendMessageW(self.combo_poem, CB_SETCURSEL, poem_idx, 0);

            set_text(self.edit_count, &cfg.count.to_string());
            SendMessageW(self.updown_count, UDM_SETPOS32, 0, cfg.count as isize);

            set_checked(self.chk_rand_len, cfg.random_count);
            set_text(self.edit_max_len, &cfg.max_random_count.to_string());
            SendMessageW(
                self.updown_max_len,
                UDM_SETPOS32,
                0,
                cfg.max_random_count as isize,
            );

            set_checked(self.chk_numbers, cfg.include_numbers);
            set_checked(self.chk_special, cfg.include_special);
            set_checked(self.chk_to_ascii, cfg.to_ascii);
            set_checked(self.chk_dr_doom, cfg.dr_doom);
            set_checked(self.chk_cap_sentence, cfg.capitalize_sentence);
            set_checked(self.chk_cap_words, cfg.capitalize_words);
            set_text(self.edit_cap_rate, &cfg.cap_rate.to_string());
            SendMessageW(self.updown_cap_rate, UDM_SETPOS32, 0, cfg.cap_rate as isize);
            set_checked(self.chk_emoji, cfg.include_emoji);
            set_text(self.edit_emoji_rate, &cfg.emoji_rate.to_string());
            SendMessageW(self.updown_emoji_rate, UDM_SETPOS32, 0, cfg.emoji_rate as isize);

            let pov_idx = match cfg.pov_mode {
                PovMode::Off => 0,
                PovMode::FirstPerson => 1,
                PovMode::ThirdPerson => 2,
            };
            SendMessageW(self.combo_pov, CB_SETCURSEL, pov_idx, 0);
            set_text(self.edit_pov_rate, &cfg.pov_rate.to_string());
            SendMessageW(self.updown_pov_rate, UDM_SETPOS32, 0, cfg.pov_rate as isize);
            set_text(self.edit_pov_name, &cfg.third_person_name);

            set_checked(self.chk_period, cfg.trailing_period);
            set_checked(self.chk_no_spaces, cfg.no_spaces);
            self.update_pov_enabled();
            self.update_lang_summary();
        }
    }

    unsafe fn update_pov_enabled(&self) {
        unsafe {
            let sel = SendMessageW(self.combo_pov, CB_GETCURSEL, 0, 0);
            EnableWindow(self.edit_pov_rate, if sel != 0 { 1 } else { 0 });
            EnableWindow(self.updown_pov_rate, if sel != 0 { 1 } else { 0 });
            EnableWindow(self.edit_pov_name, if sel == 2 { 1 } else { 0 });
        }
    }

    unsafe fn update_lang_summary(&self) {
        let summary = self.settings.gen_cfg.language_summary();
        unsafe {
            set_text(self.lbl_lang_summary, &summary);
        }
    }

    unsafe fn refresh_button_labels(&self) {
        let b_gen = self.settings.bindings[HotkeySlot::Generate as usize];
        let b_rand = self.settings.bindings[HotkeySlot::RandomAll as usize];
        let gen_txt = if b_gen.enabled && b_gen.is_set() {
            format!("⚡ Generate ({})", b_gen.format())
        } else {
            "⚡ Generate".to_string()
        };
        let rand_txt = if b_rand.enabled && b_rand.is_set() {
            format!("🎲 Random All ({})", b_rand.format())
        } else {
            "🎲 Random All".to_string()
        };
        unsafe {
            set_text(self.btn_gen, &gen_txt);
            set_text(self.btn_rand, &rand_txt);
        }
    }

    unsafe fn save_all(&mut self, hwnd: HWND) {
        unsafe {
            let mut rc: RECT = std::mem::zeroed();
            if GetWindowRect(hwnd, &mut rc) != 0 {
                self.settings.win_w = rc.right - rc.left;
                self.settings.win_h = rc.bottom - rc.top;
            }
            self.settings.gen_cfg = self.read_config();
            self.settings.auto_copy = is_checked(self.chk_auto_copy);
            self.settings.save();
        }
    }

    unsafe fn apply_theme_to_main(&self, hwnd: HWND) {
        let pairs: Vec<(HWND, CtrlKind)> = self
            .all_controls
            .iter()
            .map(|&(h, _, _, _, _, k)| (h, k))
            .collect();
        unsafe {
            apply_window_theme(hwnd, self.settings.dark_theme, &pairs);
        }
    }

    unsafe fn run_generate(&mut self, parent: HWND, force_copy: bool) {
        let cfg = unsafe { self.read_config() };
        let result = generate(&cfg, &mut self.rng);
        unsafe {
            set_text(self.edit_output, &result);
        }

        let word_count = result.split_whitespace().count();
        let char_count = result.chars().count();
        let auto_copy = force_copy || unsafe { is_checked(self.chk_auto_copy) };

        let copied = auto_copy && clipboard::copy_text(parent, &result);
        let status = if cfg.mode == ContentMode::Poem {
            if copied {
                format!("Generated: 4 poem lines ({word_count} words) | {char_count} chars — Copied!")
            } else {
                format!("Generated: 4 poem lines ({word_count} words) | {char_count} chars")
            }
        } else if cfg.mode == ContentMode::SmartRandom {
            if copied {
                format!("Generated: {word_count} words (Smart EN) | {char_count} chars — Copied!")
            } else {
                format!("Generated: {word_count} words (Smart EN) | {char_count} chars")
            }
        } else if copied {
            format!("Generated: {word_count} items | {char_count} chars — Copied!")
        } else {
            format!("Generated: {word_count} items | {char_count} chars")
        };

        unsafe {
            set_text(self.status_text, &status);
        }
    }

    unsafe fn copy_current_output(&self, parent: HWND) {
        let text = unsafe { get_text(self.edit_output) };
        if text.is_empty() {
            unsafe {
                set_text(self.status_text, "Nothing to copy.");
            }
            return;
        }
        if clipboard::copy_text(parent, &text) {
            let char_count = text.chars().count();
            unsafe {
                set_text(
                    self.status_text,
                    &format!("Copied {char_count} chars to Clipboard!"),
                );
            }
        } else {
            unsafe {
                set_text(self.status_text, "Failed to open Clipboard.");
            }
        }
    }

    unsafe fn toggle_en_vi(&mut self) {
        let is_en_only = self.settings.gen_cfg.lang_mask == LanguageId::English.bit();
        let next_mask = if is_en_only {
            LanguageId::Vietnamese.bit()
        } else {
            LanguageId::English.bit()
        };
        self.settings.gen_cfg.lang_mask = next_mask;
        unsafe {
            self.update_lang_summary();
            set_text(
                self.status_text,
                if is_en_only {
                    "Switched generator language: Vietnamese"
                } else {
                    "Switched generator language: English"
                },
            );
        }
    }

    unsafe fn unregister_global_hotkey(hwnd: HWND) {
        unsafe {
            UnregisterHotKey(hwnd, HOTKEY_QUICK_PASTE_ID);
            UnregisterHotKey(hwnd, HOTKEY_TOGGLE_LANG_ID);
            let existing = HOOK_HANDLE.swap(0, Ordering::Relaxed) as HHOOK;
            if !existing.is_null() {
                UnhookWindowsHookEx(existing);
            }
        }
    }

    unsafe fn sync_global_hotkey(&self, hwnd: HWND) {
        unsafe {
            Self::unregister_global_hotkey(hwnd);
            sync_ll_hook(hwnd, &self.settings);

            let b_toggle = self.settings.bindings[HotkeySlot::ToggleLang as usize];
            if b_toggle.enabled && b_toggle.vk != 0 {
                let _ = RegisterHotKey(
                    hwnd,
                    HOTKEY_TOGGLE_LANG_ID,
                    b_toggle.register_flags(),
                    b_toggle.vk,
                );
            }

            if !self.settings.quick_paste_enabled {
                set_text(
                    self.status_text,
                    "Quick Generate & Paste is OFF (enable via tray menu).",
                );
                return;
            }
            let b = self.settings.bindings[HotkeySlot::QuickPaste as usize];
            if !b.enabled || !b.is_set() {
                set_text(
                    self.status_text,
                    "Quick Paste hotkey not set (open Settings).",
                );
                return;
            }
            if b.vk == 0 {
                set_text(
                    self.status_text,
                    &format!("Quick Paste active: {}", b.format()),
                );
                return;
            }
            let ok = RegisterHotKey(hwnd, HOTKEY_QUICK_PASTE_ID, b.register_flags(), b.vk);
            if ok != 0 {
                set_text(
                    self.status_text,
                    &format!("Quick Paste active: {}", b.format()),
                );
            } else {
                set_text(
                    self.status_text,
                    &format!("Hotkey conflict: {} — change in Settings.", b.format()),
                );
            }
        }
    }
}

unsafe fn open_settings_dialog(parent: HWND, state: &mut AppState) {
    unsafe {
        AppState::unregister_global_hotkey(parent);
        EnableWindow(parent, 0);

        let dpi = GetDpiForWindow(parent).max(96);
        let hinstance = GetModuleHandleW(ptr::null());
        let class_name = to_wide("RandomBsSettingsDlg");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(settings_dlg_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: state.icon,
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: state.icon,
        };
        RegisterClassExW(&wc);

        let dlg_w = scale(528, dpi);
        let dlg_h = scale(560, dpi);
        let mut pr: RECT = std::mem::zeroed();
        GetWindowRect(parent, &mut pr);
        let x = pr.left + ((pr.right - pr.left) - dlg_w) / 2;
        let y = pr.top + ((pr.bottom - pr.top) - dlg_h) / 2;

        let dark = state.settings.dark_theme;
        let font = create_ui_font(9, dpi, "Segoe UI");
        let bg_brush = CreateSolidBrush(DARK_BG_COLOR);
        let edit_brush = CreateSolidBrush(DARK_EDIT_COLOR);

        let mut dlg_state = Box::new(SettingsDlgState {
            font,
            dark,
            bg_brush,
            edit_brush,
            lang_chks: [ptr::null_mut(); LanguageId::COUNT],
            theme_light: ptr::null_mut(),
            theme_dark: ptr::null_mut(),
            chk_startup: ptr::null_mut(),
            chks: [ptr::null_mut(); SLOT_COUNT],
            hotkeys: [ptr::null_mut(); SLOT_COUNT],
            bindings: state.settings.bindings,
            pending_mods: [0; SLOT_COUNT],
            pending_combo_used: [false; SLOT_COUNT],
            orig_edit_proc: None,
            controls: Vec::new(),
            saved: false,
            result_lang_mask: state.settings.gen_cfg.lang_mask,
            result_bindings: state.settings.bindings,
            result_dark: state.settings.dark_theme,
            result_startup: state.settings.startup_enabled,
        });

        let title = to_wide("Settings");
        let dlg = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_CAPTION | WS_SYSMENU,
            x,
            y,
            dlg_w,
            dlg_h,
            parent,
            ptr::null_mut(),
            hinstance,
            ptr::null(),
        );

        if dlg.is_null() {
            DeleteObject(font);
            DeleteObject(bg_brush);
            DeleteObject(edit_brush);
            EnableWindow(parent, 1);
            state.sync_global_hotkey(parent);
            return;
        }

        let mut list = Vec::new();

        // Generator Languages group (multi-select checkboxes for all 18 languages)
        let _grp_langs = create_ctrl(
            dlg,
            "BUTTON",
            "Generator Languages (pick one or mix multiple)",
            BS_GROUPBOX as u32,
            0,
            14,
            10,
            492,
            188,
            0,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut list,
        );
        for (i, lang) in LanguageId::ALL.iter().enumerate() {
            let col = (i % 3) as i32;
            let row = (i / 3) as i32;
            let chk = create_ctrl(
                dlg,
                "BUTTON",
                lang.display_name(),
                BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
                0,
                28 + col * 158,
                32 + row * 22,
                150,
                20,
                ID_DLG_LANG_BASE + i as i32,
                dpi,
                CtrlKind::GroupOrCheck,
                &mut list,
            );
            set_checked(chk, (state.settings.gen_cfg.lang_mask & lang.bit()) != 0);
            dlg_state.lang_chks[i] = chk;
        }
        let _btn_lang_all = create_ctrl(
            dlg,
            "BUTTON",
            "Select All",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            28,
            167,
            105,
            23,
            ID_DLG_LANG_ALL,
            dpi,
            CtrlKind::Button,
            &mut list,
        );
        let _btn_lang_en = create_ctrl(
            dlg,
            "BUTTON",
            "English Only",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            142,
            167,
            115,
            23,
            ID_DLG_LANG_EN_ONLY,
            dpi,
            CtrlKind::Button,
            &mut list,
        );

        // Theme group
        let _grp_theme = create_ctrl(
            dlg,
            "BUTTON",
            "Theme",
            BS_GROUPBOX as u32,
            0,
            14,
            204,
            492,
            52,
            0,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut list,
        );
        let theme_light = create_ctrl(
            dlg,
            "BUTTON",
            "Light",
            BS_AUTORADIOBUTTON as u32 | WS_GROUP | WS_TABSTOP,
            0,
            30,
            224,
            100,
            22,
            ID_DLG_THEME_LIGHT,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut list,
        );
        let theme_dark = create_ctrl(
            dlg,
            "BUTTON",
            "Dark",
            BS_AUTORADIOBUTTON as u32 | WS_TABSTOP,
            0,
            150,
            224,
            100,
            22,
            ID_DLG_THEME_DARK,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut list,
        );
        set_checked(theme_light, !dark);
        set_checked(theme_dark, dark);

        // Startup checkbox
        let chk_startup = create_ctrl(
            dlg,
            "BUTTON",
            "Run at Windows startup (shown in Task Manager Startup)",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            16,
            264,
            488,
            22,
            ID_DLG_STARTUP,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut list,
        );
        set_checked(chk_startup, state.settings.startup_enabled);

        // Keybinds group
        let _grp_hk = create_ctrl(
            dlg,
            "BUTTON",
            "Keybinds (press Esc inside box to clear)",
            BS_GROUPBOX as u32,
            0,
            14,
            292,
            492,
            176,
            0,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut list,
        );

        let _hint = create_ctrl(
            dlg,
            "STATIC",
            "Check 'On', click a box and press new key/combo, or Esc to clear:",
            0,
            0,
            28,
            312,
            462,
            20,
            0,
            dpi,
            CtrlKind::Static,
            &mut list,
        );

        for (i, slot) in HotkeySlot::ALL.iter().enumerate() {
            let row_y = 336 + (i as i32) * 32;
            let b = state.settings.bindings[i];

            let chk = create_ctrl(
                dlg,
                "BUTTON",
                "On",
                BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
                0,
                28,
                row_y + 2,
                48,
                22,
                ID_DLG_CHK_BASE + i as i32,
                dpi,
                CtrlKind::GroupOrCheck,
                &mut list,
            );
            set_checked(chk, b.enabled);

            let _lbl = create_ctrl(
                dlg,
                "STATIC",
                slot.label(),
                0,
                0,
                82,
                row_y + 4,
                215,
                20,
                0,
                dpi,
                CtrlKind::Static,
                &mut list,
            );

            let hk = create_ctrl(
                dlg,
                "EDIT",
                &b.format(),
                ES_READONLY as u32 | ES_CENTER as u32 | ES_AUTOHSCROLL as u32 | WS_BORDER | WS_TABSTOP,
                0,
                302,
                row_y,
                190,
                24,
                ID_DLG_HK_BASE + i as i32,
                dpi,
                CtrlKind::Edit,
                &mut list,
            );

            dlg_state.chks[i] = chk;
            dlg_state.hotkeys[i] = hk;
        }

        let _btn_save = create_ctrl(
            dlg,
            "BUTTON",
            "Save && Apply",
            BS_DEFPUSHBUTTON as u32 | WS_TABSTOP,
            0,
            14,
            478,
            154,
            32,
            ID_DLG_SAVE,
            dpi,
            CtrlKind::Button,
            &mut list,
        );
        let _btn_def = create_ctrl(
            dlg,
            "BUTTON",
            "Reset Defaults",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            178,
            478,
            170,
            32,
            ID_DLG_DEFAULT,
            dpi,
            CtrlKind::Button,
            &mut list,
        );
        let _btn_cancel = create_ctrl(
            dlg,
            "BUTTON",
            "Cancel",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            358,
            478,
            148,
            32,
            ID_DLG_CANCEL,
            dpi,
            CtrlKind::Button,
            &mut list,
        );

        let mut theme_pairs = Vec::with_capacity(list.len());
        for &(ctrl, _, _, _, _, kind) in &list {
            SendMessageW(ctrl, WM_SETFONT, font as usize, 1);
            theme_pairs.push((ctrl, kind));
        }

        dlg_state.theme_light = theme_light;
        dlg_state.theme_dark = theme_dark;
        dlg_state.chk_startup = chk_startup;
        dlg_state.controls = theme_pairs;

        apply_window_theme(dlg, dark, &dlg_state.controls);

        let raw_ptr = Box::into_raw(dlg_state);
        SetWindowLongPtrW(dlg, GWLP_USERDATA, raw_ptr as isize);
        for &hk in &(*raw_ptr).hotkeys {
            SetWindowLongPtrW(hk, GWLP_USERDATA, raw_ptr as isize);
            let prev = SetWindowLongPtrW(
                hk,
                GWLP_WNDPROC,
                hotkey_edit_proc as *const () as usize as isize,
            );
            if (*raw_ptr).orig_edit_proc.is_none() {
                (*raw_ptr).orig_edit_proc = std::mem::transmute::<isize, WNDPROC>(prev);
            }
        }
        ShowWindow(dlg, SW_SHOW);

        let mut msg: MSG = std::mem::zeroed();
        while IsWindow(dlg) != 0 && GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            let st = &*raw_ptr;
            let focused = GetFocus();
            let in_hotkey_box = st.hotkeys.contains(&focused);
            if in_hotkey_box
                && matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP)
            {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
                continue;
            }
            if IsDialogMessageW(dlg, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        let final_state = Box::from_raw(raw_ptr);
        DeleteObject(final_state.font);
        DeleteObject(final_state.bg_brush);
        DeleteObject(final_state.edit_brush);

        EnableWindow(parent, 1);
        SetForegroundWindow(parent);

        if final_state.saved {
            state.settings.gen_cfg.lang_mask = final_state.result_lang_mask;
            state.settings.bindings = final_state.result_bindings;
            state.settings.dark_theme = final_state.result_dark;
            if state.settings.startup_enabled != final_state.result_startup {
                let _ = apply_startup_registry(final_state.result_startup);
                state.settings.startup_enabled = final_state.result_startup;
            }
            state.update_lang_summary();
            state.refresh_button_labels();
            state.save_all(parent);
            state.apply_theme_to_main(parent);
        }
        state.sync_global_hotkey(parent);
    }
}

unsafe extern "system" fn settings_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsDlgState;
        match msg {
            WM_ERASEBKGND => {
                if !ptr.is_null() && (*ptr).dark {
                    let mut rc: RECT = std::mem::zeroed();
                    GetClientRect(hwnd, &mut rc);
                    FillRect(wparam as HDC, &rc, (*ptr).bg_brush);
                    return 1;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                if !ptr.is_null() && (*ptr).dark {
                    let hdc = wparam as HDC;
                    SetTextColor(hdc, DARK_TEXT_COLOR);
                    SetBkColor(hdc, DARK_BG_COLOR);
                    return (*ptr).bg_brush as isize;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CTLCOLOREDIT => {
                if !ptr.is_null() && (*ptr).dark {
                    let hdc = wparam as HDC;
                    SetTextColor(hdc, DARK_TEXT_COLOR);
                    SetBkColor(hdc, DARK_EDIT_COLOR);
                    return (*ptr).edit_brush as isize;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_COMMAND => {
                if !ptr.is_null() {
                    let st = &mut *ptr;
                    let id = (wparam & 0xFFFF) as i32;
                    match id {
                        ID_DLG_LANG_ALL => {
                            for &chk in &st.lang_chks {
                                set_checked(chk, true);
                            }
                        }
                        ID_DLG_LANG_EN_ONLY => {
                            for (i, &chk) in st.lang_chks.iter().enumerate() {
                                set_checked(chk, i == LanguageId::English as usize);
                            }
                        }
                        ID_DLG_THEME_LIGHT | ID_DLG_THEME_DARK => {
                            st.dark = is_checked(st.theme_dark);
                            apply_window_theme(hwnd, st.dark, &st.controls);
                        }
                        ID_DLG_SAVE | IDOK => {
                            let mut mask = 0u32;
                            for (i, &chk) in st.lang_chks.iter().enumerate() {
                                if is_checked(chk) {
                                    mask |= LanguageId::ALL[i].bit();
                                }
                            }
                            if mask == 0 {
                                mask = LanguageId::DEFAULT_MASK;
                            }
                            st.result_lang_mask = mask;
                            for i in 0..SLOT_COUNT {
                                let mut b = st.bindings[i];
                                b.enabled = is_checked(st.chks[i]) && b.is_set();
                                st.result_bindings[i] = b;
                            }
                            st.result_dark = is_checked(st.theme_dark);
                            st.result_startup = is_checked(st.chk_startup);
                            st.saved = true;
                            DestroyWindow(hwnd);
                        }
                        ID_DLG_DEFAULT => {
                            let def = AppSettings::default();
                            for (i, &chk) in st.lang_chks.iter().enumerate() {
                                set_checked(chk, i == LanguageId::English as usize);
                            }
                            for i in 0..SLOT_COUNT {
                                let b = def.bindings[i];
                                st.bindings[i] = b;
                                set_checked(st.chks[i], b.enabled);
                                set_text(st.hotkeys[i], &b.format());
                            }
                            set_checked(st.theme_light, true);
                            set_checked(st.theme_dark, false);
                            st.dark = false;
                            apply_window_theme(hwnd, false, &st.controls);
                        }
                        ID_DLG_CANCEL => {
                            DestroyWindow(hwnd);
                        }
                        _ => {}
                    }
                }
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

unsafe fn show_tray_menu(hwnd: HWND, state: &AppState) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let show_txt = to_wide("Show Window");
        let quick_txt = to_wide("Enable Quick Paste");
        let settings_txt = to_wide("Settings...");
        let exit_txt = to_wide("Exit");

        AppendMenuW(menu, MF_STRING, ID_TRAY_SHOW as usize, show_txt.as_ptr());
        let quick_flag = MF_STRING
            | if state.settings.quick_paste_enabled {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
        AppendMenuW(menu, quick_flag, ID_TRAY_TOGGLE_QUICK as usize, quick_txt.as_ptr());
        AppendMenuW(menu, MF_STRING, ID_TRAY_SETTINGS as usize, settings_txt.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(menu, MF_STRING, ID_TRAY_EXIT as usize, exit_txt.as_ptr());

        let mut pt: POINT = std::mem::zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            ptr::null(),
        );
        DestroyMenu(menu);
    }
}

unsafe fn init_controls(hwnd: HWND, icon: HICON) -> Box<AppState> {
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    let font_ui = unsafe { create_ui_font(9, dpi, "Segoe UI") };
    let font_output = unsafe { create_ui_font(10, dpi, "Segoe UI") };
    let mut controls = Vec::new();

    // Content Mode group (left)
    let grp_mode = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Content Mode",
            BS_GROUPBOX as u32,
            0,
            14,
            10,
            320,
            110,
            0,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let mode_words = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Random Words",
            BS_AUTORADIOBUTTON as u32 | WS_GROUP | WS_TABSTOP,
            0,
            28,
            32,
            122,
            22,
            ID_MODE_WORDS,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let mode_chars = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Random Chars",
            BS_AUTORADIOBUTTON as u32 | WS_TABSTOP,
            0,
            156,
            32,
            160,
            22,
            ID_MODE_CHARS,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let mode_all = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "All Mixed",
            BS_AUTORADIOBUTTON as u32 | WS_TABSTOP,
            0,
            28,
            58,
            122,
            22,
            ID_MODE_ALL,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let mode_smart = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Smart Random (EN)",
            BS_AUTORADIOBUTTON as u32 | WS_TABSTOP,
            0,
            156,
            58,
            168,
            22,
            ID_MODE_SMART,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let mode_poem = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "VI Poem:",
            BS_AUTORADIOBUTTON as u32 | WS_TABSTOP,
            0,
            28,
            86,
            90,
            22,
            ID_MODE_POEM,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let combo_poem = unsafe {
        create_ctrl(
            hwnd,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
            0,
            122,
            84,
            195,
            120,
            ID_COMBO_POEM,
            dpi,
            CtrlKind::Edit,
            &mut controls,
        )
    };
    unsafe {
        for label in ["Luc Bat (6-8)", "Song That Luc Bat", "Duong Luat (Quatrain)"] {
            let w = to_wide(label);
            SendMessageW(combo_poem, CB_ADDSTRING, 0, w.as_ptr() as isize);
        }
        SendMessageW(combo_poem, CB_SETCURSEL, 0, 0);
    }

    // Active Languages summary group (right)
    let grp_langs = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Active Languages",
            BS_GROUPBOX as u32,
            0,
            346,
            10,
            220,
            110,
            0,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let lbl_lang_summary = unsafe {
        create_ctrl(
            hwnd,
            "STATIC",
            "English",
            0,
            0,
            362,
            36,
            190,
            36,
            0,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    let btn_settings = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "⚙ Settings / Languages...",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            362,
            78,
            188,
            28,
            ID_BTN_SETTINGS,
            dpi,
            CtrlKind::Button,
            &mut controls,
        )
    };

    // Length group
    let grp_len = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Length (words / chars)",
            BS_GROUPBOX as u32,
            0,
            14,
            128,
            552,
            72,
            0,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let _lbl_len = unsafe {
        create_ctrl(
            hwnd,
            "STATIC",
            "Fixed:",
            0,
            0,
            28,
            150,
            56,
            20,
            0,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    let edit_count = unsafe {
        create_ctrl(
            hwnd,
            "EDIT",
            "15",
            ES_NUMBER as u32 | ES_AUTOHSCROLL as u32 | WS_BORDER | WS_TABSTOP,
            0,
            88,
            146,
            82,
            24,
            ID_EDIT_COUNT,
            dpi,
            CtrlKind::Edit,
            &mut controls,
        )
    };
    let updown_count = unsafe {
        create_ctrl(
            hwnd,
            "msctls_updown32",
            "",
            UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_ARROWKEYS | UDS_NOTHOUSANDS,
            0,
            152,
            146,
            18,
            24,
            ID_UPDOWN_COUNT,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    unsafe {
        SendMessageW(updown_count, 0x0469, edit_count as usize, 0);
        SendMessageW(updown_count, UDM_SETRANGE32, MIN_COUNT, MAX_COUNT as isize);
        SendMessageW(updown_count, UDM_SETPOS32, 0, 15);
    }

    for (id, label, x, w) in [
        (ID_QUICK_5, "5", 186, 46),
        (ID_QUICK_10, "10", 238, 50),
        (ID_QUICK_20, "20", 294, 50),
        (ID_QUICK_50, "50", 350, 50),
        (ID_QUICK_100, "100", 406, 56),
    ] {
        let _ = unsafe {
            create_ctrl(
                hwnd,
                "BUTTON",
                label,
                BS_PUSHBUTTON as u32 | WS_TABSTOP,
                0,
                x,
                146,
                w,
                24,
                id,
                dpi,
                CtrlKind::Button,
                &mut controls,
            )
        };
    }

    let chk_rand_len = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Random length (1 .. max):",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            28,
            174,
            195,
            22,
            ID_CHK_RAND_LEN,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let edit_max_len = unsafe {
        create_ctrl(
            hwnd,
            "EDIT",
            "30",
            ES_NUMBER as u32 | ES_AUTOHSCROLL as u32 | WS_BORDER | WS_TABSTOP,
            0,
            228,
            173,
            82,
            22,
            ID_EDIT_MAX_LEN,
            dpi,
            CtrlKind::Edit,
            &mut controls,
        )
    };
    let updown_max_len = unsafe {
        create_ctrl(
            hwnd,
            "msctls_updown32",
            "",
            UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_ARROWKEYS | UDS_NOTHOUSANDS,
            0,
            292,
            173,
            18,
            22,
            ID_UPDOWN_MAX_LEN,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    unsafe {
        SendMessageW(updown_max_len, 0x0469, edit_max_len as usize, 0);
        SendMessageW(updown_max_len, UDM_SETRANGE32, MIN_COUNT, MAX_COUNT as isize);
        SendMessageW(updown_max_len, UDM_SETPOS32, 0, 30);
    }

    // Options group
    let grp_opts = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Options",
            BS_GROUPBOX as u32,
            0,
            14,
            208,
            552,
            188,
            0,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let chk_numbers = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Include numbers (0-9)",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            28,
            228,
            230,
            22,
            ID_CHK_NUMBERS,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let chk_special = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Special chars (- , . ... # @)",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            296,
            228,
            248,
            22,
            ID_CHK_SPECIAL,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let chk_to_ascii = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Convert to ASCII (no accents)",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            28,
            253,
            250,
            22,
            ID_CHK_TO_ASCII,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let chk_cap_sentence = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Capitalize sentence start",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            296,
            253,
            220,
            22,
            ID_CHK_CAP_SENTENCE,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let chk_period = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Trailing punct (. ... ? !)",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            28,
            278,
            230,
            22,
            ID_CHK_PERIOD,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let chk_cap_words = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Capitalize words:",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            296,
            278,
            138,
            22,
            ID_CHK_CAP_WORDS,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let edit_cap_rate = unsafe {
        create_ctrl(
            hwnd,
            "EDIT",
            "15",
            ES_NUMBER as u32 | ES_AUTOHSCROLL as u32 | WS_BORDER | WS_TABSTOP,
            0,
            438,
            277,
            66,
            22,
            ID_EDIT_CAP_RATE,
            dpi,
            CtrlKind::Edit,
            &mut controls,
        )
    };
    let updown_cap_rate = unsafe {
        create_ctrl(
            hwnd,
            "msctls_updown32",
            "",
            UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_ARROWKEYS | UDS_NOTHOUSANDS,
            0,
            486,
            277,
            18,
            22,
            ID_UPDOWN_CAP_RATE,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    unsafe {
        SendMessageW(updown_cap_rate, 0x0469, edit_cap_rate as usize, 0);
        SendMessageW(updown_cap_rate, UDM_SETRANGE32, 0, 100);
        SendMessageW(updown_cap_rate, UDM_SETPOS32, 0, 15);
    }
    let _lbl_pct = unsafe {
        create_ctrl(
            hwnd,
            "STATIC",
            "%",
            0,
            0,
            510,
            280,
            22,
            20,
            0,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    let chk_no_spaces = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "No spaces (compact)",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            28,
            303,
            230,
            22,
            ID_CHK_NO_SPACES,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let chk_auto_copy = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Auto-copy on generate",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            296,
            303,
            220,
            22,
            ID_CHK_AUTO_COPY,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let chk_emoji = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Include emoji:",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            28,
            328,
            116,
            22,
            ID_CHK_EMOJI,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };
    let edit_emoji_rate = unsafe {
        create_ctrl(
            hwnd,
            "EDIT",
            "15",
            ES_NUMBER as u32 | ES_AUTOHSCROLL as u32 | WS_BORDER | WS_TABSTOP,
            0,
            148,
            327,
            66,
            22,
            ID_EDIT_EMOJI_RATE,
            dpi,
            CtrlKind::Edit,
            &mut controls,
        )
    };
    let updown_emoji_rate = unsafe {
        create_ctrl(
            hwnd,
            "msctls_updown32",
            "",
            UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_ARROWKEYS | UDS_NOTHOUSANDS,
            0,
            196,
            327,
            18,
            22,
            ID_UPDOWN_EMOJI_RATE,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    unsafe {
        SendMessageW(updown_emoji_rate, 0x0469, edit_emoji_rate as usize, 0);
        SendMessageW(updown_emoji_rate, UDM_SETRANGE32, 0, 100);
        SendMessageW(updown_emoji_rate, UDM_SETPOS32, 0, 15);
    }
    let _lbl_emoji_pct = unsafe {
        create_ctrl(
            hwnd,
            "STATIC",
            "%",
            0,
            0,
            220,
            330,
            22,
            20,
            0,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    let chk_dr_doom = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "Dr. Doom vocabulary",
            BS_CHECKBOX as u32 | 0x0003 | WS_TABSTOP,
            0,
            296,
            328,
            220,
            22,
            ID_CHK_DR_DOOM,
            dpi,
            CtrlKind::GroupOrCheck,
            &mut controls,
        )
    };

    // POV row
    let _lbl_pov = unsafe {
        create_ctrl(
            hwnd,
            "STATIC",
            "POV:",
            0,
            0,
            28,
            360,
            36,
            20,
            0,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    let combo_pov = unsafe {
        create_ctrl(
            hwnd,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
            0,
            66,
            357,
            116,
            100,
            ID_COMBO_POV,
            dpi,
            CtrlKind::Edit,
            &mut controls,
        )
    };
    unsafe {
        for label in ["Off", "1st Person (I)", "3rd Person (Name)"] {
            let w = to_wide(label);
            SendMessageW(combo_pov, CB_ADDSTRING, 0, w.as_ptr() as isize);
        }
        SendMessageW(combo_pov, CB_SETCURSEL, 0, 0);
    }
    let edit_pov_rate = unsafe {
        create_ctrl(
            hwnd,
            "EDIT",
            "25",
            ES_NUMBER as u32 | ES_AUTOHSCROLL as u32 | WS_BORDER | WS_TABSTOP,
            0,
            190,
            358,
            58,
            22,
            ID_EDIT_POV_RATE,
            dpi,
            CtrlKind::Edit,
            &mut controls,
        )
    };
    let updown_pov_rate = unsafe {
        create_ctrl(
            hwnd,
            "msctls_updown32",
            "",
            UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_ARROWKEYS | UDS_NOTHOUSANDS,
            0,
            230,
            358,
            18,
            22,
            ID_UPDOWN_POV_RATE,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    unsafe {
        SendMessageW(updown_pov_rate, 0x0469, edit_pov_rate as usize, 0);
        SendMessageW(updown_pov_rate, UDM_SETRANGE32, 0, 100);
        SendMessageW(updown_pov_rate, UDM_SETPOS32, 0, 25);
    }
    let _lbl_pov_pct = unsafe {
        create_ctrl(
            hwnd,
            "STATIC",
            "%",
            0,
            0,
            254,
            360,
            20,
            20,
            0,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    let _lbl_name = unsafe {
        create_ctrl(
            hwnd,
            "STATIC",
            "Name:",
            0,
            0,
            296,
            360,
            46,
            20,
            0,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };
    let edit_pov_name = unsafe {
        create_ctrl(
            hwnd,
            "EDIT",
            "",
            ES_AUTOHSCROLL as u32 | WS_BORDER | WS_TABSTOP,
            0,
            344,
            358,
            206,
            22,
            ID_EDIT_POV_NAME,
            dpi,
            CtrlKind::Edit,
            &mut controls,
        )
    };

    // Action buttons
    let btn_gen = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "⚡ Generate (F5)",
            BS_DEFPUSHBUTTON as u32 | WS_TABSTOP,
            0,
            14,
            406,
            176,
            32,
            ID_BTN_GENERATE,
            dpi,
            CtrlKind::Button,
            &mut controls,
        )
    };
    let btn_rand = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "🎲 Random All (Ctrl+R)",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            198,
            406,
            224,
            32,
            ID_BTN_RANDOM_ALL,
            dpi,
            CtrlKind::Button,
            &mut controls,
        )
    };
    let btn_copy = unsafe {
        create_ctrl(
            hwnd,
            "BUTTON",
            "📋 Copy",
            BS_PUSHBUTTON as u32 | WS_TABSTOP,
            0,
            430,
            406,
            136,
            32,
            ID_BTN_COPY,
            dpi,
            CtrlKind::Button,
            &mut controls,
        )
    };

    // Output box
    let edit_output = unsafe {
        create_ctrl(
            hwnd,
            "EDIT",
            "",
            ES_MULTILINE as u32 | ES_AUTOVSCROLL as u32 | ES_WANTRETURN as u32 | WS_VSCROLL | WS_TABSTOP,
            WS_EX_CLIENTEDGE,
            14,
            OUTPUT_Y_BASE,
            552,
            162,
            ID_EDIT_OUTPUT,
            dpi,
            CtrlKind::Edit,
            &mut controls,
        )
    };

    // Status bar
    let status_text = unsafe {
        create_ctrl(
            hwnd,
            "STATIC",
            "Ready",
            0,
            0,
            16,
            614,
            548,
            20,
            ID_STATUS_TEXT,
            dpi,
            CtrlKind::Static,
            &mut controls,
        )
    };

    for &(ctrl, _, _, _, _, _) in &controls {
        let f = if ctrl == edit_output {
            font_output
        } else {
            font_ui
        };
        unsafe {
            SendMessageW(ctrl, WM_SETFONT, f as usize, 1);
        }
    }

    let loaded = AppSettings::load();
    let dark_bg_brush = unsafe { CreateSolidBrush(DARK_BG_COLOR) };
    let dark_edit_brush = unsafe { CreateSolidBrush(DARK_EDIT_COLOR) };

    let mut state = Box::new(AppState {
        rng: Rng::new(),
        settings: loaded,
        font_ui,
        font_output,
        dark_bg_brush,
        dark_edit_brush,
        icon,
        grp_mode,
        mode_words,
        mode_chars,
        mode_all,
        mode_smart,
        mode_poem,
        combo_poem,
        grp_langs,
        lbl_lang_summary,
        btn_settings,
        grp_len,
        edit_count,
        updown_count,
        chk_rand_len,
        edit_max_len,
        updown_max_len,
        grp_opts,
        chk_numbers,
        chk_special,
        chk_to_ascii,
        chk_cap_sentence,
        chk_cap_words,
        edit_cap_rate,
        updown_cap_rate,
        chk_emoji,
        edit_emoji_rate,
        updown_emoji_rate,
        chk_dr_doom,
        combo_pov,
        edit_pov_rate,
        updown_pov_rate,
        edit_pov_name,
        chk_period,
        chk_no_spaces,
        chk_auto_copy,
        btn_gen,
        btn_rand,
        btn_copy,
        edit_output,
        status_text,
        all_controls: controls,
    });

    unsafe {
        let nid = make_tray_data(hwnd, icon);
        Shell_NotifyIconW(NIM_ADD, &nid);

        let saved_gen = state.settings.gen_cfg.clone();
        let auto_copy = state.settings.auto_copy;
        state.apply_config(&saved_gen);
        set_checked(state.chk_auto_copy, auto_copy);
        state.refresh_button_labels();
        state.apply_theme_to_main(hwnd);
        state.run_generate(hwnd, false);
        state.sync_global_hotkey(hwnd);
    }

    state
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;

        match msg {
            WM_CREATE => {
                let cs = &*(lparam
                    as *const windows_sys::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
                let icon = cs.lpCreateParams as HICON;
                let state = init_controls(hwnd, icon);
                let ptr = Box::into_raw(state);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);
                0
            }
            WM_ERASEBKGND => {
                if !state_ptr.is_null() && (*state_ptr).settings.dark_theme {
                    let mut rc: RECT = std::mem::zeroed();
                    GetClientRect(hwnd, &mut rc);
                    FillRect(wparam as HDC, &rc, (*state_ptr).dark_bg_brush);
                    return 1;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                if !state_ptr.is_null() && (*state_ptr).settings.dark_theme {
                    let hdc = wparam as HDC;
                    SetTextColor(hdc, DARK_TEXT_COLOR);
                    SetBkColor(hdc, DARK_BG_COLOR);
                    return (*state_ptr).dark_bg_brush as isize;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CTLCOLOREDIT => {
                if !state_ptr.is_null() && (*state_ptr).settings.dark_theme {
                    let hdc = wparam as HDC;
                    SetTextColor(hdc, DARK_TEXT_COLOR);
                    SetBkColor(hdc, DARK_EDIT_COLOR);
                    return (*state_ptr).dark_edit_brush as isize;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_TRAYICON => {
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    let ev = lparam as u32;
                    if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                        ShowWindow(hwnd, SW_SHOW);
                        SetForegroundWindow(hwnd);
                    } else if ev == WM_RBUTTONUP {
                        show_tray_menu(hwnd, state);
                    }
                }
                0
            }
            WM_HOTKEY => {
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    let id = wparam as i32;
                    if id == HOTKEY_QUICK_PASTE_ID {
                        let b = state.settings.bindings[HotkeySlot::QuickPaste as usize];
                        state.run_generate(hwnd, true);
                        send_ctrl_v_paste(b.vk as u16);
                        set_text(
                            state.status_text,
                            &format!("Quick generated & pasted via {}", b.format()),
                        );
                    } else if id == HOTKEY_TOGGLE_LANG_ID {
                        state.toggle_en_vi();
                        state.save_all(hwnd);
                    }
                }
                0
            }
            WM_MOD_HOTKEY => {
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    let idx = wparam;
                    if idx == HotkeySlot::QuickPaste as usize {
                        let b = state.settings.bindings[idx];
                        state.run_generate(hwnd, true);
                        send_ctrl_v_paste(0);
                        set_text(
                            state.status_text,
                            &format!("Quick generated & pasted via {}", b.format()),
                        );
                    } else if idx == HotkeySlot::ToggleLang as usize {
                        state.toggle_en_vi();
                        state.save_all(hwnd);
                    } else if GetForegroundWindow() == hwnd {
                        if idx == HotkeySlot::Generate as usize {
                            state.run_generate(hwnd, false);
                        } else if idx == HotkeySlot::RandomAll as usize {
                            let cur = state.settings.gen_cfg.lang_mask;
                            let cfg = GenConfig::randomize_with_langs(&mut state.rng, cur);
                            state.apply_config(&cfg);
                            state.run_generate(hwnd, false);
                        }
                    }
                }
                0
            }
            WM_COMMAND => {
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    let id = (wparam & 0xFFFF) as i32;
                    let code = ((wparam >> 16) & 0xFFFF) as u16;
                    match id {
                        ID_BTN_GENERATE | IDOK => {
                            state.run_generate(hwnd, false);
                            state.save_all(hwnd);
                        }
                        ID_BTN_RANDOM_ALL => {
                            let cur = state.settings.gen_cfg.lang_mask;
                            let cfg = GenConfig::randomize_with_langs(&mut state.rng, cur);
                            state.apply_config(&cfg);
                            state.run_generate(hwnd, false);
                            state.save_all(hwnd);
                        }
                        ID_BTN_COPY => state.copy_current_output(hwnd),
                        ID_BTN_SETTINGS | ID_TRAY_SETTINGS => {
                            ShowWindow(hwnd, SW_SHOW);
                            SetForegroundWindow(hwnd);
                            open_settings_dialog(hwnd, state);
                        }
                        ID_TRAY_SHOW => {
                            ShowWindow(hwnd, SW_SHOW);
                            SetForegroundWindow(hwnd);
                        }
                        ID_TRAY_TOGGLE_QUICK => {
                            state.settings.quick_paste_enabled =
                                !state.settings.quick_paste_enabled;
                            state.save_all(hwnd);
                            state.sync_global_hotkey(hwnd);
                        }
                        ID_TRAY_EXIT => {
                            DestroyWindow(hwnd);
                        }
                        ID_QUICK_5 | ID_QUICK_10 | ID_QUICK_20 | ID_QUICK_50 | ID_QUICK_100 => {
                            let val = match id {
                                ID_QUICK_5 => 5,
                                ID_QUICK_10 => 10,
                                ID_QUICK_20 => 20,
                                ID_QUICK_50 => 50,
                                _ => 100,
                            };
                            set_checked(state.chk_rand_len, false);
                            set_text(state.edit_count, &val.to_string());
                            SendMessageW(state.updown_count, UDM_SETPOS32, 0, val);
                            state.run_generate(hwnd, false);
                            state.save_all(hwnd);
                        }
                        ID_MODE_WORDS | ID_MODE_CHARS | ID_MODE_ALL | ID_MODE_SMART | ID_MODE_POEM
                        | ID_CHK_RAND_LEN | ID_CHK_NUMBERS | ID_CHK_SPECIAL | ID_CHK_TO_ASCII
                        | ID_CHK_DR_DOOM | ID_CHK_CAP_SENTENCE | ID_CHK_CAP_WORDS
                        | ID_CHK_EMOJI | ID_CHK_PERIOD | ID_CHK_NO_SPACES | ID_CHK_AUTO_COPY => {
                            if code == 0 {
                                state.save_all(hwnd);
                            }
                        }
                        ID_COMBO_POEM => {
                            if code == 1 {
                                state.save_all(hwnd);
                            }
                        }
                        ID_COMBO_POV => {
                            if code == 1 {
                                state.update_pov_enabled();
                                state.save_all(hwnd);
                            }
                        }
                        ID_EDIT_COUNT | ID_EDIT_MAX_LEN | ID_EDIT_CAP_RATE | ID_EDIT_EMOJI_RATE
                        | ID_EDIT_POV_RATE | ID_EDIT_POV_NAME => {
                            if code == 0x0300 {
                                state.save_all(hwnd);
                            }
                        }
                        _ => {}
                    }
                }
                0
            }
            WM_GETMINMAXINFO => {
                let dpi = GetDpiForWindow(hwnd).max(96);
                let mmi = &mut *(lparam as *mut MINMAXINFO);
                mmi.ptMinTrackSize.x = scale(BASE_WIN_W, dpi);
                mmi.ptMinTrackSize.y = scale(560, dpi);
                0
            }
            WM_SIZE => {
                if !state_ptr.is_null() {
                    let state = &*state_ptr;
                    let dpi = GetDpiForWindow(hwnd).max(96);
                    let cw = (lparam & 0xFFFF) as i32;
                    let ch = ((lparam >> 16) & 0xFFFF) as i32;
                    let pad = scale(14, dpi);
                    let full_w = (cw - pad * 2).max(scale(552, dpi));

                    SetWindowPos(
                        state.grp_langs,
                        ptr::null_mut(),
                        0,
                        0,
                        (cw - pad - scale(346, dpi)).max(scale(220, dpi)),
                        scale(110, dpi),
                        SWP_NOZORDER | 0x0002,
                    );
                    SetWindowPos(
                        state.grp_len,
                        ptr::null_mut(),
                        0,
                        0,
                        full_w,
                        scale(72, dpi),
                        SWP_NOZORDER | 0x0002,
                    );
                    SetWindowPos(
                        state.grp_opts,
                        ptr::null_mut(),
                        0,
                        0,
                        full_w,
                        scale(188, dpi),
                        SWP_NOZORDER | 0x0002,
                    );
                    let out_y = scale(OUTPUT_Y_BASE, dpi);
                    let out_h = (ch - out_y - scale(34, dpi)).max(scale(80, dpi));
                    SetWindowPos(
                        state.edit_output,
                        ptr::null_mut(),
                        pad,
                        out_y,
                        full_w,
                        out_h,
                        SWP_NOZORDER,
                    );
                    SetWindowPos(
                        state.status_text,
                        ptr::null_mut(),
                        scale(16, dpi),
                        (ch - scale(26, dpi)).max(out_y + out_h + scale(6, dpi)),
                        (cw - scale(32, dpi)).max(scale(200, dpi)),
                        scale(20, dpi),
                        SWP_NOZORDER,
                    );
                    InvalidateRect(hwnd, ptr::null(), 1);
                }
                0
            }
            WM_CLOSE => {
                if !state_ptr.is_null() {
                    (*state_ptr).save_all(hwnd);
                }
                ShowWindow(hwnd, SW_HIDE);
                0
            }
            WM_QUERYENDSESSION => 1,
            WM_ENDSESSION => {
                if wparam != 0 && !state_ptr.is_null() {
                    (*state_ptr).save_all(hwnd);
                }
                0
            }
            WM_DPICHANGED => {
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    let dpi = (wparam & 0xFFFF) as u32;
                    let new_rect = &*(lparam as *const RECT);
                    SetWindowPos(
                        hwnd,
                        ptr::null_mut(),
                        new_rect.left,
                        new_rect.top,
                        new_rect.right - new_rect.left,
                        new_rect.bottom - new_rect.top,
                        SWP_NOZORDER,
                    );
                    let new_ui = create_ui_font(9, dpi, "Segoe UI");
                    let new_out = create_ui_font(10, dpi, "Segoe UI");
                    for &(ctrl, x, y, w, h, _) in &state.all_controls {
                        SetWindowPos(
                            ctrl,
                            ptr::null_mut(),
                            scale(x, dpi),
                            scale(y, dpi),
                            scale(w, dpi),
                            scale(h, dpi),
                            SWP_NOZORDER,
                        );
                        let f = if ctrl == state.edit_output {
                            new_out
                        } else {
                            new_ui
                        };
                        SendMessageW(ctrl, WM_SETFONT, f as usize, 1);
                    }
                    DeleteObject(state.font_ui);
                    DeleteObject(state.font_output);
                    state.font_ui = new_ui;
                    state.font_output = new_out;
                }
                0
            }
            WM_DESTROY => {
                AppState::unregister_global_hotkey(hwnd);
                if !state_ptr.is_null() {
                    let mut state = Box::from_raw(state_ptr);
                    let nid = make_tray_data(hwnd, state.icon);
                    Shell_NotifyIconW(NIM_DELETE, &nid);
                    state.save_all(hwnd);
                    DeleteObject(state.font_ui);
                    DeleteObject(state.font_output);
                    DeleteObject(state.dark_bg_brush);
                    DeleteObject(state.dark_edit_brush);
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                }
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

pub fn run_gui(minimized: bool) -> i32 {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES | ICC_UPDOWN_CLASS,
        };
        InitCommonControlsEx(&icc);

        let hinstance = GetModuleHandleW(ptr::null());
        let icon = LoadIconW(hinstance, 1usize as *const u16);
        let class_name = to_wide("RandomBullshitGenWnd");

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: icon,
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: icon,
        };

        if RegisterClassExW(&wc) == 0 {
            return 1;
        }

        let title = to_wide("Random Bullshit Generator");
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_THICKFRAME;
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            BASE_WIN_W,
            BASE_WIN_H,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            icon as *const _,
        );

        if hwnd.is_null() {
            return 1;
        }

        let dpi = GetDpiForWindow(hwnd).max(96);
        let mut win_w = scale(BASE_WIN_W, dpi);
        let mut win_h = scale(BASE_WIN_H, dpi);
        let st_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const AppState;
        if !st_ptr.is_null() {
            let s = &(*st_ptr).settings;
            if s.win_w >= win_w && s.win_h >= scale(560, dpi) {
                win_w = s.win_w;
                win_h = s.win_h;
            }
        }
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let x = ((screen_w - win_w) / 2).max(0);
        let y = ((screen_h - win_h) / 2).max(0);
        SetWindowPos(hwnd, ptr::null_mut(), x, y, win_w, win_h, SWP_NOZORDER);

        if !minimized {
            ShowWindow(hwnd, SW_SHOW);
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;

            if msg.message == WM_KEYDOWN && !state_ptr.is_null() {
                let state = &*state_ptr;
                let ctrl = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
                let alt = (GetKeyState(VK_MENU as i32) as u16 & 0x8000) != 0;
                let shift = (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0;
                let mut mods = 0u32;
                if ctrl {
                    mods |= MOD_CONTROL;
                }
                if alt {
                    mods |= MOD_ALT;
                }
                if shift {
                    mods |= MOD_SHIFT;
                }

                if matches_inapp_binding(
                    state.settings.bindings[HotkeySlot::Generate as usize],
                    msg.wParam,
                    mods,
                ) {
                    SendMessageW(hwnd, WM_COMMAND, ID_BTN_GENERATE as usize, 0);
                    continue;
                }
                if matches_inapp_binding(
                    state.settings.bindings[HotkeySlot::RandomAll as usize],
                    msg.wParam,
                    mods,
                ) {
                    SendMessageW(hwnd, WM_COMMAND, ID_BTN_RANDOM_ALL as usize, 0);
                    continue;
                }
                if ctrl
                    && !alt
                    && !shift
                    && msg.wParam == b'A' as usize
                    && GetFocus() == state.edit_output
                {
                    SendMessageW(state.edit_output, EM_SETSEL, 0, -1);
                    continue;
                }
                if msg.wParam == VK_RETURN as usize && GetFocus() != state.edit_output {
                    SendMessageW(hwnd, WM_COMMAND, ID_BTN_GENERATE as usize, 0);
                    continue;
                }
            }

            if IsDialogMessageW(hwnd, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        let _ = DestroyWindow(hwnd);
        let _ = SetFocus(ptr::null_mut());
        msg.wParam as i32
    }
}
