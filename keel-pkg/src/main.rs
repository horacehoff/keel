use crate::install::install_library;
use crate::list::list_installed_packages;
use crate::uninstall::uninstall_library;
use anyhow::Context;
use anyhow::Result;
use clap::{Parser, Subcommand};
use console::style;
use constcat::concat;
use hybrid_format::hformat;
use reqwest::Client;
use std::hint::cold_path;
use std::time::Duration;

mod install;
mod list;
mod packages;
mod uninstall;

#[derive(Parser)]
#[command(about, version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install a package system-wide
    Install {
        /// The GitHub repository of the package to install. Format: `author/repository_name[@tag]`
        repository: String,
        /// Force the installation of the package, potentially overwriting a previously-installed package
        #[arg(short, long)]
        force: bool,
    },
    /// Uninstall a system-wide package
    Uninstall {
        /// The Github repository of the package to uninstall. Format: `[author/]repository_name[@tag]`
        repository: String,
    },
    /// List all installed global packages
    List,
    /// Benchmark Keel. Make sure the `benchmarks` folder from the GitHub repo is in the same folder as the keel and keel-pkg executables. Make sure you have Python, LuaJIT, and Hyperfine installed.
    Bench {
        #[arg(short, long, default_value_t = 10)]
        /// The number of warmup runs. The default is 10.
        warmup: u16,
        #[arg(short, long, default_value_t = 150)]
        /// The number of runs. The default is 150 (you might want to lower it for some benchmarks).
        runs: u16,
        #[arg(short, long)]
        show_output: bool,
        #[arg(required = true)]
        /// The list of benchmarks, separated by spaces. To add an argument, add `=<arg>`.
        /// For example: `bench prog1=50 prog2 prog3=7`.
        benchmarks: Vec<String>,
    },
}

pub const TMP_PREFIX: &str = ".tmp-keel-adastra";

#[cfg(target_os = "macos")]
const OS_SUFFIX: &str = "-macos";
#[cfg(target_os = "linux")]
const OS_SUFFIX: &str = "-linux";
#[cfg(target_os = "windows")]
const OS_SUFFIX: &str = "-windows";

#[cfg(target_arch = "aarch64")]
const ARCH_SUFFIX: &str = "-aarch64";
#[cfg(target_arch = "x86_64")]
const ARCH_SUFFIX: &str = "-x86_64";
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
const ARCH_SUFFIX: &str = "";

pub const SUFFIXES: [&str; 4] = [concat!(OS_SUFFIX, ARCH_SUFFIX), OS_SUFFIX, ARCH_SUFFIX, ""];

pub const BUG_NOTICE: &str =
    "Internal error. Please report this at https://github.com/horacehoff/keel/issues.\nDetails: ";

pub fn secondary<F>(value: F) -> console::StyledObject<F> {
    style(value).italic().true_color(128, 128, 128)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    if let Err(e) = cli().await {
        cold_path();
        eprintln!("[{}] {e:#}", style("ERROR").red().for_stderr());
        std::process::exit(1);
    }
}

async fn cli() -> Result<()> {
    let args = Cli::parse();

    let keel_home_libs =
        std::env::home_dir().context("Cannot find the home directory!")?.join(".keel/libs/");
    let manifest_path = keel_home_libs.join(".packages.toml");
    fs_err::create_dir_all(&keel_home_libs)?;

    let user_agent = Client::builder()
        .user_agent(concat!("keel-pkg@", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(42));

    match args.command {
        Commands::Install { repository, force } => {
            install_library(repository, user_agent, &keel_home_libs, &manifest_path, force).await
        }
        Commands::Uninstall { repository } => {
            uninstall_library(repository, &keel_home_libs, &manifest_path)
        }
        Commands::List => list_installed_packages(&manifest_path, &keel_home_libs),
        Commands::Bench { warmup, runs, show_output, benchmarks } => {
            cold_path();

            let keel_pkg_path = std::env::current_exe()
                .expect("Report this bug at github.com/horacehoff/keel/issues")
                .canonicalize()
                .expect("Report this bug at github.com/horacehoff/keel/issues")
                .parent()
                .expect("Report this bug at github.com/horacehoff/keel/issues")
                .to_owned();

            for benchmark in benchmarks {
                let (program, arg): (&str, &str) = match benchmark.split_once('=') {
                    Some((p, a)) => (p, a),
                    None => (&benchmark, ""),
                };
                for _ in 0..(program.len() + 12) {
                    print!("=");
                }
                println!("\n====  {program}  ====");
                for _ in 0..(program.len() + 12) {
                    print!("=");
                }
                println!("");
                let program_path = hformat!("benchmarks/{program}/{program}");

                let mut bench_cmd = std::process::Command::new("hyperfine");

                bench_cmd
                    .current_dir(&keel_pkg_path)
                    .arg("-N")
                    .arg("--runs")
                    .arg(hformat!("{runs}"))
                    .arg("--warmup")
                    .arg(hformat!("{warmup}"));

                if show_output {
                    bench_cmd.arg("--show-output");
                }

                bench_cmd
                    .arg(hformat!("./keel {program_path}.kl {arg}"))
                    .arg(hformat!("python {program_path}.py {arg}"))
                    .arg(hformat!("luajit -joff {program_path}.lua {arg}"));

                let native_file_path = keel_pkg_path
                    .join(&program_path)
                    .with_extension(std::env::consts::EXE_EXTENSION);
                if native_file_path.exists() {
                    bench_cmd.arg(hformat!("./{program_path}{std::env::consts::EXE_SUFFIX} {arg}"));
                };

                let status = bench_cmd.status().context(hformat!(
                        "Failed to benchmark {program}. Make sure you have Keel, Python, LuaJIT, and Hyperfine installed and on the PATH. Also make sure the benchmarks/ folder is next to the keel & keel-pkg executables."
                    ))?;
                if !status.success() {
                    return Err(anyhow::Error::msg(hformat!(
                        "Failed to benchmark {program}. Make sure you have Keel, Python, LuaJIT, and Hyperfine installed and on the PATH. Also make sure the benchmarks/ folder is next to the keel & keel-pkg executables."
                    )));
                }
            }
            Ok(())
        }
    }
}
