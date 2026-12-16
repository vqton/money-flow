<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import { t } from '../lib/i18n.svelte';
  import AdminView from './AdminView.svelte';
  import OpeningBalancesView from './OpeningBalancesView.svelte';

  interface Props {
    token: string;
    companyId: string;
    onCompanyCreated: (id: string) => void;
    onComplete: () => void;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }

  let { token, companyId, onCompanyCreated, onComplete, onStatus, onError }: Props = $props();

  let step = $state<1 | 2 | 3>(1);
  let newCompanyId = $state('0101234567');
  let taxCode = $state('');
  let addrProvince = $state('');
  let addrWardStreet = $state('');
  let legalRep = $state('');
  let legalForm = $state('TNHH');
  $effect(() => {
    if (companyId) newCompanyId = companyId;
  });
  let regime = $state('TT99');
  let clientAuthorized = $state(false);
  let costingMethod = $state('WEIGHTED_AVG_MONTHLY');
  let vatMethod = $state('DEDUCTION');
  let fiscalMonth = $state(1);
  let saving = $state(false);

  async function saveStep1() {
    if (!clientAuthorized) {
      onError('Vui lòng xác nhận khách hàng đã đồng ý chế độ kế toán trước khi lưu.');
      return;
    }
    saving = true;
    onError('');
    try {
      const targetId = taxCode.trim() || newCompanyId.trim() || '0101234567';
      const fullAddress = [addrWardStreet.trim(), addrProvince.trim()].filter(Boolean).join(', ');
      await apiRequest(`/api/v1/companies/${targetId}/settings`, {
        method: 'PUT',
        token,
        companyId: targetId,
        body: {
          regime,
          costing_method: costingMethod,
          vat_method: vatMethod,
          fiscal_year_start_month: fiscalMonth,
        },
      });
      localStorage.setItem(`mf_erc_${targetId}`, JSON.stringify({ taxCode, address: fullAddress, legalRep, legalForm }));
      onCompanyCreated(targetId);
      onStatus(`${targetId}: ${regime}`);
      step = 2;
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể lưu thiết lập đơn vị kế toán');
    } finally {
      saving = false;
    }
  }
</script>

<section class="max-w-4xl mx-auto mt-8 bg-white border border-[#e2e8f0] rounded-2xl shadow-sm overflow-hidden grid grid-cols-1 md:grid-cols-12">
  <aside class="md:col-span-4 bg-[#4f46e5] text-white p-6 flex flex-col justify-between">
    <div>
      <div class="text-xs font-semibold uppercase tracking-wider text-blue-200 mb-1">Money Flow ERP</div>
      <h2 class="text-lg font-bold m-0 mb-1">Thiết lập Đơn vị</h2>
      <p class="text-xs text-blue-100 mb-6">Chuẩn Luật Kế toán 88/2015/QH13</p>

      <ol class="space-y-3 text-sm list-none p-0 m-0">
        <li class="flex items-center gap-2.5 text-emerald-200">
          <span class="w-6 h-6 rounded-full bg-emerald-500/30 flex items-center justify-center text-xs font-bold">&#10003;</span>
          <span>0. Quản trị hệ thống</span>
        </li>
        <li class={step === 1 ? 'flex items-center gap-2.5 font-semibold text-white' : 'flex items-center gap-2.5 text-emerald-200'}>
          <span class={step === 1 ? 'w-6 h-6 rounded-full bg-white text-blue-700 flex items-center justify-center text-xs font-bold' : 'w-6 h-6 rounded-full bg-emerald-500/30 flex items-center justify-center text-xs font-bold'}>
            {step > 1 ? '✓' : '1'}
          </span>
          <span>1. Đơn vị &amp; Chế độ</span>
        </li>
        <li class={step === 2 ? 'flex items-center gap-2.5 font-semibold text-white' : step > 2 ? 'flex items-center gap-2.5 text-emerald-200' : 'flex items-center gap-2.5 text-blue-200'}>
          <span class={step === 2 ? 'w-6 h-6 rounded-full bg-white text-blue-700 flex items-center justify-center text-xs font-bold' : step > 2 ? 'w-6 h-6 rounded-full bg-emerald-500/30 flex items-center justify-center text-xs font-bold' : 'w-6 h-6 rounded-full bg-blue-600 flex items-center justify-center text-xs font-bold'}>
            {step > 2 ? '✓' : '2'}
          </span>
          <span>2. Nhân sự &amp; Phân quyền</span>
        </li>
        <li class={step === 3 ? 'flex items-center gap-2.5 font-semibold text-white' : 'flex items-center gap-2.5 text-blue-200'}>
          <span class={step === 3 ? 'w-6 h-6 rounded-full bg-white text-blue-700 flex items-center justify-center text-xs font-bold' : 'w-6 h-6 rounded-full bg-blue-600 flex items-center justify-center text-xs font-bold'}>
            3
          </span>
          <span>3. Số dư đầu kỳ</span>
        </li>
      </ol>
    </div>

    <div class="mt-8 pt-4 border-t border-blue-600 text-xs text-blue-100">
      Dữ liệu mỗi đơn vị được tách riêng trên SQLite cục bộ.
    </div>
  </aside>

  <div class="md:col-span-8 p-6 flex flex-col justify-between">
    {#if step === 1}
      <div>
        <div class="flex items-center justify-between mb-4">
          <h3 class="text-base font-semibold text-slate-900 m-0">Thông tin Đơn vị kế toán</h3>
          <span class="text-xs font-medium text-blue-600 bg-blue-50 px-2.5 py-0.5 rounded-full">Bước 1 / 3</span>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
          <label class="flex flex-col gap-1 text-xs font-medium text-slate-700">
            Mã số thuế (MST / PK) *
            <input class="rounded-lg border border-slate-300 px-3 py-2 text-sm tabular-nums" bind:value={taxCode} placeholder="0101234567" />
          </label>
          <label class="flex flex-col gap-1 text-xs font-medium text-slate-700">
            Loại hình doanh nghiệp
            <select class="rounded-lg border border-slate-300 px-3 py-2 text-sm bg-white" bind:value={legalForm}>
              <option value="TNHH">Công ty TNHH</option>
              <option value="CP">Công ty Cổ phần</option>
              <option value="DNTN">Doanh nghiệp tư nhân</option>
            </select>
          </label>
          <label class="flex flex-col gap-1 text-xs font-medium text-slate-700 sm:col-span-2">
            Người đại diện theo pháp luật
            <input class="rounded-lg border border-slate-300 px-3 py-2 text-sm" bind:value={legalRep} placeholder="Nguyễn Văn A" />
          </label>

          <label class="flex flex-col gap-1 text-xs font-medium text-slate-700">
            Tỉnh / Thành phố
            <input class="rounded-lg border border-slate-300 px-3 py-2 text-sm" bind:value={addrProvince} placeholder="TP. Hà Nội / TP.HCM" />
          </label>
          <label class="flex flex-col gap-1 text-xs font-medium text-slate-700">
            Phường / Xã, Số nhà, Đường
            <input class="rounded-lg border border-slate-300 px-3 py-2 text-sm" bind:value={addrWardStreet} placeholder="Số 12 Lê Lợi, Phường Bến Nghé" />
          </label>
        </div>

        <div class="mt-4">
          <div class="text-xs font-medium text-slate-700 mb-2">Chế độ kế toán *</div>
          <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <label class={regime === 'TT99' ? 'border-2 border-blue-600 bg-blue-50/60 rounded-xl p-3 cursor-pointer' : 'border border-slate-200 rounded-xl p-3 cursor-pointer hover:bg-slate-50'}>
              <div class="flex items-center gap-2 text-sm font-semibold text-slate-900">
                <input type="radio" name="regime" value="TT99" bind:group={regime} />
                TT 99/2025/TT-BTC
              </div>
              <div class="text-xs text-slate-500 mt-1">Doanh nghiệp (thay thế TT 200)</div>
            </label>
            <label class={regime === 'TT133' ? 'border-2 border-blue-600 bg-blue-50/60 rounded-xl p-3 cursor-pointer' : 'border border-slate-200 rounded-xl p-3 cursor-pointer hover:bg-slate-50'}>
              <div class="flex items-center gap-2 text-sm font-semibold text-slate-900">
                <input type="radio" name="regime" value="TT133" bind:group={regime} />
                TT 133/2016/TT-BTC
              </div>
              <div class="text-xs text-slate-500 mt-1">Doanh nghiệp nhỏ và vừa</div>
            </label>
          </div>
          <div class="mt-3">
            <label class="flex items-center gap-2 text-xs text-slate-700 cursor-pointer">
              <input type="checkbox" bind:checked={clientAuthorized} />
              Khách hàng đã xác nhận chế độ kế toán
            </label>
          </div>
        </div>

        <div class="grid grid-cols-3 gap-3 mt-4">
          <label class="flex flex-col gap-1 text-xs font-medium text-slate-700">
            Tính giá kho
            <select class="rounded-lg border border-slate-300 px-2 py-1.5 text-xs bg-white" bind:value={costingMethod}>
              <option value="WEIGHTED_AVG_MONTHLY">Bình quân tháng</option>
              <option value="FIFO">FIFO</option>
            </select>
          </label>
          <label class="flex flex-col gap-1 text-xs font-medium text-slate-700">
            Thuế GTGT
            <select class="rounded-lg border border-slate-300 px-2 py-1.5 text-xs bg-white" bind:value={vatMethod}>
              <option value="DEDUCTION">Khấu trừ</option>
              <option value="DIRECT">Trực tiếp</option>
            </select>
          </label>
          <label class="flex flex-col gap-1 text-xs font-medium text-slate-700">
            Tháng đầu năm TC
            <input class="rounded-lg border border-slate-300 px-2 py-1.5 text-xs tabular-nums" type="number" min="1" max="12" bind:value={fiscalMonth} />
          </label>
        </div>

        <p class="mt-3 rounded-lg bg-amber-50 border border-amber-200 px-3 py-2 text-xs text-amber-800">
          Chế độ kế toán sẽ khóa sau khi ghi sổ chứng từ kế toán đầu tiên.
        </p>
      </div>

      <div class="mt-6 pt-4 border-t border-slate-200 flex justify-between">
        <button onclick={onComplete} class="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 cursor-pointer">
          {t('skip')}
        </button>
        <button onclick={saveStep1} disabled={saving} class="rounded-lg bg-[#4f46e5] px-5 py-2 text-sm font-semibold text-white hover:bg-[#4338ca] disabled:opacity-50 transition cursor-pointer">
          {t('next')} &rarr;
        </button>
      </div>
    {:else if step === 2}
      <AdminView {token} companyId={newCompanyId} {onStatus} {onError} />
      <div class="mt-6 pt-4 border-t border-slate-200 flex justify-between">
        <button onclick={() => (step = 1)} class="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 cursor-pointer">
          &larr; {t('back')}
        </button>
        <button onclick={() => (step = 3)} class="rounded-lg bg-[#4f46e5] px-5 py-2 text-sm font-semibold text-white hover:bg-[#4338ca] transition cursor-pointer">
          {t('next')} &rarr;
        </button>
      </div>
    {:else}
      <OpeningBalancesView {token} companyId={newCompanyId} {onStatus} {onError} />
      <div class="mt-6 pt-4 border-t border-slate-200 flex justify-between">
        <button onclick={() => (step = 2)} class="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 cursor-pointer">
          &larr; {t('back')}
        </button>
        <button onclick={onComplete} class="rounded-lg bg-emerald-600 px-5 py-2 text-sm font-medium text-white hover:bg-emerald-700 transition cursor-pointer">
          {t('finish')}
        </button>
      </div>
    {/if}
  </div>
</section>
