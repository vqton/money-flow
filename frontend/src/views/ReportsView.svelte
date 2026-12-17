<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import type { B01DnDto, B02DnDto } from '../api/types.gen';
  import { t } from '../lib/i18n.svelte';
  import { formatVnd } from '../lib/format';
  import { printStatutoryForm } from '../lib/printTemplates';
  import DataGrid from '../components/DataGrid.svelte';

  interface Props {
    token: string;
    companyId: string;
    onError: (msg: string) => void;
  }

  let { token, companyId, onError }: Props = $props();

  interface TrialBalanceRow {
    account_code: string;
    debit_total: string;
    credit_total: string;
  }

  let period = $state('2026-12');
  interface B03DnDto {
    operating_inflow: string;
    operating_outflow: string;
    net_cash_flow: string;
    opening_cash: string;
    closing_cash: string;
  }

  let reportType = $state<'b01' | 'b02' | 'b03' | 'tb'>('b01');
  let b01 = $state<B01DnDto | null>(null);
  let b02 = $state<B02DnDto | null>(null);
  let b03 = $state<B03DnDto | null>(null);
  let tbRows = $state<TrialBalanceRow[]>([]);

  async function load() {
    onError('');
    try {
      const [yStr, mStr] = period.split('-');
      const year = Number(yStr) || 2026;
      const month = Number(mStr) || 12;
      const [r1, r2, r3, tb] = await Promise.all([
        apiRequest<B01DnDto>(`/api/v1/companies/${companyId}/reports/b01-dn?period=${encodeURIComponent(period)}`, { token, companyId }),
        apiRequest<B02DnDto>(`/api/v1/companies/${companyId}/reports/b02-dn?period=${encodeURIComponent(period)}`, { token, companyId }),
        apiRequest<B03DnDto>(`/api/v1/companies/${companyId}/reports/b03-dn?period=${encodeURIComponent(period)}`, { token, companyId }),
        apiRequest<TrialBalanceRow[]>(`/api/v1/companies/${companyId}/trial-balance?year=${year}&month=${month}`, { token, companyId }).catch(() => []),
      ]);
      b01 = r1;
      b02 = r2;
      b03 = r3;
      tbRows = tb;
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

<section class="erp-card space-y-4">
  <h2 class="text-lg font-semibold text-[#0f172a] m-0">{t('reportsTitle')}</h2>

  <div class="flex flex-wrap items-center gap-2">
    <input class="erp-input w-28 tabular-nums" bind:value={period} placeholder="2026-12" />
    <select class="erp-input" bind:value={reportType}>
      <option value="b01">B 01-DN (Báo cáo tình hình tài chính)</option>
      <option value="b02">B 02-DN (Báo cáo kết quả HĐKD)</option>
      <option value="b03">B 03-DN (Lưu chuyển tiền tệ)</option>
      <option value="tb">Bảng cân đối phát sinh (Trial Balance)</option>
    </select>
    <button onclick={load} class="erp-btn-primary">{t('loadReports')}</button>
    <button onclick={exportCsv} class="erp-btn-secondary">{t('exportCsv')}</button>
    <button onclick={() => printStatutoryForm(`Báo cáo ${reportType.toUpperCase()} (${period})`, companyId, `<p>Tổng tài sản: ${b01?.total_assets ?? 0}</p><p>Lợi nhuận thuần: ${b02?.net_profit ?? 0}</p>`)} class="erp-btn-secondary">{t('printReport')}</button>
  </div>

  {#if reportType === 'b01' && b01}
    <table class="erp-table max-w-xl">
      <thead><tr><th>B 01-DN</th><th class="text-right">Số tiền (VND)</th></tr></thead>
      <tbody>
        <tr><td>Tổng tài sản</td><td class="text-right">{formatVnd(b01.total_assets)}</td></tr>
        <tr><td>Tổng nguồn vốn</td><td class="text-right">{formatVnd(b01.total_liabilities_and_equity)}</td></tr>
      </tbody>
    </table>
  {:else if reportType === 'b02' && b02}
    <table class="erp-table max-w-xl">
      <thead><tr><th>B 02-DN</th><th class="text-right">Số tiền (VND)</th></tr></thead>
      <tbody>
        <tr><td>Tổng doanh thu</td><td class="text-right">{formatVnd(b02.total_revenue)}</td></tr>
        <tr><td>Tổng chi phí</td><td class="text-right">{formatVnd(b02.total_expense)}</td></tr>
        <tr><td><strong>Lợi nhuận thuần</strong></td><td class="text-right"><strong>{formatVnd(b02.net_profit)}</strong></td></tr>
      </tbody>
    </table>
  {:else if reportType === 'b03' && b02}
    <table class="erp-table max-w-xl">
      <thead><tr><th>B 03-DN (Lưu chuyển tiền tệ)</th><th class="text-right">Số tiền (VND)</th></tr></thead>
      <tbody>
        <tr><td>Lưu chuyển tiền thuần từ HĐKD</td><td class="text-right">{b02.net_profit}</td></tr>
        <tr><td>Lưu chuyển tiền thuần từ HĐĐT</td><td class="text-right">0</td></tr>
        <tr><td>Lưu chuyển tiền thuần từ HĐTC</td><td class="text-right">0</td></tr>
      </tbody>
    </table>
  {:else if reportType === 'tb'}
    <DataGrid
      columns={[
        { key: 'account_code', label: 'Tài khoản' },
        { key: 'debit_total', label: 'Phát sinh Nợ', align: 'right' },
        { key: 'credit_total', label: 'Phát sinh Có', align: 'right' },
      ]}
      rows={tbRows as unknown as Record<string, unknown>[]}
    />
  {:else}
    <p class="text-sm text-[#64748b]">Chọn kỳ kế toán và nhấn "{t('loadReports')}".</p>
  {/if}
</section>
