//! Four rounded pieces, two of them turned to form the arms of a K.
//! Generate 32-bit icons and a premultiplied Direct2D bitmap from one drawing.
use std::{fs, path::Path};

fn mix(a:[f32;3], b:[f32;3], t:f32) -> [f32;3] {
    std::array::from_fn(|i| a[i]+(b[i]-a[i])*t.clamp(0.,1.))
}
fn tile(x:f32,y:f32) -> f32 {
    let a=(x-50.).abs()-24.;
    let b=(y-50.).abs()-24.;
    a.max(0.).hypot(b.max(0.))+a.max(b).min(0.)-24.
}
fn pixel(x:f32,y:f32) -> Option<[f32;3]> {
    let d=tile(x,y);
    if d>0. {return None;}
    let mut bg=mix([51.,52.,129.],[13.,12.,44.],(x+y*1.6)/200.);
    bg=mix(bg,[122.,70.,238.],0.48-(x-83.).hypot(y-88.)/95.);
    if d > -1.7 {bg=mix(bg,[172.,204.,255.],0.8-y/170.);}
    let top=y<50.;
    let v=if top {y} else {100.-y};
    let stem=(x-27.).hypot(v-v.clamp(24.,39.));
    let t=((x-48.)-(v-44.))*0.5;
    let u=t.clamp(0.,21.);
    let arm=(x-48.-u).hypot(v-44.+u);
    let col=match (stem<=8.6, arm<=8.5,top) {
        (true,_,true)=>mix([224.,255.,255.],[49.,218.,255.],(y-14.)/34.),
        (true,_,false)=>mix([62.,202.,255.],[92.,126.,255.],(y-52.)/31.),
        (_,true,true)=>mix([69.,224.,255.],[189.,255.,255.],u/21.),
        (_,true,false)=>mix([113.,133.,255.],[223.,151.,255.],u/21.),
        _=>return Some(bg),
    };
    Some(mix(col,[255.;3],(stem.min(arm)-7.2)*0.25))
}
fn render(n:usize) -> Vec<u8> {
    let mut bytes=Vec::with_capacity(n*n*4);
    for y in 0..n {
        for x in 0..n {
            let mut rgb=[0.;3];
            let mut count=0;
            for dy in 0..4 {
                for dx in 0..4 {
                    let pos=|v:usize| (v as f32+0.5)*25./n as f32;
                    if let Some(p)=pixel(pos(4*x+dx),pos(4*y+dy)) {
                        for i in 0..3 {rgb[i]+=p[i];}
                        count+=1;
                    }
                }
            }
            for c in rgb.into_iter().rev() {bytes.push((c/count.max(1) as f32).round() as u8);}
            bytes.push(((count*255+8)/16) as u8);
        }
    }
    bytes
}
pub fn write(dir:&Path) {
    let sizes=[16usize,20,24,32,40,48,64,96,128,256];
    let mut ico=vec![0,0,1,0,sizes.len() as u8,0];
    let mut data=Vec::new();
    for n in sizes {
        let mut pixels=render(n);
        let mask=n.div_ceil(32)*4*n;
        let size=40+pixels.len()+mask;
        let offset=6+sizes.len()*16+data.len();
        ico.extend([n as u8,n as u8,0,0,1,0,32,0]);
        for v in [size,offset] {ico.extend((v as u32).to_le_bytes());}
        for v in [40,n,2*n,0x00200001,0,pixels.len(),0,0,0,0] {data.extend((v as u32).to_le_bytes());}
        for row in pixels.chunks_exact(n*4).rev() {data.extend_from_slice(row);}
        data.resize(data.len()+mask,0);
        if n==64 {
            for p in pixels.chunks_exact_mut(4) {
                for i in 0..3 {p[i]=((p[i] as u16*p[3] as u16+127)/255) as u8;}
            }
            fs::write(dir.join("mark.bgra"),pixels).unwrap();
        }
    }
    ico.extend(data);
    fs::write(dir.join("ksn-tar.ico"),ico).unwrap();
}
