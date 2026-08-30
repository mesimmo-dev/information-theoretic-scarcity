fn information_score(count: f64, total: f64) -> f64 {
    let probability = count / total;

    -probability.log2()
}

fn classify_scarcity(score: f64) -> &'static str {
    if score < 1.5 {
        "abundant"
    } else if score < 3.0 {
        "constrained"
    } else {
        "scarce"
    }
}

fn main() {
    let frequencies = [48.0, 24.0, 12.0, 8.0, 4.0];
    let total: f64 = frequencies.iter().sum();

    println!("INFORMATION-THEORETIC SCARCITY");
    println!("-------------------------------");

    for frequency in frequencies {
        let score = information_score(frequency, total);
        let state = classify_scarcity(score);

        println!(
            "frequency: {:>5.1} | information: {:.3} bits | {}",
            frequency,
            score,
            state
        );
    }
}
