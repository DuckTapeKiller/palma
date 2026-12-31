//! Lee `palabras separadas por espacios\t...` y escribe los trozos y lo que piensa el modelo, para comparar con PyTorch: compara <modelo> <frases> <salida>
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = palma_modelo::Modelo::lee(std::fs::read(&a[1]).unwrap()).unwrap();
    let t = std::fs::read_to_string(&a[2]).unwrap();
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[3]).unwrap());
    let (t0, mut n) = (std::time::Instant::now(), 0);
    for l in t.lines() {
        let w: Vec<&str> = l.split('\t').next().unwrap().split(' ').collect();
        let ids: Vec<u32> = m.trozos(&w).concat();
        n += ids.len();
        let r = m.palabras(&w);
        writeln!(o, "{}\t{}", ids.iter().map(u32::to_string).collect::<Vec<_>>().join(" "), r.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>().join(" ")).unwrap();
    }
    println!("{n} trozos, {:.0} por segundo", n as f64 / t0.elapsed().as_secs_f64());
}
