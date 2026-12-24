use chrono::{Datelike, Local};
use std::env;
use std::process;

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[derive(Debug, PartialEq)]
enum View {
    Month { month: u32, year: i32 },
    Year { year: i32 },
    Around,
}

fn is_leap_year(year: i32) -> bool {
    year % 400 == 0 || (year % 4 == 0 && year % 100 != 0)
}

fn days_in_month(month: u32, year: i32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn day_of_week(year: i32, month: u32, day: u32) -> u32 {
    // Sakamoto's algorithm; 0 = Sunday.
    let mut y = year;
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    if month < 3 {
        y -= 1;
    }
    ((y + y / 4 - y / 100 + y / 400 + t[(month - 1) as usize] + day as i32) % 7)
        .rem_euclid(7) as u32
}

fn month_lines(month: u32, year: i32) -> Vec<String> {
    let heading = format!("{} {}", MONTH_NAMES[(month - 1) as usize], year);
    let mut lines = vec![format!("{heading:^20}"), "Su Mo Tu We Th Fr Sa".to_string()];

    let first = day_of_week(year, month, 1);
    let mut line = String::new();
    for _ in 0..first {
        line.push_str("   ");
    }

    for day in 1..=days_in_month(month, year) {
        if (first + day - 1) % 7 == 0 && day != 1 {
            lines.push(line.trim_end().to_string());
            line.clear();
        }
        line.push_str(&format!("{day:2} "));
    }
    if !line.is_empty() {
        lines.push(line.trim_end().to_string());
    }
    lines
}

fn print_month(month: u32, year: i32) {
    for line in month_lines(month, year) {
        println!("{line}");
    }
}

fn adjacent_month(month: u32, year: i32, offset: i32) -> (u32, i32) {
    let value = year * 12 + (month - 1) as i32 + offset;
    let year = value.div_euclid(12);
    let month = value.rem_euclid(12) as u32 + 1;
    (month, year)
}

fn print_three_months(year: i32, month: u32) {
    let months: Vec<_> = (-1..=1)
        .map(|offset| adjacent_month(month, year, offset))
        .collect();
    let blocks: Vec<Vec<String>> = months
        .iter()
        .map(|&(m, y)| month_lines(m, y))
        .collect();
    let height = blocks.iter().map(Vec::len).max().unwrap_or(0);

    for row in 0..height {
        let mut rendered = String::new();
        for (index, block) in blocks.iter().enumerate() {
            if index > 0 {
                rendered.push_str("  ");
            }
            rendered.push_str(&format!("{:<20}", block.get(row).map_or("", String::as_str)));
        }
        println!("{}", rendered.trim_end());
    }
}

fn print_year(year: i32) {
    println!("{year:^64}");
    println!();
    for row in 0..4 {
        let months: Vec<_> = (1..=3)
            .map(|column| row * 3 + column)
            .collect();
        let blocks: Vec<Vec<String>> = months
            .iter()
            .map(|&month| month_lines(month, year))
            .collect();
        let height = blocks.iter().map(Vec::len).max().unwrap_or(0);

        for line in 0..height {
            let mut rendered = String::new();
            for (index, block) in blocks.iter().enumerate() {
                if index > 0 {
                    rendered.push_str("  ");
                }
                rendered.push_str(&format!("{:<20}", block.get(line).map_or("", String::as_str)));
            }
            println!("{}", rendered.trim_end());
        }
        println!();
    }
}

fn usage() -> &'static str {
    "Usage:\n\
  cal                 Display the current month\n\
  cal MONTH YEAR      Display a month (e.g. cal 12 2026)\n\
  cal YEAR            Display a full year (e.g. cal 2026)\n\
  cal -3              Display the previous, current, and next month\n\
  cal -y [YEAR]       Display a full year (defaults to the current year)\n\
  cal --help          Show this help"
}

fn parse_view(args: &[String]) -> Result<View, String> {
    if args.is_empty() {
        let now = Local::now();
        return Ok(View::Month {
            month: now.month(),
            year: now.year(),
        });
    }

    match args[0].as_str() {
        "-h" | "--help" => Err(usage().to_string()),
        "-3" if args.len() == 1 => Ok(View::Around),
        "-y" if args.len() <= 2 => {
            let year = if args.len() == 2 {
                parse_year(&args[1])?
            } else {
                Local::now().year()
            };
            Ok(View::Year { year })
        }
        _ if args.len() == 1 => {
            let year = parse_year(&args[0])?;
            Ok(View::Year { year })
        }
        _ if args.len() == 2 => {
            let month = parse_month(&args[0])?;
            let year = parse_year(&args[1])?;
            Ok(View::Month { month, year })
        }
        _ => Err(format!("Invalid arguments.\n\n{}", usage())),
    }
}

fn parse_year(value: &str) -> Result<i32, String> {
    let year: i32 = value
        .parse()
        .map_err(|_| format!("Invalid year: {value}"))?;
    if !(1..=9999).contains(&year) {
        return Err("Year must be between 1 and 9999.".to_string());
    }
    Ok(year)
}

fn parse_month(value: &str) -> Result<u32, String> {
    let month: u32 = value
        .parse()
        .map_err(|_| format!("Invalid month: {value}"))?;
    if !(1..=12).contains(&month) {
        return Err("Month must be between 1 and 12.".to_string());
    }
    Ok(month)
}

fn run(args: &[String]) -> Result<(), String> {
    match parse_view(args)? {
        View::Month { month, year } => print_month(month, year),
        View::Year { year } => print_year(year),
        View::Around => {
            let now = Local::now();
            print_three_months(now.year(), now.month());
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{}", usage());
        return;
    }
    if let Err(error) = run(&args) {
        eprintln!("cal: {error}");
        process::exit(2);
    }
}

#[cfg(test)]
mod tests {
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
}
