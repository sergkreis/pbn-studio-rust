#[path = "win.rs"]
mod win;
use win::*;
use crate::engine::Art;
use std::{
    cell::RefCell, ffi::OsString, mem, os::windows::ffi::OsStringExt,
    path::PathBuf, ptr, sync::{Arc, mpsc::{self, Receiver}},
    time::Instant,
};
const OPEN: i32 = 101;
const COLORS: i32 = 102;
const HEIGHT: i32 = 103;
const APPLY: i32 = 104;
const ANSWER: i32 = 105;
const SCHEME: i32 = 106;
const SAVE: i32 = 107;
const MERGE: i32 = 108;
const CALLOUT: i32 = 109;
const AREAS:[f32;7]=[0.,0.10,0.25,0.5,1.,2.,4.];
#[link(name="comctl32")] extern "system" {fn InitCommonControls();}
#[link(name="user32")] extern "system" {fn ShowWindow(hwnd:H,how:i32)->i32;}
#[derive(Copy,Clone,PartialEq,Default)] struct Options {level:usize, leaders:bool}
unsafe fn options(h:H)->Options {Options{level:(SendMessageW(GetDlgItem(h,MERGE),0x400,0,0) as usize).min(AREAS.len()-1),leaders:SendMessageW(GetDlgItem(h,CALLOUT),0xf0,0,0)==1}}

const BG: u32 = 0x211810;
const SIDE: u32 = 0x30251b;
const FG: u32 = 0xf5eee5;
const MUTED: u32 = 0xc9bca9;
const ACCENT: u32 = 0xc9dc6b;
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
struct View {
    options: Options,
    leads:Arc<Vec<crate::leaders::Leader>>,
    art: Arc<Art>,
    answer: Vec<u32>,
    scheme: Vec<u32>,
    pw: i32,
    ph: i32,
    height: f32,
    colors: usize,
    path: PathBuf,
}
enum Event { Loaded(View), Saved(PathBuf), }
struct State {
    view: Option<View>,
    rx: Option<Receiver<Result<Event, String>>>,
    scheme: bool,
    status: String,
    start: Instant,
    working: &'static str,
    exporting: bool,
    font: H,
    title: H,
}
thread_local! {
    static STATE:RefCell<Option<State>>=const{RefCell::new(None)};
}
fn view(path: PathBuf, colors: usize, height: f32, opts:Options) -> Result<View, String> {
    let mut art=crate::convert_path(&path,colors,height)?;crate::engine::merge_tiny(&mut art,height,AREAS[opts.level]);
    let leads=Arc::new(if opts.leaders {crate::leaders::layout(&art,height)} else {Vec::new()});let art=Arc::new(art);
    let (w, h) = (art.w, art.h);
    let scale = (1600. / w.max(h) as f64).min(1.);
    let pw = (w as f64 * scale).round().max(1.) as usize;
    let ph = (h as f64 * scale).round().max(1.) as usize;
    let mut answer = Vec::with_capacity(pw * ph);
    let mut scheme = vec![0xffffff;pw*ph];
    for y in 0..ph {
        for x in 0..pw {
            let i = (y * h / ph) * w + x * w / pw;
            let [r, g, b] = art.palette[art.map[i] as usize];
            answer.push(u32::from_be_bytes([0, r, g, b]));
        }
    }
    // The exported scheme shades unresolved components and keys them on detail pages.
    let (unresolved,_)=crate::export::inspect_layout(&art,&leads)?;
    for y in 0..ph { for x in 0..pw {
        if unresolved[(y*h/ph)*w+x*w/pw] {scheme[y*pw+x]=0xd8d8d8;}
    }}
    // Coverage preview of the same cubic boundary primitives used by the exporters.
    let mut coverage=vec![0u8;pw*ph];let mut arcs=Vec::new();let sx=pw as f64/w as f64;let sy=ph as f64/h as f64;
    let mut seg=|(ax,ay):(f64,f64),(bx,by):(f64,f64)|{let(ax,ay,bx,by)=(ax*sx,ay*sy,bx*sx,by*sy);let dx=bx-ax;let dy=by-ay;let dd=dx*dx+dy*dy;for j in ((ay.min(by)-1.).max(0.) as usize)..=((ay.max(by)+1.)as usize).min(ph-1){for i in ((ax.min(bx)-1.).max(0.) as usize)..=((ax.max(bx)+1.)as usize).min(pw-1){let(ex,ey)=(i as f64+0.5-ax,j as f64+0.5-ay);let t=((ex*dx+ey*dy)/dd.max(1e-12)).clamp(0.,1.);let ink=(1.-(ex-t*dx).hypot(ey-t*dy)).clamp(0.,1.);let k=j*pw+i;coverage[k]=coverage[k].max((255.*ink)as u8);}}};crate::smooth::visit(&art,(0,0,w,h),&mut seg,|c|arcs.push(c));for c in arcs{let mut prev=c.p[0];for j in 1..=4{let t=j as f64/4.;let u=1.-t;let mut pt=(0.,0.);for(i,z) in [u*u*u,3.*t*u*u,3.*t*t*u,t*t*t].into_iter().enumerate(){pt.0+=c.p[i].0*z;pt.1+=c.p[i].1*z}seg(prev,pt);prev=pt}}for l in leads.iter(){let anchor=&art.labels[l.index];let(ex,ey)=l.line_end(&art,height);seg((anchor.x as f64,anchor.y as f64),(ex as f64,ey as f64));}drop(seg);
    for l in leads.iter(){let a=&art.labels[l.index];let(cx,cy)=(a.x as f64*sx,a.y as f64*sy);let r=(crate::leaders::DOT_RADIUS_PT as f64*25.4/72.*ph as f64/height as f64).max(0.65);for yy in ((cy-r-1.).max(0.) as usize)..=((cy+r+1.)as usize).min(ph-1){for xx in ((cx-r-1.).max(0.) as usize)..=((cx+r+1.)as usize).min(pw-1){let ink=((r+0.5-(xx as f64+0.5-cx).hypot(yy as f64+0.5-cy)).clamp(0.,1.)*255.)as u8;coverage[yy*pw+xx]=coverage[yy*pw+xx].max(ink)}}}for (pixel,k) in scheme.iter_mut().zip(coverage){let k=k as u32;let v=(((*pixel&255)*(255-k)+96*k)/255)as u32;*pixel=v*0x010101;}
    Ok(View {options:opts,leads,
            art,
            answer,
            scheme,
            pw: pw as i32,
            ph: ph as i32,
            height,
            colors,
            path,
        })
}
unsafe fn font(h: i32, weight: i32) -> H {
    CreateFontW(-h, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0,
        wide("Segoe UI").as_ptr())
}
unsafe fn child(h: H, id: i32, class: &str, name: &str, x: i32, y: i32,
    w: i32, hh: i32, style: u32, f: H) {
    let win =
        CreateWindowExW(if class == "EDIT" { 0x200 } else { 0 },
            wide(class).as_ptr(), wide(name).as_ptr(), 0x50010000 | style, x,
            y, w, hh, h, id as H, GetModuleHandleW(ptr::null()), 0);
    SendMessageW(win, 0x30, f as usize, 1);
}
unsafe fn invalidate(h: H) { InvalidateRect(h, ptr::null(), 0); }
unsafe fn text(h: H, id: i32) -> String {
    let mut b = [0u16; 80];
    let n = GetWindowTextW(GetDlgItem(h, id), b.as_mut_ptr(), 80);
    String::from_utf16_lossy(&b[..n as usize])
}
unsafe fn settings(h: H) -> Result<(usize, f32), String> {
    let c =
        text(h,
                                COLORS).parse::<usize>().ok().filter(|v|
                        (2..=crate::export::CODES.len()).contains(v)).ok_or_else(|| format!("Число цветов: целое от 2 до {}.",crate::export::CODES.len()))?;
    let mm =
        text(h,
                                    HEIGHT).replace(',',
                                ".").parse::<f32>().ok().filter(|v|
                        (20.0..=1200.).contains(v)).ok_or("Высота рисунка: от 20 до 1200 мм.")?;
    Ok((c, mm))
}
unsafe fn msg(h: H, s: &str) {
    MessageBoxW(h, wide(s).as_ptr(),
        wide("Мастерская раскрасок").as_ptr(), 0x30);
}
unsafe fn pick(h: H, save: bool) -> Option<PathBuf> {
    let mut b = vec![0u16;32768];
    if save {
        let v = wide("Раскраска");
        b[..v.len()].copy_from_slice(&v)
    }
    let filter =
        wide(if save {
                "Папка нового набора\0*.*\0"
            } else {
                "Изображения\0*.png;*.jpg;*.jpeg;*.bmp;*.gif;*.tif;*.tiff\0Все файлы\0*.*\0"
            });
    let title =
        wide(if save {
                "Введите имя НОВОЙ папки для файлов раскраски"
            } else {
                "Открыть исходное изображение"
            });
    let mut d: Dialog = mem::zeroed();
    d.size = mem::size_of::<Dialog>() as u32;
    d.owner = h;
    d.file = b.as_mut_ptr();
    d.max = b.len() as u32;
    d.filter = filter.as_ptr();
    d.title = title.as_ptr();
    d.flags = 0x80000 | 0x800 | 0x8 | if save { 4 | 0x10000 } else { 0x1000 };
    let ok =
        if save {
            GetSaveFileNameW(&mut d)
        } else { GetOpenFileNameW(&mut d) };
    if ok != 0 {
        Some(PathBuf::from(OsString::from_wide(&b[..b.iter().position(|v|
                                            *v == 0)?])))
    } else {
        let e = CommDlgExtendedError();
        if e != 0 {
            msg(h, &format!("Ошибка диалога Windows: {e}"))
        }
        None
    }
}
unsafe fn controls(h: H) {
    let (busy, has, matching) =
        STATE.with_borrow(|s|
                {
                    let s = s.as_ref().unwrap();
                    (s.rx.is_some(), s.view.is_some(),
                        s.view.as_ref().is_some_and(|v|
                                options(h)==v.options && settings(h).ok() == Some((v.colors, v.height))))
                });
    for (id, on) in
        [(MERGE, !busy),(CALLOUT,!busy),(OPEN, !busy), (COLORS, !busy), (HEIGHT, !busy),
                (APPLY, has && !busy), (ANSWER, has), (SCHEME, has),
                (SAVE, has && matching && !busy)] {
        EnableWindow(GetDlgItem(h, id), on as i32);
    }
    let show=STATE.with_borrow(|s|s.as_ref().is_some_and(|s|s.scheme));
    for id in [MERGE,CALLOUT]{ShowWindow(GetDlgItem(h,id),if show{5}else{0});}
    invalidate(h);
}
unsafe fn start(h: H, exporting: bool,
    job: impl FnOnce() -> Result<Event, String> + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    STATE.with_borrow_mut(|s|
            {
                let s = s.as_mut().unwrap();
                s.rx = Some(rx);
                s.start = Instant::now();
                s.exporting = exporting;
                s.working =
                    if exporting {
                        "Запись файлов"
                    } else { "Построение раскраски" };
            });
    std::thread::spawn(move || { let _ = tx.send(job()); });
    SetTimer(h, 1, 150, 0);
    controls(h);
}
unsafe fn load(h: H, path: PathBuf) {
    let opts=options(h);
    match settings(h) {
        Ok((c, mm)) =>
            start(h, false, move || view(path, c, mm,opts).map(Event::Loaded)),
        Err(e) => msg(h, &e),
    }
}
unsafe fn tick(h: H) {
    let event =
        STATE.with_borrow(|s|
                s.as_ref().and_then(|s|
                            s.rx.as_ref()).and_then(|rx|
                        match rx.try_recv() {
                            Ok(e) => Some(e),
                            Err(mpsc::TryRecvError::Disconnected) =>
                                Some(Err("Рабочий поток остановился.".into())),
                            _ => None,
                        }));
    if let Some(e) = event {
        KillTimer(h, 1);
        let mut error = None;
        STATE.with_borrow_mut(|s|
                {
                    let s = s.as_mut().unwrap();
                    s.rx = None;
                    s.exporting = false;
                    match e {
                        Ok(Event::Loaded(v)) => {
                            s.status =
                                format!("{} × {} пикс.\n{} цветов · {:.0} мм\nЗон: {} · выносок: {}\nБез номера: {}",v.art.w,v.art.h,v.art.palette.len(),v.height,v.art.labels.len(),v.leads.len(),v.art.labels.iter().filter(|l|!l.placed).count()-v.leads.len());
                            s.view = Some(v)
                        }
                        Ok(Event::Saved(p)) =>
                            s.status =
                                format!("Сохранено в:\n{}",p.display()),
                        Err(e) => {
                            s.status =
                                "Операция не выполнена".into();
                            error = Some(e)
                        }
                    }
                });
        controls(h);
        if let Some(e) = error { msg(h, &e) }
    } else { InvalidateRect(h, &rect(0, 510, 238, 850), 0); }
}
unsafe fn fill(dc: H, r: Rect, c: u32) {
    let b = CreateSolidBrush(c);
    FillRect(dc, &r, b);
    DeleteObject(b);
}
fn rect(l: i32, t: i32, r: i32, b: i32) -> Rect { Rect { l, t, r, b } }
unsafe fn label(dc: H, r: Rect, s: &str, color: u32, f: H, flags: u32) {
    SetTextColor(dc, color);
    SetBkMode(dc, 1);
    let orig = SelectObject(dc, f);
    let mut r = r;
    DrawTextW(dc, wide(s).as_ptr(), -1, &mut r, flags | 0x800);
    SelectObject(dc, orig);
}
unsafe fn draw(h: H) {
    let mut ps: Paint = mem::zeroed();
    let dc = BeginPaint(h, &mut ps);
    let mut r = Rect::default();
    GetClientRect(h, &mut r);
    // Repaint only the invalid part; WS_CLIPCHILDREN protects the live controls.
    fill(dc, r, BG);
    fill(dc, rect(0, 0, 238, r.b), SIDE);
    STATE.with_borrow(|s|
            {
                let Some(s) = s.as_ref() else { return };
                label(dc, rect(16, 18, 228, 48), "Мастерская", FG,
                    s.title, 0);
                label(dc, rect(16, 50, 229, 74),
                    "РАСКРАСКИ ПО НОМЕРАМ", ACCENT, s.font,
                    0);
                for (y, t) in
                    [(144, "Количество цветов"),
                            (222, "Высота рисунка, мм"),
                            (361, "Предпросмотр")] {
                    label(dc, rect(16, y, 222, y + 25), t, MUTED, s.font, 0);
                }
                let status =
                    if s.rx.is_some() {
                        format!("{}… {} с",s.working,s.start.elapsed().as_secs())
                    } else if s.view.as_ref().is_some_and(|v|options(h)!=v.options || settings(h).ok()!=Some((v.colors,v.height))) {
                        "Настройки изменены. Нажмите «Пересчитать», чтобы обновить схему и включить экспорт.".into()
                    } else { s.status.clone() };
                if s.scheme {let lev=options(h).level;let txt=if lev==0{"Мелкие зоны: не сливать".to_string()}else{format!("Сливать до {} мм²",AREAS[lev])};label(dc,rect(16,504,232,530),&txt,FG,s.font,0);}
                label(dc, rect(16, if s.scheme{612}else{514}, 230, r.b - 8), &status, MUTED, s.font,
                    0x10 | 0x4000);
                if ps.rect.r <= 238 { return }
                if let Some(v) = &s.view {
                    let name =
                        v.path.file_name().unwrap_or_default().to_string_lossy();
                    label(dc, rect(265, 19, r.r - 12, 53), &name, FG, s.title,
                        0x8020);
                    label(dc, rect(266, 58, r.r - 8, 81),
                        if s.scheme {
                            "СХЕМА  /  СЕРЫЕ ЗОНЫ — НА ЛИСТАХ ДЕТАЛЕЙ"
                        } else {
                            "ОТВЕТ  /  ЦВЕТНАЯ ИЛЛЮСТРАЦИЯ"
                        }, ACCENT, s.font, 0);
                    let cols = ((r.r - 285) / 31).max(1) as usize;
                    let rows = v.art.palette.len().div_ceil(cols);
                    let legend_height = rows as i32 * 28 + 8;
                    for (i, &[red, green, blue]) in
                        v.art.palette.iter().enumerate() {
                        let xx = 265 + (i % cols) as i32 * 31;
                        let yy = r.b - legend_height + (i / cols) as i32 * 28;
                        let rr = rect(xx, yy, xx + 27, yy + 24);
                        fill(dc, rr,
                            red as u32 | (green as u32) << 8 | (blue as u32) << 16);
                        let lum =
                            red as u32 * 299 + green as u32 * 587 + blue as u32 * 114;
                        label(dc, rr, &crate::export::code(i as u8).to_string(),
                            if lum > 140000 { 0x101010 } else { 0xffffff }, s.font,
                            0x25);
                    }
                    let avail = (r.r - 290, r.b - 118 - legend_height);
                    if avail.0 <= 0 || avail.1 <= 0 { return }
                    let z =
                        (avail.0 as f64 /
                                    v.pw as f64).min(avail.1 as f64 / v.ph as f64);
                    let (dw, dh) =
                        ((v.pw as f64 * z).round().max(1.) as i32,
                            (v.ph as f64 * z).round().max(1.) as i32);
                    let (x, y) =
                        (264 + (avail.0 - dw) / 2, 89 + (avail.1 - dh) / 2);
                    let info =
                        Dib {
                            size: 40,
                            w: v.pw,
                            h: -v.ph,
                            planes: 1,
                            bits: 32,
                            rest: [0; 6],
                        };
                    StretchDIBits(dc, x, y, dw, dh, 0, 0, v.pw, v.ph,
                        if s.scheme {
                            v.scheme.as_ptr()
                        } else { v.answer.as_ptr() }, &info, 0, 0xcc0020);
                    if s.scheme {
                        let mut fonts = std::collections::BTreeMap::new();
                        for (lx,ly,pt,color) in v.art.labels.iter().filter(|l|l.placed).map(|l|(l.x,l.y,l.pt,l.color)).chain(v.leads.iter().map(|l|(l.x,l.y,l.pt,v.art.labels[l.index].color))) {
                            let px =
                                (pt * 25.4 / 72. * dh as f32 / v.height).round() as i32;
                            if px < 2 { continue }
                            let f = *fonts.entry(px).or_insert_with(|| font(px, 400));
                            let cx =
                                x + ((lx as f64) * dw as f64 / v.art.w as f64) as i32;
                            let cy =
                                y + ((ly as f64) * dh as f64 / v.art.h as f64) as i32;
                            label(dc, rect(cx - px * 2, cy - px, cx + px * 2, cy + px),
                                &crate::export::code(color).to_string(), 0x303030, f,
                                0x25);
                        }
                        for f in fonts.values() { DeleteObject(*f); }
                    }
                } else {
                    label(dc, rect(264, 110, r.r - 24, r.b - 20),
                        "Откройте изображение", FG, s.title, 0);
                    label(dc, rect(265, 155, r.r - 24, r.b - 20),
                        "Перетащите картинку сюда или нажмите «Открыть изображение».\nЗдесь появятся цветной ответ и схема с номерами.",
                        MUTED, s.font, 0x10);
                }
            });
    EndPaint(h, &ps);
}
#[link(name = "shell32")]
extern "system" {
    fn DragAcceptFiles(hwnd: H, accept: i32);
    fn DragQueryFileW(drop: H, index: u32, buf: *mut u16, count: u32) -> u32;
    fn DragFinish(drop: H);
}
unsafe fn dropped_path(drop: H) -> Option<PathBuf> {
    let result = if DragQueryFileW(drop, u32::MAX, ptr::null_mut(), 0) == 1 {
        let n = DragQueryFileW(drop, 0, ptr::null_mut(), 0);
        if n == 0 || n > 32767 { None } else {
            let mut buf = vec![0u16; n as usize + 1];
            (DragQueryFileW(drop, 0, buf.as_mut_ptr(), n + 1) == n)
                .then(|| PathBuf::from(OsString::from_wide(&buf[..n as usize])))
        }
    } else { None };
    DragFinish(drop);
    result
}
unsafe extern "system" fn proc(h: H, m: u32, w: usize, l: isize) -> isize {
    match m {
        1 => {
            DragAcceptFiles(h, 1);
            let f = font(17, 400);
            let title = font(26, 600);
            STATE.with_borrow_mut(|s|
                    *s =
                        Some(State {
                                view: None,
                                rx: None,
                                scheme: false,
                                status: "Ожидание изображения".into(),
                                start: Instant::now(),
                                working: "",
                                exporting: false,
                                font: f,
                                title,
                            }));
            for (id, title, x, y, ww) in
                [(OPEN, "Открыть изображение…", 16, 87,
                            206), (APPLY, "Пересчитать", 16, 300, 206),
                        (ANSWER, "Ответ", 16, 391, 97),
                        (SCHEME, "Схема", 121, 391, 101),
                        (SAVE, "Экспорт в новую папку…", 16,
                            459, 206)] {
                child(h, id, "BUTTON", title, x, y, ww, 36, 0, f)
            }
            child(h, COLORS, "EDIT", "24", 16, 169, 206, 32, 0x2080, f);
            child(h, HEIGHT, "EDIT", "270", 16, 246, 206, 32, 0x80, f);
            InitCommonControls();child(h,MERGE,"msctls_trackbar32","",16,534,206,30,1,f);
            SendMessageW(GetDlgItem(h,MERGE),0x406,1,((AREAS.len()-1)<<16) as isize);
            child(h,CALLOUT,"BUTTON","Выноски для номеров",16,570,210,29,3,f);
            controls(h);
            0
        }
        0x114 => { if l==GetDlgItem(h,MERGE){controls(h);} 0 }
        0x233 => { // WM_DROPFILES from Windows Explorer
            let file = dropped_path(w as H);
            if STATE.with_borrow(|s| s.as_ref().is_some_and(|s| s.rx.is_none())) {
                match file {
                    Some(path) if path.is_file() => load(h, path),
                    _ => msg(h, "Перетащите один файл изображения, а не папку или несколько файлов."),
                }
            }
            0
        }
        0x111 => {
            let id = (w & 0xffff) as i32;
            let notice = w >> 16;
            if notice == 0x300 { controls(h); return 0 }
            if notice != 0 { return 0 }
            match id {
                CALLOUT => controls(h),
                OPEN => { if let Some(p) = pick(h, false) { load(h, p) } }
                APPLY => {
                    let p =
                        STATE.with_borrow(|s|
                                s.as_ref()?.view.as_ref().map(|v| v.path.clone()));
                    if let Some(p) = p { load(h, p) }
                }
                ANSWER | SCHEME => {
                    STATE.with_borrow_mut(|s|
                            s.as_mut().unwrap().scheme = id == SCHEME);
                    controls(h)
                }
                SAVE => {
                    if let Some(p) = pick(h, true) {
                        let data =
                            STATE.with_borrow(|s|
                                    s.as_ref()?.view.as_ref().map(|v|
                                            (v.art.clone(), v.height, v.leads.clone())));
                        if let Some((a, mm, leads)) = data {
                            start(h, true,
                                move ||
                                    crate::save_new_using(&p,||crate::export::save_layout(&a,&p,mm,&leads)).map(|_| Event::Saved(p)))
                        }
                    }
                }
                _ => {}
            }
            0
        }
        0x113 => { tick(h); 0 }
        0x24 => {
            let mm = &mut *(l as *mut [[i32; 2]; 5]);
            mm[3] = [660, 750];
            0
        }
        15 => { draw(h); 0 }
        20 => 1,
        5 => { invalidate(h); 0 }
        0x10 if STATE.with_borrow(|s| s.as_ref().is_some_and(|s| s.exporting))
            => {
            msg(h,
                "Дождитесь окончания записи файлов.");
            0
        }
        2 => { PostQuitMessage(0); 0 }
        _ => DefWindowProcW(h, m, w, l),
    }
}
pub fn run(initial: Option<PathBuf>) -> Result<(), String> {
    unsafe {
        SetProcessDPIAware();
        let name = wide("PbnRustStudio08");
        let inst = GetModuleHandleW(ptr::null());
        let c =
            Class {
                style: 3,
                proc,
                c: 0,
                wc: 0,
                inst,
                icon: 0,
                cursor: LoadCursorW(0, 32512),
                brush: 0,
                menu: ptr::null(),
                name: name.as_ptr(),
            };
        if RegisterClassW(&c) == 0 {
            return Err(std::io::Error::last_os_error().to_string())
        }
        let h =
            CreateWindowExW(0, name.as_ptr(),
                wide("Мастерская раскрасок — Студия").as_ptr(),
                0x12cf0000, i32::MIN, i32::MIN, 1100, 760, 0, 0, inst, 0);
        if h == 0 { return Err(std::io::Error::last_os_error().to_string()) }
        if let Some(p) = initial { load(h, p) }
        let mut m = Msg::default();
        loop {
            let r = GetMessageW(&mut m, 0, 0, 0);
            if r < 0 {
                return Err(std::io::Error::last_os_error().to_string())
            }
            if r == 0 { break }
            if IsDialogMessageW(h, &mut m) == 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        STATE.with_borrow_mut(|s|
                if let Some(s) = s.take() {
                    DeleteObject(s.font);
                    DeleteObject(s.title);
                });
        Ok(())
    }
}

#[cfg(test)]
mod drop_tests {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    #[link(name="kernel32")] extern "system" {fn GlobalAlloc(flags:u32,size:usize)->H; fn GlobalLock(h:H)->*mut u8; fn GlobalUnlock(h:H)->i32;}
    #[link(name="user32")] extern "system" {fn SendMessageW(h:H,m:u32,w:usize,l:isize)->isize; fn DestroyWindow(h:H)->i32; fn GetWindowLongW(h:H,index:i32)->i32;}
    #[test] fn shell_drop_opens_unicode_png_in_real_window() { unsafe {
        let inst=GetModuleHandleW(ptr::null()); let name=wide("PbnDropTest");
        let c=Class{style:0,proc,c:0,wc:0,inst,icon:0,cursor:0,brush:0,menu:ptr::null(),name:name.as_ptr()}; assert_ne!(RegisterClassW(&c),0);
        let h=CreateWindowExW(0,name.as_ptr(),name.as_ptr(),0,0,0,800,600,0,0,inst,0); assert_ne!(h,0);
        assert_ne!(GetWindowLongW(h,-20)&0x10,0,"window must accept Explorer drops");
        let dir=std::env::temp_dir().join(format!("pbn-drop-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();let file=dir.join("Маяк с пробелом.png");std::fs::write(&file,include_bytes!("../examples/harbor.png")).unwrap();
        let names:Vec<u16>=file.as_os_str().encode_wide().chain([0,0]).collect();let hd=GlobalAlloc(0x42,20+2*names.len());let mem=GlobalLock(hd);assert!(!mem.is_null());*(mem as *mut u32)=20;*(mem.add(16) as *mut u32)=1;ptr::copy_nonoverlapping(names.as_ptr(),mem.add(20) as *mut u16,names.len());GlobalUnlock(hd);
        SendMessageW(h,0x233,hd as usize,0);for _ in 0..200{tick(h);if STATE.with_borrow(|s|s.as_ref().unwrap().view.is_some()){break}std::thread::sleep(std::time::Duration::from_millis(20));}
        assert!(STATE.with_borrow(|s|s.as_ref().unwrap().view.as_ref().is_some_and(|v|v.path==file)));
        assert_ne!(GetDlgItem(h, MERGE),0);assert_ne!(GetDlgItem(h,CALLOUT),0);
        assert_eq!(options(h).level,0);assert!(!options(h).leaders);
        SendMessageW(h,0x111,SCHEME as usize,0);
        SendMessageW(GetDlgItem(h,MERGE),0x405,1,3);SendMessageW(h,0x114,8,GetDlgItem(h,MERGE));
        SendMessageW(GetDlgItem(h,CALLOUT),0xf5,0,0);
        assert_eq!(options(h).level,3);assert!(options(h).leaders);
        SendMessageW(h,0x111,APPLY as usize,0);
        for _ in 0..250{tick(h);if STATE.with_borrow(|s|s.as_ref().unwrap().rx.is_none()){break}std::thread::sleep(std::time::Duration::from_millis(20));}
        assert!(STATE.with_borrow(|s|s.as_ref().unwrap().view.as_ref().unwrap().options==options(h)));
        DestroyWindow(h);std::fs::remove_dir_all(dir).unwrap();
    }}
}
