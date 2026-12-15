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
  import QuickAddPartnerModal from './components/QuickAddPartnerModal.svelte';
  import { Toaster, toast } from 'svelte-sonner';
  import BootstrapView from './views/BootstrapView.svelte';
  import MasterDataView from './views/MasterDataView.svelte';
  import BankReconcileView from './views/BankReconcileView.svelte';
  import { t, getLang, toggleLang } from './lib/i18n.svelte';
  import { canAccessTab, type NavTab, type UserRole, type CompanyOption } from './lib/session.svelte';
  import {
    LayoutDashboard,
    Wallet,
    Receipt,
    BookOpen,
    Package,
    Calculator,
    Lock,
    Landmark,
    BarChart3,
    Database,
    FileSpreadsheet,
    Building2,
    Settings,
    Shield,
  } from 'lucide-svelte';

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
  let quickAddOpen = $state(false);
  let syncItems = $state<SyncItem[]>([]);
  let activeTab = $state<Tab>('dashboard');
  let statusMsg = $state('');
  let errorMsg = $state('');

  $effect(() => {
    if (statusMsg) toast.success(statusMsg);
  });
  $effect(() => {
    if (errorMsg) toast.error(errorMsg);
  });
  let demoEnabled = $state(false);
  let isDemo = $state(false);
  let demoRole = $state<'SystemAdmin' | 'ChiefAccountant' | 'Auditor'>('SystemAdmin');
  let demoScenariosOpen = $state(false);

  const DEMO_SCENARIOS: Array<{ title: string; detail: string; tab: Tab }> = [
    {
      title: '1. Chung tu Tien mat & Ngan hang',
      detail: 'Xem PT/PC/BC da hach toan hoac lap chung tu kep moi (TK 1111/1121).',
      tab: 'gl',
    },
    {
      title: '2. Cong no Phai thu (131) & Doanh thu (5111)',
      detail: 'Kiem tra hoa don HD-DEMO-001 va but toan thu tien BC-DEMO-001.',
      tab: 'apar',
    },
    {
      title: '3. Can doi Phat sinh & Khoa ky 2026-12',
      detail: 'Doi chieu tong No = tong Co va thu nghiem khoa ky ke toan.',
      tab: 'closetax',
    },
    {
      title: '4. Bao cao Tai chinh & Phan quyen RBAC',
      detail: 'Xem B01-DN/B02-DN va doi vai tro Auditor (chi xem) vs ChiefAccountant.',
      tab: 'reports',
    },
  ];

  if (typeof window !== 'undefined') {
    apiRequest<{ initialized: boolean; demo_enabled?: boolean }>('/api/v1/auth/bootstrap-status')
      .then((res) => {
        demoEnabled = Boolean(res.demo_enabled);
      })
      .catch(() => {});
  }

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
      isDemo = false;
      if (!companyId) {
        needsOnboarding = true;
      }
      statusMsg = `Logged in as ${username}`;
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Login failed';
    }
  }

  async function demoLogin() {
    errorMsg = '';
    try {
      const res = await apiRequest<{ token: string }>('/api/v1/auth/demo-login', {
        method: 'POST',
        body: { role: 'SystemAdmin' },
      });
      token = res.token;
      isDemo = true;
      demoRole = 'SystemAdmin';
      companyId = '0312345678';
      if (!companies.some((c) => c.id === '0312345678')) {
        companies = [{ id: '0312345678', name: 'Demo Viet Nam (0312345678)' }, ...companies];
      }
      needsOnboarding = false;
      activeTab = 'dashboard';
      statusMsg = 'Demo Mode active (SystemAdmin)';
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Demo login failed';
    }
  }

  async function switchDemoRole(nextRole: 'SystemAdmin' | 'ChiefAccountant' | 'Auditor') {
    errorMsg = '';
    try {
      const res = await apiRequest<{ token: string }>('/api/v1/auth/demo-switch-role', {
        method: 'POST',
        token,
        body: { role: nextRole },
      });
      token = res.token;
      demoRole = nextRole;
      statusMsg = `Switched demo role to ${nextRole}`;
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Role switch failed';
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

<Toaster richColors position="top-right" />

<main class="min-h-screen bg-[#f8fafc] text-[#0f172a]">
  <header class="h-14 bg-white border-b border-[#e2e8f0] px-5 flex items-center justify-between">
    <div class="flex items-center gap-3">
      <strong class="text-base font-bold text-[#4f46e5]">money-flow</strong>
      {#if token}
        <select class="erp-input text-xs py-1" bind:value={companyId}>
          {#each companies as c}
            <option value={c.id}>{c.name}</option>
          {/each}
        </select>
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
      <section class="max-w-md mx-auto mt-12 bg-white border border-[#e2e8f0] border-t-4 border-t-[#4f46e5] rounded-xl p-6 shadow-sm">
        <h2 class="text-lg font-semibold text-[#0f172a] mt-0 mb-4">{t('login')}</h2>
        <div class="flex flex-col gap-3">
          <input class="rounded-lg border border-[#cbd5e1] bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-[#4f46e5]" placeholder={t('username')} bind:value={username} />
          <input class="rounded-lg border border-[#cbd5e1] bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-[#4f46e5]" type="password" placeholder={t('password')} bind:value={password} />
          <button onclick={login} class="mt-1 w-full rounded-lg bg-[#4f46e5] px-4 py-2 text-sm font-semibold text-white hover:bg-[#4338ca] transition cursor-pointer">{t('login')}</button>
          {#if demoEnabled}
            <button onclick={demoLogin} class="w-full rounded-lg border border-[#4f46e5] bg-[#eef2ff] px-4 py-2 text-sm font-semibold text-[#4f46e5] hover:bg-[#DBEAFE] transition cursor-pointer">
              Dung thu Demo (1-Click)
            </button>
          {/if}
          <button onclick={() => (showBootstrap = true)} class="text-sm text-[#4f46e5] hover:underline bg-transparent border-none cursor-pointer py-1">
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
    {#if isDemo}
      <div class="mt-2 mb-3 rounded-lg border border-amber-300 bg-amber-50 px-4 py-2.5 text-sm text-amber-950 flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <span class="rounded bg-amber-600 px-2 py-0.5 text-xs font-bold text-white">DEMO MODE</span>
          <span>MST <strong>0312345678</strong> (TT99)</span>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <label class="text-xs font-medium">
            Vai tro:
            <select
              class="ml-1 rounded border border-amber-300 bg-white px-2 py-1 text-xs"
              value={demoRole}
              onchange={(e) => switchDemoRole((e.currentTarget as HTMLSelectElement).value as 'SystemAdmin' | 'ChiefAccountant' | 'Auditor')}
            >
              <option value="SystemAdmin">SystemAdmin</option>
              <option value="ChiefAccountant">ChiefAccountant</option>
              <option value="Auditor">Auditor (Read-only)</option>
            </select>
          </label>
          <button
            onclick={() => (demoScenariosOpen = !demoScenariosOpen)}
            class="rounded border border-amber-400 bg-white px-2.5 py-1 text-xs font-semibold text-amber-900 hover:bg-amber-100 cursor-pointer"
          >
            4 Kich ban Review {demoScenariosOpen ? '▲' : '▼'}
          </button>
        </div>
      </div>
      {#if demoScenariosOpen}
        <div class="mb-3 grid grid-cols-1 md:grid-cols-2 gap-2 rounded-lg border border-amber-200 bg-white p-3">
          {#each DEMO_SCENARIOS as sc}
            <button
              onclick={() => {
                activeTab = sc.tab;
                demoScenariosOpen = false;
              }}
              class="text-left rounded-md border border-[#E4E6EB] p-2.5 hover:border-[#4f46e5] hover:bg-[#f8fafc] transition cursor-pointer bg-white"
            >
              <div class="text-xs font-semibold text-[#4f46e5]">{sc.title}</div>
              <div class="text-xs text-[#64748b] mt-0.5">{sc.detail}</div>
            </button>
          {/each}
        </div>
      {/if}
    {/if}
    <div class="flex flex-wrap items-center gap-2 px-5 py-2 bg-white border-b border-[#e2e8f0]">
      <button onclick={toggleLang} class="erp-btn-secondary text-xs py-1">{getLang().toUpperCase()}</button>
      <button onclick={() => (syncDrawerOpen = true)} class="erp-btn-secondary text-xs py-1">{t('syncQueue')} ({syncItems.length})</button>
      <span class="text-xs text-[#64748b] ml-auto">Role: {role}</span>
    </div>

    <div class="flex min-h-[calc(100vh-7rem)]">
      <aside class="w-60 shrink-0 bg-white border-r border-[#e2e8f0] p-3 space-y-4">
        <div>
          <div class="px-2 text-[11px] font-semibold uppercase tracking-wider text-[#64748b] mb-1">Tổng quan</div>
          {#if canAccessTab(role, 'dashboard')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'dashboard' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'dashboard')}><LayoutDashboard class="w-4 h-4 shrink-0" />{t('navDashboard')}</button>{/if}
        </div>
        <div>
          <div class="px-2 text-[11px] font-semibold uppercase tracking-wider text-[#64748b] mb-1">Nghiệp vụ hàng ngày</div>
          {#if canAccessTab(role, 'cash')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'cash' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'cash')}><Wallet class="w-4 h-4 shrink-0" />{t('navCash')}</button>{/if}
          {#if canAccessTab(role, 'apar')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'apar' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'apar')}><Receipt class="w-4 h-4 shrink-0" />{t('navApar')}</button>{/if}
          {#if canAccessTab(role, 'gl')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'gl' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'gl')}><BookOpen class="w-4 h-4 shrink-0" />{t('navGl')}</button>{/if}
        </div>
        <div>
          <div class="px-2 text-[11px] font-semibold uppercase tracking-wider text-[#64748b] mb-1">Kho &amp; TSCĐ</div>
          {#if canAccessTab(role, 'inv')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'inv' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'inv')}><Package class="w-4 h-4 shrink-0" />{t('navInv')}</button>{/if}
        </div>
        <div>
          <div class="px-2 text-[11px] font-semibold uppercase tracking-wider text-[#64748b] mb-1">Thuế &amp; Khóa sổ</div>
          {#if canAccessTab(role, 'tax')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'tax' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'tax')}><Calculator class="w-4 h-4 shrink-0" />{t('navTax')}</button>{/if}
          {#if canAccessTab(role, 'close')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'close' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'close')}><Lock class="w-4 h-4 shrink-0" />{t('navClose')}</button>{/if}
          {#if canAccessTab(role, 'bank')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'bank' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'bank')}><Landmark class="w-4 h-4 shrink-0" />Ngân hàng (112)</button>{/if}
        </div>
        <div>
          <div class="px-2 text-[11px] font-semibold uppercase tracking-wider text-[#64748b] mb-1">Báo cáo</div>
          {#if canAccessTab(role, 'reports')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'reports' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => { activeTab = 'reports'; void loadReports(); }}><BarChart3 class="w-4 h-4 shrink-0" />{t('navReports')}</button>{/if}
        </div>
        <div>
          <div class="px-2 text-[11px] font-semibold uppercase tracking-wider text-[#64748b] mb-1">Danh mục &amp; Hệ thống</div>
          {#if canAccessTab(role, 'master')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'master' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'master')}><Database class="w-4 h-4 shrink-0" />Danh mục</button>{/if}
          {#if canAccessTab(role, 'opening')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'opening' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'opening')}><FileSpreadsheet class="w-4 h-4 shrink-0" />{t('navOpening')}</button>{/if}
          {#if canAccessTab(role, 'practice')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'practice' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'practice')}><Building2 class="w-4 h-4 shrink-0" />{t('navPractice')}</button>{/if}
          {#if canAccessTab(role, 'setup')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'setup' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'setup')}><Settings class="w-4 h-4 shrink-0" />{t('navSetup')}</button>{/if}
          {#if canAccessTab(role, 'admin')}<button class="w-full flex items-center gap-2 text-left px-2.5 py-1.5 rounded-lg text-sm cursor-pointer {activeTab === 'admin' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'hover:bg-[#f8fafc]'}" onclick={() => (activeTab = 'admin')}><Shield class="w-4 h-4 shrink-0" />{t('navAdmin')}</button>{/if}
        </div>
      </aside>

      <div class="flex-1 p-5 max-w-6xl">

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
          <button onclick={() => (quickAddOpen = true)} class="erp-btn-secondary ml-2">+ Đối tượng</button>
        </div>
        <QuickAddPartnerModal
          open={quickAddOpen}
          {token}
          {companyId}
          onClose={() => (quickAddOpen = false)}
          onCreated={(p) => (statusMsg = `Đã thêm đối tượng ${p.code}: ${p.name}`)}
        />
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
      <MasterDataView {token} {companyId} />
    {:else if activeTab === 'bank'}
      <BankReconcileView {token} {companyId} />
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
      </div>
    </div>
  {/if}
</main>
