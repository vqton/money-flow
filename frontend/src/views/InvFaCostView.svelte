<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  let sku = $state('');
  let itemName = $state('');
  let costingMethod = $state('FIFO');

  let assetCode = $state('');
  let assetName = $state('');
  let assetCost = $state('10000000');
  let usefulLifeMonths = $state(36);
  let isPassengerCar = $state(false);

  let periodYm = $state('2026-01');
  let openingWip = $state('0');
  let directMaterial = $state('0');
  let directLabor = $state('0');
  let overhead = $state('0');
  let closingWip = $state('0');

  async function createInvItem() {
    if (!companyId) return;
    onError('');
    try {
      const res = await apiRequest<{ id: number; sku: string; name: string }>(
        `/api/v1/companies/${companyId}/inv/items`,
        {
          method: 'POST',
          token,
          companyId,
          body: JSON.stringify({
            sku,
            name: itemName,
            costing_method: costingMethod || null,
          }),
        },
      );
      onStatus(`Inventory item #${res.id} (${res.sku}) created`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Create inventory item failed');
    }
  }

  async function createFaAsset() {
    if (!companyId) return;
    onError('');
    try {
      const res = await apiRequest<{ id: number; asset_code: string; cost: string }>(
        `/api/v1/companies/${companyId}/fa/assets`,
        {
          method: 'POST',
          token,
          companyId,
          body: JSON.stringify({
            asset_code: assetCode,
            name: assetName,
            cost: assetCost,
            useful_life_months: Number(usefulLifeMonths),
            is_passenger_car_under_9_seats: isPassengerCar,
          }),
        },
      );
      onStatus(`Fixed asset #${res.id} (${res.asset_code}) created: ${res.cost} VND`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Create fixed asset failed');
    }
  }

  async function upsertCostPool() {
    if (!companyId) return;
    onError('');
    try {
      const res = await apiRequest<{ id: number; period_ym: string }>(
        `/api/v1/companies/${companyId}/cost/pools`,
        {
          method: 'POST',
          token,
          companyId,
          body: JSON.stringify({
            period_ym: periodYm,
            opening_wip_154: openingWip,
            direct_material_621: directMaterial,
            direct_labor_622: directLabor,
            overhead_627: overhead,
            closing_wip_154: closingWip,
          }),
        },
      );
      onStatus(`Cost pool #${res.id} saved for ${res.period_ym}`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Save cost pool failed');
    }
  }
</script>

<section class="erp-card space-y-4 max-w-2xl">
  <h3>Inventory, Fixed Assets &amp; Costing</h3>

  <div style="display: flex; flex-direction: column; gap: 0.4rem;">
    <strong>Inventory Item</strong>
    <input class="erp-input" placeholder="SKU" bind:value={sku} />
    <input class="erp-input" placeholder="Item Name" bind:value={itemName} />
    <input class="erp-input" placeholder="Costing Method (FIFO/WEIGHTED_AVG)" bind:value={costingMethod} />
    <button class="erp-btn-primary" onclick={createInvItem}>Create Item</button>
  </div>

  <div style="display: flex; flex-direction: column; gap: 0.4rem;">
    <strong>Fixed Asset</strong>
    <input class="erp-input" placeholder="Asset Code" bind:value={assetCode} />
    <input class="erp-input" placeholder="Asset Name" bind:value={assetName} />
    <input class="erp-input" placeholder="Cost (VND)" bind:value={assetCost} />
    <input class="erp-input" type="number" placeholder="Useful Life (months)" bind:value={usefulLifeMonths} />
    <label>
      <input class="erp-input" type="checkbox" bind:checked={isPassengerCar} />
      Passenger car under 9 seats
    </label>
    <button class="erp-btn-primary" onclick={createFaAsset}>Create Asset</button>
  </div>

  <div style="display: flex; flex-direction: column; gap: 0.4rem;">
    <strong>Cost Pool</strong>
    <input class="erp-input" placeholder="Period (YYYY-MM)" bind:value={periodYm} />
    <input class="erp-input" placeholder="Opening WIP (154)" bind:value={openingWip} />
    <input class="erp-input" placeholder="Direct Material (621)" bind:value={directMaterial} />
    <input class="erp-input" placeholder="Direct Labor (622)" bind:value={directLabor} />
    <input class="erp-input" placeholder="Overhead (627)" bind:value={overhead} />
    <input class="erp-input" placeholder="Closing WIP (154)" bind:value={closingWip} />
    <button class="erp-btn-primary" onclick={upsertCostPool}>Save Cost Pool</button>
  </div>
</section>
