<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import { formatVnd } from '../lib/format';
  import { t } from '../lib/i18n.svelte';

  interface Props {
    token: string | null;
    companyId: string;
    online: boolean;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, online, onStatus, onError }: Props = $props();

  let periodYm = $state('2026-12');
  let revenue = $state('150000000');
  let expense = $state('95000000');
  let einvSymbol = $state('1C26TAA');
  let einvNo = $state('0000001');
  let einvAmt = $state('1100000');
  let einvProvider = $state('MISA meInvoice');
  let einvSignMode = $state('USB_TOKEN');

  let checklist = $state([
    { key: 'chkDrafts', done: false },
    { key: 'chkDepr', done: false },
    { key: 'chkCost', done: false },
    { key: 'chkCloseEntries', done: false },
    { key: 'chkLock', done: false },
  ]);

  function toggleStep(idx: number) {
    checklist = checklist.map((c, i) => (i === idx ? { ...c, done: !c.done } : c));
  }

  async function runClose() {
    if (!companyId) return;
    onError('');
    try {
      const r = await apiRequest<{ net_profit_421: string }>(`/api/v1/companies/${companyId}/close/runs`, {
        method: 'POST',
        token,
        companyId,
        body: { period_ym: periodYm, total_revenue: revenue, total_expense: expense },
      });
      onStatus(`Closed ${periodYm}: Net Profit (421) = ${r.net_profit_421} VND`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Close failed');
    }
  }

  async function issueEInvoice() {
    if (!companyId) return;
    onError('');
    try {
      const r = await apiRequest<{ id: number; invoice_no: string }>(`/api/v1/companies/${companyId}/einv/invoices`, {
        method: 'POST',
        token,
        companyId,
        idempotencyKey: crypto.randomUUID(),
        body: {
          symbol: einvSymbol,
          invoice_no: einvNo,
          total_amount: einvAmt,
          idempotency_key: crypto.randomUUID(),
          is_online: online,
        },
      });
      onStatus(`Issued E-Invoice #${r.id} (${r.invoice_no})`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'E-Invoice failed');
    }
  }
</script>

<div class="erp-card mb-4 flex flex-wrap gap-3 items-center">
  <strong class="text-sm font-semibold text-slate-900">E-Invoice Provider:</strong>
  <select class="erp-input" bind:value={einvProvider}>
    <option value="MISA meInvoice">MISA meInvoice</option>
    <option value="VNPT-Invoice">VNPT-Invoice</option>
    <option value="Viettel S-Invoice">Viettel S-Invoice</option>
  </select>
  <select class="erp-input" bind:value={einvSignMode}>
    <option value="USB_TOKEN">USB Token</option>
    <option value="HSM">HSM Cloud</option>
  </select>
</div>

<div class="erp-card mb-4">
  <h3 style="margin-top: 0;">{t('closeChecklist')}</h3>
  <ul style="list-style: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 0.35rem;">
    {#each checklist as item, idx}
      <li style="display: flex; align-items: center; gap: 0.5rem;">
        <input type="checkbox" checked={item.done} onchange={() => toggleStep(idx)} />
        <span>{t(item.key)}</span>
        <small style:color={item.done ? '#15803d' : '#64748b'}>({item.done ? t('done') : t('pending')})</small>
      </li>
    {/each}
  </ul>
</div>

<section style="display: flex; flex-direction: column; gap: 1rem;">
  <h3>Close &amp; E-Invoice</h3>
  <div style="display: flex; gap: 0.5rem;">
    <input placeholder="YYYY-MM" bind:value={periodYm} style="width: 90px;" />
    <input class="erp-input tabular-nums text-right" placeholder="Revenue" value={formatVnd(revenue)} oninput={(e) => (revenue = e.currentTarget.value.replace(/\D/g, '') || '0')} />
    <input class="erp-input tabular-nums text-right" placeholder="Expense" value={formatVnd(expense)} oninput={(e) => (expense = e.currentTarget.value.replace(/\D/g, '') || '0')} />
    <button onclick={runClose}>Run 911-&gt;421 Close</button>
  </div>
  <div style="display: flex; gap: 0.5rem;">
    <input placeholder="Symbol" bind:value={einvSymbol} style="width: 100px;" />
    <input placeholder="Invoice No" bind:value={einvNo} style="width: 100px;" />
    <input class="erp-input tabular-nums text-right" placeholder="Amount" value={formatVnd(einvAmt)} oninput={(e) => (einvAmt = e.currentTarget.value.replace(/\D/g, '') || '0')} />
    <button disabled={!online} onclick={issueEInvoice}>Issue E-Invoice (Online Only)</button>
  </div>
</section>
