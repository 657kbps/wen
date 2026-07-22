export function countWords(text: string): number {
  if (!text) return 0

  try {
    const segmenter = new Intl.Segmenter('zh-CN', { granularity: 'grapheme' })
    let count = 0
    for (const { segment } of segmenter.segment(text)) {
      if (!/^\s$/u.test(segment)) {
        count++
      }
    }
    return count
  } catch {
    return [...text].filter((ch) => !/\s/.test(ch)).length
  }
}
