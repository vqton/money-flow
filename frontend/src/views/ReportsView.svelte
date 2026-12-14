<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import type { B01DnDto, B02DnDto } from '../api/types.gen';
  import { t } from '../lib/i18n.svelte';
  import { printStatutoryForm } from '../lib/printTemplates';

  interface Props {
    token: string;
    companyId: string;
    onError: (msg: string) => void;
  }

  let { token, companyId, onError }: Props = $props();

  let period = $state('2026-12');
  let reportType = $state<'b01' | 'b02' | 'tb'>('b01');
  let b01 = $state<B01DnDto | null>(null);
  let b02 = $state<B02DnDto | null>(null);

  async function load() {
    onError('');
    try {
      const [r1, r2] = await Promise.all([
        apiRequest<B01DnDto>(`/api/v1/reports/b01-dn?period=${encodeURIComponent(period)}`, { token, companyId }),
        apiRequest<B02DnDto>(`/api/v1/reports/b02-dn?period=${encodeURIComponent(period)}`, { token, companyId }),
      ]);
      b01 = r1;
      b02 = r2;
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Failed to load reports');
    }
  }

  function exportCsv() {
    const rows = [
      ['Report', 'Metric', 'Amount'],
      ['B01-DN', 'Total Assets', String(b01?.total_assets ?? 0)],
      ['B01-DN', 'Total Liabilities & Equity', String(b01?.total_liabilities_and_equity ?? 0)],
      ['B02-DN', 'Total Revenue', String(b02?.total_revenue ?? 0)],
      ['B02-DN', 'Total Expense', String(b02?.total_expense ?? 0)],
      ['B02-DN', 'Net Profit', String(b02?.net_profit ?? 0)],
    ];
    const csv = rows.map((r) => r.join(',')).join('\n');
    const blob = new Blob([csv], { type: 'text/csv;charset=utf-8;' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `reports-${companyId || 'company'}-${period}.csv`;
    a.click();
    URL.revokeObjectURL(url);
  }
</script>

<section>
  <h2 style="margin-top: 0;">{t('reportsTitle')}</h2>

  <div style="display: flex; gap: 0.5rem; align-items: center; margin-bottom: 1rem; flex-wrap: wrap;">
    <input bind:value={period} placeholder="2026-12" style="width: 110px;" />
    <select bind:value={reportType}>
      <option value="b01">B 01-DN (Statement of Financial Position)</option>
      <option value="b02">B 02-DN (Income Statement)</option>
      <option value="tb">Trial Balance (Bảng cân đối phát sinh)</option>
    </select>
    <button onclick={load}>{t('loadReports')}</button>
    <button onclick={exportCsv}>{t('exportCsv')}</button>
    <button onclick={() => printStatutoryForm(`Báo cáo ${reportType.toUpperCase()} (${period})`, companyId, `<p>Tổng tài sản: ${b01?.total_assets ?? 0}</p><p>Lợi nhuận thuần: ${b02?.net_profit ?? 0}</p>`)}>{t('printReport')}</button>
  </div>

  {#if reportType === 'b01' && b01}
    <table border="1" cellpadding="6" style="border-collapse: collapse; min-width: 420px;">
      <thead><tr><th>B 01-DN</th><th>Amount (VND)</th></tr></thead>
      <tbody>
        <tr><td>Total Assets</td><td style="text-align: right;">{b01.total_assets}</td></tr>
        <tr><td>Total Liabilities &amp; Equity</td><td style="text-align: right;">{b01.total_liabilities_and_equity}</td></tr>
      </tbody>
    </table>
  {:else if reportType === 'b02' && b02}
    <table border="1" cellpadding="6" style="border-collapse: collapse; min-width: 420px;">
      <thead><tr><th>B 02-DN</th><th>Amount (VND)</th></tr></thead>
      <tbody>
        <tr><td>Total Revenue</td><td style="text-align: right;">{b02.total_revenue}</td></tr>
        <tr><td>Total Expense</td><td style="text-align: right;">{b02.total_expense}</td></tr>
        <tr><td><strong>Net Profit</strong></td><td style="text-align: right;"><strong>{b02.net_profit}</strong></td></tr>
      </tbody>
    </table>
  {:else}
    <p style="color: #64748b;">Select period and click "{t('loadReports')}".</p>
  {/if}
</section>
