<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

  interface OpeningLine {
    account_code: string;
    debit: string;
    credit: string;
  }

  interface CoaItem {
    code: string;
    name: string;
  }

  let cutoverDate = $state(new Date().toISOString().slice(0, 10));
  let isLocked = $state(false);
  let coaList = $state<CoaItem[]>([]);
  let showCsvImport = $state(false);
  let csvText = $state('');
  let lines = $state<OpeningLine[]>([
    { account_code: '1111', debit: '0', credit: '0' },
    { account_code: '4111', debit: '0', credit: '0' },
  ]);

  function parseVnd(val: string): number {
    const n = Number(val);
    return Number.isFinite(n) && n >= 0 ? n : 0;
  }

  function formatVnd(n: number): string {
    return new Intl.NumberFormat('vi-VN').format(n) + ' ₫';
  }

  let totalDebit = $derived(lines.reduce((sum, l) => sum + parseVnd(l.debit), 0));
  let totalCredit = $derived(lines.reduce((sum, l) => sum + parseVnd(l.credit), 0));
  let diff = $derived(totalDebit - totalCredit);
  let isBalanced = $derived(diff === 0 && totalDebit > 0);

  async function loadData() {
    if (!companyId || !token) return;
    try {
      const [ob, coa] = await Promise.all([
        apiRequest<{ cutover_date: string; is_locked: boolean; lines: OpeningLine[] }>(
          `/api/v1/companies/${companyId}/opening-balances`,
          { token, companyId },
        ),
        apiRequest<CoaItem[]>('/api/v1/master-data/coa', { token, companyId }).catch(() => []),
      ]);
      isLocked = ob.is_locked;
      if (ob.cutover_date) cutoverDate = ob.cutover_date;
      if (ob.lines.length > 0) lines = ob.lines;
      coaList = coa;
    } catch {
      // Keep default editable rows on first-time setup
    }
  }

  $effect(() => {
    void token;
    void companyId;
    void loadData();
  });

  function addLine() {
    if (isLocked) return;
    lines = [...lines, { account_code: '', debit: '0', credit: '0' }];
  }

  function removeLine(index: number) {
    if (isLocked || lines.length <= 2) return;
    lines = lines.filter((_, i) => i !== index);
  }

  function applyCsvImport() {
    if (isLocked) return;
    const parsed: OpeningLine[] = [];
    for (const raw of csvText.split(/\r?\n/)) {
      const trimmed = raw.trim();
      if (!trimmed || trimmed.startsWith('account_code')) continue;
      const parts = trimmed.split(/[,\t;]/).map((s) => s.trim());
      if (parts.length >= 3 && parts[0]) {
        parsed.push({
          account_code: parts[0],
          debit: String(parseVnd(parts[1])),
          credit: String(parseVnd(parts[2])),
        });
      }
    }
    if (parsed.length > 0) {
      lines = parsed;
      showCsvImport = false;
      csvText = '';
    }
  }

  async function submitOpeningBalances() {
    if (!companyId || isLocked) return;
    onError('');
    try {
      await apiRequest(`/api/v1/companies/${companyId}/opening-balances`, {
        method: 'POST',
        token,
        companyId,
        body: { cutover_date: cutoverDate, lines },
      });
      onStatus('Đã lưu số dư đầu kỳ thành công');
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể lưu số dư đầu kỳ');
    }
  }
</script>

<datalist id="ob-coa-list">
  {#each coaList as c}
    <option value={c.code}>{c.code} — {c.name}</option>
  {/each}
</datalist>

<section class="erp-card space-y-4 max-w-3xl">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <h3 class="text-base font-bold text-slate-900">Số dư đầu kỳ (GL)</h3>
    <div class="flex items-center gap-2">
      <label class="text-xs text-slate-600">
        Ngày chốt số dư:
        <input class="erp-input ml-1 w-36" type="date" bind:value={cutoverDate} disabled={isLocked} />
      </label>
      {#if !isLocked}
        <button class="erp-btn-secondary text-xs" onclick={() => (showCsvImport = !showCsvImport)}>
          Nhập CSV / Excel
        </button>
      {/if}
    </div>
  </div>

  {#if isLocked}
    <div class="rounded-lg bg-amber-50 border border-amber-200 px-3 py-2 text-xs text-amber-800 font-medium">
      Đã khóa — Công ty đã phát sinh chứng từ ghi sổ (POSTED), không thể sửa số dư đầu kỳ.
    </div>
  {/if}

  {#if showCsvImport && !isLocked}
    <div class="rounded-lg border border-slate-200 bg-slate-50 p-3 space-y-2">
      <p class="text-xs text-slate-600">Dán dữ liệu từ Excel/CSV theo định dạng: <code>Số_hiệu_TK, Dư_Nợ, Dư_Có</code></p>
      <textarea class="erp-input w-full h-24 font-mono text-xs" placeholder="1111, 50000000, 0&#10;4111, 0, 50000000" bind:value={csvText}></textarea>
      <div class="flex gap-2">
        <button class="erp-btn-primary text-xs" onclick={applyCsvImport}>Áp dụng dữ liệu</button>
        <button class="erp-btn-secondary text-xs" onclick={() => (showCsvImport = false)}>Đóng</button>
      </div>
    </div>
  {/if}

  <div class="space-y-2">
    <div class="grid grid-cols-12 gap-2 text-xs font-semibold text-slate-500 px-1">
      <span class="col-span-3">Số hiệu TK</span>
      <span class="col-span-4 text-right">Dư Nợ (VND)</span>
      <span class="col-span-4 text-right">Dư Có (VND)</span>
      <span class="col-span-1"></span>
    </div>
    {#each lines as line, i}
      <div class="grid grid-cols-12 gap-2 items-center">
        <input
          class="erp-input col-span-3 font-mono"
          list="ob-coa-list"
          placeholder="Số hiệu TK"
          bind:value={line.account_code}
          disabled={isLocked}
        />
        <input
          class="erp-input col-span-4 text-right font-mono"
          placeholder="Dư Nợ"
          bind:value={line.debit}
          disabled={isLocked}
        />
        <input
          class="erp-input col-span-4 text-right font-mono"
          placeholder="Dư Có"
          bind:value={line.credit}
          disabled={isLocked}
        />
        {#if !isLocked}
          <button class="erp-btn-secondary col-span-1 text-xs" onclick={() => removeLine(i)} disabled={lines.length <= 2}>✕</button>
        {/if}
      </div>
    {/each}
  </div>

  <div class="flex flex-wrap items-center justify-between gap-3 pt-2 border-t border-slate-200 text-xs">
    <div class="flex gap-4 font-mono">
      <span>Tổng Dư Nợ: <strong>{formatVnd(totalDebit)}</strong></span>
      <span>Tổng Dư Có: <strong>{formatVnd(totalCredit)}</strong></span>
      <span class={diff === 0 ? 'text-emerald-700' : 'text-rose-600'}>
        Chênh lệch: <strong>{formatVnd(diff)}</strong>
      </span>
    </div>
    {#if !isLocked}
      <div class="flex gap-2">
        <button class="erp-btn-secondary text-xs" onclick={addLine}>+ Thêm dòng</button>
        <button class="erp-btn-primary text-xs" onclick={submitOpeningBalances} disabled={!isBalanced}>
          Lưu số dư đầu kỳ
        </button>
      </div>
    {/if}
  </div>
</section>
