use nonce_tracker::error::NonceError;
use nonce_tracker::{parse_log, parse_record, report};

fn line(address: &str, nonce: u64) -> String {
    format!("{{\"address\":\"{}\",\"nonce\":{}}}", address, nonce)
}

#[test]
fn parses_plain_record() {
    let record = parse_record("{\"address\":\"0xabc\",\"nonce\":5}").unwrap();
    assert_eq!(record.address, "0xabc");
    assert_eq!(record.nonce, 5);
}

#[test]
fn tolerates_spacing_around_fields() {
    let record = parse_record("{ \"address\" : \"0xabc\" , \"nonce\" : 12 }").unwrap();
    assert_eq!(record.address, "0xabc");
    assert_eq!(record.nonce, 12);
}

#[test]
fn rejects_missing_nonce() {
    let err = parse_record("{\"address\":\"0xabc\"}").unwrap_err();
    assert_eq!(err, NonceError::MissingField("nonce".to_string()));
}

#[test]
fn rejects_quoted_nonce() {
    let err = parse_record("{\"address\":\"0xabc\",\"nonce\":\"5\"}").unwrap_err();
    assert_eq!(err, NonceError::BadNumber("nonce".to_string()));
}

#[test]
fn rejects_empty_address() {
    let err = parse_record("{\"address\":\"\",\"nonce\":1}").unwrap_err();
    assert_eq!(err, NonceError::EmptyAddress);
}

#[test]
fn skips_blank_and_comment_lines() {
    let text = format!("# header\n\n{}\n{}\n", line("0xabc", 0), line("0xabc", 1));
    let records = parse_log(&text).unwrap();
    assert_eq!(records.len(), 2);
}

#[test]
fn reports_line_numbers() {
    let text = format!("{}\n{{\"address\":\"0xabc\"}}\n", line("0xabc", 0));
    match parse_log(&text).unwrap_err() {
        NonceError::Line(number, inner) => {
            assert_eq!(number, 2);
            assert_eq!(*inner, NonceError::MissingField("nonce".to_string()));
        }
        other => panic!("unexpected error: {:?}", other),
    }
}

#[test]
fn contiguous_nonces_are_clean() {
    let records = vec![
        parse_record(&line("0xabc", 4)).unwrap(),
        parse_record(&line("0xabc", 5)).unwrap(),
        parse_record(&line("0xabc", 6)).unwrap(),
    ];
    let result = report(&records, "0xabc").unwrap();
    assert!(result.is_clean());
    assert_eq!(result.gap_total(), 0);
}

#[test]
fn flags_missing_nonces() {
    let records = vec![
        parse_record(&line("0xabc", 4)).unwrap(),
        parse_record(&line("0xabc", 7)).unwrap(),
    ];
    let result = report(&records, "0xabc").unwrap();
    assert_eq!(result.gaps.len(), 1);
    assert_eq!(result.gaps[0].after, 4);
    assert_eq!(result.gaps[0].next, 7);
    assert_eq!(result.gap_total(), 2);
}

#[test]
fn records_duplicate_nonces_once() {
    let records = vec![
        parse_record(&line("0xabc", 9)).unwrap(),
        parse_record(&line("0xabc", 9)).unwrap(),
        parse_record(&line("0xabc", 10)).unwrap(),
    ];
    let result = report(&records, "0xabc").unwrap();
    assert_eq!(result.accepted, 3);
    assert_eq!(result.duplicates, vec![9]);
    assert!(result.is_clean());
}

#[test]
fn repeated_nonce_does_not_open_gap() {
    let records = vec![
        parse_record(&line("0xabc", 1)).unwrap(),
        parse_record(&line("0xabc", 1)).unwrap(),
        parse_record(&line("0xabc", 2)).unwrap(),
    ];
    let result = report(&records, "0xabc").unwrap();
    assert_eq!(result.duplicates.len(), 1);
    assert_eq!(result.gaps.len(), 0);
    assert_eq!(result.gap_total(), 0);
}

#[test]
fn duplicate_of_last_nonce_is_listed() {
    let records = vec![
        parse_record(&line("0xabc", 3)).unwrap(),
        parse_record(&line("0xabc", 4)).unwrap(),
        parse_record(&line("0xabc", 4)).unwrap(),
    ];
    let result = report(&records, "0xabc").unwrap();
    assert_eq!(result.accepted, 3);
    assert_eq!(result.duplicates, vec![4]);
    assert!(result.is_clean());
}

#[test]
fn ignores_other_addresses() {
    let records = vec![
        parse_record(&line("0xabc", 1)).unwrap(),
        parse_record(&line("0xdef", 50)).unwrap(),
        parse_record(&line("0xabc", 2)).unwrap(),
    ];
    let result = report(&records, "0xabc").unwrap();
    assert_eq!(result.accepted, 2);
    assert!(result.is_clean());
}

#[test]
fn unknown_address_is_an_error() {
    let records = vec![parse_record(&line("0xabc", 1)).unwrap()];
    let err = report(&records, "0xdef").unwrap_err();
    assert_eq!(err, NonceError::UnknownAddress("0xdef".to_string()));
}

#[test]
fn unsorted_input_still_reports_gaps() {
    let records = vec![
        parse_record(&line("0xabc", 9)).unwrap(),
        parse_record(&line("0xabc", 2)).unwrap(),
        parse_record(&line("0xabc", 5)).unwrap(),
    ];
    let result = report(&records, "0xabc").unwrap();
    assert_eq!(result.gaps.len(), 2);
    assert_eq!(result.gap_total(), 5);
}
