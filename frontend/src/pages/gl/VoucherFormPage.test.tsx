import { describe, expect, it } from 'vitest';
import { validateVoucherLines } from './VoucherFormPage';

describe('validateVoucherLines', () => {
  it('accepts valid balanced voucher lines', () => {
    const res = validateVoucherLines([
      { key: '1', description: 'Chi phí', debitAccount: '6421', creditAccount: '1111', amount: 2_000_000 },
    ]);
    expect(res.valid).toBe(true);
    expect(res.totalAmount).toBe(2_000_000);
  });

  it('rejects empty or zero-amount lines', () => {
    expect(validateVoucherLines([]).valid).toBe(false);
    expect(
      validateVoucherLines([
        { key: '1', description: 'Zero', debitAccount: '6421', creditAccount: '1111', amount: 0 },
      ]).valid,
    ).toBe(false);
  });
});
