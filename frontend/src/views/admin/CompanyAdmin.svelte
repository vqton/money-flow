<script lang="ts">
  import { apiRequest, ApiClientError } from '../../api/client';
  import DataGrid from '../../components/DataGrid.svelte';

  interface Props {
    token: string | null;
    onError: (msg: string) => void;
  }
  let { token, onError }: Props = $props();

  interface CompanyRow {
    id: string;
    name: string;
    status: string;
  }

  let rows = $state<CompanyRow[]>([]);
  let newId = $state('');
  let newName = $state('');
  let lookingUp = $state(false);
  let opsCompanyId = $state('');
  let opsMsg = $state('');

  async function backupCompany() {
    if (!opsCompanyId.trim()) return;
    opsMsg = 'Đang sao lưu...';
    try {
      const res = await apiRequest<{ sha256: string; backup_path: string }>(
        `/api/v1/admin/companies/${encodeURIComponent(opsCompanyId.trim())}/backup`,
        { method: 'POST', token },
      );
      opsMsg = `Sao lưu thành công (${res.sha256.slice(0, 12)}…) → ${res.backup_path}`;
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể sao lưu DB');
      opsMsg = '';
    }
  }

  async function checkHealth() {
    if (!opsCompanyId.trim()) return;
    opsMsg = 'Đang kiểm tra...';
    try {
      const res = await apiRequest<{
        integrity_ok: boolean;
        db_size_bytes: number;
        wal_size_bytes: number;
        schema_version: number;
      }>(`/api/v1/admin/companies/${encodeURIComponent(opsCompanyId.trim())}/health`, {
        token,
      });
      opsMsg = `DB ${res.integrity_ok ? 'OK' : 'LỖI'} · Schema v${res.schema_version} · ${(res.db_size_bytes / 1024).toFixed(1)} KB (WAL ${(res.wal_size_bytes / 1024).toFixed(1)} KB)`;
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể kiểm tra DB');
      opsMsg = '';
    }
  }

  async function lookupTaxCode() {
    const mst = newId.trim();
    if (!mst) {
      onError('Vui lòng nhập MST trước khi tra cứu.');
      return;
    }
    lookingUp = true;
    try {
      const resp = await fetch(`https://api.vietqr.io/v2/business/${encodeURIComponent(mst)}`);
      const json = (await resp.json()) as { code?: string; desc?: string; data?: { name?: string } };
      if (json.code === '00' && json.data?.name) {
        newName = json.data.name;
      } else {
        onError(json.desc || 'Không tìm thấy thông tin MST.');
      }
    } catch {
      onError('Không thể kết nối dịch vụ tra cứu MST.');
    } finally {
      lookingUp = false;
    }
  }

  async function load() {
    if (!token) return;
    try {
      rows = await apiRequest<CompanyRow[]>('/api/v1/admin/companies', { token });
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể tải danh sách công ty');
    }
  }

  async function createCompany() {
    if (!token || !newId.trim() || !newName.trim()) {
      onError('Vui lòng nhập MST và Tên doanh nghiệp.');
      return;
    }
    try {
      await apiRequest<CompanyRow>('/api/v1/admin/companies', {
        method: 'POST',
        token,
        body: { id: newId.trim(), name: newName.trim() },
      });
      newId = '';
      newName = '';
      await load();
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể tạo công ty');
    }
  }

  $effect(() => {
    void token;
    void load();
  });
</script>

<div class="space-y-3">
  <div class="erp-card flex flex-wrap items-center gap-2">
    <input class="erp-input w-40" placeholder="MST (vd: 0300588569)" bind:value={newId} />
    <button onclick={lookupTaxCode} disabled={lookingUp} class="erp-btn-secondary text-xs">
      {lookingUp ? 'Đang tra cứu...' : 'Tra cứu MST'}
    </button>
    <input class="erp-input flex-1 min-w-48" placeholder="Tên doanh nghiệp" bind:value={newName} />
    <button onclick={createCompany} class="erp-btn-primary text-xs">+ Tạo công ty</button>
  </div>
  <DataGrid
    columns={[
      { key: 'id', label: 'MST' },
      { key: 'name', label: 'Tên doanh nghiệp' },
      { key: 'status', label: 'Trạng thái' },
    ]}
    rows={rows as unknown as Record<string, unknown>[]}
  />
  <div class="erp-card flex flex-wrap items-center gap-2">
    <select class="erp-input w-56" bind:value={opsCompanyId}>
      <option value="">-- Chọn MST vận hành DB --</option>
      {#each rows as r}
        <option value={r.id}>{r.id} — {r.name}</option>
      {/each}
    </select>
    <button onclick={checkHealth} disabled={!opsCompanyId} class="erp-btn-secondary text-xs">
      Kiểm tra sức khỏe DB
    </button>
    <button onclick={backupCompany} disabled={!opsCompanyId} class="erp-btn-primary text-xs">
      Sao lưu DB (VACUUM INTO)
    </button>
    {#if opsMsg}
      <span class="text-xs text-slate-600">{opsMsg}</span>
    {/if}
  </div>
</div>
