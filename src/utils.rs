pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year(year) { 29 } else { 28 },
        _ => 0,
    }
}

// Simple ISO week calculation
pub fn iso_week(year: i32, month: u32, day: u32) -> u32 {
    // Basic implementation of ISO 8601 week number
    // Thursday in the week determines the week number.
    
    let y = year;
    let m = month as i32;
    let d = day as i32;
    
    // Day of week (0=Sunday, 1=Monday, ..., 6=Saturday)
    // Zeller's congruence or similar
    let a = (14 - m) / 12;
    let y_prime = y - a;
    let m_prime = m + 12 * a - 2;
    let dow = (d + y_prime + y_prime / 4 - y_prime / 100 + y_prime / 400 + (31 * m_prime) / 12) % 7;
    
    // ISO DoW (1=Monday, ..., 7=Sunday)
    let iso_dow = if dow == 0 { 7 } else { dow as u32 };
    
    // Find the Thursday of this week
    // Thursday is DoW 4.
    let m_day = day as i32;
    let target_thursday = m_day + (4 - iso_dow as i32);
    
    // Use target_thursday to find the week number
    // We can simplify this by finding the day of the year of the Thursday
    let mut doy_thursday = 0;
    for i in 1..month {
        doy_thursday += days_in_month(year, i) as i32;
    }
    doy_thursday += target_thursday;
    
    // Adjust if Thursday is in previous or next year
    if doy_thursday <= 0 {
        // Previous year
        let prev_year = year - 1;
        let days_in_prev = if is_leap_year(prev_year) { 366 } else { 365 };
        doy_thursday += days_in_prev;
    } else {
        let days_in_curr = if is_leap_year(year) { 366 } else { 365 };
        if doy_thursday > days_in_curr {
            doy_thursday -= days_in_curr;
        }
    }
    
    ((doy_thursday - 1) / 7) as u32 + 1
}

pub fn day_of_week(year: i32, month: u32, day: u32) -> u32 {
    let m = month as i32;
    let y = year;
    let a = (14 - m) / 12;
    let y_prime = y - a;
    let m_prime = m + 12 * a - 2;
    let dow = (day as i32 + y_prime + y_prime / 4 - y_prime / 100 + y_prime / 400 + (31 * m_prime) / 12) % 7;
    // 0=Sunday, 1=Monday, ..., 6=Saturday
    if dow == 0 { 7 } else { dow as u32 } // Map 0 (Sun) to 7
}
