//! Las multiplicaciones. En WebAssembly se hacen de ocho en ocho.
use std::ops::Range;
use std::sync::OnceLock;

/// Lo más que vale un número de entrada: 127 × 4095 × 3072 cabe en 32 bits.
const TECHO: f32 = 4095.0;

pub struct Norma {
    pub w: Vec<f32>,
    pub b: Vec<f32>,
}
impl Norma {
    pub fn pasa(&self, x: &mut [f32]) {
        let d = self.w.len();
        for f in x.chunks_exact_mut(d) {
            let m = f.iter().sum::<f32>() / d as f32;
            let v = f.iter().map(|x| (x - m) * (x - m)).sum::<f32>() / d as f32;
            let r = 1.0 / (v + 1e-12).sqrt();
            for ((x, w), b) in f.iter_mut().zip(&self.w).zip(&self.b) {
                *x = (*x - m) * r * w + b;
            }
        }
    }
}

/// Una matriz de `sale` filas de `entra` números de 8 bits, cada fila con su escala.
pub struct Lineal {
    pub entra: usize,
    pub sale: usize,
    pub escalas: Vec<f32>,
    pub b: Vec<f32>,
    /// Dónde empieza en el archivo.
    pub en: usize,
}
impl Lineal {
    pub fn pasa(&self, datos: &[u8], x: &[f32]) -> Vec<f32> {
        let (e, s) = (self.entra, self.sale);
        let n = x.len() / e;
        // Cada fila de la entrada, en enteros de 16 bits con su propia escala.
        let mut q = vec![0i16; x.len()];
        let mut esc = vec![0f32; n];
        for ((x, q), esc) in x.chunks_exact(e).zip(q.chunks_exact_mut(e)).zip(&mut esc) {
            let m = x.iter().fold(0f32, |m, x| m.max(x.abs()));
            let r = if m > 0.0 { TECHO / m } else { 0.0 };
            *esc = m / TECHO;
            for (q, x) in q.iter_mut().zip(x) {
                *q = (x * r).round() as i16;
            }
        }
        let w = &datos[self.en..self.en + e * s];
        let mut o = vec![0f32; n * s];
        // De cuatro en cuatro filas de pesos, que así siguen en la memoria rápida para todas las palabras.
        let mut f = 0;
        while f < s {
            let r: Range<usize> = f..(f + 4).min(s);
            for i in 0..n {
                let qi = &q[i * e..(i + 1) * e];
                if r.len() == 4 {
                    let c = cuatro(&w[f * e..(f + 4) * e], qi);
                    for (k, c) in c.into_iter().enumerate() {
                        o[i * s + f + k] = c as f32 * self.escalas[f + k] * esc[i] + self.b[f + k];
                    }
                } else {
                    for j in r.clone() {
                        o[i * s + j] = una(&w[j * e..(j + 1) * e], qi) as f32 * self.escalas[j] * esc[i] + self.b[j];
                    }
                }
            }
            f = r.end;
        }
        o
    }
}

fn una(w: &[u8], x: &[i16]) -> i32 {
    w.iter().zip(x).map(|(w, x)| i32::from(*w as i8) * i32::from(*x)).sum()
}

#[cfg(not(target_arch = "wasm32"))]
fn cuatro(w: &[u8], x: &[i16]) -> [i32; 4] {
    let e = x.len();
    [0, 1, 2, 3].map(|k| una(&w[k * e..(k + 1) * e], x))
}
#[cfg(target_arch = "wasm32")]
fn cuatro(w: &[u8], x: &[i16]) -> [i32; 4] {
    assert_eq!(w.len(), x.len() * 4);
    // Se puede: las longitudes se acaban de comprobar, y este módulo solo se carga donde hay instrucciones de 128 bits.
    unsafe { cuatro_simd(w, x) }
}
#[cfg(target_arch = "wasm32")]
#[target_feature(enable = "simd128")]
unsafe fn cuatro_simd(w: &[u8], x: &[i16]) -> [i32; 4] {
    use std::arch::wasm32::*;
    let e = x.len();
    let mut s = [i32x4_splat(0); 4];
    let mut i = 0;
    while i + 8 <= e {
        unsafe {
            let v = v128_load(x.as_ptr().add(i).cast());
            for (k, s) in s.iter_mut().enumerate() {
                *s = i32x4_add(*s, i32x4_dot_i16x8(i16x8_load_extend_i8x8(w.as_ptr().add(k * e + i).cast()), v));
            }
        }
        i += 8;
    }
    let mut o = [0; 4];
    for (k, o) in o.iter_mut().enumerate() {
        let v = s[k];
        *o = i32x4_extract_lane::<0>(v) + i32x4_extract_lane::<1>(v) + i32x4_extract_lane::<2>(v) + i32x4_extract_lane::<3>(v) + una(&w[k * e + i..(k + 1) * e], &x[i..]);
    }
    o
}

/// El producto de dos filas. Ocho sumas a la vez, que así el compilador las hace juntas.
pub fn por(a: &[f32], b: &[f32]) -> f32 {
    let mut s = [0f32; 8];
    for (a, b) in a.chunks_exact(8).zip(b.chunks_exact(8)) {
        for k in 0..8 {
            s[k] += a[k] * b[k];
        }
    }
    s.iter().sum()
}

pub fn suma_a(a: &mut [f32], b: &[f32], por: f32) {
    for (a, b) in a.iter_mut().zip(b) {
        *a += b * por;
    }
}

pub fn softmax(x: &mut [f32]) {
    let m = x.iter().fold(f32::MIN, |m, x| m.max(*x));
    let mut s = 0.0;
    for x in x.iter_mut() {
        *x = (*x - m).exp();
        s += *x;
    }
    for x in x {
        *x /= s;
    }
}

/// `x · Φ(x)`, de una tabla: calcularla para cada número costaría tanto como multiplicar.
pub fn gelu(x: &mut [f32]) {
    const N: usize = 4096;
    const A: f32 = 6.0;
    static T: OnceLock<Vec<f32>> = OnceLock::new();
    let t = T.get_or_init(|| {
        (0..=N + 1).map(|i| {
            let x = f64::from(i as u32) / N as f64 * f64::from(2.0 * A) - f64::from(A);
            // La función de error, por Abramowitz y Stegun 7.1.26.
            let z = x.abs() / std::f64::consts::SQRT_2;
            let u = 1.0 / (1.0 + 0.327_591_1 * z);
            let e = 1.0 - u * (0.254_829_592 + u * (-0.284_496_736 + u * (1.421_413_741 + u * (-1.453_152_027 + u * 1.061_405_429)))) * (-z * z).exp();
            (x * 0.5 * (1.0 + if x < 0.0 { -e } else { e })) as f32
        }).collect()
    });
    for x in x {
        if *x <= -A {
            *x = 0.0;
        } else if *x < A {
            let p = (*x + A) * (N as f32 / (2.0 * A));
            let i = p as usize;
            *x = t[i] + (t[i + 1] - t[i]) * (p - i as f32);
        }
    }
}
