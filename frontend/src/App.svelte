<script lang="ts">
  import { apiRequest, ApiClientError } from './api/client';
  import type { B01DnDto, B02DnDto, CompanySettingsDto } from './api/types.gen';
  import CashView from './views/CashView.svelte';
  import ApArView from './views/ApArView.svelte';
  import CloseTaxEinvView from './views/CloseTaxEinvView.svelte';
  import InvFaCostView from './views/InvFaCostView.svelte';
  import TaxPayView from './views/TaxPayView.svelte';
  import PracticeView from './views/PracticeView.svelte';
  import OpeningBalancesView from './views/OpeningBalancesView.svelte';
  import AdminView from './views/AdminView.svelte';

  type Tab = 'gl' | 'cash' | 'apar' | 'inv' | 'tax' | 'practice' | 'close' | 'opening' | 'setup' | 'reports' | 'admin';

  interface VoucherLine {
    account_code: string;
    counterparty: string;
    description: string;
    debit: number;
    credit: number;
  }

  let online = $state(typeof navigator !== 'undefined' ? navigator.onLine : true);
  let storagePersisted = $state<boolean | null>(null);
  let storageWarning = $state('');

  $effect(() => {
    if (typeof navigator !== 'undefined' && navigator.storage?.persist) {
      void navigator.storage.persist().then(async (ok) => {
        storagePersisted = ok;
        const est = await navigator.storage.estimate?.();
        if (!ok) {
          storageWarning = 'Storage not persisted; sync before closing browser.';
        } else if (est?.quota && est.usage && est.usage / est.quota >= 0.85) {
          storageWarning = 'Offline storage >= 85% full; sync and clear old cache.';
        }
      });
    }
  });
  let token = $state<string | null>(null);
  let username = $state('');
  let password = $state('');
  let companyId = $state('');
  let activeTab = $state<Tab>('gl');
  let statusMsg = $state('');
  let errorMsg = $state('');

  // GL Voucher Grid state
  let voucherDate = $state('2026-12-14');
  let lines = $state<VoucherLine[]>([
    { account_code: '1111', counterparty: '', description: '', debit: 0, credit: 0 },
    { account_code: '131', counterparty: '', description: '', debit: 0, credit: 0 },
  ]);

  let totalDebit = $derived(lines.reduce((s, l) => s + (Number(l.debit) || 0), 0));
  let totalCredit = $derived(lines.reduce((s, l) => s + (Number(l.credit) || 0), 0));
  let diff = $derived(totalDebit - totalCredit);
  let canPost = $derived(online && diff === 0 && totalDebit > 0 && lines.length >= 2);

  // Setup state
  let regime = $state('TT99');
  let costingMethod = $state('WEIGHTED_AVG_MONTHLY');
  let vatMethod = $state('DEDUCTION');
  let fiscalMonth = $state(1);

  // Reports state
  let b01 = $state<B01DnDto | null>(null);
  let b02 = $state<B02DnDto | null>(null);

  async function login() {
    errorMsg = '';
    try {
      const res = await apiRequest<{ token: string }>('/api/v1/auth/login', {
        method: 'POST',
        body: { username, password },
      });
      token = res.token;
      statusMsg = `Logged in as ${username}`;
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Login failed';
    }
  }

  function addLine() {
    lines = [...lines, { account_code: '', counterparty: '', description: '', debit: 0, credit: 0 }];
  }

  function removeLine(idx: number) {
    if (lines.length <= 2) return;
    lines = lines.filter((_, i) => i !== idx);
  }

  function onGridKeydown(e: KeyboardEvent) {
    if (e.isComposing || e.keyCode === 229) return;
    if (e.altKey && e.key.toLowerCase() === 'n') {
      e.preventDefault();
      addLine();
    } else if (e.ctrlKey && e.key === 'Enter' && canPost) {
      e.preventDefault();
      void saveVoucher(true);
    } else if (e.ctrlKey && e.key.toLowerCase() === 's') {
      e.preventDefault();
      void saveVoucher(false);
    }
  }

  async function saveVoucher(postNow: boolean) {
    if (!companyId) {
      errorMsg = 'Enter Company UUID first';
      return;
    }
    errorMsg = '';
    statusMsg = '';
    try {
      const created = await apiRequest<{ id: number }>(`/api/v1/companies/${companyId}/vouchers`, {
        method: 'POST',
        token,
        companyId,
        body: {
          voucher_date: voucherDate,
          voucher_type: 'GL',
          lines: lines.map((l) => ({
            account_code: l.account_code,
            description: l.description,
            debit: String(l.debit || 0),
            credit: String(l.credit || 0),
          })),
        },
      });
      if (postNow) {
        await apiRequest(`/api/v1/companies/${companyId}/vouchers/${created.id}/post`, {
          method: 'POST',
          token,
          companyId,
        });
        statusMsg = `Posted voucher #${created.id}`;
      } else {
        statusMsg = `Saved draft #${created.id}`;
      }
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Save failed';
    }
  }

  async function saveSettings() {
    if (!companyId) return;
    errorMsg = '';
    try {
      await apiRequest<CompanySettingsDto>(`/api/v1/companies/${companyId}/settings`, {
        method: 'PUT',
        token,
        companyId,
        body: {
          regime,
          costing_method: costingMethod,
          vat_method: vatMethod,
          fiscal_year_start_month: Number(fiscalMonth),
        },
      });
      statusMsg = 'Company settings saved';
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Settings failed';
    }
  }

  async function loadReports() {
    if (!companyId) return;
    errorMsg = '';
    try {
      b01 = await apiRequest<B01DnDto>(`/api/v1/companies/${companyId}/reports/b01-dn`, { token, companyId });
      b02 = await apiRequest<B02DnDto>(`/api/v1/companies/${companyId}/reports/b02-dn`, { token, companyId });
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Report load failed';
    }
  }
</script>

<svelte:window ononline={() => (online = true)} onoffline={() => (online = false)} />

<main style="font-family: system-ui, sans-serif; padding: 1.25rem; max-width: 1100px; margin: 0 auto;">
  <header style="display: flex; justify-content: space-between; align-items: center; border-bottom: 1px solid #cbd5e1; padding-bottom: 0.75rem;">
    <div style="display: flex; gap: 1rem; align-items: center;">
      <strong>money-flow</strong>
      {#if token}
        <input placeholder="Company UUID" bind:value={companyId} style="padding: 0.25rem 0.5rem; width: 260px;" />
      {/if}
    </div>
    <span style="font-weight: 600; color: {online ? '#15803d' : '#b45309'};">
      {online ? 'ONLINE' : 'OFFLINE'}
      {#if storagePersisted !== null}
        ({storagePersisted ? 'PERSISTED' : 'EPHEMERAL'})
      {/if}
    </span>
  </header>

  {#if storageWarning}
    <div role="alert" style="background: #fef3c7; color: #92400e; padding: 0.5rem 0.75rem; margin-top: 0.75rem;">
      {storageWarning}
    </div>
  {/if}

  {#if errorMsg}
    <div role="alert" aria-live="assertive" style="background: #fee2e2; color: #991b1b; padding: 0.5rem 0.75rem; margin-top: 0.75rem;">
      {errorMsg}
    </div>
  {/if}
  {#if statusMsg}
    <div style="background: #dcfce7; color: #166534; padding: 0.5rem 0.75rem; margin-top: 0.75rem;">
      {statusMsg}
    </div>
  {/if}

  {#if !token}
    <section style="margin-top: 2rem; max-width: 340px;">
      <h2>Login</h2>
      <div style="display: flex; flex-direction: column; gap: 0.5rem;">
        <input placeholder="Username" bind:value={username} />
        <input type="password" placeholder="Password" bind:value={password} />
        <button onclick={login}>Login</button>
      </div>
    </section>
  {:else}
    <nav style="display: flex; flex-wrap: wrap; gap: 0.5rem; margin: 1rem 0;">
      <button onclick={() => (activeTab = 'gl')}>GL</button>
      <button onclick={() => (activeTab = 'cash')}>Cash</button>
      <button onclick={() => (activeTab = 'apar')}>AP / AR</button>
      <button onclick={() => (activeTab = 'inv')}>INV / FA / Cost</button>
      <button onclick={() => (activeTab = 'tax')}>Tax / Pay</button>
      <button onclick={() => (activeTab = 'practice')}>Practice</button>
      <button onclick={() => (activeTab = 'close')}>Close / E-Inv</button>
      <button onclick={() => (activeTab = 'opening')}>Opening</button>
      <button onclick={() => (activeTab = 'setup')}>Setup</button>
      <button onclick={() => { activeTab = 'reports'; void loadReports(); }}>Reports</button>
      <button onclick={() => (activeTab = 'admin')}>Admin</button>
    </nav>

    {#if activeTab === 'gl'}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <section onkeydown={onGridKeydown}>
        <div style="margin-bottom: 0.5rem;">
          <label>Date: <input type="date" bind:value={voucherDate} /></label>
          <button onclick={addLine} style="margin-left: 0.5rem;">+ Line (Alt+N)</button>
        </div>
        <table role="grid" style="width: 100%; border-collapse: collapse;">
          <thead>
            <tr>
              <th>#</th><th>Account</th><th>Counterparty</th><th>Description</th><th>Debit (VND)</th><th>Credit (VND)</th><th></th>
            </tr>
          </thead>
          <tbody>
            {#each lines as line, idx}
              <tr>
                <td>{idx + 1}</td>
                <td><input bind:value={line.account_code} style="width: 90px;" /></td>
                <td><input bind:value={line.counterparty} style="width: 100px;" /></td>
                <td><input bind:value={line.description} style="width: 180px;" /></td>
                <td><input type="number" min="0" step="1" bind:value={line.debit} style="width: 120px; text-align: right;" /></td>
                <td><input type="number" min="0" step="1" bind:value={line.credit} style="width: 120px; text-align: right;" /></td>
                <td><button onclick={() => removeLine(idx)}>x</button></td>
              </tr>
            {/each}
          </tbody>
        </table>
        <div style="margin-top: 0.75rem; display: flex; justify-content: space-between; align-items: center;">
          <span>Debit: <strong>{totalDebit.toLocaleString()}</strong> | Credit: <strong>{totalCredit.toLocaleString()}</strong> | Diff: <strong style="color: {diff === 0 ? '#15803d' : '#dc2626'}">{diff.toLocaleString()}</strong></span>
          <div style="display: flex; gap: 0.5rem;">
            <button onclick={() => saveVoucher(false)}>Save Draft (Ctrl+S)</button>
            <button disabled={!canPost} onclick={() => saveVoucher(true)}>Post (Ctrl+Enter)</button>
          </div>
        </div>
      </section>
    {:else if activeTab === 'cash'}
      <CashView {token} {companyId} onStatus={(m) => (statusMsg = m)} onError={(m) => (errorMsg = m)} />
    {:else if activeTab === 'apar'}
      <ApArView {token} {companyId} onStatus={(m) => (statusMsg = m)} onError={(m) => (errorMsg = m)} />
    {:else if activeTab === 'inv'}
      <InvFaCostView {token} {companyId} onStatus={(m) => (statusMsg = m)} onError={(m) => (errorMsg = m)} />
    {:else if activeTab === 'tax'}
      <TaxPayView {token} {companyId} onStatus={(m) => (statusMsg = m)} onError={(m) => (errorMsg = m)} />
    {:else if activeTab === 'practice'}
      <PracticeView {token} {companyId} onStatus={(m) => (statusMsg = m)} onError={(m) => (errorMsg = m)} />
    {:else if activeTab === 'close'}
      <CloseTaxEinvView {token} {companyId} {online} onStatus={(m) => (statusMsg = m)} onError={(m) => (errorMsg = m)} />
    {:else if activeTab === 'opening'}
      <OpeningBalancesView {token} {companyId} onStatus={(m) => (statusMsg = m)} onError={(m) => (errorMsg = m)} />
    {:else if activeTab === 'admin'}
      <AdminView {token} {companyId} onStatus={(m) => (statusMsg = m)} onError={(m) => (errorMsg = m)} />
    {:else if activeTab === 'setup'}
      <section style="display: flex; flex-direction: column; gap: 0.5rem; max-width: 360px;">
        <label>Regime: <select bind:value={regime}><option value="TT99">TT 99/2025</option><option value="TT133">TT 133/2016</option></select></label>
        <label>Costing: <select bind:value={costingMethod}><option value="WEIGHTED_AVG_MONTHLY">Weighted Avg Monthly</option><option value="FIFO">FIFO</option></select></label>
        <label>VAT: <select bind:value={vatMethod}><option value="DEDUCTION">Deduction</option><option value="DIRECT">Direct</option></select></label>
        <label>Fiscal Start Month: <input type="number" min="1" max="12" bind:value={fiscalMonth} /></label>
        <button onclick={saveSettings}>Save Settings</button>
      </section>
    {:else}
      <section>
        {#if b01}
          <p><strong>B 01-DN:</strong> Assets {b01.total_assets} | Liabilities &amp; Equity {b01.total_liabilities_and_equity}</p>
        {/if}
        {#if b02}
          <p><strong>B 02-DN:</strong> Revenue {b02.total_revenue} | Expense {b02.total_expense} | Net Profit {b02.net_profit}</p>
        {/if}
      </section>
    {/if}
  {/if}
</main>
