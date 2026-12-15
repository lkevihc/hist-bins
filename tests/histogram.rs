use hist::{auto_width, build, build_with_width, parse_numbers, render, HistError};

fn sample() -> Vec<i64> {
    vec![0, 1, 2, 3, 10, 11, 12, 19, 20]
}

#[test]
fn parses_whitespace_and_commas() {
    let values = parse_numbers("1 2,3\n\n# note\n4\n").expect("parse");
    assert_eq!(values, vec![1, 2, 3, 4]);
}

#[test]
fn rejects_non_integer_tokens() {
    let err = parse_numbers("1\nnope\n").unwrap_err();
    assert!(matches!(err, HistError::NonInteger { line: 2, .. }));
}

#[test]
fn rejects_empty_input() {
    assert!(matches!(
        parse_numbers("\n \n").unwrap_err(),
        HistError::EmptyInput
    ));
}

#[test]
fn auto_width_covers_span() {
    let width = auto_width(&sample(), 4).expect("width");
    assert_eq!(width, 6);
}

#[test]
fn counts_are_conserved() {
    let values = sample();
    let histogram = build(&values, 4).expect("build");
    assert_eq!(histogram.total(), values.len());
    assert_eq!(histogram.bin_count(), 4);
}

#[test]
fn edges_are_contiguous() {
    let histogram = build(&sample(), 5).expect("build");
    for index in 1..histogram.bin_count() {
        assert_eq!(histogram.upper_edge(index - 1), histogram.lower_edge(index));
    }
}

#[test]
fn last_bin_absorbs_maximum() {
    let histogram = build(&[0, 100], 3).expect("build");
    assert_eq!(histogram.counts()[2], 1);
}

#[test]
fn explicit_width_is_respected() {
    let histogram = build_with_width(&sample(), 4, 5).expect("build");
    assert_eq!(histogram.width(), 5);
    assert_eq!(histogram.counts()[0], 4);
}

#[test]
fn zero_bins_is_rejected() {
    assert!(matches!(build(&[1, 2], 0).unwrap_err(), HistError::ZeroBins));
}

#[test]
fn zero_width_is_rejected() {
    assert!(matches!(
        build_with_width(&[1, 2], 2, 0).unwrap_err(),
        HistError::InvalidWidth(0)
    ));
}

#[test]
fn render_lists_every_bin() {
    let histogram = build(&sample(), 3).expect("build");
    let text = render(&histogram);
    assert_eq!(text.lines().count(), 3);
    assert!(text.contains('#'));
}
