//! Time 100,000 calls of pluralize over a fixed word list.
use std::hint::black_box;
use std::time::Instant;

const WORDS: &[&str] = &["post", "octopus", "person", "sheep", "query", "matrix", "wife",
                         "status", "CamelOctopus", "child"];

fn main() {
    let _ = pgchangeling_inflection::pluralize("warm up"); // compile the rules once
    let mut best = f64::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        for i in 0..100_000 {
            black_box(pgchangeling_inflection::pluralize(black_box(WORDS[i % WORDS.len()])));
        }
        best = best.min(t.elapsed().as_secs_f64());
    }
    println!("rust: 100000 pluralize calls, best of 5: {best:.4} s");
}
