//! Local RGB segmentation and geometric number placement. Palette IDs are zero-based.
#[derive(Clone, Debug, PartialEq)]
pub struct Art { pub w:usize, pub h:usize, pub map:Vec<u8>, pub palette:Vec<[u8;3]>, pub labels:Vec<Label> }
#[derive(Clone, Debug, PartialEq)]
pub struct Label { pub x:f32, pub y:f32, pub color:u8, pub pt:f32, pub placed:bool }
pub fn convert(w:usize,h:usize,rgb:&[[u8;3]],colors:usize,height_mm:f32)->Result<Art,String>{
 let n=rgb.len();if w==0||h==0||w.checked_mul(h)!=Some(n)||n>24_000_000||!(1..=33).contains(&colors)||!height_mm.is_finite()||height_mm<=0.{return Err("Недопустимый размер или палитра".into())}
 let bin=|c:[u8;3]| ((c[0] as usize>>3)<<10)|((c[1] as usize>>3)<<5)|(c[2] as usize>>3);
 let mut hist=vec![[0u64;4];32768];for &c in rgb {let t=&mut hist[bin(c)];for d in 0..3{t[d]+=c[d] as u64}t[3]+=1;}
 let bins:Vec<_>=hist.iter().enumerate().filter(|(_,t)|t[3]>0).map(|(i,t)|(i,[0,1,2].map(|d|(t[d]/t[3]) as i32),t[3])).collect();
 let dist=|a:[i32;3],b:[i32;3]| (0..3).map(|d|(a[d]-b[d]).pow(2)).sum::<i32>();let mut centers=vec![bins.iter().max_by_key(|t|t.2).unwrap().1];let mut ds=vec![i32::MAX;bins.len()];while centers.len()<colors.min(bins.len()){for (i,b) in bins.iter().enumerate(){ds[i]=ds[i].min(dist(b.1,*centers.last().unwrap()));}let j=(0..bins.len()).max_by_key(|&i|ds[i] as u64*bins[i].2).unwrap();if ds[j]==0{break}centers.push(bins[j].1);}
 let mut lut=vec![0u8;32768];for _ in 0..24{let mut sums=vec![[0u64;4];centers.len()];for &(i,c,_) in &bins{let j=(0..centers.len()).min_by_key(|&j|dist(c,centers[j])).unwrap();lut[i]=j as u8;for d in 0..4{sums[j][d]+=hist[i][d]}}let prev=centers.clone();for (j,s) in sums.iter().enumerate(){if s[3]>0{centers[j]=[0,1,2].map(|d|((s[d]+s[3]/2)/s[3]) as i32)}}if prev==centers{break}}
 let mut map:Vec<_>=rgb.iter().map(|&c|lut[bin(c)]).collect();let mut buf=map.clone();let radius=if n>500_000{3}else{1};for _ in 0..2{for y in 0..h{let mut cnt=[0i32;33];let ya=y.saturating_sub(radius);let yb=(y+radius+1).min(h);for yy in ya..yb{for x in 0..radius.min(w){cnt[map[yy*w+x] as usize]+=1}}for x in 0..w{for yy in ya..yb{if x+radius<w{cnt[map[yy*w+x+radius] as usize]+=1}if x>radius{cnt[map[yy*w+x-radius-1] as usize]-=1}}let mut best=map[y*w+x] as usize;for c in 0..centers.len(){if cnt[c]>cnt[best]{best=c}}buf[y*w+x]=best as u8}}std::mem::swap(&mut map,&mut buf)}drop(buf);
 // Order of largest all-same square ending at a cell, exact containment certificate for a monospace sign.
 let mut sq=vec![1u16;n];for y in 1..h{for x in 1..w{let p=y*w+x;let c=map[p];if [p-1,p-w,p-w-1].iter().all(|&q|map[q]==c){sq[p]=sq[p-1].min(sq[p-w]).min(sq[p-w-1]).saturating_add(1)}}}
 let unit=height_mm*72./25.4/h as f32;let mut labels=Vec::new();let mut stack=Vec::new();let mut seen=vec![false;n];for i in 0..n{if seen[i]{continue}let c=map[i];let mut best=i;seen[i]=true;stack.push(i);while let Some(p)=stack.pop(){if sq[p]>sq[best]{best=p}let(x,y)=(p%w,p/w);for yy in y.saturating_sub(1)..=(y+1).min(h-1){for xx in x.saturating_sub(1)..=(x+1).min(w-1){let q=yy*w+xx;if !seen[q]&&map[q]==c{seen[q]=true;stack.push(q)}}}}let side=sq[best] as f32;let pt=[9.,8.5,8.,7.5,7.,6.5,6.,5.5,5.,4.5,4.,3.5].into_iter().find(|&pt|side*unit>=pt+1.);labels.push(Label{x:(best%w+1) as f32-side/2.,y:(best/w+1) as f32-side/2.,color:c,pt:pt.unwrap_or(3.5),placed:pt.is_some()});}
 Ok(Art{w,h,map,palette:centers.into_iter().map(|c|c.map(|v|v as u8)).collect(),labels})}
#[cfg(test)] mod tests {
use super::*;
#[test] fn deterministic_quantization_and_modal_cleanup(){
 let mut pixels=vec![[20,40,60];64]; for y in 0..8 { for x in 4..8 {pixels[y*8+x]=[202,180,160];} } pixels[18]=[202,180,160];
 let a=convert(8,8,&pixels,2,100.).unwrap(); assert_eq!(a,convert(8,8,&pixels,2,100.).unwrap()); assert_eq!((a.w,a.h),(8,8)); assert_eq!(a.map.len(),64); assert_eq!(a.palette.len(),2);
 for i in 0..64 {assert_eq!(a.palette[a.map[i] as usize],if i%8<4 {[20,40,60]} else {[202,180,160]});}
 let avg=convert(2,1,&[[0,10,20],[80,50,40]],1,100.).unwrap(); assert_eq!(avg.palette,[[40,30,30]]);
}
}

#[cfg(test)] mod print_sizes {
 use super::*;
 #[test] fn largest_readable_size_with_last_resort_fallback() {
   for (room, expected) in [(12.,Some(9.)),(8.2,Some(7.)),(5.2,Some(4.)),(4.7,Some(3.5)),(4.2,None)] {
     let a=convert(16,16,&[[0;3];256],1,room*25.4/72.).unwrap();
     assert_eq!(a.labels.len(),1);let l=&a.labels[0];assert_eq!(l.placed.then_some(l.pt),expected);
   }
 }
}
