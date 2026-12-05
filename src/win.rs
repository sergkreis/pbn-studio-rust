//! ABI declarations for the subset of Win32 used by the desktop UI (64-bit Windows).
#![allow(non_snake_case)]
pub type H = isize;
#[repr(C)]
#[derive(Default,Clone,Copy)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}
#[repr(C)]
#[derive(Default)]
pub struct Msg {
    pub hwnd: H,
    pub message: u32,
    pub w: usize,
    pub l: isize,
    pub time: u32,
    pub pt: [i32; 2],
    pub private: u32,
}
#[repr(C)]
pub struct Class {
    pub style: u32,
    pub proc: unsafe extern "system" fn(H, u32, usize, isize) -> isize,
    pub c: i32,
    pub wc: i32,
    pub inst: H,
    pub icon: H,
    pub cursor: H,
    pub brush: H,
    pub menu: *const u16,
    pub name: *const u16,
}
#[repr(C)]
pub struct Paint {
    pub dc: H,
    pub erase: i32,
    pub rect: Rect,
    pub restore: i32,
    pub inc: i32,
    pub reserved: [u8; 32],
}
#[repr(C)]
pub struct Dialog {
    pub size: u32,
    pub owner: H,
    pub inst: H,
    pub filter: *const u16,
    pub cf: *mut u16,
    pub maxcf: u32,
    pub index: u32,
    pub file: *mut u16,
    pub max: u32,
    pub titlefile: *mut u16,
    pub max_title: u32,
    pub dir: *const u16,
    pub title: *const u16,
    pub flags: u32,
    pub offset: u16,
    pub ext: u16,
    pub def: *const u16,
    pub data: isize,
    pub hook: usize,
    pub template: *const u16,
    pub reserved: usize,
    pub dwr: u32,
    pub flags_ex: u32,
}
#[repr(C)]
pub struct Dib {
    pub size: u32,
    pub w: i32,
    pub h: i32,
    pub planes: u16,
    pub bits: u16,
    pub rest: [u32; 6],
}
#[link(name="kernel32")]
extern "system" {
    pub fn GetModuleHandleW(s: *const u16)
    -> H;
}
#[link(name="user32")]
extern "system" {
    pub fn SetProcessDPIAware()
    -> i32;
    pub fn RegisterClassW(c: *const Class)
    -> u16;
    pub fn CreateWindowExW(ex: u32, c: *const u16, s: *const u16, style: u32,
    x: i32, y: i32, w: i32, h: i32, parent: H, id: H, inst: H, param: usize)
    -> H;
    pub fn LoadCursorW(inst: H, res: usize)
    -> H;
    pub fn DefWindowProcW(h: H, m: u32, w: usize, l: isize)
    -> isize;
    pub fn PostQuitMessage(n: i32);
    pub fn GetMessageW(m: *mut Msg, h: H, a: u32, b: u32)
    -> i32;
    pub fn TranslateMessage(m: *const Msg)
    -> i32;
    pub fn DispatchMessageW(m: *const Msg)
    -> isize;
    pub fn IsDialogMessageW(h: H, m: *mut Msg)
    -> i32;
    pub fn SendMessageW(h: H, m: u32, w: usize, l: isize)
    -> isize;
    pub fn GetDlgItem(h: H, id: i32)
    -> H;
    pub fn GetWindowTextW(h: H, s: *mut u16, n: i32)
    -> i32;
    pub fn EnableWindow(h: H, on: i32)
    -> i32;
    pub fn InvalidateRect(h: H, r: *const Rect, erase: i32)
    -> i32;
    pub fn GetClientRect(h: H, r: *mut Rect)
    -> i32;
    pub fn BeginPaint(h: H, p: *mut Paint)
    -> H;
    pub fn EndPaint(h: H, p: *const Paint)
    -> i32;
    pub fn FillRect(dc: H, r: *const Rect, b: H)
    -> i32;
    pub fn DrawTextW(dc: H, s: *const u16, n: i32, r: *mut Rect, flags: u32)
    -> i32;
    pub fn MessageBoxW(h: H, s: *const u16, t: *const u16, f: u32)
    -> i32;
    pub fn SetTimer(h: H, id: usize, ms: u32, callback: usize)
    -> usize;
    pub fn KillTimer(h: H, id: usize)
    -> i32;
}
#[link(name="gdi32")]
extern "system" {
    pub fn CreateSolidBrush(c: u32)
    -> H;
    pub fn DeleteObject(o: H)
    -> i32;
    pub fn SelectObject(dc: H, o: H)
    -> H;
    pub fn SetTextColor(dc: H, c: u32)
    -> u32;
    pub fn SetBkMode(dc: H, m: i32)
    -> i32;
    pub fn CreateFontW(height: i32, width: i32, esc: i32, ori: i32,
    weight: i32, italic: u32, under: u32, strike: u32, charset: u32, out: u32,
    clip: u32, quality: u32, pitch: u32, name: *const u16)
    -> H;
    pub fn StretchDIBits(dc: H, x: i32, y: i32, w: i32, h: i32, sx: i32,
    sy: i32, sw: i32, sh: i32, data: *const u32, info: *const Dib, usage: u32,
    rop: u32)
    -> i32;
}
#[link(name="comdlg32")]
extern "system" {
    pub fn GetOpenFileNameW(d: *mut Dialog)
    -> i32;
    pub fn GetSaveFileNameW(d: *mut Dialog)
    -> i32;
    pub fn CommDlgExtendedError()
    -> u32;
}

#[cfg(all(test,target_pointer_width="64"))]
mod abi_tests {
    use super::*;
    use std::mem::size_of;
    #[test]
    fn matches_win64_struct_layouts() {
        assert_eq!(size_of::<Dialog>(), 152);
        assert_eq!(size_of::<Paint>(), 72);
        assert_eq!(size_of::<Msg>(), 48);
        assert_eq!(size_of::<Dib>(), 40);
        assert_eq!(size_of::<Class>(), 72);
    }
}
