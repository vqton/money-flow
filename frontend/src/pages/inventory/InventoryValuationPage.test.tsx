import { describe, expect, it } from 'vitest';
import { computeWeightedAverage } from './InventoryValuationPage';

describe('computeWeightedAverage', () => {
  it('computes weighted average unit cost accurately', () => {
    // 100 * 10,000 + 100 * 12,000 = 2,200,000 / 200 = 11,000
    expect(computeWeightedAverage(100, 1_000_000, 100, 1_200_000)).toBe(11_000);
  });

  it('returns 0 when total quantity is 0', () => {
    expect(computeWeightedAverage(0, 0, 0, 0)).toBe(0);
  });
});
