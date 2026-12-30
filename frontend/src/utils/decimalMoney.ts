/**
 * Zero-float scaled BigInt helpers for NUMERIC(18,4) monetary amounts, quantities, and FX rates.
 * Never converts monetary totals through IEEE-754 JS `number`.
 */

const SCALE = 10_000n;
const DECIMAL_PATTERN = /^\d{1,14}(\.\d{1,4})?$/;

/** Validates a non-negative decimal string matching `NUMERIC(18,4)`. */
export function isValidDecimalInput(raw: string): boolean {
  const s = raw.trim();
  return s === '' || DECIMAL_PATTERN.test(s);
}

/** Parses a non-negative decimal string into a `10^4` scaled `bigint` (`0n` for empty/invalid). */
export function parseScaled4(raw: string | undefined | null): bigint {
  if (!raw) return 0n;
  const s = raw.trim();
  if (!DECIMAL_PATTERN.test(s)) return 0n;
  const [intPart, fracPart = ''] = s.split('.');
  const paddedFrac = (fracPart + '0000').slice(0, 4);
  return BigInt(intPart) * SCALE + BigInt(paddedFrac);
}

/** Parses a signed decimal string (optional leading `-`) into a `10^4` scaled `bigint`. */
export function parseSignedScaled4(raw: string | undefined | null): bigint {
  if (!raw) return 0n;
  const s = raw.trim();
  if (s.startsWith('-')) {
    return -parseScaled4(s.slice(1));
  }
  return parseScaled4(s);
}

/** Formats a `10^4` scaled `bigint` into a `vi-VN` readable string (e.g., `30.000.000`). */
export function formatScaled4(scaled: bigint): string {
  const neg = scaled < 0n;
  const abs = neg ? -scaled : scaled;
  const intPart = abs / SCALE;
  const fracPart = abs % SCALE;
  const intFormatted = intPart.toString().replace(/\B(?=(\d{3})+(?!\d))/g, '.');
  if (fracPart === 0n) {
    return neg ? `-${intFormatted}` : intFormatted;
  }
  const fracTrimmed = fracPart.toString().padStart(4, '0').replace(/0+$/, '');
  return `${neg ? '-' : ''}${intFormatted},${fracTrimmed}`;
}

/**
 * Computes VND integer string `round(foreignAmount * exchangeRate, 0)` using scaled BigInt.
 * Both inputs are `10^4` scaled (`10^8` product -> rounded to nearest `10^8`).
 */
export function computeFxVndString(foreignAmount: string, exchangeRate: string): string {
  const fc = parseScaled4(foreignAmount);
  const rate = parseScaled4(exchangeRate);
  if (fc <= 0n || rate <= 0n) return '0';
  const denom = SCALE * SCALE; // 10^8
  const prod = fc * rate;
  const rounded = (prod + denom / 2n) / denom;
  return rounded.toString();
}

/** Mirrors backend `is_control_opening_account` (`131*`, `331*`, `151`–`153`, `155`–`158`; excludes `154`). */
export function isControlOpeningAccount(code: string): boolean {
  const c = code.trim();
  return (
    c.startsWith('131') ||
    c.startsWith('331') ||
    c.startsWith('151') ||
    c.startsWith('152') ||
    c.startsWith('153') ||
    c.startsWith('155') ||
    c.startsWith('156') ||
    c.startsWith('157') ||
    c.startsWith('158')
  );
}
