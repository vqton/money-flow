<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

  interface Props {
    token: string | null;
    companyId: string;
  }
  let { token, companyId }: Props = $props();

  interface BankLine {
    id: string;
    tx_date: string;
    description: string;
    amount: string;
    matched: boolean;
  }

  let lines = $state<BankLine[]>([]);
  let errorMsg = $state('');

  async function loadLines() {
    if (!token || !companyId) return;
    errorMsg = '';
    try {
      lines = await apiRequest<BankLine[]>('/api/v1/bank-reconcile/lines', {
        token,
        companyId,
      });
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Failed to load bank lines';
    }
  }

  $effect(() => {
    void token;
    void companyId;
    void loadLines();
  });

  function onFileChange(e: Event) {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file || !token || !companyId) return;
    void file.text().then(async (txt) => {
      const parsed = txt
        .split(/\r?\n/)
        .slice(1)
        .filter((l) => l.trim().length > 0)
        .map((l) => {
          const [tx_date = '', description = '', amount = '0'] = l.split(',');
          return {
            tx_date: tx_date.trim(),
            description: description.trim(),
            amount: amount.trim(),
          };
        });
      if (parsed.length === 0) return;
      errorMsg = '';
      try {
        await apiRequest('/api/v1/bank-reconcile/import', {
          method: 'POST',
          token,
          companyId,
          body: { lines: parsed },
        });
        await loadLines();
      } catch (err) {
        errorMsg = err instanceof ApiClientError ? `${err.body.code}: ${err.body.message}` : 'Import failed';
      }
    });
  }

  async function toggleMatch(id: string) {
    if (!token || !companyId) return;
    errorMsg = '';
    try {
      await apiRequest(`/api/v1/bank-reconcile/lines/${encodeURIComponent(id)}/toggle`, {
        method: 'POST',
        token,
        companyId,
      });
      await loadLines();
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Toggle failed';
    }
  }
</script>

<section>
  <h2 style="margin-top: 0;">Đối chiếu Ngân hàng (Bank Reconciliation - 112)</h2>
  {#if errorMsg}
    <p style="color: #b91c1c; font-size: 0.875rem;">{errorMsg}</p>
  {/if}
  <div style="margin-bottom: 0.75rem;">
    <label>Import Bank Statement (CSV): <input type="file" accept=".csv" onchange={onFileChange} /></label>
  </div>
  <table border="1" cellpadding="6" style="border-collapse: collapse; width: 100%; max-width: 680px;">
    <thead><tr><th>Ngày</th><th>Diễn giải</th><th>Số tiền</th><th>Trạng thái</th></tr></thead>
    <tbody>
      {#each lines as row}
        <tr>
          <td>{row.tx_date}</td>
          <td>{row.description}</td>
          <td style="text-align: right;">{row.amount}</td>
          <td>
            <button onclick={() => toggleMatch(row.id)}>
              {row.matched ? 'Matched' : 'Unmatched'}
            </button>
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>
