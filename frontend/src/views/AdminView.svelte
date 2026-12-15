<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import DataGrid from '../components/DataGrid.svelte';
  import { getRecentClientErrors } from '../lib/errorReporter';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  let username = $state('');
  let password = $state('');
  let userRole = $state('accountant');

  let companyCode = $state('');
  let companyName = $state('');

  let assignCompanyId = $state('');
  let assignUserId = $state('');
  let assignRole = $state('accountant');

  async function createUser() {
    onError('');
    try {
      await apiRequest('/api/v1/admin/users', {
        method: 'POST',
        token,
        companyId,
        body: { username, password, role: userRole },
      });
      onStatus(`User created: ${username}`);
      username = '';
      password = '';
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Create user failed');
    }
  }

  async function createCompany() {
    onError('');
    try {
      await apiRequest('/api/v1/admin/companies', {
        method: 'POST',
        token,
        companyId,
        body: { code: companyCode, name: companyName },
      });
      onStatus(`Company created: ${companyCode}`);
      companyCode = '';
      companyName = '';
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Create company failed');
    }
  }

  async function assignUser() {
    const targetId = assignCompanyId || companyId;
    if (!targetId) return;
    onError('');
    try {
      await apiRequest(`/api/v1/admin/companies/${targetId}/assign`, {
        method: 'POST',
        token,
        companyId,
        body: { user_id: assignUserId, role: assignRole },
      });
      onStatus(`Assigned ${assignUserId} to ${targetId}`);
      assignUserId = '';
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Assign user failed');
    }
  }
  let auditFilter = $state('');
  let auditLogs = $state<Array<{ ts: string; actor: string; action: string; target: string }>>([]);

  async function loadAuditLogs() {
    if (!token || !companyId) return;
    try {
      const q = auditFilter.trim() ? `?q=${encodeURIComponent(auditFilter.trim())}` : '';
      auditLogs = await apiRequest(`/api/v1/admin/audit-logs${q}`, {
        token,
        companyId,
      });
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Load audit logs failed');
    }
  }

  $effect(() => {
    void token;
    void companyId;
    void auditFilter;
    void loadAuditLogs();
  });
  let sysHealth = $state('unknown');
  let sysReady = $state('unknown');
  let sysMetrics = $state('');

  async function refreshSystemOps() {
    try {
      const h = await fetch('/health');
      sysHealth = h.ok ? 'OK' : `ERR ${h.status}`;
      const r = await fetch('/ready');
      sysReady = r.ok ? 'READY' : `ERR ${r.status}`;
      const m = await fetch('/metrics');
      sysMetrics = m.ok ? await m.text() : '';
    } catch {
      sysHealth = 'UNREACHABLE';
    }
  }
</script>

<section style="display: flex; flex-direction: column; gap: 1rem; max-width: 500px;">
  <h3>Admin</h3>

  <div style="display: flex; flex-direction: column; gap: 0.4rem;">
    <strong>Create User</strong>
    <input placeholder="Username" bind:value={username} />
    <input type="password" placeholder="Password" bind:value={password} />
    <input placeholder="Role" bind:value={userRole} />
    <button onclick={createUser}>Create User</button>
  </div>

  <div style="display: flex; flex-direction: column; gap: 0.4rem;">
    <strong>Create Company</strong>
    <input placeholder="Company Code" bind:value={companyCode} />
    <input placeholder="Company Name" bind:value={companyName} />
    <button onclick={createCompany}>Create Company</button>
  </div>

  <div style="display: flex; flex-direction: column; gap: 0.4rem;">
    <strong>Assign User to Company</strong>
    <input placeholder="Company ID (default: active)" bind:value={assignCompanyId} />
    <input placeholder="User ID" bind:value={assignUserId} />
    <input placeholder="Role" bind:value={assignRole} />
    <button onclick={assignUser}>Assign User</button>
  </div>
  <div class="space-y-2">
    <strong>Audit Trail (Nhật ký hệ thống)</strong>
    <DataGrid
      columns={[
        { key: 'ts', label: 'Time' },
        { key: 'actor', label: 'Actor' },
        { key: 'action', label: 'Action' },
        { key: 'target', label: 'Target' },
      ]}
      rows={auditLogs as unknown as Record<string, unknown>[]}
    />
  </div>
  <div class="erp-card space-y-2">
    <div class="flex items-center justify-between">
      <strong class="text-sm font-semibold text-slate-900">Vận hành hệ thống (System Operations)</strong>
      <button onclick={refreshSystemOps} class="erp-btn-secondary text-xs">Kiểm tra</button>
    </div>
    <div class="text-xs text-slate-700 flex gap-4">
      <span>Health: <strong>{sysHealth}</strong></span>
      <span>Ready: <strong>{sysReady}</strong></span>
      <span>Client Errors: <strong>{getRecentClientErrors().length}</strong></span>
    </div>
    {#if sysMetrics}
      <pre class="text-xs bg-slate-50 border border-slate-200 rounded p-2 overflow-x-auto">{sysMetrics}</pre>
    {/if}
  </div>
</section>
