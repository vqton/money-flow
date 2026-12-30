import { describe, expect, it } from 'vitest';
import type { OpenInvoiceDto, PartnerAgingRowDto, UnappliedCreditDto } from '../../api/client';
import { computeArKpiSummary, computeClearingPairsFifo, computeFifoAllocations } from './arHelpers';

describe('arHelpers BigInt calculations', () => {
  it('computes exact AR KPI totals without floating-point drift', () => {
    const rows: PartnerAgingRowDto[] = [
      {
        partner_id: 1,
        bucket_0_30: '300000000.0000',
        bucket_31_60: '150000000.0000',
        bucket_61_90: '0',
        bucket_over_90: '0',
        unapplied_credits: '10000000.0000',
        net_balance: '440000000.0000',
      },
      {
        partner_id: 2,
        bucket_0_30: '0.1000',
        bucket_31_60: '0.2000',
        bucket_61_90: '0',
        bucket_over_90: '50000000.0000',
        unapplied_credits: '5000000.0000',
        net_balance: '45000000.3000',
      },
    ];

    const kpi = computeArKpiSummary(rows);
    expect(kpi.current0To30).toBe('300000000.1');
    expect(kpi.overdueOver30).toBe('200000000.2');
    expect(kpi.totalReceivable).toBe('500000000.3');
    expect(kpi.unappliedCredits).toBe('15000000');
  });

  it('allocates receipt FIFO by posting_date ascending and stops at receipt amount', () => {
    const invoices: OpenInvoiceDto[] = [
      {
        voucher_id: 12,
        voucher_number: 'BH003',
        partner_id: 1,
        posting_date: '2026-12-20',
        original_amount: '200000000',
        allocated_amount: '0',
        open_amount: '200000000',
        currency_code: 'VND',
      },
      {
        voucher_id: 10,
        voucher_number: 'BH001',
        partner_id: 1,
        posting_date: '2026-11-01',
        original_amount: '100000000',
        allocated_amount: '0',
        open_amount: '100000000',
        currency_code: 'VND',
      },
      {
        voucher_id: 11,
        voucher_number: 'BH002',
        partner_id: 1,
        posting_date: '2026-12-01',
        original_amount: '150000000',
        allocated_amount: '0',
        open_amount: '150000000',
        currency_code: 'VND',
      },
    ];

    const allocs = computeFifoAllocations('220000000', invoices, 'VND');
    expect(allocs).toEqual({
      10: '100000000',
      11: '120000000',
    });
  });

  it('caps FIFO allocation at total open invoices when customer overpays', () => {
    const invoices: OpenInvoiceDto[] = [
      {
        voucher_id: 5,
        voucher_number: 'BH-USD',
        partner_id: 1,
        posting_date: '2026-12-01',
        original_amount: '25000000',
        allocated_amount: '0',
        open_amount: '25000000',
        currency_code: 'USD',
        open_foreign_amount: '1000.50',
      },
    ];

    const allocs = computeFifoAllocations('1500', invoices, 'USD');
    expect(allocs).toEqual({ 5: '1000.5' });
  });

  it('computes FIFO clearing pairs across unapplied credits and open invoices', () => {
    const credits: UnappliedCreditDto[] = [
      {
        voucher_id: 1,
        voucher_number: 'UNC01',
        posting_date: '2026-12-01',
        partner_id: 7,
        original_amount: '100000000',
        allocated_amount: '0',
        unapplied_amount: '100000000',
        currency_code: 'VND',
        exchange_rate: '1',
      },
    ];
    const invoices: OpenInvoiceDto[] = [
      {
        voucher_id: 2,
        voucher_number: 'HD01',
        partner_id: 7,
        posting_date: '2026-12-10',
        original_amount: '60000000',
        allocated_amount: '0',
        open_amount: '60000000',
        currency_code: 'VND',
      },
      {
        voucher_id: 3,
        voucher_number: 'HD02',
        partner_id: 7,
        posting_date: '2026-12-15',
        original_amount: '80000000',
        allocated_amount: '0',
        open_amount: '80000000',
        currency_code: 'VND',
      },
    ];

    expect(computeClearingPairsFifo(credits, invoices, 'VND')).toEqual([
      { settlement_voucher_id: 1, invoice_voucher_id: 2, amount: '60000000' },
      { settlement_voucher_id: 1, invoice_voucher_id: 3, amount: '40000000' },
    ]);
  });
});
