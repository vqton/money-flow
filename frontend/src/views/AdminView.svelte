<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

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
  <div style="display: flex; flex-direction: column; gap: 0.4rem;">
    <strong>Audit Trail (Nhật ký hệ thống)</strong>
    <input placeholder="Filter by actor / action..." bind:value={auditFilter} />
    <table border="1" cellpadding="4" style="border-collapse: collapse; font-size: 0.85rem;">
      <thead><tr><th>Time</th><th>Actor</th><th>Action</th><th>Target</th></tr></thead>
      <tbody>
        {#each auditLogs.filter((l) => !auditFilter || l.actor.includes(auditFilter) || l.action.includes(auditFilter)) as log}
          <tr><td>{log.ts}</td><td>{log.actor}</td><td>{log.action}</td><td>{log.target}</td></tr>
        {/each}
      </tbody>
    </table>
  </div>
</section>
