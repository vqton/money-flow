<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  interface OpeningLine {
    account_code: string;
    debit: string;
    credit: string;
  }

  let lines = $state<OpeningLine[]>([
    { account_code: '1111', debit: '0', credit: '0' },
    { account_code: '4111', debit: '0', credit: '0' },
  ]);

  function parseVnd(val: string): number {
    const n = Number(val);
    return Number.isFinite(n) && n >= 0 ? n : 0;
  }

  let totalDebit = $derived(lines.reduce((sum, l) => sum + parseVnd(l.debit), 0));
  let totalCredit = $derived(lines.reduce((sum, l) => sum + parseVnd(l.credit), 0));
  let diff = $derived(totalDebit - totalCredit);
  let isBalanced = $derived(diff === 0 && totalDebit > 0);

  function addLine() {
    lines = [...lines, { account_code: '', debit: '0', credit: '0' }];
  }

  function removeLine(index: number) {
    if (lines.length <= 2) return;
    lines = lines.filter((_, i) => i !== index);
  }

  async function submitOpeningBalances() {
    if (!companyId) return;
    onError('');
    try {
      await apiRequest(`/api/v1/companies/${companyId}/opening-balances`, {
        method: 'POST',
        token,
        companyId,
        body: { lines },
      });
      onStatus('Opening balances posted');
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Opening balances failed');
    }
  }
</script>

<section class="erp-card space-y-4 max-w-2xl">
  <h3>Opening Balances</h3>
  {#each lines as line, i}
    <div style="display: flex; gap: 0.5rem; align-items: center;">
      <input class="erp-input" placeholder="Account Code" bind:value={line.account_code} style="width: 120px;" />
      <input class="erp-input" placeholder="Debit (VND)" bind:value={line.debit} style="width: 140px;" />
      <input class="erp-input" placeholder="Credit (VND)" bind:value={line.credit} style="width: 140px;" />
      <button class="erp-btn-primary" onclick={() => removeLine(i)} disabled={lines.length <= 2}>Remove</button>
    </div>
  {/each}

  <div style="display: flex; gap: 0.5rem; align-items: center;">
    <button class="erp-btn-primary" onclick={addLine}>Add Line</button>
    <button class="erp-btn-primary" onclick={submitOpeningBalances} disabled={!isBalanced}>Post Opening Balances</button>
  </div>

  <p>
    Debit: <strong>{totalDebit} VND</strong> | Credit: <strong>{totalCredit} VND</strong> |
    Tie-out: <strong style="color: {diff === 0 ? 'green' : 'crimson'};">{diff} VND</strong>
  </p>
</section>
