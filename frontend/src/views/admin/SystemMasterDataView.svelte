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

  const CATEGORIES = [
    { key: '', label: 'Tất cả' },
    { key: 'ROLE', label: 'Vai trò' },
    { key: 'VOUCHER_TYPE', label: 'Loại chứng từ' },
    { key: 'CURRENCY', label: 'Tiền tệ' },
    { key: 'UOM', label: 'Đơn vị tính' },
    { key: 'PAYMENT_METHOD', label: 'Thanh toán' },
    { key: 'WORKFLOW_STATUS', label: 'Trạng thái' },
    { key: 'DOCUMENT_CATEGORY', label: 'Tài liệu' },
  ] as const;

  function countFor(cat: string): number {
    return cat ? items.filter((i) => i.category === cat).length : items.length;
  }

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
  <div class="flex flex-wrap gap-1.5">
    {#each CATEGORIES as cat (cat.key)}
      <button
        onclick={() => (categoryFilter = cat.key)}
        class="px-2.5 py-1 rounded-lg text-xs font-medium cursor-pointer {categoryFilter === cat.key
          ? 'bg-indigo-600 text-white'
          : 'bg-slate-100 text-slate-700 hover:bg-slate-200'}"
      >
        {cat.label} ({countFor(cat.key)})
      </button>
    {/each}
  </div>

  <div class="erp-card flex flex-wrap items-center justify-between gap-2">
    <input class="erp-input w-64" placeholder="Tìm mã hoặc tên..." bind:value={search} />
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
