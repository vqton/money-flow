<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import { formatVnd } from '../lib/format';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  let taxPeriodYm = $state('2026-01');
  let taxableIncome = $state('100000000');
  let citTier = $state('STANDARD_20');

  let payPeriodYm = $state('2026-01');
  let grossTotal = $state('50000000');
  let payTaxableIncome = $state('40000000');

  async function createTaxReturn() {
    if (!companyId) return;
    onError('');
    try {
      const res = await apiRequest<{ id: number; period_ym: string; tax_payable: string; status: string }>(
        `/api/v1/companies/${companyId}/tax/returns`,
        {
          method: 'POST',
          token,
          companyId,
          body: JSON.stringify({
            period_ym: taxPeriodYm,
            taxable_income: taxableIncome,
            tier: citTier,
          }),
        },
      );
      onStatus(`Tax return #${res.id} (${res.period_ym}): ${res.tax_payable} VND [${res.status}]`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Create tax return failed');
    }
  }

  async function runPayroll() {
    if (!companyId) return;
    onError('');
    try {
      const res = await apiRequest<{
        id: number;
        period_ym: string;
        employee_ins_total: string;
        employer_ins_total: string;
        pit_total: string;
      }>(`/api/v1/companies/${companyId}/pay/runs`, {
        method: 'POST',
        token,
        companyId,
        body: JSON.stringify({
          period_ym: payPeriodYm,
          gross_total: grossTotal,
          taxable_income: payTaxableIncome,
        }),
      });
      onStatus(`Payroll #${res.id} (${res.period_ym}) PIT: ${res.pit_total} VND`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Run payroll failed');
    }
  }

  function exportHtkkXml() {
    const xml = `<?xml version="1.0" encoding="UTF-8"?>\n<HSoThueDTu>\n  <HSoKhaiThue>\n    <TTinChung><MST>${companyId || '0101234567'}</MST><KyKKhai>${taxPeriodYm}</KyKKhai><MaTKhai>01/GTGT</MaTKhai></TTinChung>\n  </HSoKhaiThue>\n</HSoThueDTu>`;
    const blob = new Blob([xml], { type: 'application/xml;charset=utf-8;' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `01_GTGT_${companyId || '0101234567'}_${taxPeriodYm}.xml`;
    a.click();
    URL.revokeObjectURL(url);
  }
</script>

<section class="space-y-4 max-w-2xl">
  <h3 class="text-lg font-semibold text-slate-900 m-0">Tax &amp; Payroll</h3>

  <div class="erp-card flex flex-col gap-3">
    <strong class="text-sm font-semibold text-slate-900">CIT Return</strong>
    <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
      <input class="erp-input tabular-nums" placeholder="Period (YYYY-MM)" bind:value={taxPeriodYm} />
      <input class="erp-input tabular-nums text-right" placeholder="Taxable Income (VND)" value={formatVnd(taxableIncome)} oninput={(e) => (taxableIncome = e.currentTarget.value.replace(/\D/g, '') || '0')} />
      <input class="erp-input" placeholder="CIT Tier (STANDARD_20)" bind:value={citTier} />
    </div>
    <div class="flex flex-wrap gap-2">
      <button onclick={createTaxReturn} class="erp-btn-primary">Create Tax Return</button>
      <button onclick={exportHtkkXml} class="erp-btn-secondary">Xuất XML HTKK (01/GTGT)</button>
    </div>
  </div>

  <div class="erp-card flex flex-col gap-3">
    <strong class="text-sm font-semibold text-slate-900">Payroll Run</strong>
    <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
      <input class="erp-input tabular-nums" placeholder="Period (YYYY-MM)" bind:value={payPeriodYm} />
      <input class="erp-input tabular-nums text-right" placeholder="Gross Total (VND)" value={formatVnd(grossTotal)} oninput={(e) => (grossTotal = e.currentTarget.value.replace(/\D/g, '') || '0')} />
      <input class="erp-input tabular-nums text-right" placeholder="Taxable Income (VND)" value={formatVnd(payTaxableIncome)} oninput={(e) => (payTaxableIncome = e.currentTarget.value.replace(/\D/g, '') || '0')} />
    </div>
    <div>
      <button onclick={runPayroll} class="erp-btn-primary">Run Payroll</button>
    </div>
  </div>
</section>
