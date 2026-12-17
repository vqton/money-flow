<script lang="ts">
  import { apiRequest, ApiClientError } from '../../api/client';

  interface Props {
    token: string | null;
    onError: (msg: string) => void;
  }
  let { token, onError }: Props = $props();

  interface LegalInstrument {
    id: string;
    doc_number: string;
    title_vi: string;
    issuing_authority: string;
    effective_date: string;
    status: string;
  }

  interface RegulatoryDataset {
    id: string;
    code: string;
    version: string;
    regime_code: string;
    title_vi: string;
    effective_from: string;
    status: string;
    legal_instrument_id: string;
  }

  let instruments = $state<LegalInstrument[]>([]);
  let datasets = $state<RegulatoryDataset[]>([]);
  let subTab = $state<'datasets' | 'instruments'>('datasets');

  async function load() {
    if (!token) return;
    try {
      const [inst, ds] = await Promise.all([
        apiRequest<LegalInstrument[]>('/api/v1/regulatory/instruments', { token }),
        apiRequest<RegulatoryDataset[]>('/api/v1/regulatory/datasets', { token }),
      ]);
      instruments = inst;
      datasets = ds;
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể tải danh mục pháp lý Layer 2');
    }
  }

  $effect(() => {
    void token;
    void load();
  });
</script>

<div class="space-y-3">
  <div class="flex gap-2">
    <button
      class="px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer {subTab === 'datasets' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'bg-slate-100 text-slate-600'}"
      onclick={() => (subTab = 'datasets')}
    >
      Bộ chuẩn mực & Chế độ ({datasets.length})
    </button>
    <button
      class="px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer {subTab === 'instruments' ? 'bg-[#eef2ff] text-[#4f46e5] font-semibold' : 'bg-slate-100 text-slate-600'}"
      onclick={() => (subTab = 'instruments')}
    >
      Văn bản pháp luật ({instruments.length})
    </button>
  </div>

  {#if subTab === 'datasets'}
    <div class="erp-card overflow-x-auto">
      <table class="w-full text-xs text-left">
        <thead class="text-slate-500 border-b border-slate-200">
          <tr>
            <th class="py-2 pr-3">Mã bộ dữ liệu</th>
            <th class="py-2 pr-3">Chế độ</th>
            <th class="py-2 pr-3">Phiên bản</th>
            <th class="py-2 pr-3">Hiệu lực từ</th>
            <th class="py-2 pr-3">Văn bản căn cứ</th>
            <th class="py-2">Trạng thái</th>
          </tr>
        </thead>
        <tbody>
          {#each datasets as d}
            <tr class="border-b border-slate-100">
              <td class="py-2 pr-3 font-mono font-semibold">{d.code}</td>
              <td class="py-2 pr-3">{d.regime_code}</td>
              <td class="py-2 pr-3 font-mono">{d.version}</td>
              <td class="py-2 pr-3">{d.effective_from}</td>
              <td class="py-2 pr-3 font-mono">{d.legal_instrument_id}</td>
              <td class="py-2"><span class="px-2 py-0.5 rounded bg-emerald-50 text-emerald-700">{d.status}</span></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <div class="erp-card overflow-x-auto">
      <table class="w-full text-xs text-left">
        <thead class="text-slate-500 border-b border-slate-200">
          <tr>
            <th class="py-2 pr-3">Số hiệu</th>
            <th class="py-2 pr-3">Tên văn bản</th>
            <th class="py-2 pr-3">Cơ quan ban hành</th>
            <th class="py-2 pr-3">Hiệu lực</th>
            <th class="py-2">Trạng thái</th>
          </tr>
        </thead>
        <tbody>
          {#each instruments as inst}
            <tr class="border-b border-slate-100">
              <td class="py-2 pr-3 font-mono font-semibold">{inst.doc_number}</td>
              <td class="py-2 pr-3">{inst.title_vi}</td>
              <td class="py-2 pr-3">{inst.issuing_authority}</td>
              <td class="py-2 pr-3">{inst.effective_date}</td>
              <td class="py-2"><span class="px-2 py-0.5 rounded bg-slate-100 text-slate-700">{inst.status}</span></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>
