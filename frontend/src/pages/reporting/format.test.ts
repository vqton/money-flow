import { describe, expect, it } from 'vitest';
import {
  addDecimalStrings,
  formatReportAmount,
  formatVnd,
  isZeroDecimal,
  periodEndDate,
  subDecimalStrings,
  toPeriodCode,
} from './format';

describe('reporting format helpers', () => {
  it('formats Decimal strings in Vietnamese locale without float drift', () => {
    expect(formatVnd('88000000.0000')).toBe('88.000.000');
    expect(formatVnd('-1234567.5000')).toBe('-1.234.567,5');
    expect(formatVnd('0.0000')).toBe('0');
    expect(formatVnd('-0.0000')).toBe('0');
    expect(formatVnd(null)).toBe('0');
    expect(formatReportAmount('-39000000.0000', true)).toBe('(39.000.000)');
    expect(formatReportAmount('-39000000.0000', false)).toBe('-39.000.000');
    expect(isZeroDecimal('0.0000')).toBe(true);
    expect(isZeroDecimal('0')).toBe(true);
    expect(isZeroDecimal('0.0001')).toBe(false);
    expect(addDecimalStrings('570000000.1234', '15000000.8766')).toBe('585000001.0000');
    expect(subDecimalStrings('20000000', '25000000')).toBe('-5000000.0000');
  });

  it('converts MM/YYYY to YYYY-MM and month-end date', () => {
    expect(toPeriodCode('12/2026')).toBe('2026-12');
    expect(toPeriodCode('2026-01')).toBe('2026-01');
    expect(periodEndDate('02/2024')).toBe('2024-02-29');
    expect(periodEndDate('12/2026')).toBe('2026-12-31');
  });
});
