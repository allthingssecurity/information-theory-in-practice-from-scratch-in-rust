//! What no model can learn (chapter 17): how a model's bits a byte fall as
//! it reads more text, and where the fall levels off. Chapter 6's model
//! reads the first 1/64, 1/32, ... and all of a text's first 90%, prices
//! the held-out last 10% with its counts fixed, and keeps the best number
//! of bytes known at each size. Then a curve L = E + B / D^β is fitted to
//! the points by least squares; E is where the curve levels off.
//!
//!   taar floor [--orders K] TEXT
//!       the learning curve, 0 to K bytes known (8 if not given), and the
//!       fit, on the five largest sizes and on all seven

use crate::data::split_point;
use crate::kl::{name, read};
use crate::model::Adaptive;
use crate::xent::bits_fixed;

/// The shares of the first 90% the model reads: 1/64 up to all of it.
pub const SHARES: [usize; 7] = [64, 32, 16, 8, 4, 2, 1];

/// One point of the curve: D bytes read, and the held-out bits a byte with
/// the best number of bytes known.
pub struct Point {
    pub read: usize,
    pub known: usize,
    pub bits: f64,
}

/// The held-out bits a byte after reading `train`, for each of 0 to `k`
/// bytes known, one model a thread (at most 4 at once).
fn by_order(train: &[u8], held: &[u8], k: usize) -> Vec<f64> {
    let mut out = vec![0.0; k + 1];
    for group in (0..=k).collect::<Vec<_>>().chunks(4) {
        std::thread::scope(|s| {
            let runs: Vec<_> = (group.iter())
                .map(|&o| {
                    s.spawn(move || {
                        let mut m = Adaptive::new(o);
                        m.read(train);
                        (o, bits_fixed(&m, held) / held.len() as f64)
                    })
                })
                .collect();
            for r in runs {
                let (o, b) = r.join().expect("a model thread");
                out[o] = b;
            }
        });
    }
    out
}

/// The learning curve of chapter 6's model on `text`: one point a share.
pub fn curve(text: &[u8], k: usize) -> Vec<Point> {
    let s = split_point(text);
    let (train, held) = (&text[..s], &text[s..]);
    SHARES
        .iter()
        .map(|&d| {
            let n = train.len() / d;
            let bits = by_order(&train[..n], held, k);
            let (known, &best) = (bits.iter().enumerate())
                .min_by(|a, b| a.1.total_cmp(b.1))
                .expect("at least one order");
            Point {
                read: n,
                known,
                bits: best,
            }
        })
        .collect()
}

/// A fitted curve L = E + B / D^β, and how far it misses the points: the
/// misses squared and added.
pub struct Fit {
    pub e: f64,
    pub b: f64,
    pub beta: f64,
    pub misses: f64,
}

impl Fit {
    pub fn at(&self, d: f64) -> f64 {
        self.e + self.b / d.powf(self.beta)
    }
}

/// Least squares: for each β from 0.001 to 2, put x = 1 / D^β, so the
/// curve is a straight line L = E + B × x; take the line whose misses,
/// squared and added, are smallest (its slope B and its height E at x = 0,
/// endless text); keep the β whose best line misses least.
pub fn fit(points: &[(f64, f64)]) -> Fit {
    let n = points.len() as f64;
    let mut best = Fit {
        e: 0.0,
        b: 0.0,
        beta: 0.0,
        misses: f64::INFINITY,
    };
    for i in 1..=2000 {
        let beta = i as f64 / 1000.0;
        let x: Vec<f64> = points.iter().map(|p| p.0.powf(-beta)).collect();
        let mx = x.iter().sum::<f64>() / n;
        let my = points.iter().map(|p| p.1).sum::<f64>() / n;
        let sxx: f64 = x.iter().map(|a| (a - mx) * (a - mx)).sum();
        let sxy: f64 = (x.iter().zip(points))
            .map(|(a, p)| (a - mx) * (p.1 - my))
            .sum();
        let b = sxy / sxx;
        let e = my - b * mx;
        let misses: f64 = (x.iter().zip(points))
            .map(|(a, p)| (e + b * a - p.1).powi(2))
            .sum();
        if misses < best.misses {
            best = Fit { e, b, beta, misses };
        }
    }
    best
}

fn show_fit(label: &str, f: &Fit, pts: &[Point]) {
    if f.b <= 0.0 {
        let (lo, hi) = (pts.iter().map(|p| p.bits))
            .fold((f64::MAX, f64::MIN), |(l, h), b| (l.min(b), h.max(b)));
        println!(
            "{label}: no fall to fit; the bits a byte stay between {lo:.3} \
             and {hi:.3}"
        );
        return;
    }
    println!(
        "{label}: E = {:.3} bits a byte, B = {:.1}, β = {:.3}; misses \
         squared and added: {:.5}",
        f.e, f.b, f.beta, f.misses
    );
    let on: Vec<String> = (pts.iter())
        .map(|p| format!("{:.3}", f.at(p.read as f64)))
        .collect();
    println!("  the curve at each size: {}", on.join(" "));
}

/// `taar floor [--orders K] TEXT`.
pub fn main(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let (k, path) = match a[..] {
        ["--orders", k, p] => {
            let k: usize = k.parse().map_err(|_| format!("--orders {k}"))?;
            (k.min(crate::context::MAX_ORDER), p)
        }
        [p] if !p.starts_with("--") => (8, p),
        _ => return Err("usage: taar floor [--orders K] TEXT".into()),
    };
    let text = read(path)?;
    let s = split_point(&text);
    if text.len() - s < 1000 {
        return Err(format!("{path}: too short to hold out a tenth"));
    }
    println!(
        "text: {path}; chapter 6's model reads the first part of its first \
         90% ({s} bytes), then prices the held-out last 10% ({} bytes), \
         fixed; 0 to {k} bytes known, the best kept",
        text.len() - s
    );
    println!("   read (bytes)  share  best known  bits a byte");
    let pts = curve(&text, k);
    for (p, d) in pts.iter().zip(SHARES) {
        let share = if d == 1 {
            "all".into()
        } else {
            format!("1/{d}")
        };
        println!(
            "{:>15}  {share:>5}  {:>10}  {:>11.3}",
            p.read, p.known, p.bits
        );
    }
    let xy = |ps: &[Point]| -> Vec<(f64, f64)> {
        ps.iter().map(|p| (p.read as f64, p.bits)).collect()
    };
    println!(
        "the curve L = E + B / D^β, fitted by least squares (D in bytes):"
    );
    let five = fit(&xy(&pts[2..]));
    show_fit("  the five largest sizes", &five, &pts[2..]);
    let seven = fit(&xy(&pts));
    show_fit("  all seven sizes", &seven, &pts);
    let last = &pts[pts.len() - 1];
    let floor = if five.b > 0.0 {
        format!(
            "the fit levels off at E = {:.3} (five sizes), {:.3} (seven)",
            five.e, seven.e
        )
    } else {
        format!("{:.3} after the first 1/{}", pts[0].bits, SHARES[0])
    };
    println!(
        "Mitali's slip: {:.3} bits a byte after reading all {} bytes \
         ({} known); {floor}, {} held-out",
        last.bits,
        last.read,
        last.known,
        name(path)
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fit_finds_the_curve_it_was_made_from() {
        let pts: Vec<(f64, f64)> = [1e3, 1e4, 1e5, 1e6]
            .iter()
            .map(|&d: &f64| (d, 1.5 + 40.0 / d.powf(0.5)))
            .collect();
        let f = fit(&pts);
        assert!((f.e - 1.5).abs() < 1e-6, "{}", f.e);
        assert!((f.b - 40.0).abs() < 1e-3);
        assert!((f.beta - 0.5).abs() < 1e-9);
    }

    #[test]
    fn three_points_by_hand() {
        // §17.2: at β = 0.5 the points (1, 2.645), (4, 2.077), (16, 1.799)
        // lie near the line through x = 1/√D = 1, 0.5, 0.25
        let f = fit(&[(1.0, 2.645), (4.0, 2.077), (16.0, 1.799)]);
        assert!(f.misses < 1e-4);
    }
}
