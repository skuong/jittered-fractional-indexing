use super::validate_integer::validate_integer;

pub fn increment_integer(x: &str, digits: &str) -> Option<String> {
    validate_integer(x).ok()?;
    let d: Vec<char> = digits.chars().collect();
    let base = d.len();
    let chars: Vec<char> = x.chars().collect();
    let head = chars[0];
    let mut digs: Vec<char> = chars[1..].to_vec();

    let mut carry = true;
    for i in (0..digs.len()).rev() {
        if !carry {
            break;
        }
        let pos = d.iter().position(|&c| c == digs[i])? + 1;
        if pos == base {
            digs[i] = d[0];
        } else {
            digs[i] = d[pos];
            carry = false;
        }
    }

    if carry {
        if head == 'Z' {
            return Some(format!("a{}", d[0]));
        }
        if head == 'z' {
            return None;
        }
        let h = (head as u8 + 1) as char;
        if h > 'a' {
            digs.push(d[0]);
        } else {
            digs.pop();
        }
        let result: String = std::iter::once(h).chain(digs.into_iter()).collect();
        return Some(result);
    }

    let result: String = std::iter::once(head).chain(digs.into_iter()).collect();
    Some(result)
}
