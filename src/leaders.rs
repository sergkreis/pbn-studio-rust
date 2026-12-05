//! Conservative, axis-aligned external labels. Distances are physical print points.
use crate::engine::Art;
pub const DOT_RADIUS_PT:f32=0.48;
#[derive(Clone,Debug)]
pub struct Leader{pub index:usize,pub x:f32,pub y:f32,pub pt:f32}
impl Leader{
 pub fn line_end(&self,a:&Art,height:f32)->(f32,f32){let q=&a.labels[self.index];let u=a.h as f32*25.4/(72.*height);let dx=self.x-q.x;let dy=self.y-q.y;
 (self.x-if dx==0.{0.}else{dx.signum()*(0.34*self.pt+0.5)*u},self.y-if dy==0.{0.}else{dy.signum()*(0.45*self.pt+0.5)*u})}
}
#[derive(Clone,Copy)] struct Rect(usize,usize,usize,usize);
fn rect(a:&Art,x:f32,y:f32,rx:f32,ry:f32)->Option<Rect>{if x-rx<0.||y-ry<0.||x+rx>=a.w as f32||y+ry>=a.h as f32{return None}Some(Rect((x-rx)as usize,(y-ry)as usize,(x+rx)as usize,(y+ry)as usize))}
fn reserve(bits:&mut [bool],w:usize,b:Rect){for y in b.1..=b.3{bits[y*w+b.0..=y*w+b.2].fill(true)}}
fn all(a:&Art,b:Rect,mut yes:impl FnMut(usize)->bool)->bool{(b.1..=b.3).all(|y|(b.0..=b.2).all(|x|yes(y*a.w+x)))}
pub fn layout(a:&Art,height:f32)->Vec<Leader>{let mut out=Vec::new();let u=a.h as f32*25.4/(72.*height);if !u.is_finite()||u<=0.||a.map.is_empty(){return out}let mut used=vec![false;a.map.len()];
 for l in a.labels.iter().filter(|l|l.placed){let rx=(l.pt*0.36+0.5)*u;let ry=(l.pt*0.48+0.5)*u;reserve(&mut used,a.w,Rect((l.x-rx).max(0.)as usize,(l.y-ry).max(0.)as usize,((l.x+rx)as usize).min(a.w-1),((l.y+ry)as usize).min(a.h-1)));}
 for(index,q)in a.labels.iter().enumerate().filter(|(_,l)|!l.placed){let dot=(DOT_RADIUS_PT+0.15)*u;let Some(target)=rect(a,q.x,q.y,dot,dot)else{continue};if !all(a,target,|i|a.map[i]==q.color&&!used[i]){continue}
 'search:for length in [5.,7.,9.,11.,13.5]{for(dx,dy)in [(1.,0.),(-1.,0.),(0.,1.),(0.,-1.)]{let x=q.x+dx*length*u;let y=q.y+dy*length*u;let pt=4.;let Some(box1)=rect(a,x,y,(0.36*pt+0.55)*u,(0.48*pt+0.55)*u)else{continue};let host=a.map[y as usize*a.w+x as usize];if host==q.color||!all(a,box1,|i|a.map[i]==host&&!used[i]){continue}
 let Some(path)=rect(a,(q.x+x)*0.5,(q.y+y)*0.5,(x-q.x).abs()*0.5+dot,(y-q.y).abs()*0.5+dot) else {continue};if !all(a,path,|i|!used[i]&&(a.map[i]==host||a.map[i]==q.color)){continue}
 // Every parallel raster scan must move from the target into the host only once.
 let mut monotone=true;let horizontal=dx!=0.;let (a0,a1,b0,b1)=if horizontal{(path.0,path.2,path.1,path.3)}else{(path.1,path.3,path.0,path.2)};for b in b0..=b1{let mut exited=false;for t in a0..=a1{let v=if dx+dy<0.{a1-(t-a0)}else{t};let i=if horizontal{b*a.w+v}else{v*a.w+b};if a.map[i]==host{exited=true}else if exited{monotone=false;break}}if !monotone{break}}if !monotone{continue}
 reserve(&mut used,a.w,path);reserve(&mut used,a.w,box1);out.push(Leader{index,x,y,pt});break 'search;
 }}}
 out}
