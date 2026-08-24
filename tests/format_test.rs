use weifmt::{convert, format_ether, format_wei, parse_amount, split_record, unit_index, FmtError};

#[test]
fn formats_whole_ether() {
    assert_eq!(format_ether(1_000_000_000_000_000_000), "1");
}

#[test]
fn keeps_small_fractions() {
    assert_eq!(format_ether(1), "0.000000000000000001");
    assert_eq!(format_ether(12_345_000_000_000), "0.000012345");
}

#[test]
fn trims_trailing_zeros() {
    assert_eq!(format_ether(1_234_500_000_000_000_000), "1.2345");
    assert_eq!(format_ether(0), "0");
    assert_eq!(format_ether(2_000_000_000_000_000_000), "2");
}

#[test]
fn honours_requested_decimals() {
    assert_eq!(format_wei(1_500_000_000, 9), "1.5");
    assert_eq!(format_wei(1_500_000_000, 0), "1500000000");
    assert_eq!(format_wei(0, 3), "0");
}

#[test]
fn rejects_bad_amounts() {
    assert_eq!(parse_amount(""), Err(FmtError::Empty));
    assert_eq!(parse_amount("1.5"), Err(FmtError::NotNumeric));
    assert_eq!(parse_amount("-7"), Err(FmtError::NotNumeric));
    assert_eq!(parse_amount("1e18"), Err(FmtError::NotNumeric));
    assert_eq!(
        parse_amount("340282366920938463463374607431768211456"),
        Err(FmtError::Overflow)
    );
}

#[test]
fn converts_named_units() {
    assert_eq!(convert("1500000000", "gwei").unwrap(), "1.5");
    assert_eq!(convert("1234500000000000000", "ether").unwrap(), "1.2345");
    assert_eq!(convert("42", "wei").unwrap(), "42");
    assert_eq!(convert("1", "finney"), Err(FmtError::UnknownUnit));
}

#[test]
fn unit_index_covers_known_names() {
    let index = unit_index();
    assert_eq!(index.len(), 5);
    assert_eq!(index.get("gwei"), Some(&9));
    assert_eq!(index.get("ether"), Some(&18));
}

#[test]
fn splits_csv_records() {
    assert_eq!(
        split_record("alice, 100"),
        vec!["alice".to_string(), "100".to_string()]
    );
    assert_eq!(split_record("solo"), vec!["solo".to_string()]);
}
