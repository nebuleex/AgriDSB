use clap::Parser;

/// ADSB CLI Aggregator
#[derive(Parser, Debug)]
#[command(
    name = "agrid-sb",
    version,
    about = "A CLI ADS-B aggregation and analysis tool"
)]
pub struct Cli {
    /// ADSB source
    #[arg(short, long)]
    pub source: Option<String>,

    /// Output json
    #[arg(short, long, default_value = "table")]
    pub output: String,

    /// RFR (mil secs.)
    #[arg(long, default_value_t = 1000)]
    pub refresh_ms: u64,

    /// verbose logging
    #[arg(short, long)]
    pub verbose: bool,
}
