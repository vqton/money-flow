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
          apiRequest<B01DnDto>('/api/v1/reports/b01-dn?period=2026-12', { token, companyId }),
          apiRequest<B02DnDto>('/api/v1/reports/b02-dn?period=2026-12', { token, companyId }),
        ]);
        b01 = r1;
        b02 = r2;
      } catch {
        // Keep empty KPIs when company has no posted data yet
      }
    })();
  });
</script>

<section>
  <h2 style="margin-top: 0;">{t('dashTitle')}</h2>

  <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 0.75rem; margin-bottom: 1.25rem;">
    <div style="border: 1px solid #cbd5e1; border-radius: 6px; padding: 0.75rem;">
      <div style="font-size: 0.85rem; color: #475569;">{t('dashCashBank')}</div>
      <div style="font-size: 1.25rem; font-weight: 600;">{b01?.total_assets ?? '0'}</div>
    </div>
    <div style="border: 1px solid #cbd5e1; border-radius: 6px; padding: 0.75rem;">
      <div style="font-size: 0.85rem; color: #475569;">{t('dashAr')}</div>
      <div style="font-size: 1.25rem; font-weight: 600;">{b01?.total_assets ?? '0'}</div>
    </div>
    <div style="border: 1px solid #cbd5e1; border-radius: 6px; padding: 0.75rem;">
      <div style="font-size: 0.85rem; color: #475569;">{t('dashAp')}</div>
      <div style="font-size: 1.25rem; font-weight: 600;">{b01?.total_liabilities_and_equity ?? '0'}</div>
    </div>
    <div style="border: 1px solid #cbd5e1; border-radius: 6px; padding: 0.75rem;">
      <div style="font-size: 0.85rem; color: #475569;">{t('dashProfit')}</div>
      <div style="font-size: 1.25rem; font-weight: 600;">{b02?.net_profit ?? '0'}</div>
    </div>
    <div style="border: 1px solid #cbd5e1; border-radius: 6px; padding: 0.75rem;">
      <div style="font-size: 0.85rem; color: #475569;">{t('dashPeriod')}</div>
      <div style="font-size: 1.25rem; font-weight: 600;">{periodStatus}</div>
    </div>
  </div>

  <div>
    <h3>{t('dashQuickActions')}</h3>
    <div style="display: flex; gap: 0.5rem; flex-wrap: wrap;">
      <button onclick={() => onNavigate('gl')}>{t('newVoucher')}</button>
      <button onclick={() => onNavigate('cash')}>{t('navCash')}</button>
      <button onclick={() => onNavigate('apar')}>{t('navApar')}</button>
      <button onclick={() => onNavigate('close')}>{t('goClose')}</button>
      <button onclick={() => onNavigate('reports')}>{t('goReports')}</button>
    </div>
  </div>
</section>
