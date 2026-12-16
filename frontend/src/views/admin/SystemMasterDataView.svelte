<script lang="ts">
  import { apiRequest, ApiClientError } from '../../api/client';
  import DataGrid from '../../components/DataGrid.svelte';

  interface Props {
    token: string | null;
    onError: (msg: string) => void;
  }
  let { token, onError }: Props = $props();

  interface SystemMasterItem {
    category: string;
    version: string;
    code: string;
    name_vi: string;
    name_en: string;
    is_active: boolean;
  }

  let items = $state<SystemMasterItem[]>([]);
  let categoryFilter = $state('');
  let search = $state('');

  const filtered = $derived(
    items.filter((it) => {
      if (categoryFilter && it.category !== categoryFilter) return false;
      if (search.trim()) {
        const q = search.trim().toLowerCase();
        return (
          it.code.toLowerCase().includes(q) ||
          it.name_vi.toLowerCase().includes(q) ||
          it.name_en.toLowerCase().includes(q)
        );
      }
      return true;
    }),
  );

  async function load() {
    if (!token) return;
    try {
      items = await apiRequest<SystemMasterItem[]>('/api/v1/system/master-data', { token });
    } catch (e) {
      onError(
        e instanceof ApiClientError
          ? `${e.body.code}: ${e.body.message}`
          : 'Không thể tải danh mục hệ thống (Layer 1)',
      );
    }
  }

  $effect(() => {
    void token;
    void load();
  });
</script>

<div class="space-y-3">
  <div class="erp-card flex flex-wrap items-center justify-between gap-2">
    <div class="flex flex-wrap items-center gap-2">
      <select class="erp-input w-48" bind:value={categoryFilter}>
        <option value="">Tất cả nhóm ({items.length})</option>
        <option value="ROLE">Vai trò Hệ thống (ROLE)</option>
        <option value="VOUCHER_TYPE">Loại Chứng từ (VOUCHER_TYPE)</option>
        <option value="CURRENCY">Tiền tệ (CURRENCY)</option>
        <option value="UOM">Đơn vị Tính (UOM)</option>
        <option value="PAYMENT_METHOD">Thanh toán (PAYMENT_METHOD)</option>
        <option value="WORKFLOW_STATUS">Trạng thái (WORKFLOW_STATUS)</option>
        <option value="DOCUMENT_CATEGORY">Tài liệu (DOCUMENT_CATEGORY)</option>
      </select>
      <input class="erp-input w-56" placeholder="Tìm mã hoặc tên..." bind:value={search} />
    </div>
    <span class="text-xs px-2 py-1 rounded bg-slate-100 text-slate-600 font-medium">
      Chỉ đọc • SYSTEM_IMMUTABLE
    </span>
  </div>

  <DataGrid
    columns={[
      { key: 'category', label: 'Nhóm' },
      { key: 'code', label: 'Mã' },
      { key: 'name_vi', label: 'Tên tiếng Việt' },
      { key: 'name_en', label: 'Tên tiếng Anh' },
      { key: 'version', label: 'Phiên bản' },
    ]}
    rows={filtered as unknown as Record<string, unknown>[]}
  />
</div>
