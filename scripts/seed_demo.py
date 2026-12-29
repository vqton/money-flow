#!/usr/bin/env python3
"""Demo data set cho money-flow: 1 công ty thương mại, 3 kỳ 2026-09..11.

Ghi hoàn toàn qua HTTP API (không INSERT thẳng), kỳ nào cũng đóng sổ để
health check của app làm bộ kiểm tra. Chạy lại: bỏ qua kỳ đã đóng.

    cargo run --bin seed_dev_users
    cargo run
    python scripts/seed_demo.py
"""
import base64
import calendar
import json
import os
import random
import sys
import urllib.error
import urllib.parse
import urllib.request
from datetime import date
from http.cookiejar import CookieJar

BASE = os.environ.get("BASE_URL", "http://127.0.0.1:8080")
USER = os.environ.get("SEED_USER", "admin_dev")
PASSWORD = os.environ.get("SEED_DEV_PASSWORD", "DevPass@2026")
MST = os.environ.get("DEMO_MST", "0000000099")
REGIME = os.environ.get("DEMO_REGIME", "TT99_2025")
YEAR, MONTHS = 2026, (9, 10, 11)

if urllib.parse.urlparse(BASE).hostname not in ("127.0.0.1", "localhost", "::1"):
    sys.exit("Từ chối: chỉ seed server local.")

http = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(CookieJar()))


def call(method, path, body=None, allow=()):
    req = urllib.request.Request(
        BASE + path,
        method=method,
        data=None if body is None else json.dumps(body).encode(),
        headers={"Content-Type": "application/json"},
    )
    try:
        with http.open(req, timeout=120) as res:
            return json.loads(res.read() or b"null")
    except urllib.error.HTTPError as err:
        text = err.read().decode(errors="replace")
        if any(marker in text for marker in allow):
            return None
        sys.exit(f"FAIL {method} {path} -> {err.code} {text}\nbody={body}")


def get(path):
    return call("GET", path)


def post(path, body=None, **kw):
    return call("POST", path, body if body is not None else {}, **kw)


def ensure(path, key, rows):
    """Tạo danh mục còn thiếu, trả về {khoá: id}."""
    have = {r[key] for r in get(path)}
    for row in rows:
        if row[key] not in have:
            post(path, row)
    return {r[key]: r["id"] for r in get(path)}


def day(month, d):
    return date(YEAR, month, min(d, calendar.monthrange(YEAR, month)[1])).isoformat()


def setup():
    post("/api/v1/auth/login", {"username": USER, "password": PASSWORD})
    if MST not in {c["company_id"] for c in get("/api/v1/firm/clients")}:
        post("/api/v1/firm/clients", {"company_id": MST, "legal_name": "DEMO - Công ty TNHH Thương mại Sao Mai"})
    post(f"/api/v1/firm/clients/{MST}/provision")
    post(f"/api/v1/firm/clients/{MST}/activate",
         {"regime_code": REGIME, "fiscal_year_start_month": 1, "functional_currency": "VND"})
    post(f"/api/v1/firm/clients/{MST}/switch")
    post("/api/v1/accounting/accounts/seed")
    have = {p["period_code"] for p in get("/api/v1/accounting/periods")}
    for m in MONTHS:
        if f"{YEAR}-{m:02}" not in have:
            post("/api/v1/accounting/periods",
                 {"period_code": f"{YEAR}-{m:02}", "start_date": day(m, 1), "end_date": day(m, 31)})


def master_data():
    ids = {}
    for kind, prefix, label, n in (("customers", "KH", "Khách hàng", 15), ("suppliers", "NCC", "Nhà cung cấp", 6)):
        base = 1 if prefix == "KH" else 2
        ids[kind] = ensure(f"/api/v1/treasury/{kind}", "code", [
            {"code": f"{prefix}{i:03}", "name": f"DEMO {label} {i:02}", "tax_code": f"00{base}{i:07}"}
            for i in range(1, n + 1)])
    ids["wh"] = ensure("/api/v1/trading/warehouses", "code", [
        {"code": "KHO-HCM", "name": "DEMO Kho TP.HCM"}, {"code": "KHO-BD", "name": "DEMO Kho Bình Dương"}])
    ensure("/api/v1/accounting/uoms", "code", [{"code": "CAI", "name": "Cái"}])
    ids["items"] = ensure("/api/v1/trading/items", "sku", [
        {"sku": f"SP{i:03}", "name": f"DEMO Hàng hoá {i:02}", "uom": "CAI", "gl_inventory_account": "156"}
        for i in range(1, 21)])
    bank = ensure("/api/v1/treasury/bank-accounts", "account_number",
                  [{"account_number": "DEMO-000001", "bank_name": "DEMO Bank", "gl_account_code": "1121"}])
    ids["bank"] = bank["DEMO-000001"]
    dept = ensure("/api/v1/mdm/departments", "code", [
        {"code": "BH", "name": "DEMO Bán hàng", "default_expense_account": "641" if REGIME == "TT99_2025" else "6421"},
        {"code": "QL", "name": "DEMO Quản lý", "default_expense_account": "642" if REGIME == "TT99_2025" else "6422"}])
    ensure("/api/v1/mdm/employees", "code", [
        {"code": f"NV{i:02}", "full_name": f"DEMO Nhân viên {i:02}", "department_id": dept["BH" if i <= 4 else "QL"],
         "base_salary": str(9_000_000 + i * 1_500_000), "insurance_salary": str(6_000_000 + i * 500_000),
         "dependents_count": i % 3}
        for i in range(1, 7)])
    return ids


def direct(tx_type, when, amount, account, key, text, vat=0):
    post("/api/v1/treasury/cash/transactions", {
        "tx_type": tx_type, "posting_date": when, "amount": str(amount), "counterpart_account": account,
        "vat_amount": str(vat) if vat else None, "description": f"DEMO {text}", "idempotency_key": key})


def settle(kind, partner_field, ids, invoices, month, rng, bank):
    """Thu/trả: 60% đủ, 20% một phần, 20% còn nợ."""
    path = "/api/v1/treasury/ar/receipts" if kind == "ar" else "/api/v1/treasury/ap/payments"
    for n, (partner, voucher_id, total, d) in enumerate(invoices):
        roll = rng.random()
        if roll >= 0.8:
            continue
        amount = total if roll < 0.6 else total // 2
        post(path, {
            partner_field: partner, "posting_date": day(month, d + rng.randint(1, 4)), "amount": str(amount),
            "bank_account_id": bank, "description": f"DEMO {'Thu' if kind == 'ar' else 'Trả'} công nợ",
            "idempotency_key": f"demo-{kind}-{month}-{n}",
            "allocations": [{"invoice_voucher_id": voucher_id, "amount": str(amount)}]})


def run_month(month, ids):
    rng = random.Random(f"money-flow-demo-{month}")
    period = f"{YEAR}-{month:02}"
    bank = ids["bank"]
    items, whs = list(ids["items"].values()), list(ids["wh"].values())
    cost = {item: 50_000 + i * 15_000 for i, item in enumerate(items)}

    def meta(serial_no, tax_code, when):
        return {"invoice_serial": "C26TDM", "invoice_no": f"{month:02}{serial_no:05}",
                "invoice_date": when, "partner_tax_code": tax_code}

    if month == MONTHS[0]:
        post("/api/v1/accounting/opening-balances", {
            "posting_date": day(month, 1), "idempotency_key": "demo-opening",
            "rows": [{"code": "1111", "debit": "300000000", "credit": "0"},
                     {"code": "1121", "debit": "3000000000", "credit": "0"},
                     {"code": "4111", "debit": "0", "credit": "3300000000"}]})
        # TSCĐ và chi phí trả trước: mua qua ngân hàng rồi ghi thẻ.
        direct("BANK_OUT", day(month, 1), 360_000_000, "211", "demo-fa", "Mua xe tải", vat=36_000_000)
        direct("BANK_OUT", day(month, 1), 60_000_000, "242", "demo-prepaid", "Trả trước phí thuê", vat=6_000_000)
        ensure("/api/v1/assets/fixed-assets", "code", [
            {"code": "TS001", "name": "DEMO Xe tải", "original_cost": "360000000",
             "useful_life_months": 72, "start_date": day(month, 1)}])
        ensure("/api/v1/assets/prepaid", "code", [
            {"code": "PB001", "name": "DEMO Phí thuê trả trước", "total_amount": "60000000",
             "useful_life_months": 12, "start_date": day(month, 1)}])

    # Mua: mỗi kho 3 hoá đơn, phủ đủ 20 mặt hàng.
    purchases = []
    for w, wh in enumerate(whs):
        for part in range(3):
            n = w * 3 + part
            supplier_code = f"NCC{(n % 6) + 1:03}"
            supplier = ids["suppliers"][supplier_code]
            when, rate = day(month, 2 + part), rng.choice((8, 10))
            lines = [{"item_id": i, "qty": str(rng.randint(30, 60)), "unit_cost": str(cost[i] + rng.randint(-5, 5) * 1000)}
                     for i in items[part::3]]
            res = post("/api/v1/trading/purchase-invoices", {
                "supplier_id": supplier, "warehouse_id": wh, "posting_date": when, "lines": lines,
                "vat_rate": str(rate), "description": "DEMO Mua hàng", "idempotency_key": f"demo-pur-{month}-{n}",
                **meta(n, f"002{(n % 6) + 1:07}", when)})
            subtotal = sum(int(l["qty"]) * int(l["unit_cost"]) for l in lines)
            purchases.append((supplier, res["voucher"]["id"], subtotal * (100 + rate) // 100, 2 + part,
                              wh, lines[0]["item_id"], int(lines[0]["unit_cost"])))

    sales = []
    for n in range(40):
        c = rng.randint(1, 15)
        customer = ids["customers"][f"KH{c:03}"]
        item, wh, d = rng.choice(items), rng.choice(whs), 6 + n * 18 // 40
        qty, price, rate = rng.randint(1, 8), cost[item] * 135 // 100 // 1000 * 1000, rng.choice((8, 10))
        res = post("/api/v1/trading/sales", {
            "customer_id": customer, "warehouse_id": wh, "item_id": item, "posting_date": day(month, d),
            "qty": str(qty), "unit_price": str(price), "vat_rate": str(rate), "description": "DEMO Bán hàng",
            "idempotency_key": f"demo-sale-{month}-{n}", **meta(100 + n, f"001{c:07}", day(month, d))})
        sales.append((customer, res["voucher"]["id"], qty * price * (100 + rate) // 100, d,
                      item, wh, qty, price, rate))

    # Trả hàng bán: đơn cuối, để phần thu tiền không phân bổ vào đơn này.
    # (TT133_2016 không có TK 521; xem docs/demo/BUGS.md)
    movements = get("/api/v1/trading/movements")
    if REGIME == "TT99_2025":
        customer, voucher_id, _, d, item, wh, _, price, rate = sales[-1]
        original = next(m["id"] for m in movements if m.get("voucher_id") == voucher_id)
        post("/api/v1/trading/sales-returns", {
            "customer_id": customer, "warehouse_id": wh, "item_id": item, "original_movement_id": original,
            "posting_date": day(month, d + 1), "qty": "1", "unit_price": str(price), "vat_rate": str(rate),
            "description": "DEMO Hàng bán bị trả lại", "idempotency_key": f"demo-sret-{month}"})
    # Trả hàng mua: đơn cuối, để phần trả tiền không phân bổ vào đơn này.
    p_sup, p_voucher_id, _, p_d, p_wh, p_item, p_cost = purchases[-1]
    p_original = next(
        m["id"] for m in movements
        if m.get("voucher_id") == p_voucher_id and m.get("item_id") == p_item and m.get("movement_type") == "RECEIPT"
    )
    post("/api/v1/trading/purchase-returns", {
        "supplier_id": p_sup, "warehouse_id": p_wh, "item_id": p_item,
        "original_voucher_id": p_voucher_id, "original_movement_id": p_original,
        "posting_date": day(month, p_d + 1), "qty": "1", "original_unit_cost": str(p_cost),
        "description": "DEMO Trả hàng mua", "idempotency_key": f"demo-pret-{month}"})
    post("/api/v1/trading/transfers", {
        "from_warehouse_id": whs[0], "to_warehouse_id": whs[1], "item_id": items[0],
        "movement_date": day(month, 25), "qty": "3", "idempotency_key": f"demo-trf-{month}"})

    ar_targets = [s[:4] for s in (sales[:-1] if REGIME == "TT99_2025" else sales)]
    settle("ar", "customer_id", ids, ar_targets, month, rng, bank)
    settle("ap", "supplier_id", ids, [p[:4] for p in purchases[:-1]], month, rng, bank)

    direct("BANK_OUT", day(month, 5), 25_000_000, "642" if REGIME == "TT99_2025" else "6422",
           f"demo-rent-{month}", "Thuê văn phòng", vat=2_500_000)
    direct("CASH_OUT", day(month, 15), 4_200_000, "641" if REGIME == "TT99_2025" else "6421",
           f"demo-ship-{month}", "Chi phí giao hàng", vat=336_000)

    exp_acc = "642" if REGIME == "TT99_2025" else "6422"
    void_src = post("/api/v1/accounting/vouchers", {
        "posting_date": day(month, 16),
        "description": "DEMO Chi phí hạch toán nhầm (sẽ huỷ)",
        "idempotency_key": f"demo-void-src-{month}",
        "lines": [
            {"account_code": exp_acc, "debit": "500000", "credit": "0"},
            {"account_code": "1111", "debit": "0", "credit": "500000"},
        ],
    })
    if void_src["status"] == "POSTED":
        post(f"/api/v1/accounting/vouchers/{void_src['id']}/void", {
            "reason": "DEMO Huỷ chứng từ hạch toán nhầm",
        })

    adj_src = post("/api/v1/accounting/vouchers", {
        "posting_date": day(month, 17),
        "description": "DEMO Chi phí văn phòng phẩm",
        "idempotency_key": f"demo-adj-src-{month}",
        "lines": [
            {"account_code": exp_acc, "debit": "1000000", "credit": "0"},
            {"account_code": "1111", "debit": "0", "credit": "1000000"},
        ],
    })
    post(f"/api/v1/accounting/vouchers/{adj_src['id']}/adjust", {
        "posting_date": day(month, 18),
        "description": "DEMO Điều chỉnh bổ sung chi phí văn phòng phẩm",
        "reason": "DEMO Điều chỉnh bổ sung hoá đơn thiếu",
        "idempotency_key": f"demo-adj-{month}",
        "lines": [
            {"account_code": exp_acc, "debit": "200000", "credit": "0"},
            {"account_code": "1111", "debit": "0", "credit": "200000"},
        ],
    })

    if month != MONTHS[0]:  # trả lương kỳ trước
        prev = f"{YEAR}-{month - 1:02}"
        run = next(r for r in get("/api/v1/payroll/runs") if r["period_code"] == prev)
        direct("BANK_OUT", day(month, 10), int(float(run["total_net"])), "334", f"demo-salary-{prev}", f"Trả lương {prev}")

    idx = MONTHS.index(month)
    open_rate = 25_000 + idx * 100
    close_rate = 25_100 + idx * 100
    if idx == 0:
        post("/api/v1/accounting/vouchers", {
            "posting_date": day(month, 10),
            "description": "DEMO Nộp 1.000 USD vào TK ngân hàng ngoại tệ (tỷ giá 25.000)",
            "idempotency_key": "demo-fx-dep-1",
            "lines": [
                {"account_code": "1122", "debit": "25000000", "credit": "0"},
                {"account_code": "1121", "debit": "0", "credit": "25000000"},
            ],
        })
    post("/api/v1/accounting/exchange-rates", {"currency_code": "USD", "rate_date": day(month, 1), "rate": str(open_rate)})
    post("/api/v1/accounting/exchange-rates", {"currency_code": "USD", "rate_date": day(month, 31), "rate": str(close_rate)})

    if idx == 0:
        projects = ensure("/api/v1/construction/projects", "code", [{
            "code": "DA-2026-01",
            "name": "DEMO Thi công hạ tầng mạng",
            "contract_value": "500000000",
        }])
        proj_id = projects["DA-2026-01"]
        wip = get(f"/api/v1/construction/projects/{proj_id}/wip-summary")
        if float(wip.get("actual_cost", 0)) == 0:
            post(f"/api/v1/construction/projects/{proj_id}/costs", {
                "cost_type": "MATERIAL",
                "amount": "35000000",
                "cost_date": day(month, 19),
                "counterpart_account_code": "1121",
            })
            post(f"/api/v1/construction/projects/{proj_id}/costs", {
                "cost_type": "LABOR",
                "amount": "15000000",
                "cost_date": day(month, 20),
                "counterpart_account_code": "1121",
            })
        ensure("/api/v1/services/contracts", "code", [{
            "code": "HD-DV-2026-01",
            "customer_id": ids["customers"]["KH001"],
            "title": "DEMO Hợp đồng bảo trì hệ thống",
            "contract_value": "120000000",
        }])
        demo_xml = (
            '<?xml version="1.0" encoding="UTF-8"?>'
            "<HDon><DLHDon>"
            f"<TTChung><KHMSHDon>1</KHMSHDon><KHHDon>C26DEM</KHHDon><SHDon>0000999</SHDon><NLap>{day(month, 2)}</NLap><DVTTe>VND</DVTTe></TTChung>"
            "<NDHDon>"
            "<NBan><Ten>DEMO Nhà cung cấp Thiết bị</Ten><MST>0109990001</MST><DChi>DEMO Hà Nội</DChi></NBan>"
            f"<NMua><Ten>DEMO Công ty {MST}</Ten><MST>{MST}</MST><DChi>DEMO TP.HCM</DChi></NMua>"
            "<DSHHDVu><HHDVu><THHDVu>DEMO Thiết bị kiểm thử XML</THHDVu><DVTinh>Cái</DVTinh><SLuong>2</SLuong><DGia>10000000</DGia><TSuat>8%</TSuat><ThTien>20000000</ThTien></HHDVu></DSHHDVu>"
            "</NDHDon></DLHDon></HDon>"
        )
        parsed = post("/api/v1/trading/einvoice/parse", {"mode": "INPUT", "xml_content": demo_xml})
        assert parsed["invoice_no"] == "0000999", f"XML parse unexpected: {parsed}"
        docs = get("/api/v1/documents")
        if not any(doc["file_name"] == "demo_hdon_0000999.xml" for doc in docs):
            post("/api/v1/documents/upload", {
                "doc_type": "INVOICE",
                "file_name": "demo_hdon_0000999.xml",
                "content_type": "application/xml",
                "content_base64": base64.b64encode(demo_xml.encode("utf-8")).decode("ascii"),
                "linked_voucher_id": purchases[0][1],
            })

    if month == MONTHS[-1]:
        post("/api/v1/accounting/vouchers", {
            "posting_date": day(month, 26),
            "description": "DEMO Doanh thu cung cấp dịch vụ & bán hàng lô lớn",
            "idempotency_key": f"demo-rev-{period}",
            "lines": [
                {"account_code": "1121", "debit": "324000000", "credit": "0"},
                {"account_code": "5111", "debit": "0", "credit": "300000000"},
                {"account_code": "3331", "debit": "0", "credit": "24000000"},
            ],
        })

    # Cuối kỳ, đúng thứ tự.
    post("/api/v1/payroll/runs", {"period_code": period, "idempotency_key": f"demo-pay-{period}"})
    post("/api/v1/assets/depreciate-period", {"period_code": period, "idempotency_key": f"demo-dep-{period}"})
    post("/api/v1/assets/amortize-period", {"period_code": period, "idempotency_key": f"demo-amo-{period}"})
    post("/api/v1/trading/recalculate-cost", {"posting_date": day(month, 31)})
    post(f"/api/v1/accounting/periods/{period}/fx-revaluation", {
        "currency_code": "USD",
        "closing_rate": str(close_rate),
        "monetary_items": [{
            "account_code": "1122",
            "is_asset": True,
            "foreign_amount": "1000",
            "book_vnd_amount": str(1000 * open_rate),
        }],
        "idempotency_key": f"demo-fx-reval-{period}",
    })
    post(f"/api/v1/accounting/periods/{period}/vat-netting")
    post("/api/v1/tax/cit-provision", {
        "period_code": period,
        "non_deductible_expenses": "0",
        "loss_carryforward": "0",
        "idempotency_key": f"demo-cit-{period}",
    })
    post(f"/api/v1/accounting/periods/{period}/closing-entries")
    post(f"/api/v1/accounting/periods/{period}/close")


def verify():
    closed = {p["period_code"]: p["is_closed"] for p in get("/api/v1/accounting/periods")}
    bad = [f"{YEAR}-{m:02}" for m in MONTHS if not closed.get(f"{YEAR}-{m:02}")]
    print("Kỳ đã đóng:", "PASS" if not bad else f"FAIL {bad}")
    print("Trial balance:", json.dumps(get("/api/v1/accounting/gl/trial-balance"), ensure_ascii=False)[:400])
    for name, path in (("AR/AP", "/api/v1/treasury/ar-ap/reconciliation"),
                       ("Kho", "/api/v1/trading/reconciliation"),
                       ("B01", f"/api/v1/reports/balance-sheet?as_of={day(MONTHS[-1], 31)}")):
        res = call("GET", path, allow=("not found",))
        print(f"{name}:", json.dumps(res, ensure_ascii=False)[:600])
    print("Số chứng từ:", len(get("/api/v1/accounting/vouchers")))
    if bad:
        sys.exit(1)


def main():
    setup()
    ids = master_data()
    closed = {p["period_code"] for p in get("/api/v1/accounting/periods") if p["is_closed"]}
    for month in MONTHS:  # loop chính: mỗi vòng = 1 kỳ, đóng được mới đi tiếp
        period = f"{YEAR}-{month:02}"
        if period in closed:
            print(period, "đã đóng, bỏ qua")
            continue
        run_month(month, ids)
        print(period, "OK")
    verify()


if __name__ == "__main__":
    main()
