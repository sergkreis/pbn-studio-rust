//! Exact ownership lattice, vector PDF/SVG, no external libraries.
use crate::engine::Art;
use std::{collections::BTreeMap, fmt::Write as _,fs,io::Write as _,path::Path};
pub const CODES:&[u8]=b"123456789ABCDEFGHJKLMNPQRSTUVWXYZ";
pub fn code(c:u8)->char{CODES.get(c as usize).copied().unwrap_or(b'?') as char}
const TILE:usize=32;
type Tiles=BTreeMap<(usize,usize),Vec<usize>>;
type Bounds=(usize,usize,usize,usize);
#[cfg(test)] fn inspect(a:&Art)->Result<(Vec<bool>,Tiles),String>{inspect_layout(a,&[])}
pub(crate) fn inspect_layout(a:&Art,leads:&[crate::leaders::Leader])->Result<(Vec<bool>,Tiles),String>{
 let mut has_lead=vec![false;a.labels.len()]; for l in leads{has_lead[l.index]=true;}
 if a.w==0||a.h==0||a.w.checked_mul(a.h)!=Some(a.map.len())||a.palette.is_empty()||a.palette.len()>CODES.len()||a.map.iter().any(|&v|v as usize>=a.palette.len()){return Err("Некорректная карта или палитра".into())}
 let mut seen=vec![false;a.map.len()]; let mut gray=seen.clone(); let mut tiles=Tiles::new();let mut stack=Vec::new();
 for (i,l) in a.labels.iter().enumerate(){if !l.x.is_finite()||!l.y.is_finite()||l.x<0.||l.y<0.||l.x as usize>=a.w||l.y as usize>=a.h||(l.placed&&(!l.pt.is_finite()||l.pt<=0.)){return Err("Некорректная метка".into())}
 let(x,y)=(l.x as usize,l.y as usize);let p=y*a.w+x;if seen[p]||a.map[p]!=l.color{return Err("Метка не соответствует области".into())}
 if !l.placed && !has_lead[i]{tiles.entry((y/TILE,x/TILE)).or_default().push(i)}seen[p]=true;stack.push(p);
 while let Some(p)=stack.pop(){gray[p]=!l.placed && !has_lead[i];let x=p%a.w;let mut add=|q:usize|{if !seen[q]&&a.map[q]==l.color{seen[q]=true;stack.push(q)}};
 if p>=a.w{if x>0{add(p-a.w-1)}if x+1<a.w{add(p-a.w+1)}}if p<a.map.len()-a.w{if x>0{add(p+a.w-1)}if x+1<a.w{add(p+a.w+1)}}if x>0{add(p-1)}if x+1<a.w{add(p+1)}if p>=a.w{add(p-a.w)}if p<a.map.len()-a.w{add(p+a.w)}}}
 if seen.contains(&false){return Err("Есть область без метки".into())}Ok((gray,tiles))}

struct Page{w:f64,h:f64,p:String,s:String}
impl Page{
 fn new(w:f64,h:f64)->Self{Self{w,h,p:format!("q 1 0 0 -1 0 {h:.6} cm\n"),s:format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.6}pt\" height=\"{h:.6}pt\" viewBox=\"0 0 {w:.6} {h:.6}\">\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n")}}
 fn begin(&mut self,scale:f64,x:f64,y:f64){writeln!(self.p,"q {scale:.9} 0 0 {scale:.9} {x:.7} {y:.7} cm").unwrap();writeln!(self.s,"<g transform=\"translate({x:.7} {y:.7}) scale({scale:.9})\">").unwrap()}
 fn end(&mut self){self.p.push_str("Q\n");self.s.push_str("</g>\n")}
 fn block(&mut self,c:[u8;3],rects:&[(usize,usize,usize,usize)]){if rects.is_empty(){return}let [r,g,b]=c;writeln!(self.p,"{:.6} {:.6} {:.6} rg",r as f64/255.,g as f64/255.,b as f64/255.).unwrap();write!(self.s,"<path shape-rendering=\"crispEdges\" fill=\"#{r:02X}{g:02X}{b:02X}\" d=\"").unwrap();for &(x,y,w,h) in rects{writeln!(self.p,"{x} {y} {w} {h} re").unwrap();write!(self.s,"M{x} {y}h{w}v{h}h-{w}z").unwrap()} self.s.push_str("\"/>\n");self.p.push_str("f\n")}
 fn text(&mut self,x:f64,y:f64,pt:f64,t:&str){debug_assert!(t.bytes().all(|c|c.is_ascii_alphanumeric()||b" #:/+.,=-".contains(&c)));writeln!(self.p,"0.18 g BT /F1 {pt:.6} Tf 1 0 0 -1 {x:.6} {y:.6} Tm ({t}) Tj ET").unwrap();writeln!(self.s,"<text x=\"{x:.6}\" y=\"{y:.6}\" font-family=\"Courier New,monospace\" font-size=\"{pt:.6}\" fill=\"#2e2e2e\">{t}</text>").unwrap()}
 fn label(&mut self,x:f64,y:f64,pt:f64,c:u8){self.text(x-0.3*pt,y+0.29*pt,pt,&code(c).to_string())}
 fn outlines(&mut self,a:&Art,b:Bounds,width:f64){writeln!(self.p,"1 J 0.38 G {width:.7} w").unwrap();write!(self.s,"<path stroke-linecap=\"round\" stroke=\"#616161\" stroke-width=\"{width:.7}\" fill=\"none\" d=\"").unwrap();let mut arcs=Vec::new();crate::smooth::visit(a,b,|(x,y),(u,v)|{writeln!(self.p,"{x} {y} m {u} {v} l").unwrap();write!(self.s,"M{x} {y}L{u} {v}").unwrap()},|c|arcs.push(c));for c in arcs{let[(x,y),(a,b),(d,e),(u,v)]=c.p;writeln!(self.p,"{x} {y} m {a:.2} {b:.2} {d:.2} {e:.2} {u} {v} c").unwrap();write!(self.s,"M{x} {y}C{a:.2} {b:.2} {d:.2} {e:.2} {u} {v}").unwrap()}self.s.push_str("\"/>\n");self.p.push_str("S\n")}
 fn finish(mut self)->Self{self.p.push_str("Q\n");self.s.push_str("</svg>\n");self}
}
fn fills(p:&mut Page,a:&Art,b:Bounds,gray:Option<&[bool]>){let(x,y,u,v)=b;let mut buf=vec![Vec::new();a.palette.len()];for j in y..v{let mut i=x;while i<u{let idx=j*a.w+i;let color=if let Some(g)=gray{if !g[idx]{i+=1;continue}0}else{a.map[idx] as usize};let k=i;i+=1;while i<u&&gray.map_or(a.map[j*a.w+i] as usize==color,|g|g[j*a.w+i]){i+=1} let rr=&mut buf[color];rr.push((k,j,i-k,1));if rr.len()>=1024{p.block(if gray.is_some(){[216;3]}else{a.palette[color]},rr);rr.clear()}}}for(c,r)in buf.iter().enumerate(){p.block(if gray.is_some(){[216;3]}else{a.palette[c]},r)}}
fn corners_fill(p:&mut Page,a:&Art,b:Bounds,gray:Option<&[bool]>){crate::smooth::visit(a,b,|_,_|{},|c|{let[(x,y),(a1,b1),(d,e),(u,v)]=c.p;let(vx,vy)=c.v;let col=if let Some(g)=gray{let(i,j)=(vx as usize,vy as usize);let ids=[j*a.w+i,j*a.w+i-1,(j-1)*a.w+i,(j-1)*a.w+i-1];let old=g[*ids.iter().find(|&&k|a.map[k]==c.owner).unwrap()];let new=g[*ids.iter().find(|&&k|a.map[k]==c.other).unwrap()];if old==new{return}if new{[216;3]}else{[255;3]}}else{a.palette[c.other as usize]};let[r,g,b]=col;writeln!(p.p,"{:.5} {:.5} {:.5} rg {x} {y} m {a1:.2} {b1:.2} {d:.2} {e:.2} {u} {v} c {vx} {vy} l h f",r as f64/255.,g as f64/255.,b as f64/255.).unwrap();write!(p.s,"<path fill=\"#{r:02X}{g:02X}{b:02X}\" d=\"M{x} {y}C{a1:.2} {b1:.2} {d:.2} {e:.2} {u} {v}L{vx} {vy}Z\"/>").unwrap()})}
fn pdf(pages:&[Page])->Vec<u8>{let mut out=b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();let mut offsets=vec![0];let mut obj=|bytes:&str|{offsets.push(out.len());writeln!(out,"{} 0 obj\n{}\nendobj",offsets.len()-1,bytes).unwrap()};obj("<< /Type /Catalog /Pages 2 0 R >>");let kids=(0..pages.len()).map(|i|format!("{} 0 R",4+i*2)).collect::<Vec<_>>().join(" ");obj(&format!("<< /Type /Pages /Count {} /Kids [{kids}] >>",pages.len()));obj("<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>");for (i,page)in pages.iter().enumerate(){let Page{w,h,p:data,..}=page;obj(&format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w:.6} {h:.6}] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",5+i*2));obj(&format!("<< /Length {} >>\nstream\n{data}endstream",data.len()))}let x=out.len();writeln!(out,"xref\n0 {}\n0000000000 65535 f ",offsets.len()).unwrap();for o in &offsets[1..]{writeln!(out,"{o:010} 00000 n ").unwrap()}writeln!(out,"trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{x}\n%%EOF",offsets.len()).unwrap();out}

pub fn save(a:&Art,dir:&Path,height_mm:f32)->Result<(),String>{save_layout(a,dir,height_mm,&[])}
pub fn save_layout(a:&Art,dir:&Path,height_mm:f32,leads:&[crate::leaders::Leader])->Result<(),String>{let(gray,tiles)=inspect_layout(a,leads)?;let h=height_mm as f64*72./25.4;let scale=h/a.h as f64;let w=a.w as f64*scale;if !h.is_finite()||h<=0.||h>14400.||w>14400.||scale<1e-8{return Err("Недопустимый физический размер".into())}let bounds=(0,0,a.w,a.h);let mut scheme=Page::new(w,h);scheme.begin(scale,0.,0.);fills(&mut scheme,a,bounds,Some(&gray));corners_fill(&mut scheme,a,bounds,Some(&gray));scheme.outlines(a,bounds,0.75/scale);scheme.end();for l in &a.labels{if l.placed{scheme.label(l.x as f64*scale,l.y as f64*scale,l.pt as f64,l.color)}}for l in leads {let anchor=&a.labels[l.index];let (x,y)=(anchor.x as f64*scale,anchor.y as f64*scale);let(endx,endy)=l.line_end(a,height_mm);let(u,v)=(endx as f64*scale,endy as f64*scale);let dot=crate::leaders::DOT_RADIUS_PT as f64;let diameter=2.*dot;
 writeln!(scheme.p,"q 0.18 G 1 J 0.50 w {x:.5} {y:.5} m {u:.5} {v:.5} l S {diameter:.5} w {x:.5} {y:.5} m {x:.5} {y:.5} l S Q").unwrap();
 writeln!(scheme.s,"<g class=\"callout\"><path d=\"M{x:.5} {y:.5}L{u:.5} {v:.5}\" stroke=\"#2e2e2e\" stroke-linecap=\"round\" stroke-width=\"0.5\"/><circle cx=\"{x:.5}\" cy=\"{y:.5}\" r=\"{dot:.5}\" fill=\"#2e2e2e\"/></g>").unwrap();scheme.label(l.x as f64*scale,l.y as f64*scale,l.pt as f64,anchor.color);}
 let mut pages=vec![scheme.finish()];
 let mut key=String::from("page,tile_col,tile_row,pixel_col,pixel_row,code\n");for ((row,col),ids) in tiles{let(x,y)=(col*TILE,row*TILE);let(u,v)=((x+TILE).min(a.w),(y+TILE).min(a.h));let z=14.;let mut p=Page::new(504.,554.);let n=pages.len()+1;p.text(24.,25.,14.,&format!("DETAIL {n} / TILE {},{}",col+1,row+1));p.text(24.,44.,10.,&format!("Source pixels x={}..{}, y={}..{} / {} x {}",x+1,u,y+1,v,a.w,a.h));p.text(24.,61.,10.,"Gray = see detail code. Coordinates start at 1.");
 // A proportional locator on each sheet links the crop to the full illustration.
 let ratio=(76.0/a.w as f64).min(53.0/a.h as f64);let mw=(a.w as f64*ratio).ceil() as usize;let mh=(a.h as f64*ratio).ceil() as usize;let(mx,my)=(405,12);p.block([70;3],&[(mx,my,mw+2,mh+2)]);p.block([246;3],&[(mx+1,my+1,mw,mh)]);let tx=(x as f64*ratio) as usize;let ty=(y as f64*ratio) as usize;let tw=((u as f64*ratio).ceil() as usize-tx).max(1);let th=((v as f64*ratio).ceil() as usize-ty).max(1);p.block([68;3],&[(mx+1+tx,my+1+ty,tw,th)]);p.begin(z,28.-x as f64*z,82.-y as f64*z);fills(&mut p,a,(x,y,u,v),Some(&gray));corners_fill(&mut p,a,(x,y,u,v),Some(&gray));p.outlines(a,(x,y,u,v),0.055);p.end();for i in ids{let l=&a.labels[i];let(px,py)=(l.x as usize,l.y as usize);p.label(28.+(px-x)as f64*z+z/2.,82.+(py-y)as f64*z+z/2.,9.,l.color);writeln!(key,"{n},{},{},{},{},{}",col+1,row+1,px+1,py+1,code(l.color)).unwrap()}pages.push(p.finish())}
 let mut answer=Page::new(w,h);answer.begin(scale,0.,0.);fills(&mut answer,a,bounds,None);corners_fill(&mut answer,a,bounds,None);answer.end();let answer=answer.finish();let mut palette=Page::new(330.,60.+24.*a.palette.len().div_ceil(2) as f64);palette.text(18.,23.,15.,"PALETTE / RGB");for(i,&c)in a.palette.iter().enumerate(){let x=18+152*(i%2);let y=38+24*(i/2);palette.block([90;3],&[(x,y,29,17)]);palette.block(c,&[(x+1,y+1,27,15)]);let[r,g,b]=c;palette.text((x+36)as f64,(y+13)as f64,13.,&format!("{} #{r:02X}{g:02X}{b:02X}",code(i as u8)))}let palette=palette.finish();
 fs::create_dir_all(dir).map_err(|e|e.to_string())?;let mut created=Vec::new();let mut write=|name:&str,data:&[u8]|->Result<(),String>{let path=dir.join(name);let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&path).map_err(|e|format!("{name}: {e}"))?;created.push(path);f.write_all(data).and_then(|_|f.flush()).map_err(|e|e.to_string())};let result=(||{write("scheme.pdf",&pdf(&pages[..1]))?;write("scheme.svg",pages[0].s.as_bytes())?;if pages.len()>1{write("details.pdf",&pdf(&pages))?;}let mut atlas=Page::new(w,h);atlas.begin(scale,0.,0.);atlas.outlines(a,bounds,0.10);for l in &a.labels{let size=if l.placed{l.pt as f64/scale}else{0.87};atlas.label(if l.placed{l.x as f64}else{l.x.floor() as f64+0.5},if l.placed{l.y as f64}else{l.y.floor() as f64+0.5},size,l.color)}atlas.end();write("zoom-key.svg",atlas.finish().s.as_bytes())?;for(name,p)in [("answer",answer),("palette",palette)]{write(&format!("{name}.svg"),p.s.as_bytes())?;write(&format!("{name}.pdf"),&pdf(&[p]))?}write("detail-key.csv",key.as_bytes())?;let missed=a.labels.iter().filter(|l|!l.placed).count()-leads.len();write("README.txt",format!("Областей: {}. На основном листе: {}. На увеличениях: {}.\r\nВыносок на основном листе: {}. Точка указывает подписанную зону.\r\nСерые области не вмещают символ: см. zoom-key.svg (увеличьте в браузере) или страницы 2 и далее details.pdf. Координаты в detail-key.csv — пиксели от левого верхнего угла, начиная с 1. Печатайте основной лист без масштабирования.\r\n",a.labels.len(),a.labels.len()-missed,missed,leads.len()).as_bytes())})();if result.is_err(){for p in created{let _=fs::remove_file(p);}}result}
#[cfg(test)]mod tests{use super::*;use crate::engine::Label;
#[test]fn codes(){assert_eq!(code(9),'A');assert_eq!(code(23),'Q');}
fn fixture()->Art{Art{w:2,h:2,map:vec![0,1,1,0],palette:vec![[1;3],[2;3]],labels:(0..2).map(|p|Label{x:(p%2)as f32+0.5,y:(p/2)as f32+0.5,color:[0,1,1,0][p],pt:5.,placed:p==0}).collect()}}
#[test]fn diagonal_cells_share_one_eight_connected_zone(){let a=fixture();let(mask,t)=inspect(&a).unwrap();assert_eq!(mask,[false,true,true,false]);assert_eq!(t[&(0,0)],[1]);}
#[test]
fn bundle_contains_full_scheme_and_numbered_supplement() {
    let art = fixture();
    let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("pbn-vector-test-{}-{unique}",std::process::id()));
    save(&art, &dir, 25.4).unwrap();
    let read = |file:&str| fs::read_to_string(dir.join(file)).unwrap();
    let svg = read("scheme.svg"); let height:f64 = svg.split_once("height=\"").unwrap().1.split_once("pt\"").unwrap().0.parse().unwrap(); assert!((height-72.).abs()<0.00001);
    assert!(read("scheme.svg").contains("#D8D8D8"));
    assert!(read("zoom-key.svg").contains(">2</text>"));assert!(String::from_utf8_lossy(&fs::read(dir.join("details.pdf")).unwrap()).contains("/Count 2"));
    assert_eq!(read("detail-key.csv").lines().count(),2);
    assert!(read("palette.svg").contains("2 #020202"));
    assert!(read("answer.svg").contains("#010101"));
    let pdf = fs::read(dir.join("scheme.pdf")).unwrap();
    let body = String::from_utf8_lossy(&pdf);
    assert!(body.contains("/Count 1")); assert!(!body.contains("/Image"));
    assert!(save(&art,&dir,25.4).is_err());
    assert_eq!(pdf,fs::read(dir.join("scheme.pdf")).unwrap());
    fs::remove_dir_all(dir).unwrap();
}
#[test]fn missing_or_duplicate_zone_is_rejected(){let mut a=fixture();a.labels.remove(0);assert!(inspect(&a).is_err());a.labels.push(a.labels[0].clone());assert!(inspect(&a).is_err());}}

#[cfg(test)] mod curved_tests{use super::*;#[test] fn stair_uses_cubics_in_both_formats(){let a=Art{w:6,h:6,map:(0..36).map(|p|u8::from(p%6>p/6)).collect(),palette:vec![[0;3],[255;3]],labels:vec![]};let mut p=Page::new(6.,6.);p.outlines(&a,(0,0,6,6),0.1);assert!(p.s.contains("C"));assert!(p.p.contains(" c\n"));} }
#[cfg(test)] mod leader_export_tests {
 use super::*;
 #[test] fn callout_is_exported_without_marking_the_host_as_its_target(){
 let mut a=Art{w:20,h:10,map:vec![0;200],palette:vec![[255;3],[0;3]],labels:vec![crate::engine::Label{x:4.5,y:5.5,color:0,pt:9.,placed:true},crate::engine::Label{x:12.5,y:5.5,color:1,pt:3.5,placed:false}]};a.map[112]=1;
 let leads=crate::leaders::layout(&a,12.);assert_eq!(leads.len(),1);
 let root=std::env::temp_dir().join(format!("pbn-leader-export-{}",std::process::id()));let _=fs::create_dir(&root);
 save_layout(&a,&root,12.,&leads).unwrap();let s=fs::read_to_string(root.join("scheme.svg")).unwrap();assert!(s.contains("class=\"callout\""));assert!(!root.join("details.pdf").exists());fs::remove_dir_all(root).unwrap(); }
}
