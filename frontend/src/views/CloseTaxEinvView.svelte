<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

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

<section style="display: flex; flex-direction: column; gap: 1rem;">
  <h3>Close &amp; E-Invoice</h3>
  <div style="display: flex; gap: 0.5rem;">
    <input placeholder="YYYY-MM" bind:value={periodYm} style="width: 90px;" />
    <input placeholder="Revenue" bind:value={revenue} />
    <input placeholder="Expense" bind:value={expense} />
    <button onclick={runClose}>Run 911-&gt;421 Close</button>
  </div>
  <div style="display: flex; gap: 0.5rem;">
    <input placeholder="Symbol" bind:value={einvSymbol} style="width: 100px;" />
    <input placeholder="Invoice No" bind:value={einvNo} style="width: 100px;" />
    <input placeholder="Amount" bind:value={einvAmt} />
    <button disabled={!online} onclick={issueEInvoice}>Issue E-Invoice (Online Only)</button>
  </div>
</section>
