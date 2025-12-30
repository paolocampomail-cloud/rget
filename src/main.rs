extern crate clap;

use clap::{Arg, Command};
use indicatif::{ProgressBar, ProgressStyle};
use console::style;
use reqwest::{blocking::Client, Url};
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE};
use std::fs::File;
use std::io::{Read, Write};

fn main() {
    let matches = Command::new("rget")
        .version("1.0")
        .author("Paolo Campo <paolocampomail@gmail.com>")
        .about("A simple wget clone written in Rust")
        .arg(
            Arg::new("URL")
                .required(true)
                .index(1)
                .help("The URL to download"),
        )
        .get_matches();

    let url = matches.get_one::<String>("URL").unwrap();
    println!("Downloading from URL: {}", url);

    fn create_progress_bar(quiet_mode: bool, msg: &str, length: Option<u64>) -> ProgressBar {
        let bar = match quiet_mode {
            true => ProgressBar::hidden(),
            false => match length {
                Some(len) => ProgressBar::new(len),
                None => ProgressBar::new_spinner(),
            },
        };

        bar.set_message(msg.to_string());
        match length.is_some() {
            true => bar.set_style(
                ProgressStyle::default_bar()
                    .template("{msg} {spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {bytes}/{total_bytes} eta: {eta_precise}")
                    .unwrap()
                    .progress_chars("=> "),
            ),
            false => bar.set_style(ProgressStyle::default_spinner()),
        };

        return bar;
    }

    fn download(target: &str, quiet_mode: bool) -> Result<(), Box<dyn ::std::error::Error>> {
        let url = Url::parse(target)?;
        let client = Client::new();
        let mut resp = client.get(url).send()?;
        println!(
            "HTTP request sent... {}",
            style(format!("{}", resp.status())).green()
        );

        if resp.status().is_success() {
            let headers = resp.headers().clone();
            let ct_len = headers
                .get(CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok());
            let ct_type = headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok());

            match ct_len {
                Some(len) => {
                    println!(
                        "Length: {} ({})",
                        style(len).green(),
                        style(format!("{}", len)).red()
                    );
                }
                None => {
                    println!("Length: {}", style("unknown").red());
                }
            }

            println!("Type: {}", style(ct_type.unwrap_or("unknown")).green());

            let fname = target.split('/').last().unwrap_or("output");

            println!("Saving to: {}", style(fname).green());

            let chunk_size = match ct_len {
                Some(x) => x as usize / 99,
                None => 1024usize,
            };

            let mut buf = Vec::new();
            let bar = create_progress_bar(quiet_mode, fname, ct_len);

            loop {
                let mut buffer = vec![0; chunk_size];
                let bcount = resp.read(&mut buffer[..])?;
                buffer.truncate(bcount);
                if !buffer.is_empty() {
                    buf.extend(buffer);
                    bar.inc(bcount as u64);
                } else {
                    break;
                }
            }

            bar.finish();
            save_to_file(&buf, fname)?;
        }

        Ok(())
    }

    fn save_to_file(buf: &[u8], fname: &str) -> std::io::Result<()> {
        let mut file = File::create(fname)?;
        file.write_all(buf)?;
        Ok(())
    }

    if let Err(e) = download(url, false) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}