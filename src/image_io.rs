//! Windows inbox GDI+ decoders. Alpha is composited on the white paper.
use std::{path::Path, os::windows::ffi::OsStrExt, ptr};
#[repr(C)]
struct Startup {
    version: u32,
    callback: usize,
    no_thread: i32,
    no_codecs: i32,
}
#[repr(C)]
struct Bits {
    w: u32,
    h: u32,
    stride: i32,
    format: i32,
    scan: *const u8,
    reserved: usize,
}
#[link(name="gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const Startup, output: usize)
    -> i32;
    fn GdiplusShutdown(token: usize);
    fn GdipCreateBitmapFromFile(filename: *const u16, bitmap: *mut usize)
    -> i32;
    fn GdipDisposeImage(image: usize)
    -> i32;
    fn GdipGetImageWidth(image: usize, w: *mut u32)
    -> i32;
    fn GdipGetImageHeight(image: usize, h: *mut u32)
    -> i32;
    fn GdipBitmapLockBits(bitmap: usize, rect: *const [i32; 4], flags: u32,
    fmt: i32, bits: *mut Bits)
    -> i32;
    fn GdipBitmapUnlockBits(bitmap: usize, bits: *mut Bits)
    -> i32;
}
struct Session(usize);
impl Drop for Session {
    fn drop(&mut self) { unsafe { GdiplusShutdown(self.0) } }
}
struct Bitmap(usize);
impl Drop for Bitmap {
    fn drop(&mut self) { unsafe { GdipDisposeImage(self.0); } }
}
fn ok(code: i32) -> Result<(), String> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!("Не удалось прочитать изображение (GDI+: {code})."))
    }
}
pub fn read(path: &Path) -> Result<(usize, usize, Vec<[u8; 3]>), String> {
    let meta =
        std::fs::metadata(path).map_err(|e|
                    format!("Файл недоступен: {e}"))?;
    if !meta.is_file() || meta.len() > 256 * 1024 * 1024 {
        return Err("Нужен файл изображения размером не более 256 МБ.".into())
    }
    let name =
        path.as_os_str().encode_wide().chain(Some(0)).collect::<Vec<_>>();
    unsafe {
        let mut token = 0;
        ok(GdiplusStartup(&mut token,
                    &Startup {
                            version: 1,
                            callback: 0,
                            no_thread: 0,
                            no_codecs: 0,
                        }, 0))?;
        let _session = Session(token);
        let mut p = 0;
        ok(GdipCreateBitmapFromFile(name.as_ptr(), &mut p))?;
        let _bitmap = Bitmap(p);
        let (mut w, mut h) = (0, 0);
        ok(GdipGetImageWidth(p, &mut w))?;
        ok(GdipGetImageHeight(p, &mut h))?;
        if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 32_000_000 {
            return Err("Поддерживаются изображения до 32 мегапикселей; оригинал не уменьшается автоматически.".into())
        }
        let mut out = Vec::with_capacity(w as usize * h as usize);
        let mut b =
            Bits {
                w: 0,
                h: 0,
                stride: 0,
                format: 0,
                scan: ptr::null(),
                reserved: 0,
            };
        ok(GdipBitmapLockBits(p, &[0, 0, w as i32, h as i32], 1, 0x26200a,
                    &mut b))?;
        for y in 0..h {
            let row =
                std::slice::from_raw_parts(b.scan.offset(y as isize *
                            b.stride as isize), w as usize * 4);
            for c in row.chunks_exact(4) {
                let a = c[3] as u32;
                let over =
                    |v: u8|
                        ((v as u32 * a + 255 * (255 - a) + 127) / 255) as u8;
                out.push([over(c[2]), over(c[1]), over(c[0])]);
            }
        }
        ok(GdipBitmapUnlockBits(p, &mut b))?;
        Ok((w as usize, h as usize, out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::OpenOptions;
    use std::io::Write;
    #[test]
    fn reads_bottom_up_bmp_in_rgb_order() {
        // One 24-bit row, two pixels, padded to a DWORD boundary.
        let stamp =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path =
            std::env::temp_dir().join(format!("раскраска-{}-{stamp}.bmp",std::process::id()));
        let mut bytes = vec![0u8;62];
        bytes[0..2].copy_from_slice(b"BM");
        bytes[2] = 62;
        bytes[10] = 54;
        bytes[14] = 40;
        bytes[18] = 2;
        bytes[22] = 1;
        bytes[26] = 1;
        bytes[28] = 24;
        bytes[54..60].copy_from_slice(&[30, 20, 10, 40, 50, 60]);
        let mut file =
            OpenOptions::new().create_new(true).write(true).open(&path).unwrap();
        file.write_all(&bytes).unwrap();
        drop(file);
        let actual = read(&path);
        std::fs::remove_file(path).unwrap();
        assert_eq!(actual.unwrap(),(2,1,vec![[10,20,30],[60,50,40]]));
    }
}
