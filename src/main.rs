use std::{env, fs, io::{self, prelude::*}, process::Command};

use anyhow::{Context, Result, ensure};
use clap::Parser;
use itertools::Itertools;
use tempdir::TempDir;

/// Accepts a binary on stdin, and outputs a wrapped version on stdout.
#[derive(Parser)]
#[command()]
struct Args {
    start_addr: Option<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let start_addr: u16 = match args.start_addr {
        None => {
            eprintln!("note: no start address given, assuming $6000");
            0x6000
        }
        Some(s) => decode_u16(&s)?,
    };

    let mut user_program = vec![];
    io::stdin().lock().read_to_end(&mut user_program)?;
    let program_len: u16 = user_program.len().try_into()?;

    let template_asm = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/asm/prodos-startup.s"));
    let bootloader_asm = format!(concat!(
        "start_addr equ ${:0x}\n",
        "payload_len equ ${:0x}\n",
        "{}"
    ), start_addr, program_len, template_asm);

    let bootloader_bin = assemble(&bootloader_asm)?;
    io::stdout().write_all(&bootloader_bin)?;
    io::stdout().write_all(&user_program)?;
    io::stdout().flush()?;

    Ok(())
}

fn assemble(asm: &str) -> Result<Vec<u8>> {
    let tmp_dir = TempDir::new("merlin")?;

    // maybe this is bad? Not going to think too hard about it
    env::set_current_dir(tmp_dir.path())?;

    // maybe this could be improved? stdout/stderr aren't interleaved properly, if that matters...
    fs::write("code.s", asm)?;
    let output = Command::new("merlin").arg("code.s").output()?;
    io::stderr().write_all(&output.stdout)?;
    io::stderr().write_all(&output.stderr)?;
    ensure!(output.status.success());

    let bin = fs::read("code")?;
    Ok(bin)
}

// ---

/// Optional $ or 0x prefix.
pub fn decode_u16(mut s: &str) -> Result<u16> {
    if let Some(stripped) = s.strip_prefix("$") {
        s = stripped;
    } else if let Some(stripped) = s.strip_prefix("0x") {
        s = stripped;
    }

    ensure!(!s.is_empty());
    ensure!(s.len() <= 4);

    let left_pad = "0".repeat(4_usize.saturating_sub(s.len()));
    let digits = format!("{left_pad}{s}");
    let hi = hex_to_byte(&digits[0..2])?;
    let lo = hex_to_byte(&digits[2..4])?;
    Ok(u16::from_be_bytes([hi, lo]))
}

fn hex_to_byte(s: &str) -> Result<u8> {
    ensure!(s.len() == 2);
    let (hi, lo) = s.chars().collect_tuple().unwrap();
    let hi = hex_to_nibble(hi)?;
    let lo = hex_to_nibble(lo)?;
    let byte = hi << 4 | lo;
    Ok(byte)
}

fn hex_to_nibble(c: char) -> Result<u8> {
    let n: u32 = c
        .to_digit(16)
        .with_context(|| format!("not a hex digit: {c:?}"))?;
    Ok(n as u8)
}
