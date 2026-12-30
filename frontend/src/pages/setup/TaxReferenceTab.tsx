import { Alert, Space, Table, Tag, Typography } from 'antd';

interface VatRateRow {
  _rowKey: string;
  code: string;
  description: string;
  rate: string;
  gtgtIndicator: string;
  inputAccount: string;
  outputAccount: string;
  source: 'Luật Thuế GTGT' | 'Nghị quyết giảm thuế';
}

interface PitBracketRow {
  _rowKey: string;
  tier: number;
  range: string;
  rate: string;
  quickSubtract: string;
}

const VAT_RATES: VatRateRow[] = [
  {
    _rowKey: 'vat-KCT',
    code: 'KCT',
    description: 'Không chịu thuế GTGT',
    rate: '—',
    gtgtIndicator: 'Chỉ tiêu [26]',
    inputAccount: '—',
    outputAccount: '—',
    source: 'Luật Thuế GTGT',
  },
  {
    _rowKey: 'vat-0',
    code: '0%',
    description: 'Hàng hóa, dịch vụ xuất khẩu (0%)',
    rate: '0%',
    gtgtIndicator: 'Chỉ tiêu [29]',
    inputAccount: '1331',
    outputAccount: '33311',
    source: 'Luật Thuế GTGT',
  },
  {
    _rowKey: 'vat-5',
    code: '5%',
    description: 'Thuế suất ưu đãi 5%',
    rate: '5%',
    gtgtIndicator: 'Chỉ tiêu [30], [31]',
    inputAccount: '1331',
    outputAccount: '33311',
    source: 'Luật Thuế GTGT',
  },
  {
    _rowKey: 'vat-8',
    code: '8%',
    description: 'Thuế suất giảm 8% (theo Nghị quyết Quốc hội)',
    rate: '8%',
    gtgtIndicator: 'Chỉ tiêu [32a] / PL giảm thuế',
    inputAccount: '1331',
    outputAccount: '33311',
    source: 'Nghị quyết giảm thuế',
  },
  {
    _rowKey: 'vat-10',
    code: '10%',
    description: 'Thuế suất phổ thông 10%',
    rate: '10%',
    gtgtIndicator: 'Chỉ tiêu [32], [33]',
    inputAccount: '1331',
    outputAccount: '33311',
    source: 'Luật Thuế GTGT',
  },
];

const PIT_BRACKETS_2026: PitBracketRow[] = [
  { _rowKey: 'pit-1', tier: 1, range: 'Đến 10 triệu đồng / tháng', rate: '5%', quickSubtract: '0 đ' },
  { _rowKey: 'pit-2', tier: 2, range: 'Trên 10 đến 30 triệu đồng / tháng', rate: '10%', quickSubtract: '500.000 đ' },
  { _rowKey: 'pit-3', tier: 3, range: 'Trên 30 đến 60 triệu đồng / tháng', rate: '20%', quickSubtract: '3.500.000 đ' },
  { _rowKey: 'pit-4', tier: 4, range: 'Trên 60 đến 100 triệu đồng / tháng', rate: '30%', quickSubtract: '9.500.000 đ' },
  { _rowKey: 'pit-5', tier: 5, range: 'Trên 100 triệu đồng / tháng', rate: '35%', quickSubtract: '14.500.000 đ' },
];

export function TaxReferenceTab() {
  return (
    <Space direction="vertical" size={16} style={{ width: '100%' }}>
      <Alert
        type="info"
        showIcon
        message="Biểu thuế chuẩn hệ thống (Layer 1 — Chỉ đọc)"
        description="Các mức thuế suất pháp định được khóa ở tầng hệ thống để bảo đảm tính toàn vẹn tờ khai 01/GTGT và quyết toán TNCN. Tham số chính sách theo thời kỳ (8% GTGT, giảm trừ gia cảnh) do Quản trị viên (ADMIN) cấu hình tại Cấu hình Hệ thống."
      />

      <Typography.Title level={5} style={{ margin: 0 }}>
        1. Thuế suất GTGT & Chỉ tiêu Tờ khai 01/GTGT
      </Typography.Title>
      <Table<VatRateRow>
        rowKey="_rowKey"
        size="small"
        pagination={false}
        dataSource={VAT_RATES}
        columns={[
          { title: 'Mã thuế', dataIndex: 'code', width: 90, render: (v: string) => <Tag color="blue">{v}</Tag> },
          { title: 'Mô tả', dataIndex: 'description' },
          { title: 'Thuế suất', dataIndex: 'rate', width: 90, align: 'center' },
          { title: 'Chỉ tiêu 01/GTGT', dataIndex: 'gtgtIndicator', width: 190 },
          { title: 'TK Đầu vào', dataIndex: 'inputAccount', width: 100, align: 'center' },
          { title: 'TK Đầu ra', dataIndex: 'outputAccount', width: 100, align: 'center' },
          {
            title: 'Nguồn',
            dataIndex: 'source',
            width: 165,
            render: (v: string) => (
              <Tag color={v === 'Luật Thuế GTGT' ? 'default' : 'gold'}>{v}</Tag>
            ),
          },
        ]}
      />

      <Typography.Title level={5} style={{ margin: 0 }}>
        2. Biểu thuế lũy tiến TNCN (5 bậc — Luật Thuế TNCN 109/2025/QH15)
      </Typography.Title>
      <Table<PitBracketRow>
        rowKey="_rowKey"
        size="small"
        pagination={false}
        dataSource={PIT_BRACKETS_2026}
        columns={[
          { title: 'Bậc', dataIndex: 'tier', width: 70, align: 'center' },
          { title: 'Thu nhập tính thuế / tháng', dataIndex: 'range' },
          { title: 'Thuế suất', dataIndex: 'rate', width: 100, align: 'center' },
          { title: 'Số giảm trừ nhanh', dataIndex: 'quickSubtract', width: 160, align: 'right' },
        ]}
      />
    </Space>
  );
}
