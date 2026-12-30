import type {
  ClearDebtItemDto,
  OpenInvoiceDto,
  PartnerAgingRowDto,
  PartnerBalanceDto,
  UnappliedCreditDto,
} from '../../api/client';
import { formatScaledDecimal, parseDecimalScaled } from '../gl/VoucherFormPage';

export interface CustomerSummaryLike {
  id: number;
  code: string;
  name: string;
  tax_code?: string | null;
}

export interface ArKpiSummary {
  totalReceivable: string;
  current0To30: string;
  overdueOver30: string;
  unappliedCredits: string;
}

export interface CustomerArRow {
  _rowKey: string;
  partnerId: number;
  code: string;
  name: string;
  taxCode: string | null;
  bucket0To30: string;
  overdueOver30: string;
  unappliedCredits: string;
  netBalance: string;
}

export interface OpenInvoiceRow {
  _rowKey: string;
  voucherId: number;
  voucherNumber: string;
  postingDate: string;
  partnerId: number;
  partnerCode: string;
  partnerName: string;
  currencyCode: string;
  originalAmount: string;
  allocatedAmount: string;
  openAmount: string;
  openForeignAmount: string | null;
}

export interface SettlementDraft {
  mode: 'AR_RECEIPT' | 'AP_PAYMENT';
  partnerId: number;
  invoiceId?: number;
  currencyCode?: 'VND' | 'USD' | 'EUR' | 'JPY';
  amount?: string;
}

export type ArReceiptDraft = SettlementDraft;
export type PartnerArApRow = CustomerArRow;

function safeParseScaled(raw?: string | null): bigint {
  const s = (raw ?? '0').trim();
  if (!s || s.startsWith('-')) return 0n;
  return parseDecimalScaled(s) ?? 0n;
}

/** Converts a non-negative scaled `BigInt` (10,000 scale) into a raw ASCII decimal string. */
export function scaledToRawDecimal(scaled: bigint): string {
  if (scaled <= 0n) return '0';
  const intVal = scaled / 10_000n;
  const fracVal = scaled % 10_000n;
  if (fracVal === 0n) {
    return intVal.toString();
  }
  const fracTrimmed = fracVal.toString().padStart(4, '0').replace(/0+$/, '');
  return `${intVal.toString()}.${fracTrimmed}`;
}

/** Computes AR KPI totals from aging rows using exact `BigInt` arithmetic. */
export function computeArKpiSummary(partners: PartnerAgingRowDto[]): ArKpiSummary {
  let totalScaled = 0n;
  let currentScaled = 0n;
  let overdueScaled = 0n;
  let unappliedScaled = 0n;

  for (const row of partners) {
    const b0 = safeParseScaled(row.bucket_0_30);
    const b31 = safeParseScaled(row.bucket_31_60);
    const b61 = safeParseScaled(row.bucket_61_90);
    const b90 = safeParseScaled(row.bucket_over_90);
    const unapplied = safeParseScaled(row.unapplied_credits);

    currentScaled += b0;
    overdueScaled += b31 + b61 + b90;
    totalScaled += b0 + b31 + b61 + b90;
    unappliedScaled += unapplied;
  }

  return {
    totalReceivable: scaledToRawDecimal(totalScaled),
    current0To30: scaledToRawDecimal(currentScaled),
    overdueOver30: scaledToRawDecimal(overdueScaled),
    unappliedCredits: scaledToRawDecimal(unappliedScaled),
  };
}

/** Builds merged partner AR/AP rows for CUSTOMER (131) or SUPPLIER (331). */
export function buildPartnerArApRows(
  summaryList: PartnerBalanceDto[],
  agingPartners: PartnerAgingRowDto[],
  partners: CustomerSummaryLike[],
  fallbackPrefix: 'KH' | 'NCC',
): PartnerArApRow[] {
  const partnerById = new Map(partners.map((c) => [c.id, c]));
  const agingById = new Map(agingPartners.map((a) => [a.partner_id, a]));
  const summaryById = new Map(summaryList.map((s) => [s.id, s]));

  const allIds = new Set<number>([
    ...summaryList.map((s) => s.id),
    ...agingPartners.map((a) => a.partner_id),
  ]);

  const rows: PartnerArApRow[] = [];
  for (const partnerId of allIds) {
    const summary = summaryById.get(partnerId);
    const aging = agingById.get(partnerId);
    const partner = partnerById.get(partnerId);

    const b0 = safeParseScaled(aging?.bucket_0_30);
    const overdue =
      safeParseScaled(aging?.bucket_31_60) +
      safeParseScaled(aging?.bucket_61_90) +
      safeParseScaled(aging?.bucket_over_90);

    rows.push({
      _rowKey: `${fallbackPrefix.toLowerCase()}-${partnerId}`,
      partnerId,
      code: summary?.code ?? partner?.code ?? `${fallbackPrefix}-${partnerId}`,
      name:
        summary?.name ??
        partner?.name ??
        `${fallbackPrefix === 'KH' ? 'Khách hàng' : 'Nhà cung cấp'} #${partnerId}`,
      taxCode: summary?.tax_code ?? partner?.tax_code ?? null,
      bucket0To30: aging ? scaledToRawDecimal(b0) : '0',
      overdueOver30: aging ? scaledToRawDecimal(overdue) : '0',
      unappliedCredits: aging?.unapplied_credits ?? '0',
      netBalance: aging?.net_balance ?? summary?.balance ?? '0',
    });
  }

  return rows.sort((a, b) => a.code.localeCompare(b.code));
}

/** Builds merged customer AR rows from summary balances, aging buckets, and MDM customers. */
export function buildCustomerArRows(
  summaryAr: PartnerBalanceDto[],
  agingPartners: PartnerAgingRowDto[],
  customers: CustomerSummaryLike[],
): CustomerArRow[] {
  return buildPartnerArApRows(summaryAr, agingPartners, customers, 'KH');
}

/** Enriches open invoices with partner code/name and precomputed `_rowKey`. */
export function buildOpenInvoiceRows(
  invoices: OpenInvoiceDto[],
  customers: CustomerSummaryLike[],
  fallbackPrefix: 'KH' | 'NCC' = 'KH',
): OpenInvoiceRow[] {
  const customerById = new Map(customers.map((c) => [c.id, c]));
  return invoices.map((inv) => {
    const c = customerById.get(inv.partner_id);
    return {
      _rowKey: `inv-${inv.voucher_id}`,
      voucherId: inv.voucher_id,
      voucherNumber: inv.voucher_number,
      postingDate: inv.posting_date,
      partnerId: inv.partner_id,
      partnerCode: c?.code ?? `${fallbackPrefix}-${inv.partner_id}`,
      partnerName:
        c?.name ?? `${fallbackPrefix === 'KH' ? 'Khách hàng' : 'Nhà cung cấp'} #${inv.partner_id}`,
      currencyCode: (inv.currency_code || 'VND').toUpperCase(),
      originalAmount: inv.original_amount,
      allocatedAmount: inv.allocated_amount,
      openAmount: inv.open_amount,
      openForeignAmount: inv.open_foreign_amount ?? null,
    };
  });
}

/**
 * Distributes `receiptAmountRaw` across `openInvoices` matching `currencyCode`
 * in chronological FIFO order (`posting_date ASC`, then `voucher_id ASC`).
 */
export function computeFifoAllocations(
  receiptAmountRaw: string,
  openInvoices: OpenInvoiceDto[],
  currencyCode: string,
): Record<number, string> {
  let remaining = safeParseScaled(receiptAmountRaw);
  if (remaining <= 0n) {
    return {};
  }

  const targetCurrency = currencyCode.toUpperCase();
  const eligible = [...openInvoices]
    .filter((inv) => (inv.currency_code || 'VND').toUpperCase() === targetCurrency)
    .sort((a, b) => {
      const dateCmp = a.posting_date.localeCompare(b.posting_date);
      return dateCmp !== 0 ? dateCmp : a.voucher_id - b.voucher_id;
    });

  const result: Record<number, string> = {};
  for (const inv of eligible) {
    if (remaining <= 0n) break;
    const rawOpen =
      targetCurrency === 'VND'
        ? inv.open_amount
        : (inv.open_foreign_amount ?? inv.open_amount);
    const openScaled = safeParseScaled(rawOpen);
    if (openScaled <= 0n) continue;

    const alloc = remaining < openScaled ? remaining : openScaled;
    result[inv.voucher_id] = scaledToRawDecimal(alloc);
    remaining -= alloc;
  }

  return result;
}

export function formatRawDecimalVnd(raw?: string | null): string {
  const s = (raw ?? '0').trim();
  if (s.startsWith('-')) {
    const absScaled = safeParseScaled(s.slice(1));
    return `-${formatScaledDecimal(absScaled)}`;
  }
  return formatScaledDecimal(safeParseScaled(s));
}

/**
 * Pairs unapplied `DECREASE` credits with open `INCREASE` invoices in FIFO chronological order
 * using exact `BigInt` arithmetic (zero floats).
 */
export function computeClearingPairsFifo(
  credits: UnappliedCreditDto[],
  invoices: OpenInvoiceDto[],
  currencyCode: string,
): ClearDebtItemDto[] {
  const targetCurrency = currencyCode.toUpperCase();
  const sortedCredits = [...credits]
    .filter((c) => (c.currency_code || 'VND').toUpperCase() === targetCurrency)
    .sort((a, b) => {
      const cmp = a.posting_date.localeCompare(b.posting_date);
      return cmp !== 0 ? cmp : a.voucher_id - b.voucher_id;
    })
    .map((c) => ({
      id: c.voucher_id,
      rem: safeParseScaled(
        targetCurrency === 'VND' ? c.unapplied_amount : (c.unapplied_foreign_amount ?? c.unapplied_amount),
      ),
    }))
    .filter((c) => c.rem > 0n);

  const sortedInvoices = [...invoices]
    .filter((inv) => (inv.currency_code || 'VND').toUpperCase() === targetCurrency)
    .sort((a, b) => {
      const cmp = a.posting_date.localeCompare(b.posting_date);
      return cmp !== 0 ? cmp : a.voucher_id - b.voucher_id;
    })
    .map((inv) => ({
      id: inv.voucher_id,
      rem: safeParseScaled(
        targetCurrency === 'VND' ? inv.open_amount : (inv.open_foreign_amount ?? inv.open_amount),
      ),
    }))
    .filter((inv) => inv.rem > 0n);

  const pairs: ClearDebtItemDto[] = [];
  let ci = 0;
  let ii = 0;

  while (ci < sortedCredits.length && ii < sortedInvoices.length) {
    const credit = sortedCredits[ci];
    const invoice = sortedInvoices[ii];
    const clearAmt = credit.rem < invoice.rem ? credit.rem : invoice.rem;
    if (clearAmt > 0n) {
      const raw = scaledToRawDecimal(clearAmt);
      pairs.push({
        settlement_voucher_id: credit.id,
        invoice_voucher_id: invoice.id,
        amount: raw,
        ...(targetCurrency !== 'VND' ? { foreign_amount: raw } : {}),
      });
      credit.rem -= clearAmt;
      invoice.rem -= clearAmt;
    }
    if (credit.rem === 0n) ci++;
    if (invoice.rem === 0n) ii++;
  }

  return pairs;
}

export function normalizeSupportedCurrency(raw?: string | null): 'VND' | 'USD' | 'EUR' | 'JPY' {
  const upper = (raw || 'VND').toUpperCase();
  if (upper === 'USD' || upper === 'EUR' || upper === 'JPY') {
    return upper;
  }
  return 'VND';
}
