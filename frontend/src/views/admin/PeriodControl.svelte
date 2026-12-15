<script lang="ts">
  import { apiRequest, ApiClientError } from '../../api/client';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  let year = $state(2026);
  let month = $state(12);
  let reason = $state('');

  async function closePeriod() {
    if (!token || !companyId) return;
    try {
      await apiRequest(`/api/v1/companies/${companyId}/periods/${year}/${month}/close`, {
        method: 'POST',
        token,
        companyId,
      });
      onStatus(`Đã khóa kỳ ${year}-${String(month).padStart(2, '0')}`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể khóa kỳ');
    }
  }

  async function reopenPeriod() {
    if (!token || !companyId || !reason.trim()) {
      onError('Vui lòng nhập lý do mở lại kỳ.');
      return;
    }
    try {
      await apiRequest(`/api/v1/companies/${companyId}/periods/${year}/${month}/reopen`, {
        method: 'POST',
        token,
        companyId,
        body: { reason: reason.trim() },
      });
      onStatus(`Đã mở lại kỳ ${year}-${String(month).padStart(2, '0')}`);
      reason = '';
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể mở lại kỳ');
    }
  }
</script>

<div class="erp-card space-y-3 max-w-xl">
  <h3 class="text-sm font-semibold text-slate-900 m-0">Khóa / Mở kỳ kế toán (ChiefAccountant)</h3>
  <div class="flex flex-wrap items-center gap-2">
    <input type="number" class="erp-input w-24" bind:value={year} min="2020" max="2035" />
    <input type="number" class="erp-input w-20" bind:value={month} min="1" max="12" />
    <button onclick={closePeriod} class="erp-btn-primary text-xs">Khóa kỳ (Close)</button>
  </div>
  <div class="flex flex-wrap items-center gap-2 pt-2 border-t border-slate-100">
    <input class="erp-input flex-1" placeholder="Lý do mở lại kỳ..." bind:value={reason} />
    <button onclick={reopenPeriod} class="erp-btn-secondary text-xs">Mở lại kỳ (Reopen)</button>
  </div>
</div>
