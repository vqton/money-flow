<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

  interface Props {
    token: string | null;
    companyId: string;
  }
  let { token, companyId }: Props = $props();

  interface MasterItem {
    code: string;
    name: string;
  }

  let subTab = $state<'coa' | 'partners' | 'items'>('coa');
  let search = $state('');
  let rows = $state<MasterItem[]>([]);
  let errorMsg = $state('');
  let newCode = $state('');
  let newName = $state('');

  async function loadMasterData() {
    if (!token || !companyId) return;
    errorMsg = '';
    try {
      rows = await apiRequest<MasterItem[]>(`/api/v1/master-data/${subTab}`, {
        token,
        companyId,
      });
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Failed to load master data';
    }
  }

  $effect(() => {
    void subTab;
    void companyId;
    void token;
    void loadMasterData();
  });

  let activeList = $derived(
    rows.filter(
      (x) =>
        x.code.toLowerCase().includes(search.toLowerCase()) ||
        x.name.toLowerCase().includes(search.toLowerCase()),
    ),
  );

  async function addItem() {
    if (!token || !companyId || !newCode.trim() || !newName.trim()) return;
    errorMsg = '';
    try {
      await apiRequest(`/api/v1/master-data/${subTab}`, {
        method: 'POST',
        token,
        companyId,
        body: { code: newCode.trim(), name: newName.trim() },
      });
      newCode = '';
      newName = '';
      await loadMasterData();
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Failed to save item';
    }
  }
</script>

<section>
  <h2 style="margin-top: 0;">Danh mục (Master Data)</h2>
  {#if errorMsg}
    <p style="color: #b91c1c; font-size: 0.875rem;">{errorMsg}</p>
  {/if}
  <div style="display: flex; gap: 0.5rem; margin-bottom: 0.75rem;">
    <button onclick={() => (subTab = 'coa')}>Tài khoản (CoA)</button>
    <button onclick={() => (subTab = 'partners')}>Khách hàng / NCC</button>
    <button onclick={() => (subTab = 'items')}>Vật tư / Hàng hóa</button>
    <input placeholder="Tìm mã / tên..." bind:value={search} style="margin-left: auto;" />
  </div>

  <div style="display: flex; gap: 0.5rem; margin-bottom: 0.75rem;">
    <input placeholder="Mã (Code)" bind:value={newCode} style="width: 120px;" />
    <input placeholder="Tên (Name)" bind:value={newName} style="width: 240px;" />
    <button onclick={addItem}>+ Thêm</button>
  </div>

  <table border="1" cellpadding="6" style="border-collapse: collapse; width: 100%; max-width: 640px;">
    <thead><tr><th>Mã</th><th>Tên</th></tr></thead>
    <tbody>
      {#each activeList as row}
        <tr><td>{row.code}</td><td>{row.name}</td></tr>
      {/each}
    </tbody>
  </table>
</section>
