import { describe, expect, it } from 'vitest';
import { isOpeningBalanced } from './OpeningBalancesPage';

describe('OpeningBalancesPage balance check', () => {
  it('returns true when total debit equals total credit', () => {
    expect(
      isOpeningBalanced([
        { debit: 500_000_000, credit: 0 },
        { debit: 500_000_000, credit: 0 },
        { debit: 0, credit: 1_000_000_000 },
      ]),
    ).toBe(true);
  });

  it('returns false when total debit differs from total credit', () => {
    expect(
      isOpeningBalanced([
        { debit: 500_000_000, credit: 0 },
        { debit: 0, credit: 400_000_000 },
      ]),
    ).toBe(false);
  });
});
