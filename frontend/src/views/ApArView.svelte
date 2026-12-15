<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import type { ApAgingDto, ArAgingDto, SupplierDto, CustomerDto } from '../api/types.gen';
  import DataGrid from '../components/DataGrid.svelte';
  import { formatVnd } from '../lib/format';

  let subTab = $state<'ar' | 'ap' | 'aging'>('ar');

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  let supTax = $state('');
  let supName = $state('');
  let supAddress = $state('');
  let supEmail = $state('');
  let supBankNo = $state('');
  let supBankName = $state('');
  let custTax = $state('');
  let custName = $state('');
  let custAddress = $state('');
  let custEmail = $state('');
  let custPhone = $state('');
  let custCreditLimit = $state('50000000');
  let custTermsDays = $state(30);
  let asOf = $state('2026-12-31');
  let apAging = $state<ApAgingDto[]>([]);
  let arAging = $state<ArAgingDto[]>([]);

  async function createSupplier() {
    if (!companyId) return;
    onError('');
    try {
      const s = await apiRequest<SupplierDto>(`/api/v1/companies/${companyId}/ap/suppliers`, {
        method: 'POST',
        token,
        companyId,
        body: { tax_code: supTax, name: supName },
      });
      onStatus(`Created supplier #${s.id}: ${s.name}`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Supplier failed');
    }
  }

  async function createCustomer() {
    if (!companyId) return;
    onError('');
    try {
      const c = await apiRequest<CustomerDto>(`/api/v1/companies/${companyId}/ar/customers`, {
        method: 'POST',
        token,
        companyId,
        body: { tax_code: custTax, name: custName, credit_limit: custCreditLimit, payment_terms_days: Number(custTermsDays) },
      });
      onStatus(`Created customer #${c.id}: ${c.name}`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Customer failed');
    }
  }

  async function loadAging() {
    if (!companyId) return;
    onError('');
    try {
      apAging = await apiRequest<ApAgingDto[]>(`/api/v1/companies/${companyId}/ap/aging?as_of=${asOf}`, { token, companyId });
      arAging = await apiRequest<ArAgingDto[]>(`/api/v1/companies/${companyId}/ar/aging?as_of=${asOf}`, { token, companyId });
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Aging failed');
    }
  }
</script>

<section class="space-y-4">
  <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
    <div class="erp-card">
      <div class="text-xs font-medium text-slate-500">Phải thu khách hàng (131)</div>
      <div class="text-xl font-bold text-indigo-600 mt-1 tabular-nums">{arAging.length} khoản</div>
    </div>
    <div class="erp-card">
      <div class="text-xs font-medium text-slate-500">Phải trả nhà cung cấp (331)</div>
      <div class="text-xl font-bold text-slate-900 mt-1 tabular-nums">{apAging.length} khoản</div>
    </div>
    <div class="erp-card">
      <div class="text-xs font-medium text-slate-500">Ngày đối chiếu công nợ</div>
      <div class="text-xl font-bold text-slate-900 mt-1 tabular-nums">{asOf}</div>
    </div>
  </div>

  <div class="flex gap-2 border-b border-slate-200 pb-2">
    <button onclick={() => (subTab = 'ar')} class={subTab === 'ar' ? 'erp-btn-primary' : 'erp-btn-secondary'}>Bán hàng (AR)</button>
    <button onclick={() => (subTab = 'ap')} class={subTab === 'ap' ? 'erp-btn-primary' : 'erp-btn-secondary'}>Mua hàng (AP)</button>
    <button onclick={() => (subTab = 'aging')} class={subTab === 'aging' ? 'erp-btn-primary' : 'erp-btn-secondary'}>Công nợ (Aging)</button>
  </div>

  {#if subTab === 'ar'}
    <div class="erp-card space-y-3 max-w-xl">
      <h3 class="text-base font-semibold text-slate-900 m-0">Khách hàng (AR - 131)</h3>
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
        <input class="erp-input tabular-nums" placeholder="Mã số thuế KH" bind:value={custTax} />
        <input class="erp-input" placeholder="Tên khách hàng" bind:value={custName} />
        <input class="erp-input sm:col-span-2" placeholder="Địa chỉ" bind:value={custAddress} />
        <input class="erp-input" type="email" placeholder="Email (nhận HĐĐT)" bind:value={custEmail} />
        <input class="erp-input tabular-nums" placeholder="Điện thoại" bind:value={custPhone} />
        <input
          class="erp-input tabular-nums text-right"
          placeholder="Hạn mức nợ (VND)"
          value={formatVnd(custCreditLimit)}
          oninput={(e) => {
            custCreditLimit = e.currentTarget.value.replace(/\D/g, '') || '0';
          }}
        />
        <input class="erp-input tabular-nums" type="number" placeholder="Số ngày nợ" bind:value={custTermsDays} />
      </div>
      <button onclick={createCustomer} class="erp-btn-primary">Tạo Khách hàng</button>
    </div>
  {:else if subTab === 'ap'}
    <div class="erp-card space-y-3 max-w-xl">
      <h3 class="text-base font-semibold text-slate-900 m-0">Nhà cung cấp (AP - 331)</h3>
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
        <input class="erp-input tabular-nums" placeholder="Mã số thuế NCC" bind:value={supTax} />
        <input class="erp-input" placeholder="Tên nhà cung cấp" bind:value={supName} />
        <input class="erp-input sm:col-span-2" placeholder="Địa chỉ" bind:value={supAddress} />
        <input class="erp-input" type="email" placeholder="Email" bind:value={supEmail} />
        <input class="erp-input tabular-nums" placeholder="Số TK ngân hàng" bind:value={supBankNo} />
        <input class="erp-input sm:col-span-2" placeholder="Tên ngân hàng" bind:value={supBankName} />
      </div>
      <button onclick={createSupplier} class="erp-btn-primary">Tạo Nhà cung cấp</button>
    </div>
  {:else}
    <div class="erp-card space-y-4">
      <div class="flex flex-wrap items-center gap-2">
        <input class="erp-input w-40 tabular-nums" type="date" bind:value={asOf} />
        <button onclick={loadAging} class="erp-btn-primary">Tải Công nợ (Aging)</button>
      </div>
      <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div>
          <h4 class="text-sm font-semibold text-slate-800 mb-2">Phải thu (AR - 131)</h4>
          <DataGrid
            columns={[
              { key: 'customer_id', label: 'Khách hàng' },
              { key: 'total_outstanding', label: 'Còn phải thu', align: 'right' },
            ]}
            rows={arAging as unknown as Record<string, unknown>[]}
          />
        </div>
        <div>
          <h4 class="text-sm font-semibold text-slate-800 mb-2">Phải trả (AP - 331)</h4>
          <DataGrid
            columns={[
              { key: 'supplier_id', label: 'Nhà cung cấp' },
              { key: 'total_outstanding', label: 'Còn phải trả', align: 'right' },
            ]}
            rows={apAging as unknown as Record<string, unknown>[]}
          />
        </div>
      </div>
    </div>
  {/if}
</section>
