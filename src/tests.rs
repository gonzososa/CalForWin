use super::*;

#[test]
fn leap_year_rules() {
    assert!(is_leap_year(2000));
    assert!(is_leap_year(2024));
    assert!(!is_leap_year(1900));
    assert!(!is_leap_year(2026));
}

#[test]
fn month_lengths() {
    assert_eq!(days_in_month(2, 2024), 29);
    assert_eq!(days_in_month(2, 2025), 28);
    assert_eq!(days_in_month(9, 2026), 30);
}

#[test]
fn known_calendar_start() {
    assert_eq!(day_of_week(2026, 12, 1), 2);
    assert_eq!(day_of_week(2000, 1, 1), 6);
}

#[test]
fn december_header_and_weekday_are_rendered() {
    let lines = month_lines(12, 2026);
    assert_eq!(lines[0], "   December 2026    ");
    assert_eq!(lines[1], "Su Mo Tu We Th Fr Sa");
    assert!(lines[2].starts_with("       1 "));
}

#[test]
fn adjacent_month_crosses_year() {
    assert_eq!(adjacent_month(1, 2026, -1), (12, 2025));
    assert_eq!(adjacent_month(12, 2026, 1), (1, 2027));
}

#[test]
fn argument_validation() {
    assert_eq!(parse_month("12"), Ok(12));
    assert!(parse_month("13").is_err());
    assert_eq!(parse_year("2026"), Ok(2026));
    assert!(parse_year("10000").is_err());
}

#[test]
fn explicit_views_parse() {
    assert_eq!(
        parse_view(&["12".into(), "2026".into()]),
        Ok(View::Month {
            month: 12,
            year: 2026
        })
    );
    assert_eq!(parse_view(&["2026".into()]), Ok(View::Year { year: 2026 }));
}
