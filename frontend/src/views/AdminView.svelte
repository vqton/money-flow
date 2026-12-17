<script lang="ts">
  import CompanyAdmin from './admin/CompanyAdmin.svelte';
  import UserRbacAdmin from './admin/UserRbacAdmin.svelte';
  import PeriodControl from './admin/PeriodControl.svelte';
  import AuditLogView from './admin/AuditLogView.svelte';
  import SystemMasterDataView from './admin/SystemMasterDataView.svelte';
  import RegulatoryCatalogView from './admin/RegulatoryCatalogView.svelte';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  type AdminTab = 'companies' | 'users' | 'periods' | 'audit' | 'system' | 'regulatory';
  let activeTab = $state<AdminTab>('companies');
</script>

<section class="space-y-4">
  <div>
    <h2 class="text-lg font-semibold text-slate-900 m-0">Quản trị hệ thống (Administration)</h2>
    <p class="text-xs text-slate-500 mt-0.5">Quản lý đơn vị, người dùng RBAC, khóa kỳ kế toán và nhật ký kiểm toán</p>
  </div>

  <div class="flex flex-wrap gap-2 border-b border-slate-200 pb-2">
    <button
      onclick={() => (activeTab = 'companies')}
      class="px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer {activeTab === 'companies' ? 'bg-indigo-600 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200'}"
    >
      1. Đơn vị / Khách hàng
    </button>
    <button
      onclick={() => (activeTab = 'users')}
      class="px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer {activeTab === 'users' ? 'bg-indigo-600 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200'}"
    >
      2. Người dùng & Phân quyền
    </button>
    <button
      onclick={() => (activeTab = 'periods')}
      class="px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer {activeTab === 'periods' ? 'bg-indigo-600 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200'}"
    >
      3. Kỳ kế toán
    </button>
    <button
      onclick={() => (activeTab = 'audit')}
      class="px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer {activeTab === 'audit' ? 'bg-indigo-600 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200'}"
    >
      4. Nhật ký thao tác
    </button>
    <button
      onclick={() => (activeTab = 'system')}
      class="px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer {activeTab === 'system' ? 'bg-indigo-600 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200'}"
    >
      5. Danh mục Hệ thống (Layer 1)
    </button>
    <button
      onclick={() => (activeTab = 'regulatory')}
      class="px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer {activeTab === 'regulatory' ? 'bg-indigo-600 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200'}"
    >
      6. Pháp lý (Layer 2)
    </button>
  </div>

  {#if activeTab === 'companies'}
    <CompanyAdmin {token} {onError} />
  {:else if activeTab === 'users'}
    <UserRbacAdmin {token} {companyId} {onStatus} {onError} />
  {:else if activeTab === 'periods'}
    <PeriodControl {token} {companyId} {onStatus} {onError} />
  {:else if activeTab === 'audit'}
    <AuditLogView {token} {companyId} {onError} />
  {:else if activeTab === 'system'}
    <SystemMasterDataView {token} {onError} />
  {:else}
    <RegulatoryCatalogView {token} {onError} />
  {/if}
</section>
