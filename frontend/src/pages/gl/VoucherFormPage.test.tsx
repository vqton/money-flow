import { afterEach, describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  VoucherFormPage,
  buildLinesFromParsedEInvoice,
  resolvePostingPeriodStatus,
  validateVoucherLines,
} from './VoucherFormPage';

describe('validateVoucherLines (exact BigInt NUMERIC(18,4))', () => {
  it('accepts exact 0.1 + 0.2 = 0.3 without binary float drift', () => {
    const res = validateVoucherLines([
      { key: '1', accountCode: '642', debit: '0.1', credit: '0' },
      { key: '2', accountCode: '642', debit: '0.2', credit: '0' },
      { key: '3', accountCode: '1111', debit: '0', credit: '0.3' },
    ]);
    expect(res.valid).toBe(true);
    expect(res.totalDebit).toBe('0,3');
    expect(res.totalCredit).toBe('0,3');
  });

  it('rejects one smallest-supported-unit (0.0001) imbalance', () => {
    const res = validateVoucherLines([
      { key: '1', accountCode: '642', debit: '100.0001', credit: '0' },
      { key: '2', accountCode: '1111', debit: '0', credit: '100.0000' },
    ]);
    expect(res.valid).toBe(false);
  });

  it('accepts large valid VND amount and maximum NUMERIC(18,4) amount', () => {
    const large = validateVoucherLines([
      { key: '1', accountCode: '642', debit: '15000000000000', credit: '0' },
      { key: '2', accountCode: '1111', debit: '0', credit: '15000000000000' },
    ]);
    expect(large.valid).toBe(true);
    expect(large.totalDebit).toBe('15.000.000.000.000');

    const maxSupported = validateVoucherLines([
      { key: '1', accountCode: '642', debit: '99999999999999.9999', credit: '0' },
      { key: '2', accountCode: '1111', debit: '0', credit: '99999999999999.9999' },
    ]);
    expect(maxSupported.valid).toBe(true);
  });

  it('rejects value beyond maximum NUMERIC(18,4) and >4 fractional digits', () => {
    const beyondMax = validateVoucherLines([
      { key: '1', accountCode: '642', debit: '100000000000000', credit: '0' },
      { key: '2', accountCode: '1111', debit: '0', credit: '100000000000000' },
    ]);
    expect(beyondMax.valid).toBe(false);

    const tooManyDecimals = validateVoucherLines([
      { key: '1', accountCode: '642', debit: '10.12345', credit: '0' },
      { key: '2', accountCode: '1111', debit: '0', credit: '10.12345' },
    ]);
    expect(tooManyDecimals.valid).toBe(false);
  });

  it('rejects empty, invalid decimal, negative, and zero-zero lines', () => {
    expect(validateVoucherLines([]).valid).toBe(false);
    expect(
      validateVoucherLines([
        { key: '1', accountCode: '642', debit: '', credit: '0' },
        { key: '2', accountCode: '1111', debit: '0', credit: '100' },
      ]).valid,
    ).toBe(false);
    expect(
      validateVoucherLines([
        { key: '1', accountCode: '642', debit: '1e5', credit: '0' },
        { key: '2', accountCode: '1111', debit: '0', credit: '100000' },
      ]).valid,
    ).toBe(false);
    expect(
      validateVoucherLines([
        { key: '1', accountCode: '642', debit: '-100', credit: '0' },
        { key: '2', accountCode: '1111', debit: '0', credit: '-100' },
      ]).valid,
    ).toBe(false);
    expect(
      validateVoucherLines([
        { key: '1', accountCode: '642', debit: '0', credit: '0' },
        { key: '2', accountCode: '1111', debit: '0', credit: '0' },
      ]).valid,
    ).toBe(false);
  });
});

describe('resolvePostingPeriodStatus & VoucherFormPage period-lock UI', () => {
  const periods = [
    { period_code: '2026-11', start_date: '2026-11-01', end_date: '2026-11-30', is_closed: true },
    { period_code: '2026-12', start_date: '2026-12-01', end_date: '2026-12-31', is_closed: false },
  ];

  it('resolves open, closed, unmatched, and invalid dates', () => {
    expect(resolvePostingPeriodStatus('2026-12-15', periods)).toEqual({
      state: 'OPEN',
      periodCode: '2026-12',
    });
    expect(resolvePostingPeriodStatus('2026-11-15', periods)).toEqual({
      state: 'CLOSED',
      periodCode: '2026-11',
    });
    expect(resolvePostingPeriodStatus('2027-01-10', periods)).toEqual({
      state: 'UNMATCHED',
    });
    expect(resolvePostingPeriodStatus('invalid', periods)).toEqual({
      state: 'INVALID_DATE',
    });
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('renders unmatched warning when default date has no matching period', () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date('2026-12-21T04:00:00Z'));
    const qc = new QueryClient();
    const html = renderToStaticMarkup(
      <QueryClientProvider client={qc}>
        <VoucherFormPage periods={[periods[0]]} onCancel={() => {}} onSaved={() => {}} />
      </QueryClientProvider>,
    );
    expect(html).toContain('Không có kỳ kế toán nào bao phủ ngày hạch toán');
    expect(html).toContain('Nạp từ XML HĐĐT');
    expect(html).toContain('1. Hạch toán Nợ / Có');
    expect(html).toContain('2. Hóa đơn GTGT');
  });

  it('builds balanced Dr/Cr lines from parsed INPUT and OUTPUT e-invoice XML', () => {
    const baseParsed = {
      invoice_serial: '1C26TAA',
      invoice_no: '0000123',
      invoice_date: '2026-12-15',
      currency_code: 'VND',
      seller: { tax_code: '0301234567', name: 'NCC A', address: '' },
      buyer: { tax_code: '0109998888', name: 'Minh Tam', address: '' },
      partner_matched: false,
      matched_partner_id: null,
      matched_partner_name: null,
      duplicate_voucher_id: null,
      duplicate_voucher_number: null,
      lines: [],
      total_net: '10000000',
      total_vat: '1000000',
      total_gross: '11000000',
    };

    const inLines = buildLinesFromParsedEInvoice({ ...baseParsed, mode: 'INPUT' }, 'TT133_2016');
    expect(inLines.map((l) => l.accountCode)).toEqual(['6422', '1331', '331']);
    expect(validateVoucherLines(inLines).valid).toBe(true);
    expect(validateVoucherLines(inLines).totalDebit).toBe('11.000.000');

    const outLines = buildLinesFromParsedEInvoice({ ...baseParsed, mode: 'OUTPUT' }, 'TT99_2025');
    expect(outLines.map((l) => l.accountCode)).toEqual(['131', '5111', '3331']);
    expect(validateVoucherLines(outLines).valid).toBe(true);
  });

  it('renders closed-period alert and error alert from seeded QueryClient state', () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date('2026-11-15T04:00:00Z'));
    const qc = new QueryClient();
    qc.setQueryData(['accounting', 'company'], { regime_code: 'TT133_2016' });
    qc.setQueryData(['accounting', 'accounts'], [
      {
        account_code: '111',
        name_vi: 'Tiền mặt',
        name_en: '',
        normal_balance: 'DEBIT',
        parent_code: null,
        account_level: 1,
        is_detail: false,
        is_debt_account: false,
        is_fx_tracked: false,
        is_system: true,
        is_active: true,
      },
      {
        account_code: '1111',
        name_vi: 'Tiền Việt Nam',
        name_en: '',
        normal_balance: 'DEBIT',
        parent_code: '111',
        account_level: 2,
        is_detail: true,
        is_debt_account: false,
        is_fx_tracked: false,
        is_system: true,
        is_active: true,
      },
    ]);

    const html = renderToStaticMarkup(
      <QueryClientProvider client={qc}>
        <VoucherFormPage periods={periods} onCancel={() => {}} onSaved={() => {}} />
      </QueryClientProvider>,
    );
    expect(html).toContain('TT133/2016');
    expect(html).toContain('Kỳ 2026-11: Đã khóa');
    expect(html).toContain('không thể ghi sổ chứng từ');
  });
});
