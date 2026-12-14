<script lang="ts">
  interface BankLine {
    date: string;
    desc: string;
    amount: number;
    matched: boolean;
  }

  let lines = $state<BankLine[]>([
    { date: '2026-12-10', desc: 'KH Alpha thanh toan HD001', amount: 15000000, matched: true },
    { date: '2026-12-12', desc: 'Phi chuyen khoan ngan hang', amount: -22000, matched: false },
  ]);

  function onFileChange(e: Event) {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    void file.text().then((txt) => {
      const parsed: BankLine[] = txt
        .split(/\r?\n/)
        .slice(1)
        .filter((l) => l.trim().length > 0)
        .map((l) => {
          const [date = '', desc = '', amt = '0'] = l.split(',');
          return { date, desc, amount: Number(amt) || 0, matched: false };
        });
      if (parsed.length > 0) lines = parsed;
    });
  }
</script>

<section>
  <h2 style="margin-top: 0;">Đối chiếu Ngân hàng (Bank Reconciliation - 112)</h2>
  <div style="margin-bottom: 0.75rem;">
    <label>Import Bank Statement (CSV): <input type="file" accept=".csv" onchange={onFileChange} /></label>
  </div>
  <table border="1" cellpadding="6" style="border-collapse: collapse; width: 100%; max-width: 680px;">
    <thead><tr><th>Ngày</th><th>Diễn giải</th><th>Số tiền</th><th>Trạng thái</th></tr></thead>
    <tbody>
      {#each lines as row, idx}
        <tr>
          <td>{row.date}</td>
          <td>{row.desc}</td>
          <td style="text-align: right;">{row.amount.toLocaleString()}</td>
          <td>
            <button onclick={() => (lines[idx].matched = !lines[idx].matched)}>
              {row.matched ? 'Matched' : 'Unmatched'}
            </button>
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>
