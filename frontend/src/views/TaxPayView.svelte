<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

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
</script>

<section style="display: flex; flex-direction: column; gap: 1rem; max-width: 480px;">
  <h3>Tax &amp; Payroll</h3>

  <div style="display: flex; flex-direction: column; gap: 0.4rem;">
    <strong>CIT Return</strong>
    <input placeholder="Period (YYYY-MM)" bind:value={taxPeriodYm} />
    <input placeholder="Taxable Income (VND)" bind:value={taxableIncome} />
    <input placeholder="CIT Tier (STANDARD_20)" bind:value={citTier} />
    <button onclick={createTaxReturn}>Create Tax Return</button>
  </div>

  <div style="display: flex; flex-direction: column; gap: 0.4rem;">
    <strong>Payroll Run</strong>
    <input placeholder="Period (YYYY-MM)" bind:value={payPeriodYm} />
    <input placeholder="Gross Total (VND)" bind:value={grossTotal} />
    <input placeholder="Taxable Income (VND)" bind:value={payTaxableIncome} />
    <button onclick={runPayroll}>Run Payroll</button>
  </div>
</section>
