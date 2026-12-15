<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import DataGrid from '../components/DataGrid.svelte';
  import QuickAddPartnerModal from '../components/QuickAddPartnerModal.svelte';
  import { Plus, ArrowLeft, CheckCircle, XCircle } from 'lucide-svelte';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  interface VoucherSummary {
    id: number;
    voucher_no: string | null;
    voucher_date: string;
    description: string;
    status: string;
    total_debit: string;
    total_credit: string;
  }

  interface VoucherLineInput {
    account_code: string;
    counterparty: string;
    description: string;
    debit: string;
    credit: string;
  }

  interface MasterItem {
    code: string;
    name: string;
  }

  let viewMode = $state<'list' | 'entry'>('list');
  let vouchers = $state<VoucherSummary[]>([]);
  let coaList = $state<MasterItem[]>([]);
  let partnerList = $state<MasterItem[]>([]);
  let statusFilter = $state<'ALL' | 'DRAFT' | 'POSTED' | 'VOIDED'>('ALL');
  let quickAddOpen = $state(false);

  // Entry form state
  let voucherDate = $state(new Date().toISOString().slice(0, 10));
  let headerDesc = $state('');
  let refDocNo = $state('');
  let lines = $state<VoucherLineInput[]>([
    { account_code: '1111', counterparty: '', description: '', debit: '0', credit: '0' },
    { account_code: '5111', counterparty: '', description: '', debit: '0', credit: '0' },
  ]);

  let totalDebit = $derived(lines.reduce((s, l) => s + (Number(l.debit) || 0), 0));
  let totalCredit = $derived(lines.reduce((s, l) => s + (Number(l.credit) || 0), 0));
  let diff = $derived(totalDebit - totalCredit);
  let canPost = $derived(lines.length >= 2 && totalDebit > 0 && diff === 0);

  let filteredVouchers = $derived(
    statusFilter === 'ALL' ? vouchers : vouchers.filter((v) => v.status === statusFilter),
  );

  async function loadAll() {
    if (!token || !companyId) return;
    try {
      const [vList, coa, partners] = await Promise.all([
        apiRequest<VoucherSummary[]>(`/api/v1/companies/${companyId}/vouchers`, { token, companyId }),
        apiRequest<MasterItem[]>(`/api/v1/master-data/coa`, { token, companyId }),
        apiRequest<MasterItem[]>(`/api/v1/master-data/partners`, { token, companyId }),
      ]);
      vouchers = vList;
      coaList = coa;
      partnerList = partners;
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể tải chứng từ');
    }
  }

  $effect(() => {
    void token;
    void companyId;
    void loadAll();
  });

  function addLine() {
    lines = [...lines, { account_code: '', counterparty: '', description: '', debit: '0', credit: '0' }];
  }

  function removeLine(idx: number) {
    if (lines.length <= 2) return;
    lines = lines.filter((_, i) => i !== idx);
  }

  async function saveVoucher(postAfter: boolean) {
    if (!token || !companyId) return;
    onError('');
    try {
      const created = await apiRequest<{ id: number }>(`/api/v1/companies/${companyId}/vouchers`, {
        method: 'POST',
        token,
        companyId,
        body: {
          voucher_date: voucherDate,
          description: [headerDesc.trim(), refDocNo.trim() ? `(Ref: ${refDocNo.trim()})` : ''].filter(Boolean).join(' '),
          lines: lines.map((l) => ({
            account_code: l.account_code.trim(),
            counterparty: l.counterparty.trim() || null,
            description: l.description.trim() || headerDesc.trim(),
            debit: String(Number(l.debit) || 0),
            credit: String(Number(l.credit) || 0),
          })),
        },
      });
      if (postAfter) {
        await apiRequest(`/api/v1/companies/${companyId}/vouchers/${created.id}/post`, {
          method: 'POST',
          token,
          companyId,
        });
        onStatus(`Đã ghi sổ chứng từ #${created.id}`);
      } else {
        onStatus(`Đã lưu nháp chứng từ #${created.id}`);
      }
      viewMode = 'list';
      await loadAll();
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể lưu chứng từ');
    }
  }

  function onGridKeydown(e: KeyboardEvent) {
    if (e.altKey && e.key.toLowerCase() === 'n') {
      e.preventDefault();
      addLine();
    } else if (e.ctrlKey && e.key.toLowerCase() === 's') {
      e.preventDefault();
      void saveVoucher(false);
    } else if (e.ctrlKey && e.key === 'Enter' && canPost) {
      e.preventDefault();
      void saveVoucher(true);
    }
  }
</script>

<datalist id="gl-coa-list">
  {#each coaList as a}
    <option value={a.code}>{a.code} — {a.name}</option>
  {/each}
</datalist>
<datalist id="gl-partner-list">
  {#each partnerList as p}
    <option value={p.code}>{p.code} — {p.name}</option>
  {/each}
</datalist>

<section class="space-y-4">
  {#if viewMode === 'list'}
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h2 class="text-lg font-semibold text-slate-900 m-0">Chứng từ chung (Nghiệp vụ khác)</h2>
        <p class="text-xs text-slate-500 mt-0.5">Danh sách chứng từ hạch toán tổng hợp, kết chuyển, khấu hao, phân bổ</p>
      </div>
      <div class="flex items-center gap-2">
        <select class="erp-input text-xs" bind:value={statusFilter}>
          <option value="ALL">Tất cả trạng thái</option>
          <option value="DRAFT">Nháp (Draft)</option>
          <option value="POSTED">Đã ghi sổ (Posted)</option>
          <option value="VOIDED">Đã hủy (Voided)</option>
        </select>
        <button onclick={() => (viewMode = 'entry')} class="erp-btn-primary flex items-center gap-1.5 text-xs">
          <Plus class="w-3.5 h-3.5" /> Lập chứng từ
        </button>
      </div>
    </div>

    <DataGrid
      columns={[
        { key: 'voucher_no', label: 'Số CT' },
        { key: 'voucher_date', label: 'Ngày CT' },
        { key: 'description', label: 'Diễn giải' },
        { key: 'total_debit', label: 'Tổng Nợ', align: 'right' },
        { key: 'total_credit', label: 'Tổng Có', align: 'right' },
        { key: 'status', label: 'Trạng thái' },
      ]}
      rows={filteredVouchers as unknown as Record<string, unknown>[]}
    />
  {:else}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="space-y-4" onkeydown={onGridKeydown}>
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-3">
          <button onclick={() => (viewMode = 'list')} class="erp-btn-secondary flex items-center gap-1.5 text-xs">
            <ArrowLeft class="w-3.5 h-3.5" /> Quay lại danh sách
          </button>
          <h2 class="text-base font-semibold text-slate-900 m-0">Lập Chứng từ chung</h2>
        </div>
        <button onclick={() => (quickAddOpen = true)} class="erp-btn-secondary text-xs">+ Đối tượng nhanh</button>
      </div>

      <QuickAddPartnerModal
        open={quickAddOpen}
        {token}
        {companyId}
        onClose={() => (quickAddOpen = false)}
        onCreated={(p) => {
          onStatus(`Đã thêm đối tượng ${p.code}: ${p.name}`);
          void loadAll();
        }}
      />

      <div class="erp-card grid grid-cols-1 sm:grid-cols-3 gap-3">
        <label class="text-xs text-slate-600 flex flex-col gap-1">
          Ngày hạch toán
          <input type="date" class="erp-input" bind:value={voucherDate} />
        </label>
        <label class="text-xs text-slate-600 flex flex-col gap-1">
          Số chứng từ gốc / Tham chiếu
          <input class="erp-input" placeholder="VD: QĐ-01, BB-12..." bind:value={refDocNo} />
        </label>
        <label class="text-xs text-slate-600 flex flex-col gap-1">
          Diễn giải chung
          <input class="erp-input" placeholder="Nội dung nghiệp vụ..." bind:value={headerDesc} />
        </label>
      </div>

      <div class="erp-card overflow-x-auto p-0">
        <div class="flex items-center justify-between px-4 py-2.5 border-b border-slate-200">
          <span class="text-xs font-semibold text-slate-700 uppercase tracking-wider">Hạch toán Nợ / Có</span>
          <button onclick={addLine} class="erp-btn-secondary text-xs">+ Thêm dòng (Alt+N)</button>
        </div>
        <table class="w-full text-sm border-collapse">
          <thead class="bg-slate-50 text-xs text-slate-600">
            <tr>
              <th class="px-3 py-2 text-left">#</th>
              <th class="px-3 py-2 text-left">Tài khoản</th>
              <th class="px-3 py-2 text-left">Đối tượng</th>
              <th class="px-3 py-2 text-left">Diễn giải dòng</th>
              <th class="px-3 py-2 text-right">Nợ (VND)</th>
              <th class="px-3 py-2 text-right">Có (VND)</th>
              <th class="px-3 py-2"></th>
            </tr>
          </thead>
          <tbody>
            {#each lines as line, idx}
              <tr class="border-t border-slate-100">
                <td class="px-3 py-1.5 text-slate-400 text-xs">{idx + 1}</td>
                <td class="px-2 py-1.5"><input class="erp-input w-24" list="gl-coa-list" bind:value={line.account_code} placeholder="1111" /></td>
                <td class="px-2 py-1.5"><input class="erp-input w-28" list="gl-partner-list" bind:value={line.counterparty} placeholder="Mã ĐT" /></td>
                <td class="px-2 py-1.5"><input class="erp-input w-full min-w-[160px]" bind:value={line.description} placeholder="Diễn giải..." /></td>
                <td class="px-2 py-1.5"><input type="number" min="0" step="1" class="erp-input w-32 text-right" bind:value={line.debit} /></td>
                <td class="px-2 py-1.5"><input type="number" min="0" step="1" class="erp-input w-32 text-right" bind:value={line.credit} /></td>
                <td class="px-2 py-1.5 text-center">
                  <button onclick={() => removeLine(idx)} class="text-slate-400 hover:text-rose-600 text-xs">✕</button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>

      <div class="erp-card flex flex-wrap items-center justify-between gap-3">
        <div class="flex items-center gap-4 text-xs">
          <span>Tổng Nợ: <strong>{totalDebit.toLocaleString('vi-VN')}</strong></span>
          <span>Tổng Có: <strong>{totalCredit.toLocaleString('vi-VN')}</strong></span>
          <span class="flex items-center gap-1 font-semibold {diff === 0 && totalDebit > 0 ? 'text-emerald-700' : 'text-rose-600'}">
            {#if diff === 0 && totalDebit > 0}
              <CheckCircle class="w-3.5 h-3.5" /> Cân bằng
            {:else}
              <XCircle class="w-3.5 h-3.5" /> Chênh lệch: {diff.toLocaleString('vi-VN')}
            {/if}
          </span>
        </div>
        <div class="flex items-center gap-2">
          <button onclick={() => saveVoucher(false)} class="erp-btn-secondary text-xs">Lưu nháp (Ctrl+S)</button>
          <button disabled={!canPost} onclick={() => saveVoucher(true)} class="erp-btn-primary text-xs disabled:opacity-50">Ghi sổ (Ctrl+Enter)</button>
        </div>
      </div>
    </div>
  {/if}
</section>
