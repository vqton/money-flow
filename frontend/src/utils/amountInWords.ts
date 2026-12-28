const ONES = ['không', 'một', 'hai', 'ba', 'bốn', 'năm', 'sáu', 'bảy', 'tám', 'chín'];
const UNITS = ['', 'nghìn', 'triệu', 'tỷ', 'nghìn tỷ', 'triệu tỷ'];

function readThreeDigits(n: number, fullPrefix: boolean): string {
  const hundreds = Math.floor(n / 100);
  const tens = Math.floor((n % 100) / 10);
  const ones = n % 10;
  const parts: string[] = [];

  if (hundreds > 0 || fullPrefix) {
    parts.push(`${ONES[hundreds]} trăm`);
  }
  if (tens > 1) {
    parts.push(`${ONES[tens]} mươi`);
    if (ones === 1) parts.push('mốt');
    else if (ones === 4) parts.push('tư');
    else if (ones === 5) parts.push('lăm');
    else if (ones > 0) parts.push(ONES[ones]);
  } else if (tens === 1) {
    parts.push('mười');
    if (ones === 5) parts.push('lăm');
    else if (ones > 0) parts.push(ONES[ones]);
  } else if (ones > 0) {
    if (hundreds > 0 || fullPrefix) parts.push('lẻ');
    parts.push(ONES[ones]);
  }
  return parts.join(' ');
}

/**
 * Converts a non-negative decimal string into Vietnamese statutory words using BigInt.
 */
export function amountInWordsVi(raw: string | null | undefined): string {
  if (!raw) return 'Không đồng chẵn';
  const trimmed = raw.trim().replace(/,/g, '');
  const isNegative = trimmed.startsWith('-');
  const intStr = trimmed.split('.')[0].replace(/^-/, '') || '0';
  if (!/^\d+$/.test(intStr)) return 'Không đồng chẵn';
  let value = BigInt(intStr);
  if (value === 0n) return 'Không đồng chẵn';

  const groups: number[] = [];
  while (value > 0n) {
    groups.push(Number(value % 1000n));
    value /= 1000n;
  }

  const words: string[] = [];
  for (let i = groups.length - 1; i >= 0; i -= 1) {
    const g = groups[i];
    if (g === 0) continue;
    const fullPrefix = i < groups.length - 1;
    const chunk = readThreeDigits(g, fullPrefix);
    const unit = UNITS[i] ?? '';
    words.push(unit ? `${chunk} ${unit}` : chunk);
  }
  const body = `${words.join(' ').trim()} đồng chẵn`;
  const sentence = isNegative ? `âm ${body}` : body;
  return sentence.charAt(0).toUpperCase() + sentence.slice(1);
}
