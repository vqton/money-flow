<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import type { ApAgingDto, ArAgingDto, SupplierDto, CustomerDto } from '../api/types.gen';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  let supTax = $state('');
  let supName = $state('');
  let custTax = $state('');
  let custName = $state('');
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
        body: { tax_code: custTax, name: custName, credit_limit: '50000000', payment_terms_days: 30 },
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

<section style="display: flex; flex-direction: column; gap: 1rem;">
  <h3>AP / AR</h3>
  <div style="display: flex; gap: 0.5rem;">
    <input placeholder="Supplier Tax" bind:value={supTax} />
    <input placeholder="Supplier Name" bind:value={supName} />
    <button onclick={createSupplier}>+ Supplier</button>
  </div>
  <div style="display: flex; gap: 0.5rem;">
    <input placeholder="Customer Tax" bind:value={custTax} />
    <input placeholder="Customer Name" bind:value={custName} />
    <button onclick={createCustomer}>+ Customer</button>
  </div>
  <div style="display: flex; gap: 0.5rem; align-items: center;">
    <label>Aging As Of: <input type="date" bind:value={asOf} /></label>
    <button onclick={loadAging}>Load AP/AR Aging</button>
  </div>
  <p>AP open bills: {apAging.length} | AR open invoices: {arAging.length}</p>
</section>
