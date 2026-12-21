fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = rpak::rmdl::parse_model(&std::fs::read(&a[1]).unwrap(), &std::fs::read(&a[2]).unwrap()).unwrap();
    let (mut pos, mut neg) = (0usize, 0usize);
    for mesh in &m.meshes {
        for t in mesh.indices.chunks_exact(3) {
            let p = |i: u16| mesh.positions[i as usize];
            let mut n = [0f32; 3];
            for &i in t { let v = mesh.normals[i as usize]; for k in 0..3 { n[k] += v[k]; } }
            let g = cross(sub(p(t[1]), p(t[0])), sub(p(t[2]), p(t[0])));
            if g[0] * n[0] + g[1] * n[1] + g[2] * n[2] > 0.0 { pos += 1 } else { neg += 1 }
        }
    }
    println!("{}: (b-a)x(c-a) agrees with normal {} / disagrees {}", a[1], pos, neg);
}
