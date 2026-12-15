<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import EntryForm from './EntryForm.svelte';

  interface Props {
    open: boolean;
    token: string | null;
    companyId: string;
    onClose: () => void;
    onCreated: (partner: { code: string; name: string }) => void;
  }

  let { open, token, companyId, onClose, onCreated }: Props = $props();

  let code = $state('');
  let name = $state('');
  let kind = $state<'CUSTOMER' | 'SUPPLIER' | 'BOTH'>('BOTH');
  let err = $state('');
  let saving = $state(false);

  async function submit() {
    if (!code.trim() || !name.trim()) {
      err = 'Mã và Tên đối tượng là bắt buộc.';
      return;
    }
    saving = true;
    err = '';
    try {
      await apiRequest(`/api/v1/companies/${companyId}/master-data/partners`, {
        method: 'POST',
        token,
        companyId,
        body: { code: code.trim(), name: name.trim(), kind },
      });
      onCreated({ code: code.trim(), name: name.trim() });
      code = '';
      name = '';
      onClose();
    } catch (e) {
      err = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể tạo đối tượng';
    } finally {
      saving = false;
    }
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 bg-slate-900/40 flex items-center justify-center p-4">
    <div class="w-full max-w-lg">
      <EntryForm title="Thêm nhanh Đối tượng (KH / NCC)" error={err} submitting={saving} submitLabel="Lưu đối tượng" onSubmit={submit} onCancel={onClose}>
        <label class="flex flex-col gap-1 text-xs font-medium text-slate-700">
          Mã đối tượng *
          <input class="erp-input" placeholder="KH002" bind:value={code} />
        </label>
        <label class="flex flex-col gap-1 text-xs font-medium text-slate-700">
          Loại
          <select class="erp-input" bind:value={kind}>
            <option value="CUSTOMER">Khách hàng</option>
            <option value="SUPPLIER">Nhà cung cấp</option>
            <option value="BOTH">Cả hai</option>
          </select>
        </label>
        <label class="flex flex-col gap-1 text-xs font-medium text-slate-700 sm:col-span-2">
          Tên đối tượng *
          <input class="erp-input" placeholder="Công ty TNHH..." bind:value={name} />
        </label>
      </EntryForm>
    </div>
  </div>
{/if}
