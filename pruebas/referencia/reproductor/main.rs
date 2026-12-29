// Reproductor de cuadros: sintetiza con el sintetizador de Tiresias un volcado
// de parámetros (formato de EVV_KLATT_TAP) para compararlo con la referencia.
// Compilar: rustc -O -o entorno/referencia/bin/reproductor.exe pruebas/referencia/reproductor/main.rs
// Uso: reproductor cuadros.k salida.wav [frecuencia] [suave]
// Los valores se sostienen durante todo el cuadro, como en la referencia; con
// «suave» se deslizan de un cuadro al siguiente.
#[path = "../../../nucleo/src/sintetizador.rs"]
#[allow(dead_code)]
mod sintetizador;
use sintetizador::*;
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let txt = std::fs::read_to_string(&a[1]).unwrap();
    let fm: u32 = a.get(3).map(|x| x.parse().unwrap()).unwrap_or(11025);
    let suave = a.get(4).map(|x| x == "suave").unwrap_or(false);
    let mut s = Sintetizador::nuevo(fm);
    let mut out: Vec<i16> = Vec::new();
    let mut lineas = txt.lines();
    let cab: Vec<&str> = lineas.next().unwrap().split('\t').collect();
    let ix = |n: &str| cab.iter().position(|x| *x == n).unwrap();
    let nombres = ["step","f0","av","oq","tl","di","ah","af","f1","b1","f2","b2","f3","b3","f4","b4","f5","b5","fnp","bnp","fnz","bnz","ftp","btp","ftz","btz","a1f","a2f","a3f","a4f","a5f","ab","b1f","b2f","b3f","b4f","b5f"];
    let idx: Vec<usize> = nombres.iter().map(|n| ix(n)).collect();
    for l in lineas {
        let v: Vec<f32> = l.split('\t').map(|x| x.parse().unwrap_or(0.0)).collect();
        let g = |k: usize| v[idx[k]];
        let c = Cuadro { f0: g(1) / 10.0, av: g(2), oq: g(3), tl: g(4), di: g(5), ah: g(6), af: g(7),
            f: [g(8), g(10), g(12), g(14), g(16)], b: [g(9), g(11), g(13), g(15), g(17)],
            fnp: g(18), bnp: g(19), fnz: g(20), bnz: g(21), ftp: g(22), btp: g(23), ftz: g(24), btz: g(25),
            a: [g(26), g(27), g(28), g(29), g(30)], ab: g(31), bf: [g(32), g(33), g(34), g(35), g(36)], ganancia: 1.0, realce: 0.0 };
        // La referencia deja la fracción de muestra de cada cuadro.
        let n = (g(0) as f64 * 11.025).floor() as usize;
        if suave { s.generar(&c, n, &mut out) } else { s.sostener(&c, n, &mut out) }
    }
    s.vaciar(&mut out);
    let mut f = std::fs::File::create(&a[2]).unwrap();
    let n = (out.len() * 2) as u32;
    f.write_all(b"RIFF").unwrap(); f.write_all(&(36 + n).to_le_bytes()).unwrap(); f.write_all(b"WAVEfmt ").unwrap();
    f.write_all(&16u32.to_le_bytes()).unwrap(); f.write_all(&1u16.to_le_bytes()).unwrap(); f.write_all(&1u16.to_le_bytes()).unwrap();
    f.write_all(&fm.to_le_bytes()).unwrap(); f.write_all(&(fm * 2).to_le_bytes()).unwrap(); f.write_all(&2u16.to_le_bytes()).unwrap(); f.write_all(&16u16.to_le_bytes()).unwrap();
    f.write_all(b"data").unwrap(); f.write_all(&n.to_le_bytes()).unwrap();
    for x in out { f.write_all(&x.to_le_bytes()).unwrap(); }
}
