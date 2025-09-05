use clap::{Parser, ValueEnum};
use hex;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use sha1::Sha1;
use sha2::{Sha256, Sha512, Digest};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone, ValueEnum)]
enum ShaAlgorithm {
    Sha1,
    Sha256,
    Sha512,
}

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Target hash to crack
    #[arg(short, long)]
    target: String,

    /// SHA algorithm to use
    #[arg(short, long, value_enum)]
    algorithm: ShaAlgorithm,

    /// Maximum password length to try
    #[arg(short, long, default_value_t = 6)]
    length: usize,

    /// Minimum password length to try
    #[arg(long, default_value_t = 1)]
    min_length: usize,

    /// Include numbers (0-9)
    #[arg(short, long)]
    numbers: bool,

    /// Include uppercase letters (A-Z)
    #[arg(short, long)]
    uppercase: bool,

    /// Include special characters
    #[arg(short, long)]
    special: bool,

    /// Include lowercase letters (a-z) - always included by default
    #[arg(long, default_value_t = true)]
    lowercase: bool,

    /// Number of threads to use (default: number of CPU cores)
    #[arg(short = 'j', long)]
    threads: Option<usize>,
}

struct CharsetBuilder {
    lowercase: bool,
    uppercase: bool,
    numbers: bool,
    special: bool,
}

impl CharsetBuilder {
    fn new() -> Self {
        Self {
            lowercase: true,
            uppercase: false,
            numbers: false,
            special: false,
        }
    }

    fn lowercase(mut self, include: bool) -> Self {
        self.lowercase = include;
        self
    }

    fn uppercase(mut self, include: bool) -> Self {
        self.uppercase = include;
        self
    }

    fn numbers(mut self, include: bool) -> Self {
        self.numbers = include;
        self
    }

    fn special(mut self, include: bool) -> Self {
        self.special = include;
        self
    }

    fn build(self) -> Vec<char> {
        let mut chars = Vec::new();

        if self.lowercase {
            chars.extend("abcdefghijklmnopqrstuvwxyz".chars());
        }
        if self.uppercase {
            chars.extend("ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars());
        }
        if self.numbers {
            chars.extend("0123456789".chars());
        }
        if self.special {
            chars.extend("!@#$%^&*()-_=+[]{}|;:',.<>?/~`".chars());
        }

        if chars.is_empty() {
            // Fallback to lowercase if no charset is selected
            chars.extend("abcdefghijklmnopqrstuvwxyz".chars());
        }

        chars
    }
}

fn hash_string(input: &str, algorithm: &ShaAlgorithm) -> String {
    match algorithm {
        ShaAlgorithm::Sha1 => {
            let mut hasher = Sha1::new();
            hasher.update(input.as_bytes());
            hex::encode(hasher.finalize())
        }
        ShaAlgorithm::Sha256 => {
            let mut hasher = Sha256::new();
            hasher.update(input.as_bytes());
            hex::encode(hasher.finalize())
        }
        ShaAlgorithm::Sha512 => {
            let mut hasher = Sha512::new();
            hasher.update(input.as_bytes());
            hex::encode(hasher.finalize())
        }
    }
}

// `generate_combinations` removed — we use an index-based generator to avoid
// allocating all candidates for large search spaces.

fn brute_force_parallel(
    target: &str,
    algorithm: &ShaAlgorithm,
    charset: &[char],
    min_length: usize,
    max_length: usize,
) -> Option<String> {
    let target_lower = target.to_lowercase();
    let found = Arc::new(AtomicBool::new(false));
    let start_time = Instant::now();

    println!("Starting brute force attack...");
    println!("Algorithm: {:?}", algorithm);
    println!("Character set: {}", charset.iter().collect::<String>());
    println!("Length range: {} to {}", min_length, max_length);
    println!("Target hash: {}", target);
    println!();

    for length in min_length..=max_length {
        if found.load(Ordering::Relaxed) {
            break;
        }


        // Use a range-based approach instead of materializing all combinations.
        // This keeps memory usage low and lets the progress bar update while work is happening.
        let total_combinations = (charset.len() as u64).pow(length as u32);
        println!("Trying passwords of length {}: {} combinations", length, total_combinations);

        let pb = ProgressBar::new(total_combinations as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {msg}")
                .unwrap()
                .progress_chars("##-"),
        );

        // Helper: convert an index in [0, total_combinations) to the corresponding password
        fn index_to_password(mut idx: u64, charset: &[char], length: usize) -> String {
            let base = charset.len() as u64;
            let mut chars = Vec::with_capacity(length);
            for _ in 0..length {
                let c = charset[(idx % base) as usize];
                chars.push(c);
                idx /= base;
            }
            // The loop produces least-significant char first; reverse to get correct order
            chars.reverse();
            chars.into_iter().collect()
        }

        // Parallel iterate over the numeric range so we never allocate all candidates.
        let result = (0..total_combinations)
            .into_par_iter()
            .find_any(|i| {
                if found.load(Ordering::Relaxed) {
                    return false;
                }

                let password = index_to_password(*i, charset, length);
                let hash = hash_string(&password, algorithm);
                pb.inc(1);

                if hash.to_lowercase() == target_lower {
                    found.store(true, Ordering::Relaxed);
                    return true;
                }

                false
            });

        if let Some(idx) = result {
            let password = index_to_password(idx, charset, length);
            let elapsed = start_time.elapsed();
            pb.finish_with_message("Password found!");
            println!("\n🎉 PASSWORD FOUND!");
            println!("Password: {}", password);
            println!("Hash: {}", hash_string(&password, algorithm));
            println!("Time taken: {:.2?}", elapsed);
            return Some(password);
        }

        pb.finish_with_message("Length exhausted");
        println!();
    }

    let elapsed = start_time.elapsed();
    println!("❌ Password not found in the given parameters.");
    println!("Time taken: {:.2?}", elapsed);
    None
}

fn main() {
    let args = Args::parse();

    // Set number of threads if specified
    if let Some(threads) = args.threads {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build_global()
            .unwrap();
        println!("Using {} threads", threads);
    } else {
        println!("Using {} threads (auto-detected)", rayon::current_num_threads());
    }

    // Build character set
    let charset = CharsetBuilder::new()
        .lowercase(args.lowercase)
        .uppercase(args.uppercase)
        .numbers(args.numbers)
        .special(args.special)
        .build();

    if charset.is_empty() {
        eprintln!("Error: No character set selected!");
        return;
    }

    // Validate length parameters
    if args.min_length > args.length {
        eprintln!("Error: Minimum length cannot be greater than maximum length!");
        return;
    }

    if args.min_length == 0 {
        eprintln!("Error: Minimum length must be at least 1!");
        return;
    }

    // Calculate estimated combinations
    let mut total_combinations = 0u64;
    for length in args.min_length..=args.length {
        total_combinations += charset.len().pow(length as u32) as u64;
    }

    println!("Total estimated combinations: {}", total_combinations);
    
    // if total_combinations > 100_000_000 {
    //     println!("⚠️  Warning: This will take a very long time! Consider reducing length or character set.");
    //     println!("Press Ctrl+C to cancel or Enter to continue...");
    //     let mut input = String::new();
    //     std::io::stdin().read_line(&mut input).unwrap();
    // }

    // Start brute force attack
    brute_force_parallel(
        &args.target,
        &args.algorithm,
        &charset,
        args.min_length,
        args.length,
    );
}
