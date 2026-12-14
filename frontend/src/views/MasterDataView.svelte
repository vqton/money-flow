<script lang="ts">
  interface MasterItem {
    code: string;
    name: string;
  }

  let subTab = $state<'coa' | 'partners' | 'items'>('coa');
  let search = $state('');

  let coa = $state<MasterItem[]>([
    { code: '1111', name: 'Tiền Việt Nam (Cash VND)' },
    { code: '1121', name: 'Tiền gửi ngân hàng VND (Bank VND)' },
    { code: '131', name: 'Phải thu của khách hàng (AR)' },
    { code: '156', name: 'Hàng hóa (Merchandise)' },
    { code: '331', name: 'Phải trả cho người bán (AP)' },
    { code: '511', name: 'Doanh thu bán hàng (Revenue)' },
    { code: '642', name: 'Chi phí quản lý doanh nghiệp (G&A)' },
  ]);

  let partners = $state<MasterItem[]>([
    { code: 'KH001', name: 'Công ty TNHH Alpha' },
    { code: 'NCC01', name: 'Nhà cung cấp Beta' },
  ]);

  let items = $state<MasterItem[]>([
    { code: 'VT001', name: 'Hàng hóa A' },
    { code: 'VT002', name: 'Dịch vụ tư vấn' },
  ]);

  let newCode = $state('');
  let newName = $state('');

  let activeList = $derived(
    (subTab === 'coa' ? coa : subTab === 'partners' ? partners : items).filter(
      (x) => x.code.toLowerCase().includes(search.toLowerCase()) || x.name.toLowerCase().includes(search.toLowerCase()),
    ),
  );

  function addItem() {
    if (!newCode.trim() || !newName.trim()) return;
    const entry = { code: newCode.trim(), name: newName.trim() };
    if (subTab === 'coa') coa = [...coa, entry];
    else if (subTab === 'partners') partners = [...partners, entry];
    else items = [...items, entry];
    newCode = '';
    newName = '';
  }
</script>

<section>
  <h2 style="margin-top: 0;">Danh mục (Master Data)</h2>
  <div style="display: flex; gap: 0.5rem; margin-bottom: 0.75rem;">
    <button onclick={() => (subTab = 'coa')}>Tài khoản (CoA)</button>
    <button onclick={() => (subTab = 'partners')}>Khách hàng / NCC</button>
    <button onclick={() => (subTab = 'items')}>Vật tư / Hàng hóa</button>
    <input placeholder="Tìm mã / tên..." bind:value={search} style="margin-left: auto;" />
  </div>

  <div style="display: flex; gap: 0.5rem; margin-bottom: 0.75rem;">
    <input placeholder="Mã (Code)" bind:value={newCode} style="width: 120px;" />
    <input placeholder="Tên (Name)" bind:value={newName} style="width: 240px;" />
    <button onclick={addItem}>+ Thêm</button>
  </div>

  <table border="1" cellpadding="6" style="border-collapse: collapse; width: 100%; max-width: 640px;">
    <thead><tr><th>Mã</th><th>Tên</th></tr></thead>
    <tbody>
      {#each activeList as row}
        <tr><td>{row.code}</td><td>{row.name}</td></tr>
      {/each}
    </tbody>
  </table>
</section>
