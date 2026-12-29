/**
 * Formats a Decimal string (or number) for Vietnamese display without
 * relying on floating-point formatting when a string is provided.
 */
export function formatVnd(value: string | number | null | undefined): string {
  if (value === null || value === undefined || value === '') return '0';
  const raw = String(value).trim();
  const negative = raw.startsWith('-');
  const unsigned = negative ? raw.slice(1) : raw;
  const [intPartRaw, fracPartRaw] = unsigned.split('.');
  const intPart = (intPartRaw || '0').replace(/\B(?=(\d{3})+(?!\d))/g, '.');
  const fracTrimmed = fracPartRaw ? fracPartRaw.replace(/0+$/, '') : '';
  const body = fracTrimmed ? `${intPart},${fracTrimmed}` : intPart;
  if (negative && body === '0') return '0';
  return negative ? `-${body}` : body;
}

/**
 * Converts UI period format (`MM/YYYY`) to backend `YYYY-MM`.
 * Leaves values already in `YYYY-MM` unchanged.
 */
export function toPeriodCode(activePeriod: string): string {
  const m = /^(\d{2})\/(\d{4})$/.exec(activePeriod.trim());
  if (m) {
    return `${m[2]}-${m[1]}`;
  }
  return activePeriod.trim();
}

/**
 * Returns the ISO month-end cut-off date (`YYYY-MM-DD`) for `MM/YYYY` or `YYYY-MM`.
 */
export function periodEndDate(activePeriod: string): string {
  const code = toPeriodCode(activePeriod);
  const m = /^(\d{4})-(\d{2})$/.exec(code);
  if (!m) return code;
  const year = Number(m[1]);
  const month = Number(m[2]);
  const lastDay = new Date(Date.UTC(year, month, 0)).getUTCDate();
  return `${m[1]}-${m[2]}-${String(lastDay).padStart(2, '0')}`;
}

/**
 * Extracts a safe error message from an unknown thrown value.
 */
export function getErrorMessage(error: unknown): string {
  if (error instanceof Error && error.message) return error.message;
  return String(error ?? 'Lỗi không xác định');
}

export const DECIMAL_RE = /^\d{1,14}(\.\d{1,4})?$/;

export function makeIdempotencyKey(): string {
  return typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
    ? crypto.randomUUID()
    : `${Date.now()}-${Math.random().toString(16).slice(2)}`;
}

export function isPositiveDecimal(raw: string): boolean {
  const s = raw.trim();
  if (!DECIMAL_RE.test(s)) return false;
  return /[1-9]/.test(s);
}

export function isNonNegativeDecimal(raw: string): boolean {
  const s = raw.trim();
  return DECIMAL_RE.test(s);
}

/** Formats a Decimal string with optional accounting parentheses for negative numbers. */
export function formatReportAmount(
  value: string | number | null | undefined,
  negativeInParens = true,
): string {
  const formatted = formatVnd(value);
  if (negativeInParens && formatted.startsWith('-')) {
    return `(${formatted.slice(1)})`;
  }
  return formatted;
}

/** Returns true when a Decimal string represents zero without floating-point conversion. */
export function isZeroDecimal(value: string | number | null | undefined): boolean {
  if (value === null || value === undefined) return true;
  const s = String(value).trim();
  if (!s) return true;
  return !/[1-9]/.test(s);
}

function parseScaled4(raw: string | null | undefined): bigint {
  const s = (raw ?? '0').trim();
  if (!s) return 0n;
  const neg = s.startsWith('-');
  const body = neg ? s.slice(1) : s;
  const [intPart = '0', fracPart = ''] = body.split('.');
  const cleanInt = intPart.replace(/[^\d]/g, '') || '0';
  const cleanFrac = fracPart.replace(/[^\d]/g, '').padEnd(4, '0').slice(0, 4);
  const scaled = BigInt(cleanInt) * 10000n + BigInt(cleanFrac);
  return neg ? -scaled : scaled;
}

function formatScaled4(val: bigint): string {
  const neg = val < 0n;
  const abs = neg ? -val : val;
  const intPart = abs / 10000n;
  const fracPart = (abs % 10000n).toString().padStart(4, '0');
  const prefix = neg && abs > 0n ? '-' : '';
  return `${prefix}${intPart}.${fracPart}`;
}

/** Exact decimal addition without JS floating-point conversion. */
export function addDecimalStrings(a: string | null | undefined, b: string | null | undefined): string {
  return formatScaled4(parseScaled4(a) + parseScaled4(b));
}

/** Exact decimal subtraction (a - b) without JS floating-point conversion. */
export function subDecimalStrings(a: string | null | undefined, b: string | null | undefined): string {
  return formatScaled4(parseScaled4(a) - parseScaled4(b));
}
