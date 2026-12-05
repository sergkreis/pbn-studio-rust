#![windows_subsystem = "windows"]
// Release packaging: RUSTFLAGS="-C target-feature=+crt-static" cargo build --locked --release.
// This links the MSVC runtime into the executable; image codecs and UI remain Windows inbox APIs.
mod engine;
mod leaders;
mod smooth;
mod export;
mod gui;
mod image_io;

use std::path::{Path, PathBuf};

pub(crate) fn convert_path(path: &Path, colors: usize, height: f32) -> Result<engine::Art, String> {
    let (w, h, rgb) = image_io::read(path)?;
    engine::convert(w, h, &rgb, colors, height)
}

// Refuse any existing target, including an existing empty directory.
pub(crate) fn save_new(art: &engine::Art, path: &Path, height: f32) -> Result<(), String> {
    save_new_using(path, || export::save(art,path,height))
}
fn save_new_using(path:&Path, write:impl FnOnce()->Result<(),String>)->Result<(),String>{
    if path.try_exists().map_err(|e| e.to_string())? {
        return Err("Выберите новое имя папки: указанное уже существует.".into());
    }
    std::fs::create_dir(path).map_err(|e| format!("Не удалось создать новую папку: {e}"))?;
    if let Err(e) = write() {
        // Only remove an empty directory we just created, never somebody else's files.
        let _ = std::fs::remove_dir(path);
        return Err(e);
    }
    Ok(())
}

fn dispatch(args: &[std::ffi::OsString]) -> Result<(), String> {
    match args {
        [] => gui::run(None),
        [p] if !p.to_string_lossy().starts_with("--") => gui::run(Some(PathBuf::from(p))),
        [flag,input,output,area_flag,area,leaders_flag,on] if flag=="--convert" && area_flag=="--merge-mm2" && leaders_flag=="--callouts" => {
            let mm2=area.to_str().and_then(|s|s.parse::<f32>().ok()).filter(|v|(0.0..=4.0).contains(v)).ok_or("Порог: 0–4 мм²")?;
            let enabled=match on.to_str(){Some("on")=>true,Some("off")=>false,_=>return Err("Выноски: on/off".into())};
            let dir=Path::new(output);if dir.exists(){return Err("Папка результата уже существует.".into())}
            let mut a=convert_path(Path::new(input),24,270.)?;engine::merge_tiny(&mut a,270.,mm2);
            let lines=if enabled{leaders::layout(&a,270.)}else{Vec::new()};save_new_using(dir,||export::save_layout(&a,dir,270.,&lines))
        }
        [flag, input, output] if flag == "--convert" => {
            let output = Path::new(output);
            if output.exists() {
                Err("Папка результата уже существует.".into())
            } else {
                convert_path(Path::new(input), 24, 270.).and_then(|a| save_new(&a, output, 270.))
            }
        }
        _ => Err("Использование: pbn-studio.exe [изображение] или --convert ВХОД НОВАЯ_ПАПКА".into()),
    }
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let Err(e) = dispatch(&args) {
        eprintln!("{e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod target_tests {
    use super::*;
    #[test]
    fn cli_decodes_converts_exports_and_refuses_a_second_run() {
        let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root=std::env::temp_dir().join(format!("pbn-cli-{}-{nonce}",std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let source=root.join("Тест.bmp"); let out=root.join("Новый набор");
        let mut bmp=vec![0u8; 54+8*24];bmp[0..2].copy_from_slice(b"BM");bmp[2]=246;bmp[10]=54;bmp[14]=40;bmp[18]=8;bmp[22]=8;bmp[26]=1;bmp[28]=24;
        for y in 0..8 {for x in 0..8 {bmp[54+y*24+x*3+usize::from(x<4)]=255;}}
        std::fs::write(&source,bmp).unwrap();
        let args=["--convert".into(),source.into_os_string(),out.clone().into_os_string()];
        dispatch(&args).unwrap();
        let before=std::fs::read(out.join("scheme.pdf")).unwrap();assert!(before.starts_with(b"%PDF-"));
        for f in ["scheme.svg","answer.pdf","answer.svg","palette.pdf","palette.svg","detail-key.csv"]{assert!(out.join(f).is_file());}
        assert!(dispatch(&args).is_err());assert_eq!(before,std::fs::read(out.join("scheme.pdf")).unwrap());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn save_new_accepts_only_the_first_writer() {
        let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let dir=std::env::temp_dir().join(format!("pbn-exclusive-{}-{nonce}",std::process::id()));
        let art=engine::Art {w:1,h:1,map:vec![0],palette:vec![[1,2,3]],labels:vec![engine::Label{x:0.5,y:0.5,color:0,pt:6.,placed:true}]};
        std::thread::scope(|s| {
            let first=s.spawn(||save_new(&art,&dir,220.));
            let second=s.spawn(||save_new(&art,&dir,220.));
            assert_ne!(first.join().unwrap().is_ok(),second.join().unwrap().is_ok());
        });
        assert!(dir.join("scheme.pdf").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn an_existing_directory_is_never_an_export_target() {
        let dir = std::env::temp_dir().join(format!("pbn-existing-dir-{}",std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let art = engine::Art {w: 1,h: 1,map: vec![0],palette:vec![[1,2,3]],labels:vec![]};
        let e = save_new(&art,&dir,220.).unwrap_err();
        assert!(e.contains("существует"));
        assert!(dir.read_dir().unwrap().next().is_none());
        std::fs::remove_dir(&dir).unwrap();
    }
}
