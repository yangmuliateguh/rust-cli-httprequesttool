use clap::Parser;
use reqwest;
use std::process;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    url: String
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let cli = Cli::parse();

    if !cli.url.starts_with("http://") && !cli.url.starts_with("https://") {
        eprintln!("Error: URL must start with http:// or https://");
        process::exit(1);
    }

    let client = reqwest::Client::new();
    let resp = client
        .get(&cli.url)
        .header("User-Agent", "rust-cli-httprequesttool")
        .send()
        .await?;

    if resp.status().is_success() {
        let body = resp.text().await?;
        println!("{}", body);
    }else {
        eprintln!("HTTP Error: {}", resp.status());
        process::exit(1);
    }

    Ok(())
}
