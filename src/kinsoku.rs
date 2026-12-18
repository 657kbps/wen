use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

/// Characters forbidden at the start of a wrapped line (行首禁则).
pub fn is_no_start(ch: char) -> bool {
    matches!(
        ch,
        '。' | '，'
            | '、'
            | '；'
            | '：'
            | '？'
            | '！'
            | '）'
            | '】'
            | '》'
            | '〉'
            | '」'
            | '』'
            | '〕'
            | '｝'
            | '］'
            | '’'
            | '”'
            | '′'
            | '″'
            | '％'
            | '‰'
            | '℃'
            | '·'
            | '…'
            | '—'
            | '–'
            | '～'
            | '∶'
            | '﹒'
            | '﹐'
            | '﹑'
            | '﹔'
            | '﹕'
            | '﹖'
            | '﹗'
            | '﹚'
            | '﹜'
            | '﹞'
            | '︶'
            | '︸'
            | '︺'
            | '︼'
            | '﹇'
            | '﹈'
            | '｠'
            | '｣'
            | '｡'
            | '､'
            | '･'
            | 'ぁ'
            | 'ぃ'
            | 'ぅ'
            | 'ぇ'
            | 'ぉ'
            | 'っ'
            | 'ゃ'
            | 'ゅ'
            | 'ょ'
            | 'ゎ'
            | 'ァ'
            | 'ィ'
            | 'ゥ'
            | 'ェ'
            | 'ォ'
            | 'ッ'
            | 'ャ'
            | 'ュ'
            | 'ョ'
            | 'ヮ'
            | 'ヵ'
            | 'ヶ'
            | 'ー'
            | '.'
            | ','
            | ';'
            | ':'
            | '?'
            | '!'
            | ')'
            | ']'
            | '}'
            | '%'
    )
}

/// Characters forbidden at the end of a wrapped line (行尾禁则).
pub fn is_no_end(ch: char) -> bool {
    matches!(
        ch,
        '（' | '【'
            | '《'
            | '〈'
            | '「'
            | '『'
            | '〔'
            | '｛'
            | '［'
            | '‘'
            | '“'
            | '￥'
            | '＄'
            | '︵'
            | '︷'
            | '︹'
            | '︻'
            | '﹇'
            | '﹈'
            | '｟'
            | '｢'
            | '('
            | '['
            | '{'
            | '$'
    )
}

fn is_ascii_word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

/// Whether a line break is permitted strictly between graphemes `prev` and `next`.
pub fn can_break_between(prev: &str, next: &str) -> bool {
    let (Some(prev_last), Some(next_first)) = (prev.chars().last(), next.chars().next()) else {
        return true;
    };

    // 行首禁则：下一行行首不能是句号/逗号/右引号/右括号/省略号/破折号等
    if is_no_start(next_first) {
        return false;
    }

    // 行尾禁则：当前行行尾不能是左引号/左括号/左书名号等
    if is_no_end(prev_last) {
        return false;
    }

    // 不拆开成对的破折号 —— 或省略号 ……
    if (prev_last == '—' && next_first == '—') || (prev_last == '…' && next_first == '…') {
        return false;
    }

    // 尽量不拆开英文单词/数字（如 "Blackwood"、"1,200"）
    if is_ascii_word_char(prev_last) && is_ascii_word_char(next_first) {
        return false;
    }
    if prev_last.is_ascii_digit() && matches!(next_first, '.' | ',' | '%') {
        return false;
    }
    if is_ascii_word_char(prev_last) && matches!(next_first, '-' | '\'') {
        return false;
    }

    true
}

/// Compute contiguous UTF-8 byte ranges for wrapped lines using strict CJK kinsoku rules
/// (避头尾 / 禁则处理).
///
/// `x_for_byte(byte_index)` must return the cumulative advance X coordinate from the start
/// of `text` up to `byte_index` (e.g., from GPUI's `ShapedLine::x_for_index`).
pub fn wrap_paragraph_kinsoku(
    text: &str,
    max_width: f32,
    mut x_for_byte: impl FnMut(usize) -> f32,
) -> Vec<Range<usize>> {
    if text.is_empty() {
        return vec![0..0];
    }

    let graphemes: Vec<(usize, &str)> = text.grapheme_indices(true).collect();
    if graphemes.is_empty() {
        return vec![0..text.len()];
    }

    let mut boundaries: Vec<usize> = Vec::with_capacity(graphemes.len() + 1);
    let mut xs: Vec<f32> = Vec::with_capacity(graphemes.len() + 1);
    for &(idx, _) in &graphemes {
        boundaries.push(idx);
        xs.push(x_for_byte(idx));
    }
    boundaries.push(text.len());
    xs.push(x_for_byte(text.len()));

    let n = graphemes.len();
    let mut lines: Vec<Range<usize>> = Vec::new();
    let mut start_gi = 0usize;

    while start_gi < n {
        let start_x = xs[start_gi];
        let remaining_width = xs[n] - start_x;
        if remaining_width <= max_width + 0.01 {
            lines.push(boundaries[start_gi]..boundaries[n]);
            break;
        }

        // Find the first grapheme index whose right edge exceeds max_width.
        let mut end_gi = start_gi + 1;
        while end_gi <= n && (xs[end_gi] - start_x) <= max_width + 0.01 {
            end_gi += 1;
        }
        // Always advance by at least 1 grapheme.
        let max_fit_gi = end_gi.saturating_sub(1).max(start_gi + 1).min(n);

        if max_fit_gi >= n {
            lines.push(boundaries[start_gi]..boundaries[n]);
            break;
        }

        // Search backwards from max_fit_gi for a valid kinsoku break boundary.
        let mut chosen_gi = None;
        for cand_gi in (start_gi + 1..=max_fit_gi).rev() {
            let prev = graphemes[cand_gi - 1].1;
            let next = graphemes[cand_gi].1;
            if can_break_between(prev, next) {
                chosen_gi = Some(cand_gi);
                break;
            }
        }

        let break_gi = chosen_gi.unwrap_or(max_fit_gi);
        lines.push(boundaries[start_gi]..boundaries[break_gi]);
        start_gi = break_gi;
    }

    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simple mock width function: CJK/fullwidth = 18.0px, ASCII = 9.0px.
    fn mock_x(text: &str, byte_idx: usize) -> f32 {
        text[..byte_idx]
            .chars()
            .map(|c| if c.is_ascii() { 9.0 } else { 18.0 })
            .sum()
    }

    #[test]
    fn test_no_orphan_period_at_line_start() {
        // 5 CJK chars = 90px; "一道斑驳的。" = 6 chars = 108px -> must NOT put "。" alone on line 2.
        let text = "一道斑驳的。";
        let ranges = wrap_paragraph_kinsoku(text, 90.0, |i| mock_x(text, i));
        let lines: Vec<&str> = ranges.into_iter().map(|r| &text[r]).collect();
        assert_eq!(lines, vec!["一道斑驳", "的。"]);
    }

    #[test]
    fn test_chained_closing_punctuation_stays_together() {
        // "渐渐露了出来。”下一句" with max_width = 6 chars (108px)
        let text = "渐渐露了出来。”下一句";
        let ranges = wrap_paragraph_kinsoku(text, 108.0, |i| mock_x(text, i));
        let lines: Vec<&str> = ranges.into_iter().map(|r| &text[r]).collect();
        assert!(!lines[1].starts_with('。'));
        assert!(!lines[1].starts_with('”'));
        assert_eq!(lines[0], "渐渐露了出");
        assert!(lines[1].starts_with("来。”"));
    }

    #[test]
    fn test_no_opening_quote_or_paren_at_line_end() {
        // max_width = 4 chars (72px); 4th char is "「", must be pulled to next line.
        let text = "他说：「你好世界」";
        let ranges = wrap_paragraph_kinsoku(text, 72.0, |i| mock_x(text, i));
        let lines: Vec<&str> = ranges.into_iter().map(|r| &text[r]).collect();
        assert!(!lines[0].ends_with('「'));
        assert_eq!(lines[0], "他说：");
        assert!(lines[1].starts_with("「你好"));
    }

    #[test]
    fn test_keeps_double_em_dash_and_ellipsis_intact() {
        let text = "声音很轻——一声";
        let ranges = wrap_paragraph_kinsoku(text, 90.0, |i| mock_x(text, i));
        let lines: Vec<&str> = ranges.into_iter().map(|r| &text[r]).collect();
        // Neither line should split between the two em-dashes
        assert!(!lines[0].ends_with('—') || !lines[1].starts_with('—'));
        assert_eq!(lines[0], "声音很");
        assert!(lines[1].starts_with("轻——"));
    }

    #[test]
    fn test_keeps_latin_words_together() {
        let text = "在 marshes 中";
        let ranges = wrap_paragraph_kinsoku(text, 72.0, |i| mock_x(text, i));
        let lines: Vec<&str> = ranges.into_iter().map(|r| &text[r]).collect();
        assert_eq!(lines[0], "在 ");
        assert!(lines[1].starts_with("marshes"));
    }

    #[test]
    fn test_exact_orphaned_sentence_from_screenshot() {
        let text = "远处的芦苇荡没有动静，只有海风穿过枯草时发出细碎的沙沙声。他缓缓蹲下身，用冻得几乎失去知觉的手指拨开覆盖在金属表面的淤泥，一道斑驳的刻痕渐渐露了出来。";
        let ranges = wrap_paragraph_kinsoku(text, 672.0, |i| mock_x(text, i));
        let lines: Vec<&str> = ranges.into_iter().map(|r| &text[r]).collect();
        for line in &lines {
            let first = line.chars().next().unwrap();
            let last = line.chars().last().unwrap();
            assert!(
                !is_no_start(first),
                "line starts with forbidden char: {line}"
            );
            assert!(!is_no_end(last), "line ends with forbidden char: {line}");
        }
        assert_eq!(lines.concat(), text);
    }
}
