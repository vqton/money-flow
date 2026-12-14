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
  import OnboardingWizard from './views/OnboardingWizard.svelte';
  import DashboardView from './views/DashboardView.svelte';
  import ReportsView from './views/ReportsView.svelte';
  import SyncDrawer, { type SyncItem } from './views/SyncDrawer.svelte';
  import BootstrapView from './views/BootstrapView.svelte';
  import MasterDataView from './views/MasterDataView.svelte';
  import BankReconcileView from './views/BankReconcileView.svelte';
  import { t, getLang, toggleLang } from './lib/i18n.svelte';
  import { canAccessTab, type NavTab, type UserRole, type CompanyOption } from './lib/session.svelte';

  type Tab = NavTab;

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
  let companies = $state<CompanyOption[]>([{ id: 'C001', name: 'C001' }]);
  let role = $state<UserRole>('admin');
  let needsOnboarding = $state(false);
  let showBootstrap = $state(typeof localStorage !== 'undefined' ? localStorage.getItem('mf_bootstrapped') !== '1' : false);
  let syncDrawerOpen = $state(false);
  let syncItems = $state<SyncItem[]>([]);
  let activeTab = $state<Tab>('dashboard');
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
      if (!companyId) {
        needsOnboarding = true;
      }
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
    {#if showBootstrap}
      <BootstrapView
        onBootstrapped={(u) => {
          username = u;
          showBootstrap = false;
          statusMsg = `Admin ${u} initialized. Please login.`;
        }}
        onSwitchToLogin={() => (showBootstrap = false)}
      />
    {:else}
      <section class="max-w-md mx-auto mt-12 bg-white border border-[#DADDE1] border-t-4 border-t-[#1877F2] rounded-xl p-6 shadow-sm">
        <h2 class="text-lg font-semibold text-[#050505] mt-0 mb-4">{t('login')}</h2>
        <div class="flex flex-col gap-3">
          <input class="rounded-lg border border-[#CED0D4] bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-[#1877F2]" placeholder={t('username')} bind:value={username} />
          <input class="rounded-lg border border-[#CED0D4] bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-[#1877F2]" type="password" placeholder={t('password')} bind:value={password} />
          <button onclick={login} class="mt-1 w-full rounded-lg bg-[#1877F2] px-4 py-2 text-sm font-semibold text-white hover:bg-[#166FE5] transition cursor-pointer">{t('login')}</button>
          <button onclick={() => (showBootstrap = true)} class="text-sm text-[#1877F2] hover:underline bg-transparent border-none cursor-pointer py-1">
            Day-0 Setup (Create First Admin)
          </button>
        </div>
      </section>
    {/if}
  {:else if needsOnboarding}
    <OnboardingWizard
      {token}
      {companyId}
      onCompanyCreated={(id) => {
        companyId = id;
        if (!companies.some((c) => c.id === id)) {
          companies = [...companies, { id, name: id }];
        }
      }}
      onComplete={() => {
        needsOnboarding = false;
        activeTab = 'dashboard';
      }}
      onStatus={(m) => (statusMsg = m)}
      onError={(m) => (errorMsg = m)}
    />
  {:else}
    <div style="display: flex; gap: 0.75rem; align-items: center; margin-top: 0.75rem; flex-wrap: wrap;">
      <label>{t('company')}:
        <select bind:value={companyId}>
          {#each companies as c}
            <option value={c.id}>{c.name}</option>
          {/each}
        </select>
      </label>
      <button onclick={toggleLang}>{getLang().toUpperCase()}</button>
      <button onclick={() => (syncDrawerOpen = true)}>{t('syncQueue')} ({syncItems.length})</button>
      <span style="font-size: 0.85rem; color: #475569;">Role: {role}</span>
    </div>

    <nav style="display: flex; flex-wrap: wrap; gap: 0.5rem; margin: 1rem 0;">
      {#if canAccessTab(role, 'dashboard')}<button onclick={() => (activeTab = 'dashboard')}>{t('navDashboard')}</button>{/if}
      {#if canAccessTab(role, 'gl')}<button onclick={() => (activeTab = 'gl')}>{t('navGl')}</button>{/if}
      {#if canAccessTab(role, 'cash')}<button onclick={() => (activeTab = 'cash')}>{t('navCash')}</button>{/if}
      {#if canAccessTab(role, 'apar')}<button onclick={() => (activeTab = 'apar')}>{t('navApar')}</button>{/if}
      {#if canAccessTab(role, 'inv')}<button onclick={() => (activeTab = 'inv')}>{t('navInv')}</button>{/if}
      {#if canAccessTab(role, 'tax')}<button onclick={() => (activeTab = 'tax')}>{t('navTax')}</button>{/if}
      {#if canAccessTab(role, 'practice')}<button onclick={() => (activeTab = 'practice')}>{t('navPractice')}</button>{/if}
      {#if canAccessTab(role, 'close')}<button onclick={() => (activeTab = 'close')}>{t('navClose')}</button>{/if}
      {#if canAccessTab(role, 'opening')}<button onclick={() => (activeTab = 'opening')}>{t('navOpening')}</button>{/if}
      {#if canAccessTab(role, 'setup')}<button onclick={() => (activeTab = 'setup')}>{t('navSetup')}</button>{/if}
      {#if canAccessTab(role, 'reports')}<button onclick={() => { activeTab = 'reports'; void loadReports(); }}>{t('navReports')}</button>{/if}
      {#if canAccessTab(role, 'master')}<button onclick={() => (activeTab = 'master')}>Danh mục</button>{/if}
      {#if canAccessTab(role, 'bank')}<button onclick={() => (activeTab = 'bank')}>Ngân hàng (112)</button>{/if}
      {#if canAccessTab(role, 'admin')}<button onclick={() => (activeTab = 'admin')}>{t('navAdmin')}</button>{/if}
    </nav>

    <SyncDrawer
      open={syncDrawerOpen}
      items={syncItems}
      onClose={() => (syncDrawerOpen = false)}
      onRetryAll={() => (statusMsg = 'Sync retry triggered')}
      onDiscard={(id) => (syncItems = syncItems.filter((i) => i.id !== id))}
    />

    {#if activeTab === 'dashboard'}
      <DashboardView {token} {companyId} onNavigate={(tab) => (activeTab = tab)} />
    {:else if activeTab === 'gl'}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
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
    {:else if activeTab === 'master'}
      <MasterDataView />
    {:else if activeTab === 'bank'}
      <BankReconcileView />
    {:else if activeTab === 'setup'}
      <section style="display: flex; flex-direction: column; gap: 0.5rem; max-width: 360px;">
        <label>Regime: <select bind:value={regime}><option value="TT99">TT 99/2025</option><option value="TT133">TT 133/2016</option></select></label>
        <label>Costing: <select bind:value={costingMethod}><option value="WEIGHTED_AVG_MONTHLY">Weighted Avg Monthly</option><option value="FIFO">FIFO</option></select></label>
        <label>VAT: <select bind:value={vatMethod}><option value="DEDUCTION">Deduction</option><option value="DIRECT">Direct</option></select></label>
        <label>Fiscal Start Month: <input type="number" min="1" max="12" bind:value={fiscalMonth} /></label>
        <button onclick={saveSettings}>Save Settings</button>
      </section>
    {:else}
      <ReportsView {token} {companyId} onError={(m) => (errorMsg = m)} />
    {/if}
  {/if}
</main>
