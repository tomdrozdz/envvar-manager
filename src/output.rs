use chrono::{DateTime, Local, Utc};
use terminal_size::{Height, Width, terminal_size};

pub fn get_terminal_size() -> (usize, usize) {
    let (Width(width), Height(height)) = terminal_size().unwrap_or((Width(80), Height(24)));
    (usize::from(width), usize::from(height))
}

pub fn format_date(date: &DateTime<Utc>) -> String {
    date.with_timezone(&Local)
        .format("%Y-%m-%d %H:%M:%S")
        .to_string()
}
