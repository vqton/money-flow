const DIGITS = ['không', 'một', 'hai', 'ba', 'bốn', 'năm', 'sáu', 'bảy', 'tám', 'chín'];
const SCALES = ['', 'nghìn', 'triệu', 'tỷ', 'nghìn tỷ', 'triệu tỷ'];

function readThreeDigits(num: number, readZeroHundred: boolean): string {
  const hundreds = Math.floor(num / 100);
  const tens = Math.floor((num / 10) % 10);
  const ones = num % 10;
  const out: string[] = [];

  if (hundreds > 0 || readZeroHundred) {
    out.push(DIGITS[hundreds], 'trăm');
  }
  if (tens === 0) {
    if (ones > 0 && (hundreds > 0 || readZeroHundred)) out.push('linh');
  } else if (tens === 1) {
    out.push('mười');
  } else {
    out.push(DIGITS[tens], 'mươi');
  }
  if (ones > 0) {
    if (ones === 1 && tens >= 2) out.push('mốt');
    else if (ones === 4 && tens >= 2) out.push('tư');
    else if (ones === 5 && tens >= 1) out.push('lăm');
    else out.push(DIGITS[ones]);
  }
  return out.join(' ');
}

export function vndToWords(amount: number): string {
  const rounded = Math.round(amount);
  if (rounded === 0) return 'Không đồng';
  const neg = rounded < 0;
  let n = Math.abs(rounded);
  const groups: number[] = [];
  while (n > 0) {
    groups.push(n % 1000);
    n = Math.floor(n / 1000);
  }
  const parts: string[] = [];
  for (let i = groups.length - 1; i >= 0; i--) {
    const g = groups[i];
    if (g === 0) continue;
    const words = readThreeDigits(g, i < groups.length - 1);
    const scale = SCALES[i] ?? '';
    parts.push(scale ? `${words} ${scale}` : words);
  }
  const full = `${neg ? 'âm ' : ''}${parts.join(' ')} đồng chẵn`;
  return full.charAt(0).toUpperCase() + full.slice(1);
}
