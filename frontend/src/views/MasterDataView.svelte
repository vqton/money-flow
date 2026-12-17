<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import DataGrid from '../components/DataGrid.svelte';
  import EntryForm from '../components/EntryForm.svelte';
  import { Users, Truck, UserCheck, Package, BookOpen, Landmark, Building, Coins, Percent, Ruler, ArrowLeft } from 'lucide-svelte';

  interface Props {
    token: string | null;
    companyId: string;
  }
  let { token, companyId }: Props = $props();

  interface MasterItem {
    code: string;
    name: string;
    is_active?: boolean;
    details?: Record<string, unknown>;
  }

  type Category = 'customers' | 'vendors' | 'employees' | 'items' | 'coa' | 'bank_accounts' | 'assets' | 'currencies' | 'tax' | 'uoms';

  let viewMode = $state<'hub' | 'detail'>('hub');
  let subTab = $state<Category>('customers');
  let rows = $state<MasterItem[]>([]);
  let errorMsg = $state('');
  let newCode = $state('');
  let newName = $state('');

  // Extended P0-P2 fields
  let taxCode = $state('');
  let address = $state('');
  let phone = $state('');
  let email = $state('');
  let creditLimit = $state('0');
  let unit = $state('Cái');
  let vatRate = $state('10');
  let accountNumber = $state('');
  let bankName = $state('');
  let assetType = $state('TSCD');
  let originalCost = $state('0');
  let exchangeRate = $state('1');

  const HUB_GROUPS: { id: Category; title: string; desc: string; icon: typeof Users }[] = [
    { id: 'customers', title: '1. Khách hàng (AR - 131)', desc: 'MST, Địa chỉ, Email HĐĐT, Hạn mức nợ', icon: Users },
    { id: 'vendors', title: '2. Nhà cung cấp (AP - 331)', desc: 'MST, Địa chỉ, TK ngân hàng chi trả', icon: Truck },
    { id: 'employees', title: '3. Nhân viên (141 / 334)', desc: 'Nhân viên tạm ứng, lương, phòng ban', icon: UserCheck },
    { id: 'items', title: '4. Vật tư hàng hóa', desc: 'VTHH, ĐVT, Thuế suất GTGT, TK 156/511/632', icon: Package },
    { id: 'coa', title: '5. Hệ thống Tài khoản', desc: 'Hệ thống TK kế toán (TT99/TT133)', icon: BookOpen },
    { id: 'bank_accounts', title: '6. Tài khoản Ngân hàng', desc: 'Số TK, Ngân hàng, Chi nhánh, Tiền tệ', icon: Landmark },
    { id: 'assets', title: '7. Tài sản & Chi phí', desc: 'TSCĐ (211), CCDC (242), Đối tượng THCP (154)', icon: Building },
    { id: 'currencies', title: '8. Loại tiền (FX)', desc: 'VND (hạch toán), USD, EUR, Tỷ giá quy đổi', icon: Coins },
    { id: 'tax', title: '9. Biểu thuế (Tax)', desc: 'Thuế GTGT 0/5/8/10/KCT (Luật định)', icon: Percent },
    { id: 'uoms', title: '10. Đơn vị tính (UOM)', desc: 'Cái, Chiếc, Hộp, Thùng, Kg, Lít, Mét', icon: Ruler },
  ];

  const CURRENCY_ROWS: MasterItem[] = [
    { code: 'VND', name: 'Đồng Việt Nam (Tiền hạch toán)', is_active: true },
    { code: 'USD', name: 'Đô la Mỹ (USD)', is_active: true },
    { code: 'EUR', name: 'Euro (EUR)', is_active: true },
  ];

  const TAX_ROWS: MasterItem[] = [
    { code: 'VAT0', name: 'Thuế GTGT 0%', is_active: true },
    { code: 'VAT5', name: 'Thuế GTGT 5%', is_active: true },
    { code: 'VAT8', name: 'Thuế GTGT 8%', is_active: true },
    { code: 'VAT10', name: 'Thuế GTGT 10%', is_active: true },
    { code: 'KCT', name: 'Không chịu thuế GTGT', is_active: true },
  ];

  function backendKind(cat: Category): string {
    if (cat === 'customers' || cat === 'vendors' || cat === 'employees') return 'partners';
    return cat;
  }

  function partnerTypeFor(cat: Category): string {
    if (cat === 'vendors') return 'VENDOR';
    if (cat === 'employees') return 'EMPLOYEE';
    return 'CUSTOMER';
  }

  async function loadMasterData() {
    if (subTab === 'tax') {
      rows = TAX_ROWS;
      errorMsg = '';
      return;
    }
    if (!token || !companyId) return;
    errorMsg = '';
    try {
      const kind = backendKind(subTab);
      const data = await apiRequest<MasterItem[]>(`/api/v1/master-data/${kind}`, {
        token,
        companyId,
      });
      if (kind === 'partners') {
        const expected = partnerTypeFor(subTab);
        rows = data.filter((r) => ((r.details?.partner_type as string) || 'CUSTOMER') === expected);
      } else {
        rows = data;
      }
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

  function openCategory(cat: Category) {
    subTab = cat;
    viewMode = 'detail';
  }

  async function addItem() {
    if (!newCode.trim() || !newName.trim()) {
      errorMsg = 'Mã và Tên là bắt buộc.';
      return;
    }
    errorMsg = '';
    const kind = backendKind(subTab);
    let details: Record<string, unknown> = {};
    if (kind === 'partners') {
      details = {
        partner_type: partnerTypeFor(subTab),
        tax_code: taxCode.trim(),
        address: address.trim(),
        phone: phone.trim(),
        email: email.trim(),
        credit_limit: creditLimit.trim() || '0',
      };
    } else if (kind === 'items') {
      details = { unit: unit.trim() || 'Cái', vat_rate: vatRate };
    } else if (kind === 'bank_accounts') {
      details = { account_number: accountNumber.trim(), bank_name: bankName.trim(), currency: 'VND' };
    } else if (kind === 'assets') {
      details = { asset_type: assetType, original_cost: originalCost.trim() || '0' };
    } else if (kind === 'currencies') {
      details = { exchange_rate: exchangeRate.trim() || '1' };
    }
    try {
      await apiRequest(`/api/v1/master-data/${kind}`, {
        method: 'POST',
        token,
        companyId,
        body: { code: newCode.trim(), name: newName.trim(), details },
      });
      newCode = '';
      newName = '';
      taxCode = '';
      address = '';
      phone = '';
      email = '';
      accountNumber = '';
      bankName = '';
      await loadMasterData();
    } catch (e) {
      errorMsg = e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể thêm danh mục';
    }
  }
</script>

<section class="space-y-4">
  {#if viewMode === 'hub'}
    <div>
      <h2 class="text-lg font-semibold text-slate-900 m-0">Danh mục (Master Data Hub)</h2>
      <p class="text-xs text-slate-500 mt-0.5">Chọn nhóm danh mục để xem, tìm kiếm và thêm mới</p>
    </div>

    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
      {#each HUB_GROUPS as g}
        {@const Icon = g.icon}
        <button
          onclick={() => openCategory(g.id)}
          class="erp-card text-left hover:border-indigo-500 hover:bg-indigo-50/30 transition cursor-pointer flex items-start gap-3"
        >
          <div class="p-2 rounded-lg bg-indigo-50 text-indigo-600">
            <Icon class="w-5 h-5" />
          </div>
          <div>
            <div class="text-sm font-semibold text-slate-900">{g.title}</div>
            <div class="text-xs text-slate-500 mt-0.5">{g.desc}</div>
          </div>
        </button>
      {/each}
    </div>
  {:else}
    <div class="flex items-center gap-3">
      <button onclick={() => (viewMode = 'hub')} class="erp-btn-secondary flex items-center gap-1.5 text-xs">
        <ArrowLeft class="w-3.5 h-3.5" /> Quay lại Danh mục
      </button>
      <h2 class="text-base font-semibold text-slate-900 m-0">
        {HUB_GROUPS.find((g) => g.id === subTab)?.title ?? subTab}
      </h2>
    </div>

    {#if subTab !== 'tax'}
      <EntryForm title="Thêm mới / Cập nhật" error={errorMsg} submitLabel="+ Lưu" onSubmit={addItem}>
        <input class="erp-input" placeholder="Mã (Code)" bind:value={newCode} />
        <input class="erp-input" placeholder="Tên (Name)" bind:value={newName} />
        {#if subTab === 'customers' || subTab === 'vendors'}
          <input class="erp-input" placeholder="Mã số thuế" bind:value={taxCode} />
          <input class="erp-input" placeholder="Địa chỉ" bind:value={address} />
          <input class="erp-input" placeholder="Email" bind:value={email} />
          <input class="erp-input" placeholder="Điện thoại" bind:value={phone} />
        {:else if subTab === 'employees'}
          <input class="erp-input" placeholder="Điện thoại" bind:value={phone} />
          <input class="erp-input" placeholder="Email" bind:value={email} />
        {:else if subTab === 'items'}
          <input class="erp-input" placeholder="Đơn vị tính" bind:value={unit} />
          <select class="erp-input" bind:value={vatRate}>
            <option value="0">VAT 0%</option>
            <option value="5">VAT 5%</option>
            <option value="8">VAT 8%</option>
            <option value="10">VAT 10%</option>
          </select>
        {:else if subTab === 'bank_accounts'}
          <input class="erp-input" placeholder="Số tài khoản" bind:value={accountNumber} />
          <input class="erp-input" placeholder="Tên ngân hàng" bind:value={bankName} />
        {:else if subTab === 'assets'}
          <select class="erp-input" bind:value={assetType}>
            <option value="TSCD">TSCĐ (211)</option>
            <option value="CCDC">CCDC (242)</option>
            <option value="THCP">Đối tượng THCP (154)</option>
          </select>
          <input class="erp-input" placeholder="Nguyên giá" bind:value={originalCost} />
        {:else if subTab === 'currencies'}
          <input class="erp-input" placeholder="Tỷ giá (VND)" bind:value={exchangeRate} />
        {/if}
      </EntryForm>
    {/if}

    <DataGrid
      columns={[
        { key: 'code', label: 'Mã' },
        { key: 'name', label: 'Tên' },
      ]}
      rows={rows.map((r) => ({ ...r, ...(r.details ?? {}) })) as Record<string, unknown>[]}
    />
  {/if}
</section>
