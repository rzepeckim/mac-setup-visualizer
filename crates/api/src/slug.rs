use rand::Rng;

fn base(nickname: &str) -> String {
    let slug = nickname
        .to_lowercase()
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() {
        "stack".to_string()
    } else {
        slug
    }
}

pub fn generate(nickname: &str) -> String {
    let suffix: u16 = rand::thread_rng().gen_range(0..10_000);
    format!("{}-{:04}", base(nickname), suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn is_valid(slug: &str) -> bool {
        match slug.rsplit_once('-') {
            Some((head, tail)) => {
                !head.is_empty()
                    && head
                        .chars()
                        .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '-'))
                    && tail.len() == 4
                    && tail.chars().all(|c| c.is_ascii_digit())
            }
            None => false,
        }
    }

    #[test]
    fn slug_matches_pattern() {
        for nick in ["Mac Pro", "  ", "żółw", "a/b\\c", "UPPER_case-1"] {
            let slug = generate(nick);
            assert!(is_valid(&slug), "{slug}");
        }
    }

    #[test]
    fn base_normalizes_nickname() {
        assert_eq!(base("My  Mac!"), "my-mac");
        assert_eq!(base("!!!"), "stack");
    }
}
