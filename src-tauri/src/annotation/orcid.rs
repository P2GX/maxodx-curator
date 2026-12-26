//! Annotations record the curator as ORCID:0000-0002-0736-9199

/// The form written to the annotation file, ORCID:0000-0002-0736-9199
pub fn curie(value: &str) -> Option<String> {
    normalize(value).map(|bare| format!("ORCID:{bare}"))
}

/// The bare form of an ORCID given as such, as "ORCID:..." or as an orcid.org address.
/// None if it is not a valid ORCID, including a wrong check character.
pub fn normalize(value: &str) -> Option<String> {
    let mut rest = value.trim().to_ascii_uppercase();
    for prefix in ["ORCID:", "HTTPS://", "HTTP://", "WWW.", "ORCID.ORG/"] {
        if let Some(stripped) = rest.strip_prefix(prefix) {
            rest = stripped.trim_start().to_string();
        }
    }
    let rest = rest.strip_suffix('/').unwrap_or(&rest);
    let groups: Vec<&str> = rest.split('-').collect();
    let chars: Vec<char> = match groups.len() {
        1 => rest.chars().collect(),
        4 if groups.iter().all(|g| g.len() == 4) => groups.concat().chars().collect(),
        _ => return None,
    };
    if chars.len() != 16 {
        return None;
    }
    // ISO 7064 mod 11-2
    let mut total = 0;
    for c in &chars[..15] {
        total = (total + c.to_digit(10)?) * 2;
    }
    let check = (12 - total % 11) % 11;
    let expected = if check == 10 { 'X' } else { char::from_digit(check, 10)? };
    if chars[15] != expected {
        return None;
    }
    let digits: String = chars.iter().collect();
    Some(format!("{}-{}-{}-{}", &digits[0..4], &digits[4..8], &digits[8..12], &digits[12..16]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_curie() {
        let expected = Some("ORCID:0000-0002-0736-9199".to_string());
        assert_eq!(curie("0000-0002-0736-9199"), expected);
        assert_eq!(curie("ORCID:0000-0002-0736-9199"), expected);
        assert_eq!(curie("n/a"), None);
    }

    #[test]
    fn test_normalize() {
        let bare = Some("0000-0002-0736-9199".to_string());
        for value in [
            "0000-0002-0736-9199",
            "0000000207369199",
            "ORCID:0000-0002-0736-9199",
            "orcid: 0000-0002-0736-9199",
            "https://orcid.org/0000-0002-0736-9199",
            "orcid.org/0000-0002-0736-9199/",
        ] {
            assert_eq!(normalize(value), bare, "{value}");
        }
        // X as check character
        assert_eq!(normalize("0000-0002-1694-233x").as_deref(), Some("0000-0002-1694-233X"));
        for value in ["", "n/a", "0000-0002-0736-9198", "0000-0002-0736-919", "0000-00020736-9199"] {
            assert_eq!(normalize(value), None, "{value}");
        }
    }
}
