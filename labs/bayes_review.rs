//! Binary Bayes decisions with a manual review option.

fn decide(n: u32, d: u32, miss: u32, false_alarm: u32, review: u32) -> usize {
    let risks = [n * miss, (d - n) * false_alarm, d * review];
    (0..3).min_by_key(|&i| (risks[i], i)).unwrap()
}

fn main() {
    if std::env::args().any(|arg| arg == "--test") {
        let mut count = 0;
        for d in 1..=16 {
            for n in 0..=d {
                for m in 1..=4 {
                    for f in 1..=4 {
                        for r in 0..=3 {
                            // Oracle evaluates posterior threshold inequalities.
                            let p = f64::from(n) / f64::from(d);
                            let eps = 1e-12;
                            let want = if p <= (f64::from(f) / f64::from(m + f))
                                .min(f64::from(r) / f64::from(m)) + eps
                            {
                                0
                            } else if p + eps >= 1.0 - f64::from(r) / f64::from(f) {
                                1
                            } else {
                                2
                            };
                            assert_eq!(decide(n, d, m, f, r), want);
                            count += 1;
                        }
                    }
                }
            }
        }
        println!("passed {count} threshold comparisons");
    } else {
        for n in [1, 4, 8] {
            println!("{n}/10: {}", ["accept", "reject", "review"][decide(n, 10, 5, 3, 1)]);
        }
    }
}
