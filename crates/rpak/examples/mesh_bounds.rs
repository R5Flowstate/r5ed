fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = rpak::rmdl::parse_model(&std::fs::read(&a[1]).unwrap(), &std::fs::read(&a[2]).unwrap()).unwrap();
    println!("{} bounds {:?} {:?}", a[1].rsplit('/').next().unwrap(), m.bounds_min, m.bounds_max);
    for (i, mesh) in m.meshes.iter().enumerate() {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for p in &mesh.positions { for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); } }
        let mid: Vec<f32> = (0..3).map(|k| (lo[k] + hi[k]) * 0.5).collect();
        println!("  mesh {i}: stored center {:?}  vertex box mid {:?}  lo {:?} hi {:?}", mesh.center, mid, lo, hi);
    }
}
