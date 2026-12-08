//! flight-compiler: rust-only

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTH_DAYS: [i64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

pub(crate) fn format_http_date(seconds: i64) -> Option<String> {
    let day = seconds.div_euclid(86_400);
    if !(days_before_year(1601)..days_before_year(10_000)).contains(&day) {
        return None;
    }
    let mut year = 1970 + day.div_euclid(366);
    while day < days_before_year(year) {
        year -= 1;
    }
    while day >= days_before_year(year + 1) {
        year += 1;
    }
    let mut day_of_month = day - days_before_year(year) + 1;
    let mut month = 0;
    while day_of_month > days_in_month(year, month) {
        day_of_month -= days_in_month(year, month);
        month += 1;
    }
    let time = seconds.rem_euclid(86_400);
    let hour = time / 3_600;
    let minute = time / 60 % 60;
    let second = time % 60;
    let weekday = WEEKDAYS[(day + 4).rem_euclid(7) as usize];
    let month = MONTHS[month];
    return Some(format!(
        "{weekday}, {day_of_month:02} {month} {year:04} {hour:02}:{minute:02}:{second:02} GMT"
    ));
}

pub(crate) fn parse_http_date(value: &str) -> Option<i64> {
    let mut time = None;
    let mut day = None;
    let mut month = None;
    let mut year = None;
    for token in value.split(|ch: char| {
        matches!(ch, '\t' | '\x20'..='\x2f' | '\x3b'..='\x40' | '\x5b'..='\x60' | '\x7b'..='\x7e')
    }) {
        if token.is_empty() {
            continue;
        }
        if time.is_none() {
            if let Some(parts) = parse_http_time(token) {
                time = Some(parts);
                continue;
            }
        }
        if day.is_none() {
            if let Some(number) = parse_http_number(token, 1, 2) {
                day = Some(number);
                continue;
            }
        }
        if month.is_none() {
            let prefix = token.get(..3);
            if let Some(index) = MONTHS.iter().position(|month| {
                prefix.is_some_and(|prefix| month.eq_ignore_ascii_case(prefix))
            }) {
                month = Some(index);
                continue;
            }
        }
        if year.is_none() {
            year = parse_http_number(token, 2, 4);
        }
    }
    let day = day?;
    let month = month?;
    let mut year = year?;
    let [hour, minute, second] = time?;
    if (70..=99).contains(&year) {
        year += 1900;
    } else if (0..=69).contains(&year) {
        year += 2000;
    }
    if year < 1601
        || !(1..=days_in_month(year, month)).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    let prior_months: i64 = (0..month).map(|month| days_in_month(year, month)).sum();
    return Some(
        (days_before_year(year) + prior_months + day - 1) * 86_400
            + hour * 3_600
            + minute * 60
            + second,
    );
}

fn days_before_year(year: i64) -> i64 {
    let previous = year - 1;
    let days = previous * 365 + previous / 4 - previous / 100 + previous / 400;
    return days - 719_162;
}

fn days_in_month(year: i64, month: usize) -> i64 {
    return if month == 1 && year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) {
        29
    } else {
        MONTH_DAYS[month]
    };
}

fn parse_http_number(value: &str, min: usize, max: usize) -> Option<i64> {
    let count = value
        .bytes()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if !(min..=max).contains(&count) {
        return None;
    }
    return value[..count].parse().ok();
}

fn parse_http_time(value: &str) -> Option<[i64; 3]> {
    let (hour, tail) = value.split_once(':')?;
    let (minute, second) = tail.split_once(':')?;
    if !hour.bytes().all(|byte| byte.is_ascii_digit())
        || !minute.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    return Some([
        parse_http_number(hour, 1, 2)?,
        parse_http_number(minute, 1, 2)?,
        parse_http_number(second, 1, 2)?,
    ]);
}
