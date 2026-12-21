//! Fuzzy matching for the command palette.

/// Scores `candidate` against `query` (letters in order, not necessarily
/// adjacent). Higher is better; `None` when it does not match. Returns the
/// matched character positions for highlighting.
pub fn score(query: &str, candidate: &str) -> Option<(i32, Vec<usize>)> {
    let q: Vec<char> = fold(query).chars().filter(|c| !c.is_whitespace()).collect();
    if q.is_empty() {
        return Some((0, Vec::new()));
    }
    let c: Vec<char> = candidate.chars().collect();
    let folded: Vec<char> = c.iter().map(|ch| fold_char(*ch)).collect();

    let mut positions = Vec::with_capacity(q.len());
    let mut qi = 0;
    let mut score = 0i32;
    let mut prev: Option<usize> = None;
    for (i, ch) in folded.iter().enumerate() {
        if qi < q.len() && *ch == q[qi] {
            let mut s = 1;
            if prev == Some(i.wrapping_sub(1)) {
                s += 6;
            }
            if i == 0 || matches!(c[i - 1], '/' | '\\' | '-' | '_' | ' ' | '.') {
                s += 8;
            }
            if c[i].is_uppercase() && i > 0 && c[i - 1].is_lowercase() {
                s += 4;
            }
            score += s;
            positions.push(i);
            prev = Some(i);
            qi += 1;
        }
    }
    if qi < q.len() {
        return None;
    }
    // Prefer short candidates and matches that start early.
    score -= (c.len() as i32) / 8;
    score -= positions[0] as i32 / 4;
    Some((score, positions))
}

fn fold(s: &str) -> String {
    s.chars().map(fold_char).collect()
}

fn fold_char(c: char) -> char {
    let c = c.to_lowercase().next().unwrap_or(c);
    match c {
        'á' | 'à' | 'ä' | 'â' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_in_order_and_ranks_word_starts_higher() {
        assert!(score("dg", "diagramas.md").is_some());
        assert!(score("xz", "diagramas.md").is_none());
        let a = score("rd", "README.md").unwrap().0;
        let b = score("rd", "border.md").unwrap().0;
        assert!(a > b, "{a} {b}");
    }

    #[test]
    fn ignores_accents_and_case() {
        assert_eq!(score("reunion", "Reunión-lunes.md").unwrap().1.len(), 7);
        assert!(score("TEMA", "Tema: oscuro").is_some());
    }
}
