<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  let accountCode = $state('1111');
  let balance = $state<string | null>(null);

  async function checkBalance() {
    if (!companyId) return;
    onError('');
    try {
      const res = await apiRequest<{ balance: string }>(
        `/api/v1/companies/${companyId}/cash/balance?account_code=${encodeURIComponent(accountCode)}`,
        { token, companyId },
      );
      balance = res.balance;
      onStatus(`Cash balance ${accountCode}: ${res.balance}`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Cash balance failed');
    }
  }
</script>

<section class="erp-card space-y-4 max-w-2xl">
  <h3>Cash &amp; Bank</h3>
  <div style="display: flex; gap: 0.5rem;">
    <input class="erp-input" placeholder="Account Code (1111/1121)" bind:value={accountCode} />
    <button class="erp-btn-primary" onclick={checkBalance}>Check Balance</button>
  </div>
  {#if balance !== null}
    <p>Balance: <strong>{balance} VND</strong></p>
  {/if}
</section>
