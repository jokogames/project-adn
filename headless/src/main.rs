//! Runs labs without a window, several at once and as fast as the machine goes, and prints how
//! they evolve: a way to try settings over hours of lab time in a few seconds.
//!
//!   adn-headless --labs 4 --seconds 3600 --every 300 --ray-rate 2 --ray-strength 120
//!
//! Each lab runs on Tokio's blocking pool, with the seeds that follow `--seed`; Ctrl+C stops them
//! all where they are and still prints the summary.

mod args;

use adn_sim::{Census, Params, Totals, World};
use args::Options;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use tokio::sync::mpsc;

/// Where a lab stands, sent as it runs.
struct Report {
    seed: u64,
    time: f64,
    census: Census,
    totals: Totals,
    done: bool,
}

#[tokio::main]
async fn main() -> ExitCode {
    let options = match args::parse(std::env::args().skip(1)) {
        Ok(Some(options)) => options,
        Ok(None) => {
            println!("{}", args::usage());
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("error: {error}\n\n{}", args::usage());
            return ExitCode::from(2);
        }
    };
    run(options).await
}

async fn run(options: Options) -> ExitCode {
    let stop = Arc::new(AtomicBool::new(false));
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let started = Instant::now();

    let mut labs = tokio::task::JoinSet::new();
    for k in 0..options.labs {
        let params = Params {
            seed: options.params.seed + u64::from(k),
            ..options.params.clone()
        };
        let sender = sender.clone();
        let stop = Arc::clone(&stop);
        let (seconds, every) = (options.seconds, options.every);
        labs.spawn_blocking(move || run_lab(params, seconds, every, &stop, &sender));
    }
    drop(sender);

    println!(
        "{:>6} {:>8} {:>6} {:>7} {:>6} {:>8} {:>8} {:>8} {:>6}",
        "seed", "time", "pop", "gen", "max", "births", "ruptures", "mutated", "diver"
    );
    let mut last: Vec<Report> = Vec::new();
    loop {
        tokio::select! {
            report = receiver.recv() => {
                let Some(report) = report else { break };
                print_report(&report);
                if report.done {
                    last.push(report);
                }
            }
            _ = tokio::signal::ctrl_c(), if !stop.load(Ordering::Relaxed) => {
                eprintln!("stopping...");
                stop.store(true, Ordering::Relaxed);
            }
        }
    }
    let mut failed = false;
    while let Some(result) = labs.join_next().await {
        if let Err(error) = result {
            eprintln!("error: a lab stopped: {error}");
            failed = true;
        }
    }

    last.sort_by_key(|r| r.seed);
    println!(
        "\nsummary after {:.1} s of real time",
        started.elapsed().as_secs_f32()
    );
    for report in &last {
        print_report(report);
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn run_lab(
    params: Params,
    seconds: f32,
    every: f32,
    stop: &AtomicBool,
    sender: &mpsc::UnboundedSender<Report>,
) {
    let seed = params.seed;
    let mut world = World::new(params);
    let report = |world: &World, done| Report {
        seed,
        time: world.time(),
        census: world.census(),
        totals: world.totals(),
        done,
    };
    let mut elapsed = 0.0;
    while elapsed < seconds && !stop.load(Ordering::Relaxed) {
        let chunk = every.min(seconds - elapsed);
        world.run_for(chunk);
        world.drain_events().for_each(drop);
        elapsed += chunk;
        if elapsed < seconds && sender.send(report(&world, false)).is_err() {
            return;
        }
    }
    // The receiver only goes away when the program is ending anyway.
    let _ = sender.send(report(&world, true));
}

fn print_report(report: &Report) {
    let c = &report.census;
    let t = &report.totals;
    println!(
        "{:>6} {:>7.0}s {:>6} {:>7.2} {:>6} {:>8} {:>8} {:>8} {:>6.2}",
        report.seed,
        report.time,
        c.population,
        c.mean_generation,
        c.max_generation,
        t.births,
        t.ruptures,
        t.mutations,
        c.diversity
    );
}
