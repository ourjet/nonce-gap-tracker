//! Sequential nonce tracking for JSONL transaction logs.

pub mod error;

use crate::error::NonceError;

/// One log line after it has been validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub address: String,
    pub nonce: u64,
}

/// A hole between two observed nonces for the same address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    pub after: u64,
    pub next: u64,
}

/// Summary for a single address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub address: String,
    pub accepted: usize,
    pub gaps: Vec<Gap>,
    pub duplicates: Vec<u64>,
}

impl Report {
    pub fn is_clean(&self) -> bool {
        self.gaps.is_empty()
    }

    pub fn gap_total(&self) -> u64 {
        self.gaps.iter().map(|gap| gap.next - gap.after - 1).sum()
    }
}

/// Return the text after the colon that follows `"key"`.
fn field_value<'a>(line: &'a str, key: &str) -> Result<&'a str, NonceError> {
    let needle = format!("\"{}\"", key);
    let start = line
        .find(&needle)
        .ok_or_else(|| NonceError::MissingField(key.to_string()))?;
    let rest = &line[start + needle.len()..];
    let colon = rest
        .find(':')
        .ok_or_else(|| NonceError::MissingField(key.to_string()))?;
    Ok(rest[colon + 1..].trim_start())
}

fn string_field(line: &str, key: &str) -> Result<String, NonceError> {
    let raw = field_value(line, key)?;
    let quoted = raw
        .strip_prefix('"')
        .ok_or_else(|| NonceError::NotAString(key.to_string()))?;
    let end = quoted
        .find('"')
        .ok_or_else(|| NonceError::NotAString(key.to_string()))?;
    Ok(quoted[..end].to_string())
}

fn number_field(line: &str, key: &str) -> Result<u64, NonceError> {
    let raw = field_value(line, key)?;
    let digits: String = raw.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Err(NonceError::BadNumber(key.to_string()));
    }
    digits
        .parse::<u64>()
        .map_err(|_| NonceError::BadNumber(key.to_string()))
}

pub fn parse_record(line: &str) -> Result<Record, NonceError> {
    let address = string_field(line, "address")?;
    if address.trim().is_empty() {
        return Err(NonceError::EmptyAddress);
    }
    let nonce = number_field(line, "nonce")?;
    Ok(Record { address, nonce })
}

pub fn parse_log(text: &str) -> Result<Vec<Record>, NonceError> {
    let mut records = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let record =
            parse_record(line).map_err(|err| NonceError::Line(index + 1, Box::new(err)))?;
        records.push(record);
    }
    Ok(records)
}

pub fn report(records: &[Record], address: &str) -> Result<Report, NonceError> {
    if address.trim().is_empty() {
        return Err(NonceError::EmptyAddress);
    }
    let mut nonces: Vec<u64> = records
        .iter()
        .filter(|record| record.address == address)
        .map(|record| record.nonce)
        .collect();
    if nonces.is_empty() {
        return Err(NonceError::UnknownAddress(address.to_string()));
    }
    let accepted = nonces.len();
    nonces.sort_unstable();

    let mut unique: Vec<u64> = Vec::with_capacity(nonces.len());
    let mut duplicates: Vec<u64> = Vec::new();
    for nonce in nonces {
        match unique.last() {
            Some(last) if *last == nonce => {
                if !duplicates.contains(&nonce) {
                    duplicates.push(nonce);
                }
            }
            _ => unique.push(nonce),
        }
    }

    let mut gaps = Vec::new();
    for pair in unique.windows(2) {
        if pair[1] > pair[0] + 1 {
            gaps.push(Gap {
                after: pair[0],
                next: pair[1],
            });
        }
    }

    Ok(Report {
        address: address.to_string(),
        accepted,
        gaps,
        duplicates,
    })
}
