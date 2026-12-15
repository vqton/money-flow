<script lang="ts">
  import { apiRequest } from '../api/client';
  import type { B01DnDto, B02DnDto } from '../api/types.gen';
  import { t } from '../lib/i18n.svelte';
  import type { NavTab } from '../lib/session.svelte';

  interface Props {
    token: string;
    companyId: string;
    onNavigate: (tab: NavTab) => void;
  }

  let { token, companyId, onNavigate }: Props = $props();

  let b01 = $state<B01DnDto | null>(null);
  let b02 = $state<B02DnDto | null>(null);
  let periodStatus = $state('OPEN');

  $effect(() => {
    if (!token || !companyId) return;
    void (async () => {
      try {
        const [r1, r2] = await Promise.all([
          apiRequest<B01DnDto>(`/api/v1/companies/${companyId}/reports/b01-dn?period=2026-12`, { token, companyId }),
          apiRequest<B02DnDto>(`/api/v1/companies/${companyId}/reports/b02-dn?period=2026-12`, { token, companyId }),
        ]);
        b01 = r1;
        b02 = r2;
      } catch {
        // Keep empty KPIs when company has no posted data yet
      }
    })();
  });
</script>

<section class="space-y-5">
  <h2 class="text-lg font-semibold text-[#050505] m-0">{t('dashTitle')}</h2>

  <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-3">
    <div class="erp-card">
      <div class="text-xs font-medium text-[#65676B]">{t('dashCashBank')}</div>
      <div class="text-xl font-bold text-[#050505] mt-1 tabular-nums">{b01?.total_assets ?? '0'}</div>
    </div>
    <div class="erp-card">
      <div class="text-xs font-medium text-[#65676B]">{t('dashAr')}</div>
      <div class="text-xl font-bold text-[#050505] mt-1 tabular-nums">{b01?.total_assets ?? '0'}</div>
    </div>
    <div class="erp-card">
      <div class="text-xs font-medium text-[#65676B]">{t('dashAp')}</div>
      <div class="text-xl font-bold text-[#050505] mt-1 tabular-nums">{b01?.total_liabilities_and_equity ?? '0'}</div>
    </div>
    <div class="erp-card">
      <div class="text-xs font-medium text-[#65676B]">{t('dashProfit')}</div>
      <div class="text-xl font-bold text-[#1877F2] mt-1 tabular-nums">{b02?.net_profit ?? '0'}</div>
    </div>
    <div class="erp-card">
      <div class="text-xs font-medium text-[#65676B]">{t('dashPeriod')}</div>
      <div class="mt-1.5 inline-block rounded-full bg-emerald-100 px-2.5 py-0.5 text-xs font-semibold text-emerald-800">{periodStatus}</div>
    </div>
  </div>

  <div class="erp-card">
    <h3 class="text-sm font-semibold text-[#050505] mt-0 mb-3">{t('dashQuickActions')}</h3>
    <div class="flex flex-wrap gap-2">
      <button onclick={() => onNavigate('gl')} class="erp-btn-primary">{t('newVoucher')}</button>
      <button onclick={() => onNavigate('cash')} class="erp-btn-secondary">{t('navCash')}</button>
      <button onclick={() => onNavigate('apar')} class="erp-btn-secondary">{t('navApar')}</button>
      <button onclick={() => onNavigate('close')} class="erp-btn-secondary">{t('goClose')}</button>
      <button onclick={() => onNavigate('reports')} class="erp-btn-secondary">{t('goReports')}</button>
    </div>
  </div>
</section>
