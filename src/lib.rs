use std::fmt;

#[derive(Debug, PartialEq)]
pub enum PermError {
    InvalidLength,
    InvalidCharacter(char, usize),
}

impl fmt::Display for PermError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PermError::InvalidLength =>
                write!(f, "The PERM string must be exactly 9 characters"),
            PermError::InvalidCharacter(c, i) =>
                write!(f, "Invalid character `{}` at position {}", c, i),
        }
    }
}

impl std::error::Error for PermError {}


pub fn perm_to_octal(p: &str) -> Result<String, PermError> {
    if p.len() != 9 {
        return Err(PermError::InvalidLength);
    }

    const PERMS: [(u8, u8); 3] = [
        (b'r', 4),
        (b'w', 2),
        (b'x', 1)];
    let mut out = String::with_capacity(3);

    for (i, chunk) in p.as_bytes().chunks(3).enumerate() {
        let mut v = 0;

        for (j, (&(expected, weight), &c)) in PERMS.iter().zip(chunk).enumerate(){
            if c == expected {
                v += weight;
            } else if c != b'-' {
                return Err(PermError::InvalidCharacter(c as char, i * 3 + j));
            }
            // if c == b'-', do nothing
        }

        out.push(char::from(b'0' + v));
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_755() {
        assert_eq!(perm_to_octal("rwxr-xr-x").unwrap(), "755");
    }

    #[test]
    fn converts_644() {
        assert_eq!(perm_to_octal("rw-r--r--").unwrap(), "644");
    }

    #[test]
    fn converts_700() {
        assert_eq!(perm_to_octal("rwx------").unwrap(), "700");
    }

    #[test]
    fn converts_000() {
        assert_eq!(perm_to_octal("---------").unwrap(), "000");
    }

    #[test]
    fn rejects_short_string() {
        assert!(perm_to_octal("rwxr-x").is_err());
    }

    #[test]
    fn rejects_long_string() {
        assert!(perm_to_octal("rwxr-xr-xr-x").is_err());
    }
}

