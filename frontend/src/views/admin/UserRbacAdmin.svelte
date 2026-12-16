<script lang="ts">
  import { apiRequest, ApiClientError } from '../../api/client';
  import DataGrid from '../../components/DataGrid.svelte';
  import EntryForm from '../../components/EntryForm.svelte';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  interface UserRow {
    id: number;
    username: string;
    is_system_admin: boolean;
  }

  let users = $state<UserRow[]>([]);
  let username = $state('');
  let password = $state('');
  let isSystemAdmin = $state(false);
  let formError = $state('');

  let assignUserId = $state('');
  let assignCompanyId = $state('');
  let assignRole = $state('ClientAccountant');

  $effect(() => {
    if (companyId) assignCompanyId = companyId;
  });

  async function loadUsers() {
    if (!token) return;
    try {
      users = await apiRequest<UserRow[]>('/api/v1/admin/users', { token });
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể tải danh sách user');
    }
  }

  $effect(() => {
    void token;
    void loadUsers();
  });

  async function createUser() {
    if (!username.trim() || !password) {
      formError = 'Username và password là bắt buộc.';
      return;
    }
    formError = '';
    try {
      await apiRequest('/api/v1/admin/users', {
        method: 'POST',
        token,
        body: { username: username.trim(), password, is_system_admin: isSystemAdmin },
      });
      onStatus(`Đã tạo user ${username.trim()}`);
      username = '';
      password = '';
      await loadUsers();
    } catch (e) {
      formError = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể tạo user';
    }
  }

  async function assignCompany() {
    if (!assignUserId.trim() || !assignCompanyId.trim()) return;
    try {
      await apiRequest('/api/v1/admin/assignments', {
        method: 'POST',
        token,
        body: { user_id: Number(assignUserId), company_id: assignCompanyId.trim(), role: assignRole },
      });
      onStatus(`Đã gán user #${assignUserId} -> ${assignCompanyId} (${assignRole})`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể gán quyền');
    }
  }
</script>

<div class="space-y-4">
  <EntryForm title="Tạo người dùng mới" error={formError} submitLabel="+ Tạo User" onSubmit={createUser}>
    <input class="erp-input" placeholder="Tên đăng nhập" bind:value={username} />
    <input class="erp-input" type="password" placeholder="Mật khẩu" bind:value={password} />
    <label class="flex items-center gap-1.5 text-xs text-slate-700">
      <input type="checkbox" bind:checked={isSystemAdmin} /> SystemAdmin
    </label>
  </EntryForm>

  <EntryForm title="Gán quyền công ty (RBAC)" submitLabel="Gán quyền" onSubmit={assignCompany}>
    <input class="erp-input" placeholder="User ID" bind:value={assignUserId} />
    <input class="erp-input" placeholder="MST Công ty" bind:value={assignCompanyId} />
    <select class="erp-input" bind:value={assignRole}>
      <option value="ChiefAccountant">ChiefAccountant</option>
      <option value="ClientAccountant">ClientAccountant</option>
      <option value="Auditor">Auditor</option>
    </select>
  </EntryForm>

  <DataGrid
    columns={[
      { key: 'id', label: 'ID' },
      { key: 'username', label: 'Tài khoản' },
      { key: 'is_system_admin', label: 'SystemAdmin' },
    ]}
    rows={users as unknown as Record<string, unknown>[]}
  />
</div>
