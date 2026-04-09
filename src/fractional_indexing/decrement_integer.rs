use super::validate_integer::validate_integer;

pub fn decrement_integer(x: &str, digits: &str) -> Option<String> {
    validate_integer(x).ok()?;
    let d: Vec<char> = digits.chars().collect();
    let base = d.len();
    let chars: Vec<char> = x.chars().collect();
    let head = chars[0];
    let mut digs: Vec<char> = chars[1..].to_vec();

    let mut borrow = true;
    for i in (0..digs.len()).rev() {
        if !borrow {
            break;
        }
        let pos = d.iter().position(|&c| c == digs[i])?;
        if pos == 0 {
            digs[i] = d[base - 1];
        } else {
            digs[i] = d[pos - 1];
            borrow = false;
        }
    }

    if borrow {
        if head == 'a' {
            return Some(format!("Z{}", d[base - 1]));
        }
        if head == 'A' {
            return None;
        }
        let h = (head as u8 - 1) as char;
        if h < 'Z' {
            digs.push(d[base - 1]);
        } else {
            digs.pop();
        }
        let result: String = std::iter::once(h).chain(digs.into_iter()).collect();
        return Some(result);
    }

    let result: String = std::iter::once(head).chain(digs.into_iter()).collect();
    Some(result)
}
