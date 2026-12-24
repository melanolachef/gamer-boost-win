//! Command-line front end for the Gamer Boost Win core.

use std::{error::Error, process::ExitCode};

use clap::{Parser, Subcommand};
use gbw_domain::{Reading, SystemReport, TimingSummary};

#[derive(Parser)]
#[command(
    name = "gbw",
    version,
    about = "Gamer Boost Win diagnostics (read-only)"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print a read-only report of the system
    Report {
        /// Print JSON instead of text
        #[arg(long)]
        json: bool,
    },
    /// Measure how much a process scan costs on this machine
    BenchScan {
        /// Number of scans to time
        #[arg(long, default_value_t = 200, value_parser = clap::value_parser!(u32).range(1..=10_000))]
        iterations: u32,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<(), Box<dyn Error>> {
    match command {
        Command::Report { json } => {
            let report = gbw_core::system_report();
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print_report(&report);
            }
        }
        Command::BenchScan { iterations } => {
            if let Some(timings) = gbw_core::measure_process_scan(iterations)? {
                println!(
                    "{} processes, {} could be inspected",
                    timings.processes, timings.inspected
                );
                print_timing("list", &timings.list);
                print_timing("list + inspect", &timings.list_and_inspect);
            }
        }
    }
    Ok(())
}

fn print_report(report: &SystemReport) {
    const GIB: f64 = (1_u64 << 30) as f64;
    println!(
        "Memory:       {}",
        show(&report.memory, |m| format!(
            "{:.1} of {:.1} GiB available, {:.1} of {:.1} GiB committed",
            m.available as f64 / GIB,
            m.total as f64 / GIB,
            m.committed as f64 / GIB,
            m.commit_limit as f64 / GIB
        ))
    );
    println!(
        "Power scheme: {}",
        show(&report.power_scheme, |s| format!("{} ({})", s.name, s.id))
    );
    println!(
        "Processes:    {}",
        show(&report.process_count, usize::to_string)
    );
    match &report.gpus {
        Reading::Available { value } => {
            for gpu in value {
                println!(
                    "GPU:          {}, temperature: {}",
                    show(&gpu.name, String::clone),
                    show(&gpu.temperature_celsius, |t| format!("{t:.1} °C"))
                );
            }
        }
        Reading::Unavailable { reason } => println!("GPU:          unavailable ({reason})"),
    }
}

fn show<T>(reading: &Reading<T>, format: impl FnOnce(&T) -> String) -> String {
    match reading {
        Reading::Available { value } => format(value),
        Reading::Unavailable { reason } => format!("unavailable ({reason})"),
    }
}

fn print_timing(label: &str, timing: &TimingSummary) {
    println!(
        "{label:<15} median {:>9.2?}   p95 {:>9.2?}   max {:>9.2?}",
        timing.median, timing.p95, timing.max
    );
}
