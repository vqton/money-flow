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

  interface PartnerOpeningLine {
    partner_code: string;
    account_code: string;
    debit: string;
    credit: string;
  }

  interface InventoryOpeningLine {
    item_sku: string;
    account_code: string;
    quantity: string;
    unit_cost: string;
  }

  interface BankOpeningLine {
    bank_code: string;
    account_code: string;
    debit: string;
    credit: string;
  }

  interface MasterRef {
    code: string;
    name: string;
  }

  type ObTab = 'gl' | 'ar' | 'ap' | 'inv' | 'bank';

  const CONTROL_ACCOUNTS = new Set(['131', '331', '152', '156', '112', '1121']);

  let activeTab = $state<ObTab>('gl');
  let cutoverDate = $state(new Date().toISOString().slice(0, 10));
  let isLocked = $state(false);
  let showCsvImport = $state(false);
  let csvText = $state('');

  let coaList = $state<MasterRef[]>([]);
  let partnerList = $state<MasterRef[]>([]);
  let itemList = $state<MasterRef[]>([]);
  let bankList = $state<MasterRef[]>([]);

  let glLines = $state<OpeningLine[]>([
    { account_code: '1111', debit: '0', credit: '0' },
    { account_code: '4111', debit: '0', credit: '0' },
  ]);
  let arLines = $state<PartnerOpeningLine[]>([]);
  let apLines = $state<PartnerOpeningLine[]>([]);
  let invLines = $state<InventoryOpeningLine[]>([]);
  let bankLines = $state<BankOpeningLine[]>([]);

  function parseVnd(val: string): number {
    const n = Number(val);
    return Number.isFinite(n) && n >= 0 ? n : 0;
  }

  function formatVnd(n: number): string {
    return new Intl.NumberFormat('vi-VN').format(n) + ' ₫';
  }

  let rolledUpControlLines = $derived.by(() => {
    const map = new Map<string, { debit: number; credit: number }>();
    const add = (acc: string, d: number, c: number) => {
      const cur = map.get(acc) ?? { debit: 0, credit: 0 };
      cur.debit += d;
      cur.credit += c;
      map.set(acc, cur);
    };
    for (const l of arLines) add(l.account_code || '131', parseVnd(l.debit), parseVnd(l.credit));
    for (const l of apLines) add(l.account_code || '331', parseVnd(l.debit), parseVnd(l.credit));
    for (const l of invLines) {
      add(l.account_code || '156', parseVnd(l.quantity) * parseVnd(l.unit_cost), 0);
    }
    for (const l of bankLines) add(l.account_code || '1121', parseVnd(l.debit), parseVnd(l.credit));
    return Array.from(map.entries()).map(([account_code, v]) => ({
      account_code,
      debit: String(v.debit),
      credit: String(v.credit),
    }));
  });

  let allEffectiveLines = $derived([
    ...glLines.filter((l) => !CONTROL_ACCOUNTS.has(l.account_code.trim())),
    ...rolledUpControlLines,
  ]);

  let totalDebit = $derived(allEffectiveLines.reduce((sum, l) => sum + parseVnd(l.debit), 0));
  let totalCredit = $derived(allEffectiveLines.reduce((sum, l) => sum + parseVnd(l.credit), 0));
  let diff = $derived(totalDebit - totalCredit);
  let isBalanced = $derived(diff === 0 && totalDebit > 0);

  async function loadData() {
    if (!companyId || !token) return;
    try {
      const [ob, coa, partners, items, banks] = await Promise.all([
        apiRequest<{ cutover_date: string; is_locked: boolean; lines: OpeningLine[] }>(
          `/api/v1/companies/${companyId}/opening-balances`,
          { token, companyId },
        ),
        apiRequest<MasterRef[]>('/api/v1/master-data/coa', { token, companyId }).catch(() => []),
        apiRequest<MasterRef[]>('/api/v1/master-data/partners', { token, companyId }).catch(() => []),
        apiRequest<MasterRef[]>('/api/v1/master-data/items', { token, companyId }).catch(() => []),
        apiRequest<MasterRef[]>('/api/v1/master-data/bank_accounts', { token, companyId }).catch(() => []),
      ]);
      isLocked = ob.is_locked;
      if (ob.cutover_date) cutoverDate = ob.cutover_date;
      if (ob.lines.length > 0) glLines = ob.lines;
      coaList = coa;
      partnerList = partners;
      itemList = items;
      bankList = banks;
    } catch {
      // Keep default editable rows on first-time setup
    }
  }

  $effect(() => {
    void token;
    void companyId;
    void loadData();
  });

  function addRow() {
    if (isLocked) return;
    if (activeTab === 'gl') glLines = [...glLines, { account_code: '', debit: '0', credit: '0' }];
    else if (activeTab === 'ar') arLines = [...arLines, { partner_code: '', account_code: '131', debit: '0', credit: '0' }];
    else if (activeTab === 'ap') apLines = [...apLines, { partner_code: '', account_code: '331', debit: '0', credit: '0' }];
    else if (activeTab === 'inv') invLines = [...invLines, { item_sku: '', account_code: '156', quantity: '0', unit_cost: '0' }];
    else bankLines = [...bankLines, { bank_code: '', account_code: '1121', debit: '0', credit: '0' }];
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
      glLines = parsed;
      activeTab = 'gl';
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
        body: { cutover_date: cutoverDate, lines: allEffectiveLines },
      });
      onStatus('Đã lưu số dư đầu kỳ thành công');
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể lưu số dư đầu kỳ');
    }
  }
</script>

<datalist id="ob-coa-list">
  {#each coaList as c}<option value={c.code}>{c.code} — {c.name}</option>{/each}
</datalist>
<datalist id="ob-partner-list">
  {#each partnerList as p}<option value={p.code}>{p.code} — {p.name}</option>{/each}
</datalist>
<datalist id="ob-item-list">
  {#each itemList as it}<option value={it.code}>{it.code} — {it.name}</option>{/each}
</datalist>
<datalist id="ob-bank-list">
  {#each bankList as b}<option value={b.code}>{b.code} — {b.name}</option>{/each}
</datalist>

<section class="erp-card space-y-4 max-w-4xl">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <h3 class="text-base font-bold text-slate-900">Số dư đầu kỳ</h3>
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

  <div class="flex flex-wrap gap-1 border-b border-slate-200 pb-2">
    {#each [
      ['gl', '1. Số dư TK (GL)'],
      ['ar', '2. Công nợ KH (131)'],
      ['ap', '3. Công nợ NCC (331)'],
      ['inv', '4. Tồn kho VTHH (156)'],
      ['bank', '5. TK Ngân hàng (112)'],
    ] as [id, label]}
      <button
        class="px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer {activeTab === id ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'text-slate-600 hover:bg-slate-100'}"
        onclick={() => (activeTab = id as ObTab)}
      >
        {label}
      </button>
    {/each}
  </div>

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

  {#if activeTab === 'gl'}
    <div class="space-y-2">
      <div class="grid grid-cols-12 gap-2 text-xs font-semibold text-slate-500 px-1">
        <span class="col-span-3">Số hiệu TK</span>
        <span class="col-span-4 text-right">Dư Nợ (VND)</span>
        <span class="col-span-4 text-right">Dư Có (VND)</span>
        <span class="col-span-1"></span>
      </div>
      {#each glLines as line, i}
        <div class="grid grid-cols-12 gap-2 items-center">
          <input class="erp-input col-span-3 font-mono" list="ob-coa-list" placeholder="Số hiệu TK" bind:value={line.account_code} disabled={isLocked} />
          <input class="erp-input col-span-4 text-right font-mono" bind:value={line.debit} disabled={isLocked} />
          <input class="erp-input col-span-4 text-right font-mono" bind:value={line.credit} disabled={isLocked} />
          {#if !isLocked}
            <button class="erp-btn-secondary col-span-1 text-xs" onclick={() => (glLines = glLines.filter((_, idx) => idx !== i))} disabled={glLines.length <= 2}>✕</button>
          {/if}
        </div>
      {/each}
      {#if rolledUpControlLines.length > 0}
        <div class="pt-2 border-t border-dashed border-slate-200 space-y-1">
          <p class="text-[11px] text-slate-500 font-medium">Tổng hợp tự động từ sổ chi tiết (chỉ đọc):</p>
          {#each rolledUpControlLines as cl}
            <div class="grid grid-cols-12 gap-2 items-center text-xs font-mono bg-slate-50 px-2 py-1 rounded">
              <span class="col-span-3 font-semibold">{cl.account_code}</span>
              <span class="col-span-4 text-right">{formatVnd(parseVnd(cl.debit))}</span>
              <span class="col-span-4 text-right">{formatVnd(parseVnd(cl.credit))}</span>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {:else if activeTab === 'ar'}
    <div class="space-y-2">
      {#each arLines as line, i}
        <div class="grid grid-cols-12 gap-2 items-center">
          <input class="erp-input col-span-4 font-mono" list="ob-partner-list" placeholder="Mã KH" bind:value={line.partner_code} disabled={isLocked} />
          <input class="erp-input col-span-2 font-mono" bind:value={line.account_code} disabled={isLocked} />
          <input class="erp-input col-span-3 text-right font-mono" placeholder="Dư Nợ" bind:value={line.debit} disabled={isLocked} />
          <input class="erp-input col-span-2 text-right font-mono" placeholder="Dư Có" bind:value={line.credit} disabled={isLocked} />
          {#if !isLocked}
            <button class="erp-btn-secondary col-span-1 text-xs" onclick={() => (arLines = arLines.filter((_, idx) => idx !== i))}>✕</button>
          {/if}
        </div>
      {/each}
    </div>
  {:else if activeTab === 'ap'}
    <div class="space-y-2">
      {#each apLines as line, i}
        <div class="grid grid-cols-12 gap-2 items-center">
          <input class="erp-input col-span-4 font-mono" list="ob-partner-list" placeholder="Mã NCC" bind:value={line.partner_code} disabled={isLocked} />
          <input class="erp-input col-span-2 font-mono" bind:value={line.account_code} disabled={isLocked} />
          <input class="erp-input col-span-3 text-right font-mono" placeholder="Dư Nợ" bind:value={line.debit} disabled={isLocked} />
          <input class="erp-input col-span-2 text-right font-mono" placeholder="Dư Có" bind:value={line.credit} disabled={isLocked} />
          {#if !isLocked}
            <button class="erp-btn-secondary col-span-1 text-xs" onclick={() => (apLines = apLines.filter((_, idx) => idx !== i))}>✕</button>
          {/if}
        </div>
      {/each}
    </div>
  {:else if activeTab === 'inv'}
    <div class="space-y-2">
      {#each invLines as line, i}
        <div class="grid grid-cols-12 gap-2 items-center">
          <input class="erp-input col-span-3 font-mono" list="ob-item-list" placeholder="Mã VTHH" bind:value={line.item_sku} disabled={isLocked} />
          <input class="erp-input col-span-2 font-mono" bind:value={line.account_code} disabled={isLocked} />
          <input class="erp-input col-span-2 text-right font-mono" placeholder="SL" bind:value={line.quantity} disabled={isLocked} />
          <input class="erp-input col-span-2 text-right font-mono" placeholder="Đơn giá" bind:value={line.unit_cost} disabled={isLocked} />
          <span class="col-span-2 text-right font-mono text-xs">{formatVnd(parseVnd(line.quantity) * parseVnd(line.unit_cost))}</span>
          {#if !isLocked}
            <button class="erp-btn-secondary col-span-1 text-xs" onclick={() => (invLines = invLines.filter((_, idx) => idx !== i))}>✕</button>
          {/if}
        </div>
      {/each}
    </div>
  {:else}
    <div class="space-y-2">
      {#each bankLines as line, i}
        <div class="grid grid-cols-12 gap-2 items-center">
          <input class="erp-input col-span-4 font-mono" list="ob-bank-list" placeholder="Mã TK Ngân hàng" bind:value={line.bank_code} disabled={isLocked} />
          <input class="erp-input col-span-2 font-mono" bind:value={line.account_code} disabled={isLocked} />
          <input class="erp-input col-span-5 text-right font-mono" placeholder="Số dư (VND)" bind:value={line.debit} disabled={isLocked} />
          {#if !isLocked}
            <button class="erp-btn-secondary col-span-1 text-xs" onclick={() => (bankLines = bankLines.filter((_, idx) => idx !== i))}>✕</button>
          {/if}
        </div>
      {/each}
    </div>
  {/if}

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
        <button class="erp-btn-secondary text-xs" onclick={addRow}>+ Thêm dòng</button>
        <button class="erp-btn-primary text-xs" onclick={submitOpeningBalances} disabled={!isBalanced}>
          Lưu số dư đầu kỳ
        </button>
      </div>
    {/if}
  </div>
</section>
