<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  let regime = $state<'TT99' | 'TT133'>('TT99');
  let costingMethod = $state('WEIGHTED_AVG_MONTHLY');
  let vatMethod = $state('DEDUCTION');
  let fiscalMonth = $state(1);

  let companyName = $state('');
  let address = $state('');
  let directorName = $state('');
  let chiefAccountantName = $state('');
  let allowNegativeInventory = $state(false);

  async function loadSettings() {
    if (!token || !companyId) return;
    try {
      const s = await apiRequest<{
        regime: 'TT99' | 'TT133';
        costing_method: string;
        vat_method: string;
        fiscal_year_start_month: number;
        company_name?: string;
        address?: string;
        director_name?: string;
        chief_accountant_name?: string;
        allow_negative_inventory?: boolean;
      }>(`/api/v1/companies/${companyId}/settings`, { token, companyId });
      regime = s.regime;
      costingMethod = s.costing_method;
      vatMethod = s.vat_method;
      fiscalMonth = s.fiscal_year_start_month;
      companyName = s.company_name ?? '';
      address = s.address ?? '';
      directorName = s.director_name ?? '';
      chiefAccountantName = s.chief_accountant_name ?? '';
      allowNegativeInventory = Boolean(s.allow_negative_inventory);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể tải thiết lập');
    }
  }

  $effect(() => {
    void token;
    void companyId;
    void loadSettings();
  });

  async function saveSettings() {
    if (!token || !companyId) return;
    onError('');
    try {
      await apiRequest(`/api/v1/companies/${companyId}/settings`, {
        method: 'PUT',
        token,
        companyId,
        body: {
          regime,
          costing_method: costingMethod,
          vat_method: vatMethod,
          fiscal_year_start_month: Number(fiscalMonth),
          company_name: companyName.trim(),
          address: address.trim(),
          director_name: directorName.trim(),
          chief_accountant_name: chiefAccountantName.trim(),
          allow_negative_inventory: allowNegativeInventory,
        },
      });
      onStatus('Đã lưu thiết lập hệ thống & chính sách kế toán.');
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể lưu thiết lập');
    }
  }
</script>

<section class="space-y-4 max-w-3xl">
  <div>
    <h2 class="text-lg font-semibold text-slate-900 m-0">Thiết lập Hệ thống & Chính sách Kế toán</h2>
    <p class="text-xs text-slate-500 mt-0.5">Thông tin pháp nhân, chế độ kế toán (TT 99/TT 133) và kiểm soát vận hành</p>
  </div>

  <div class="erp-card space-y-3">
    <h3 class="text-sm font-semibold text-slate-900 m-0">1. Thông tin Pháp nhân & Người ký</h3>
    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
      <label class="text-xs text-slate-600 flex flex-col gap-1">
        Tên doanh nghiệp
        <input class="erp-input" placeholder="Công ty TNHH..." bind:value={companyName} />
      </label>
      <label class="text-xs text-slate-600 flex flex-col gap-1">
        Địa chỉ trụ sở
        <input class="erp-input" placeholder="Phường/Xã, Tỉnh/Thành phố" bind:value={address} />
      </label>
      <label class="text-xs text-slate-600 flex flex-col gap-1">
        Giám đốc / Người đại diện PL
        <input class="erp-input" placeholder="Họ tên Giám đốc" bind:value={directorName} />
      </label>
      <label class="text-xs text-slate-600 flex flex-col gap-1">
        Kế toán trưởng
        <input class="erp-input" placeholder="Họ tên Kế toán trưởng" bind:value={chiefAccountantName} />
      </label>
    </div>
  </div>

  <div class="erp-card space-y-3">
    <h3 class="text-sm font-semibold text-slate-900 m-0">2. Chính sách Kế toán (Luật định)</h3>
    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
      <div class="text-xs text-slate-600 flex flex-col gap-1">
        <span>Chế độ kế toán (cố định theo đơn vị)</span>
        <div class="erp-input bg-slate-50 text-slate-700 font-semibold">
          {regime === 'TT99' ? 'TT 99/2025/TT-BTC (Doanh nghiệp)' : 'TT 133/2016/TT-BTC (DNNVV)'}
        </div>
      </div>
      <label class="text-xs text-slate-600 flex flex-col gap-1">
        Phương pháp tính giá xuất kho
        <select class="erp-input" bind:value={costingMethod}>
          <option value="WEIGHTED_AVG_MONTHLY">Bình quân gia quyền cuối kỳ</option>
          <option value="FIFO">Nhập trước xuất trước (FIFO)</option>
        </select>
      </label>
      <label class="text-xs text-slate-600 flex flex-col gap-1">
        Phương pháp tính thuế GTGT
        <select class="erp-input" bind:value={vatMethod}>
          <option value="DEDUCTION">Khấu trừ</option>
          <option value="DIRECT">Trực tiếp</option>
        </select>
      </label>
      <label class="text-xs text-slate-600 flex flex-col gap-1">
        Tháng bắt đầu năm tài chính
        <input type="number" min="1" max="12" class="erp-input" bind:value={fiscalMonth} />
      </label>
    </div>
  </div>

  <div class="erp-card space-y-2">
    <h3 class="text-sm font-semibold text-slate-900 m-0">3. Kiểm soát Vận hành</h3>
    <label class="flex items-center gap-2 text-xs text-slate-700">
      <input type="checkbox" bind:checked={allowNegativeInventory} />
      Cho phép xuất âm kho (Không khuyến nghị trong sản xuất)
    </label>
  </div>

  <div class="flex justify-end">
    <button onclick={saveSettings} class="erp-btn-primary text-xs">Lưu Thiết lập</button>
  </div>
</section>
