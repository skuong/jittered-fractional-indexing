use super::error::Error;

/// `a` may be empty string, `b` is None or non-empty string.
/// `a < b` lexicographically if `b` is non-null.
/// No trailing zeros allowed.
pub fn midpoint(a: &str, b: Option<&str>, digits: &str) -> Result<String, Error> {
    let d: Vec<char> = digits.chars().collect();
    let zero = d[0];

    if let Some(b) = b {
        // Remove longest common prefix. Pad `a` with zeros as we go.
        let mut n = 0;
        let a_chars: Vec<char> = a.chars().collect();
        let b_chars: Vec<char> = b.chars().collect();
        while {
            let a_ch = if n < a_chars.len() { a_chars[n] } else { zero };
            a_ch == b_chars[n]
        } {
            n += 1;
        }
        if n > 0 {
            let rest = midpoint(a.get(n..).unwrap_or(""), Some(&b[n..]), digits)?;
            return Ok(format!("{}{}", &b[..n], rest));
        }
    }

    // First digits (or lack of digit) are different
    let digit_a: usize = if !a.is_empty() {
        a.chars()
            .next()
            .and_then(|c| d.iter().position(|&x| x == c))
            .unwrap_or(0)
    } else {
        0
    };

    let digit_b: usize = b
        .and_then(|b| b.chars().next())
        .and_then(|c| d.iter().position(|&x| x == c))
        .unwrap_or(d.len());

    if digit_b - digit_a > 1 {
        let mid = ((digit_a as f64 + digit_b as f64) * 0.5).round() as usize;
        return Ok(d[mid].to_string());
    }

    // First digits are consecutive
    if let Some(b) = b {
        if b.len() > 1 {
            return Ok(b[..1].to_string());
        }
    }

    // `b` is None or has length 1
    let a_rest = if a.len() > 1 { &a[1..] } else { "" };
    let rest = midpoint(a_rest, None, digits)?;
    Ok(format!("{}{}", d[digit_a], rest))
}
