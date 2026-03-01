use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Input {
    samples: u64,
}

#[derive(Serialize)]
struct Output {
    inside: u64,
}

fn main() {
    parculo_sdk::run_task(|input: Input| {
        let mut rng = rand::thread_rng();
        let mut inside = 0;
        for _ in 0..input.samples {
            let x: f64 = rng.gen();
            let y: f64 = rng.gen();
            if x * x + y * y <= 1.0 {
                inside += 1;
            }
        }
        Output { inside }
    });
}
