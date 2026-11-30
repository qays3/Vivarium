mod channel;
mod monitor;
mod persistence;
mod sim;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "vivarium-agent", about = "In-guest executor and monitor", version)]
struct Args {
    #[arg(long, value_name = "ENDPOINT")]
    channel: Option<String>,

    #[arg(long, value_name = "SECONDS", default_value_t = 300)]
    timeout: u32,

    #[arg(long, value_name = "PROFILE", default_value = "idle")]
    sim: String,

    #[arg(long)]
    dry_run: bool,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let endpoint = args.channel.clone().unwrap_or_else(channel::default_endpoint);
    if args.dry_run {
        println!("endpoint {endpoint}");
        println!("monitors {}", monitor::available().join(", "));
        println!("persistence {}", persistence::locations().join(", "));
        println!("simulator profiles {}", sim::profiles().join(", "));
        println!("selected {}", args.sim);
        return Ok(());
    }
    let mut link = channel::connect(&endpoint)?;
    link.hello()?;
    monitor::start(&mut link)?;
    sim::run(&args.sim, args.timeout)?;
    link.flush()?;
    eprintln!("{} messages sent on {}", link.sent(), link.endpoint());
    Ok(())
}
