export function makeDiffHtml(source: string, target: string): string {
  const sourceTokens = tokenize(source);
  const targetTokens = tokenize(target);
  const table = buildLcsTable(sourceTokens, targetTokens);
  const parts: string[] = [];

  let sourceIndex = sourceTokens.length;
  let targetIndex = targetTokens.length;
  while (sourceIndex > 0 || targetIndex > 0) {
    if (
      sourceIndex > 0 &&
      targetIndex > 0 &&
      sourceTokens[sourceIndex - 1] === targetTokens[targetIndex - 1]
    ) {
      parts.push(escapeHtml(sourceTokens[sourceIndex - 1]));
      sourceIndex -= 1;
      targetIndex -= 1;
    } else if (
      targetIndex > 0 &&
      (sourceIndex === 0 ||
        table[sourceIndex][targetIndex - 1] >= table[sourceIndex - 1][targetIndex])
    ) {
      parts.push(`<ins>${escapeHtml(targetTokens[targetIndex - 1])}</ins>`);
      targetIndex -= 1;
    } else if (sourceIndex > 0) {
      parts.push(`<del>${escapeHtml(sourceTokens[sourceIndex - 1])}</del>`);
      sourceIndex -= 1;
    }
  }

  return parts.reverse().join("");
}

function tokenize(value: string): string[] {
  return value.match(/\s+|[^\s]+/g) ?? [];
}

function buildLcsTable(source: string[], target: string[]): number[][] {
  const table = Array.from({ length: source.length + 1 }, () => Array(target.length + 1).fill(0));
  for (let sourceIndex = 1; sourceIndex <= source.length; sourceIndex += 1) {
    for (let targetIndex = 1; targetIndex <= target.length; targetIndex += 1) {
      table[sourceIndex][targetIndex] =
        source[sourceIndex - 1] === target[targetIndex - 1]
          ? table[sourceIndex - 1][targetIndex - 1] + 1
          : Math.max(table[sourceIndex - 1][targetIndex], table[sourceIndex][targetIndex - 1]);
    }
  }
  return table;
}

function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}
