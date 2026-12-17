//! Distillation (chapter 13): a small student network trained to give the
//! chances a big teacher network gives, byte by byte, instead of being
//! told only which byte came.
//!
//!   taar distil --teacher NET [--hidden H] [--temperature T | --hard]
//!               [--steps N] [--rate R] [--seed S] [--first F]
//!               [--capitals] [--save OUT] TEXT
//!        a student with hidden layers of H (64), trained on TEXT's first
//!        90% (or its first F bytes) to match the teacher's chances at
//!        temperature T (1): soft targets. With --hard, trained on the bytes
//!        that came, as chapter 9 trained, the teacher only measuring. Both
//!        print the student's held-out bits a byte and its KL from the
//!        teacher as they go. --capitals reads TEXT in capitals, a and A as
//!        one, for a teacher trained the same way.

use std::time::Instant;

use crate::data::split_point;
use crate::kl::{self, compare, held_out, name, read, sums};
use crate::net::{self, BYTES, Net, Recipe, SEED, shares};

/// The teacher's chances at temperature `t` are the targets: each row of
/// the student's scores, divided by `t`, is turned into shares q, and the
/// cost is the cross-entropy of the teacher's shares p by q, in nats.
/// Each score's slope is (q - p) / t; times t², as Hinton, Vinyals and Dean
/// (2015) advise, so a step is the same size whatever the temperature:
/// t × (q - p).
pub fn soft_rule(
    teacher: &Net,
    text: &[u8],
    t: f32,
    at: &[usize],
    d: &mut [f32],
) -> f64 {
    let mut p = teacher.scores_at(text, at);
    let mut nats = 0.0;
    let rows = d
        .as_chunks_mut::<BYTES>()
        .0
        .iter_mut()
        .zip(p.as_chunks_mut::<BYTES>().0.iter_mut());
    for (q, p) in rows {
        p.iter_mut().for_each(|v| *v /= t);
        q.iter_mut().for_each(|v| *v /= t);
        shares(p);
        shares(q);
        for (q, &p) in q.iter_mut().zip(p.iter()) {
            nats -= p as f64 * (*q as f64).ln();
            *q = t * (*q - p);
        }
    }
    nats
}

struct Ask {
    teacher: String,
    hidden: usize,
    temperature: Option<f32>,
    recipe: Recipe,
    first: Option<usize>,
    capitals: bool,
    save: Option<String>,
}

fn run(ask: &Ask, path: &str) -> Result<(), String> {
    let teacher = kl::load(&ask.teacher)?;
    let mut text = read(path)?;
    if ask.capitals {
        text.make_ascii_uppercase(); // a and A as one, as telegrams were sent
    }
    let split = split_point(&text);
    let train_end = ask.first.map_or(split, |f| f.min(split));
    let k = teacher.known;
    if train_end < k + 1 || text.len() < split + 1 {
        return Err(format!("{path}: too short to train on"));
    }
    let held = held_out(&text, k);
    let r = ask.recipe;
    let mut student = Net::new(k, teacher.width, ask.hidden, r.seed);
    let th = kl::threads();
    println!(
        "text: {path}{}, {} bytes; training text: the first {train_end} \
         bytes; held-out text: the last {} bytes",
        if ask.capitals { ", a and A as one" } else { "" },
        text.len(),
        held.len()
    );
    match ask.temperature {
        Some(t) => println!(
            "teacher: {}, {} parameters; the student learns its chances at \
             temperature {t}",
            name(&ask.teacher),
            teacher.size()
        ),
        None => println!(
            "teacher: {}, {} parameters; it only measures: the student \
             learns from the bytes that came",
            name(&ask.teacher),
            teacher.size()
        ),
    }
    println!(
        "student: {k} bytes known, {} numbers a byte, two hidden layers of \
         {}: {} parameters",
        student.width,
        student.hidden,
        student.size()
    );
    println!(
        "recipe: {} steps of {} examples, learning rate {} falling to 0, \
         seed {}; {th} threads",
        r.steps, r.batch, r.rate, r.seed
    );
    println!(
        "   step   held-out text      KL(teacher ‖ student)   minutes (yours \
         will differ)"
    );
    let t0 = Instant::now();
    let mut last = (0.0, 0.0);
    let report = |s: usize, n: &Net| {
        let m = sums(&compare(&teacher, n, &text, &held, th));
        println!(
            "{s:>7}   {:.3} bits a byte  {:.3} bits a byte       {:>6.2}",
            m.bits[1],
            m.kl[0],
            t0.elapsed().as_secs_f64() / 60.0
        );
        last = (m.bits[1], m.kl[0]);
    };
    match ask.temperature {
        Some(t) => {
            let rule = |a: &[usize], d: &mut [f32]| {
                soft_rule(&teacher, &text, t, a, d)
            };
            kl::train_by(&mut student, &text, train_end, r, th, &rule, report);
        }
        None => {
            let rule = |a: &[usize], d: &mut [f32]| net::came(&text, a, d);
            kl::train_by(&mut student, &text, train_end, r, th, &rule, report);
        }
    }
    if let Some(out) = &ask.save {
        let f = net::save(&student, &r);
        std::fs::write(out, &f).map_err(|e| format!("{out}: {e}"))?;
        println!("saved: {out}, {} bytes", f.len());
    }
    println!(
        "Mitali's slip: {:.3} bits a byte (held-out, a student of {} \
         parameters, {}), {} last 10%, {} bytes; KL(teacher ‖ student) {:.3} \
         bits a byte",
        last.0,
        student.size(),
        match ask.temperature {
            Some(t) => format!("the teacher's chances at temperature {t}"),
            None => "the bytes that came".to_string(),
        },
        name(path),
        held.len(),
        last.1
    );
    Ok(())
}

pub fn main(args: &[String]) -> Result<(), String> {
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut flag = |f: &str| -> Option<String> {
        let i = a.iter().position(|x| *x == f)?;
        if i + 1 >= a.len() {
            return Some(String::new());
        }
        let v = a.remove(i + 1).to_string();
        a.remove(i);
        Some(v)
    };
    let num = |v: Option<String>, f: &str, d: f64| -> Result<f64, String> {
        match v {
            None => Ok(d),
            Some(s) => s
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && *x >= 0.0)
                .ok_or(format!("{f}: not a number: {s:?}")),
        }
    };
    let teacher = flag("--teacher");
    let hidden = num(flag("--hidden"), "--hidden", 64.0)? as usize;
    let temp = num(flag("--temperature"), "--temperature", 1.0)? as f32;
    let steps = num(flag("--steps"), "--steps", 60000.0)? as usize;
    let rate = num(flag("--rate"), "--rate", 0.5)? as f32;
    let seed = num(flag("--seed"), "--seed", SEED as f64)? as u64;
    let first = match flag("--first") {
        None => None,
        Some(f) => Some(num(Some(f), "--first", 0.0)? as usize),
    };
    let save = flag("--save");
    let capitals = a
        .iter()
        .position(|x| *x == "--capitals")
        .map(|i| a.remove(i));
    let hard = a.iter().position(|x| *x == "--hard").map(|i| a.remove(i));
    let usage = "usage: taar distil --teacher NET [--hidden H] \
                 [--temperature T | --hard] [--steps N] [--rate R] \
                 [--seed S] [--first BYTES] [--capitals] [--save OUT] TEXT";
    let (Some(teacher), [path]) = (teacher, a.as_slice()) else {
        return Err(usage.to_string());
    };
    if steps == 0 || hidden == 0 || hidden > 4096 || temp <= 0.0 {
        return Err("--steps and --hidden must be at least 1 (--hidden at \
                    most 4096), --temperature above 0"
            .to_string());
    }
    let ask = Ask {
        teacher,
        hidden,
        temperature: if hard.is_some() { None } else { Some(temp) },
        recipe: Recipe {
            steps,
            batch: 256,
            rate,
            seed,
        },
        first,
        capitals: capitals.is_some(),
        save,
    };
    run(&ask, path)
}
