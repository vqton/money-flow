import { vndToWords } from './vnWords';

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

export function printCashVoucher(
  kind: '01-TT' | '02-TT',
  companyId: string,
  voucherNo: string,
  date: string,
  party: string,
  reason: string,
  amount: number,
  debitAcc: string,
  creditAcc: string,
): void {
  const title = kind === '01-TT' ? 'PHIẾU THU (Mẫu 01-TT)' : 'PHIẾU CHI (Mẫu 02-TT)';
  const partyLabel = kind === '01-TT' ? 'Họ tên người nộp tiền' : 'Họ tên người nhận tiền';
  const words = vndToWords(amount);
  const body = `
    <p><strong>Số:</strong> ${voucherNo} | <strong>Ngày:</strong> ${date}</p>
    <p><strong>Nợ TK:</strong> ${debitAcc} | <strong>Có TK:</strong> ${creditAcc}</p>
    <p><strong>${partyLabel}:</strong> ${party}</p>
    <p><strong>Lý do:</strong> ${reason}</p>
    <p><strong>Số tiền:</strong> ${amount.toLocaleString('vi-VN')} VND</p>
    <p><strong>Bằng chữ:</strong> <em>${words}</em></p>
  `;
  printStatutoryForm(title, companyId, body);
}
