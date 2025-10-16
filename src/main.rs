use clap::Parser;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Parser, Debug)]
#[command(name = "statline", version, about = "Streaming stats over numbers")]
struct Opts {
    /// Input file path
    #[arg(long)]
    file: Option<String>,

    /// column index to parse from each line (both comma and whitespace delimiters are supported)
    #[arg(long)]
    col: Option<usize>,
}

#[derive(Default, Debug, Clone)]
struct OnlineStats {
    n: u64,
    mean: f64,
    m2: f64,
    min: f64,
    max: f64,
    sum: f64,
}

impl OnlineStats {
    fn new() -> Self {
        Self {
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
            ..Default::default()
        }
    }

    fn add(&mut self, x: f64) {
        self.n += 1;
        self.sum += x;
        if x < self.min {
            self.min = x;
        }
        if x > self.max {
            self.max = x;
        }
        let delta = x - self.mean;
        self.mean += delta / (self.n as f64);
        let delta2 = x - self.mean;
        self.m2 += delta * delta2;
    }

    fn variance(&self) -> f64 {
        if self.n > 1 {
            self.m2 / ((self.n - 1) as f64)
        } else {
            0.0
        }
    }

    fn stddev(&self) -> f64 {
        self.variance().sqrt()
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let opts = Opts::parse();
    let reader = create_reader(opts.file.as_deref())?;

    let mut stats = OnlineStats::new();

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let maybe_number = extract_number_from_line(&line, opts.col);

        if let Some(x) = maybe_number {
            stats.add(x);
        }
    }

    print_table(&stats);
    Ok(())
}

fn create_reader(file_path: Option<&str>) -> Result<Box<dyn BufRead>, Box<dyn Error>> {
    match file_path {
        Some(path) => {
            let file =
                File::open(path).map_err(|e| format!("Failed to open file '{}': {}", path, e))?;
            Ok(Box::new(BufReader::new(file)))
        }
        None => Ok(Box::new(BufReader::new(io::stdin()))),
    }
}

fn split_fields(s: &str) -> Vec<String> {
    s.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
        .collect()
}

fn extract_number_from_line(line: &str, column: Option<usize>) -> Option<f64> {
    match column {
        Some(col_index) => {
            let fields = split_fields(line);
            let zero_based_index = col_index.saturating_sub(1);

            match fields.get(zero_based_index) {
                Some(field) => field.parse::<f64>().ok(),
                None => None,
            }
        }
        None => match line.trim().parse::<f64>() {
            Ok(number) => Some(number),
            Err(_) => {
                let fields = split_fields(line);
                for field in fields {
                    match field.parse::<f64>() {
                        Ok(number) => return Some(number),
                        Err(_) => continue,
                    }
                }
                None
            }
        },
    }
}

fn print_table(s: &OnlineStats) {
    println!("count    {}", s.n);
    println!("sum      {:.4}", s.sum);
    println!("mean     {:.4}", s.mean);
    println!("variance {:.4}", s.variance());
    println!("stddev   {:.4}", s.stddev());
    println!("min      {:.4}", s.min);
    println!("max      {:.4}", s.max);
}
