//! Small text helpers for Czech words and file names.

/// Replaces Czech (and common Latin) letters with diacritics by plain ones.
pub fn fold_diacritics(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' => 'a',
            'Á' | 'À' | 'Â' | 'Ä' => 'A',
            'č' | 'ç' => 'c',
            'Č' | 'Ç' => 'C',
            'ď' => 'd',
            'Ď' => 'D',
            'é' | 'ě' | 'è' | 'ê' | 'ë' => 'e',
            'É' | 'Ě' | 'È' | 'Ê' | 'Ë' => 'E',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
            'ň' | 'ñ' => 'n',
            'Ň' | 'Ñ' => 'N',
            'ó' | 'ò' | 'ô' | 'ö' => 'o',
            'Ó' | 'Ò' | 'Ô' | 'Ö' => 'O',
            'ř' => 'r',
            'Ř' => 'R',
            'š' => 's',
            'Š' => 'S',
            'ť' => 't',
            'Ť' => 'T',
            'ú' | 'ů' | 'ù' | 'û' | 'ü' => 'u',
            'Ú' | 'Ů' | 'Ù' | 'Û' | 'Ü' => 'U',
            'ý' | 'ÿ' => 'y',
            'Ý' => 'Y',
            'ž' => 'z',
            'Ž' => 'Z',
            other => other,
        })
        .collect()
}

/// Turns a title into a folder name: lowercase ASCII words joined by dashes.
/// An empty result becomes "pisen".
pub fn slugify(title: &str) -> String {
    let folded = fold_diacritics(title).to_lowercase();
    let mut slug = String::new();
    for c in folded.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-').to_string();
    if slug.is_empty() {
        "pisen".to_string()
    } else {
        slug
    }
}

/// Picks the Czech plural form: 1 → `one`, 2–4 → `few`, otherwise `many`.
pub fn plural<'a>(count: usize, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    match count {
        1 => one,
        2..=4 => few,
        _ => many,
    }
}

/// "3 písně", "1 píseň", "5 písní" (or "3 songs").
pub fn count_songs(count: usize) -> String {
    let word = crate::tr!(
        plural(count, "píseň", "písně", "písní"),
        crate::lang::plural_en(count, "song", "songs")
    );
    format!("{count} {word}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs() {
        assert_eq!(slugify("grey morning"), "grey-morning");
        assert_eq!(slugify("  Žluťoučký kůň!  "), "zlutoucky-kun");
        assert_eq!(slugify("no title yet..."), "no-title-yet");
        assert_eq!(slugify("???"), "pisen");
    }

    #[test]
    fn plurals() {
        assert_eq!(count_songs(1), "1 píseň");
        assert_eq!(count_songs(3), "3 písně");
        assert_eq!(count_songs(0), "0 písní");
        assert_eq!(count_songs(12), "12 písní");
    }
}
