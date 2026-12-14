export function printStatutoryForm(title: string, companyId: string, bodyHtml: string): void {
  const raw = typeof localStorage !== 'undefined' ? localStorage.getItem(`mf_erc_${companyId || 'C001'}`) : null;
  const erc = raw ? (JSON.parse(raw) as { taxCode?: string; address?: string; legalRep?: string }) : {};
  const win = window.open('', '_blank', 'width=820,height=640');
  if (!win) return;
  win.document.write(`<!doctype html>
<html>
<head>
  <meta charset="utf-8" />
  <title>${title}</title>
  <style>
    body { font-family: Arial, sans-serif; padding: 24px; color: #0f172a; }
    .hdr { display: flex; justify-content: space-between; margin-bottom: 16px; font-size: 13px; }
    h1 { text-align: center; font-size: 18px; margin: 12px 0; }
    table { width: 100%; border-collapse: collapse; margin-top: 12px; }
    th, td { border: 1px solid #334155; padding: 6px 8px; font-size: 13px; }
    .sigs { display: flex; justify-content: space-between; margin-top: 36px; text-align: center; font-size: 13px; }
  </style>
</head>
<body>
  <div class="hdr">
    <div>
      <strong>Đơn vị:</strong> ${companyId || 'C001'}<br/>
      <strong>MST:</strong> ${erc.taxCode || '---'}<br/>
      <strong>Địa chỉ:</strong> ${erc.address || '---'}
    </div>
    <div><strong>Mẫu số:</strong> TT 99/2025/TT-BTC</div>
  </div>
  <h1>${title}</h1>
  ${bodyHtml}
  <div class="sigs">
    <div><strong>Người lập biểu</strong><br/>(Ký, họ tên)</div>
    <div><strong>Kế toán trưởng</strong><br/>(Ký, họ tên)</div>
    <div><strong>Giám đốc / ĐDPL</strong><br/>${erc.legalRep || '(Ký, họ tên, đóng dấu)'}</div>
  </div>
</body>
</html>`);
  win.document.close();
  win.print();
}
