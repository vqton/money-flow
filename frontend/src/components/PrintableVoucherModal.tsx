import { Button, Descriptions, Modal, Select, Space, Table, Typography } from 'antd';
import { PrinterOutlined } from '@ant-design/icons';
import { useState } from 'react';
import { formatVnd } from '../pages/reporting/format';
import { amountInWordsVi } from '../utils/amountInWords';
import type { VoucherSummary } from '../pages/gl/VoucherListPage';

export type StatutoryVoucherFormCode = '01-TT' | '02-TT' | '01-VT' | '02-VT' | 'PKT';

const FORM_TITLES: Record<StatutoryVoucherFormCode, { title: string; circular: string }> = {
  '01-TT': { title: 'PHIẾU THU', circular: 'Mẫu số 01-TT (TT 99/2025/TT-BTC)' },
  '02-TT': { title: 'PHIẾU CHI', circular: 'Mẫu số 02-TT (TT 99/2025/TT-BTC)' },
  '01-VT': { title: 'PHIẾU NHẬP KHO', circular: 'Mẫu số 01-VT (TT 99/2025/TT-BTC)' },
  '02-VT': { title: 'PHIẾU XUẤT KHO', circular: 'Mẫu số 02-VT (TT 99/2025/TT-BTC)' },
  PKT: { title: 'PHIẾU KẾ TOÁN', circular: 'Chứng từ ghi sổ (TT 99/2025/TT-BTC)' },
};

export function PrintableVoucherModal({
  open,
  voucher,
  totalAmount = '0',
  onClose,
}: {
  open: boolean;
  voucher: VoucherSummary;
  totalAmount?: string;
  onClose: () => void;
}) {
  const [formCode, setFormCode] = useState<StatutoryVoucherFormCode>('PKT');
  const meta = FORM_TITLES[formCode];

  return (
    <Modal
      open={open}
      onCancel={onClose}
      width={780}
      title={
        <Space>
          <span>In chứng từ:</span>
          <Select
            value={formCode}
            onChange={setFormCode}
            style={{ width: 220 }}
            options={[
              { value: 'PKT', label: 'Phiếu kế toán' },
              { value: '01-TT', label: 'Phiếu thu (01-TT)' },
              { value: '02-TT', label: 'Phiếu chi (02-TT)' },
              { value: '01-VT', label: 'Phiếu nhập kho (01-VT)' },
              { value: '02-VT', label: 'Phiếu xuất kho (02-VT)' },
            ]}
          />
        </Space>
      }
      footer={[
        <Button key="close" onClick={onClose}>
          Đóng
        </Button>,
        <Button key="print" type="primary" icon={<PrinterOutlined />} onClick={() => window.print()}>
          In A4 / PDF
        </Button>,
      ]}
    >
      <style>{`
        @media print {
          body * { visibility: hidden !important; }
          .printable-voucher, .printable-voucher * { visibility: visible !important; }
          .printable-voucher { position: fixed !important; left: 0 !important; top: 0 !important; width: 100% !important; background: #fff !important; }
        }
      `}</style>
      <div className="printable-voucher" style={{ padding: 12 }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 12 }}>
          <div>
            <Typography.Text strong>ĐƠN VỊ KẾ TOÁN</Typography.Text>
          </div>
          <div style={{ textAlign: 'right' }}>
            <Typography.Text strong>{meta.circular}</Typography.Text>
          </div>
        </div>

        <Typography.Title level={4} style={{ textAlign: 'center', margin: '8px 0' }}>
          {meta.title}
        </Typography.Title>
        <Typography.Paragraph style={{ textAlign: 'center', marginBottom: 16 }}>
          Số: <strong>{voucher.voucherNumber}</strong> · Ngày: <strong>{voucher.postingDate}</strong>
        </Typography.Paragraph>

        <Descriptions bordered size="small" column={1} style={{ marginBottom: 12 }}>
          <Descriptions.Item label="Kỳ kế toán">{voucher.periodCode}</Descriptions.Item>
          <Descriptions.Item label="Diễn giải">{voucher.description}</Descriptions.Item>
          <Descriptions.Item label="Tổng số tiền">
            <strong>{formatVnd(totalAmount)} đ</strong>
          </Descriptions.Item>
          <Descriptions.Item label="Bằng chữ">
            <em>{amountInWordsVi(totalAmount)}</em>
          </Descriptions.Item>
        </Descriptions>

        <Table
          rowKey="key"
          size="small"
          pagination={false}
          dataSource={[
            {
              key: '1',
              desc: voucher.description,
              debit: formatVnd(totalAmount),
              credit: formatVnd(totalAmount),
            },
          ]}
          columns={[
            { title: 'Nội dung', dataIndex: 'desc' },
            { title: 'Phát sinh Nợ', dataIndex: 'debit', align: 'right', width: 150 },
            { title: 'Phát sinh Có', dataIndex: 'credit', align: 'right', width: 150 },
          ]}
        />

        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(5, 1fr)',
            gap: 8,
            marginTop: 28,
            textAlign: 'center',
            fontSize: 12,
          }}
        >
          <div>
            <strong>Giám đốc</strong>
            <div style={{ marginTop: 36 }}>(Ký, họ tên)</div>
          </div>
          <div>
            <strong>Kế toán trưởng</strong>
            <div style={{ marginTop: 36 }}>(Ký, họ tên)</div>
          </div>
          <div>
            <strong>Người lập phiếu</strong>
            <div style={{ marginTop: 36 }}>(Ký, họ tên)</div>
          </div>
          <div>
            <strong>Thủ quỹ / Thủ kho</strong>
            <div style={{ marginTop: 36 }}>(Ký, họ tên)</div>
          </div>
          <div>
            <strong>Người nhận / nộp</strong>
            <div style={{ marginTop: 36 }}>(Ký, họ tên)</div>
          </div>
        </div>
      </div>
    </Modal>
  );
}
