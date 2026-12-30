import { Alert, Button, Card, Col, Drawer, Row, Space, Statistic, Table, Tag, Typography } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { treasuryApi, type OpenInvoiceDto, type PartnerAgingRowDto } from '../../api/client';
import { formatVnd, getErrorMessage } from './format';
import {
  formatRawDecimalVnd,
  normalizeSupportedCurrency,
  type PartnerArApRow,
  type SettlementDraft,
} from './arHelpers';

export interface PartnerArApDrawerProps {
  open: boolean;
  partnerType: 'CUSTOMER' | 'SUPPLIER';
  partner: PartnerArApRow | null;
  agingRow: PartnerAgingRowDto | null;
  asOf: string;
  onClose: () => void;
  onSettlePayment?: (draft: SettlementDraft) => void;
}

export interface PartnerArApDrawerContentProps {
  partnerType: 'CUSTOMER' | 'SUPPLIER';
  partner: PartnerArApRow;
  agingRow: PartnerAgingRowDto | null;
  asOf: string;
  open: boolean;
  onClose: () => void;
  onSettlePayment?: (draft: SettlementDraft) => void;
}

export function PartnerArApDrawerContent({
  partnerType,
  partner,
  agingRow,
  asOf,
  open,
  onClose,
  onSettlePayment,
}: PartnerArApDrawerContentProps) {
  const isCustomer = partnerType === 'CUSTOMER';
  const mode = isCustomer ? 'AR_RECEIPT' : 'AP_PAYMENT';
  const actionLabel = isCustomer ? 'Thu tiền' : 'Trả tiền';
  const partnerActionLabel = isCustomer ? 'Thu tiền KH này' : 'Trả tiền NCC này';

  const openInvoicesQuery = useQuery({
    queryKey: ['treasury', 'open-invoices', partnerType, partner.partnerId],
    queryFn: () => treasuryApi.listOpenInvoices(partnerType, partner.partnerId),
    enabled: open,
  });

  const rawInvoices = Array.isArray(openInvoicesQuery.data) ? openInvoicesQuery.data : [];
  const invoices = rawInvoices.map((inv) => ({
    ...inv,
    _rowKey: `drawer-inv-${partnerType}-${inv.voucher_id}`,
  }));

  return (
    <Space direction="vertical" size={16} style={{ width: '100%' }}>
      <Space style={{ width: '100%', justifyContent: 'space-between' }} wrap>
        <Typography.Text strong>
          {partner.code} — {partner.name}
          {partner.taxCode ? ` (MST: ${partner.taxCode})` : ''}
        </Typography.Text>
        {onSettlePayment && (
          <Button
            type="primary"
            onClick={() => {
              onClose();
              onSettlePayment({ mode, partnerId: partner.partnerId });
            }}
          >
            {partnerActionLabel}
          </Button>
        )}
      </Space>

      <Card size="small" title={`Tuổi nợ tính đến ${asOf}`}>
        <Row gutter={[12, 12]}>
          <Col xs={12} sm={6}>
            <Statistic
              title="0–30 ngày"
              value={formatRawDecimalVnd(agingRow?.bucket_0_30 ?? partner.bucket0To30)}
              suffix="đ"
              formatter={(v) => String(v)}
            />
          </Col>
          <Col xs={12} sm={6}>
            <Statistic
              title="31–60 ngày"
              value={formatRawDecimalVnd(agingRow?.bucket_31_60 ?? '0')}
              suffix="đ"
              formatter={(v) => String(v)}
            />
          </Col>
          <Col xs={12} sm={6}>
            <Statistic
              title="61–90 ngày"
              value={formatRawDecimalVnd(agingRow?.bucket_61_90 ?? '0')}
              suffix="đ"
              formatter={(v) => String(v)}
            />
          </Col>
          <Col xs={12} sm={6}>
            <Statistic
              title="> 90 ngày"
              value={formatRawDecimalVnd(agingRow?.bucket_over_90 ?? '0')}
              suffix="đ"
              formatter={(v) => String(v)}
            />
          </Col>
        </Row>
        <Space style={{ marginTop: 12 }} wrap>
          <Tag color="blue">
            {isCustomer ? 'Tiền ứng trước chưa cấn trừ' : 'Trả trước NCC chưa cấn trừ'}:{' '}
            {formatRawDecimalVnd(agingRow?.unapplied_credits ?? partner.unappliedCredits)} đ
          </Tag>
          <Tag color="geekblue">
            Tổng công nợ ròng: {formatVnd(partner.netBalance)} đ
          </Tag>
        </Space>
      </Card>

      {openInvoicesQuery.isError && (
        <Alert
          type="error"
          showIcon
          message={`Không tải được hóa đơn chưa thanh toán: ${getErrorMessage(openInvoicesQuery.error)}`}
        />
      )}

      <div>
        <Typography.Title level={5} style={{ marginBottom: 8 }}>
          {isCustomer ? 'Hóa đơn chưa thu' : 'Hóa đơn mua chưa trả'} ({invoices.length})
        </Typography.Title>
        <Table<OpenInvoiceDto & { _rowKey: string }>
          rowKey="_rowKey"
          size="small"
          loading={openInvoicesQuery.isLoading}
          pagination={false}
          dataSource={invoices}
          locale={{
            emptyText: isCustomer
              ? 'Khách hàng không có hóa đơn chưa thu.'
              : 'Nhà cung cấp không có hóa đơn mua chưa trả.',
          }}
          columns={[
            { title: 'Số CT', dataIndex: 'voucher_number', width: 130 },
            { title: 'Ngày CT', dataIndex: 'posting_date', width: 110 },
            {
              title: 'Tiền tệ',
              dataIndex: 'currency_code',
              width: 80,
              render: (v: string | null | undefined) => (v || 'VND').toUpperCase(),
            },
            {
              title: 'Giá trị gốc',
              dataIndex: 'original_amount',
              align: 'right',
              render: (v: string) => formatVnd(v),
            },
            {
              title: isCustomer ? 'Còn phải thu' : 'Còn phải trả',
              dataIndex: 'open_amount',
              align: 'right',
              render: (v: string, row) => {
                const cur = (row.currency_code || 'VND').toUpperCase();
                return cur === 'VND'
                  ? `${formatVnd(v)} đ`
                  : `${row.open_foreign_amount ?? v} ${cur}`;
              },
            },
            {
              title: '',
              key: 'action',
              width: 90,
              render: (_, row) =>
                onSettlePayment ? (
                  <Button
                    size="small"
                    type="link"
                    onClick={() => {
                      const cur = normalizeSupportedCurrency(row.currency_code);
                      onClose();
                      onSettlePayment({
                        mode,
                        partnerId: partner.partnerId,
                        invoiceId: row.voucher_id,
                        currencyCode: cur,
                        amount:
                          cur === 'VND'
                            ? row.open_amount
                            : (row.open_foreign_amount ?? row.open_amount),
                      });
                    }}
                  >
                    {actionLabel}
                  </Button>
                ) : null,
            },
          ]}
        />
      </div>
    </Space>
  );
}

export function PartnerArApDrawer({
  open,
  partnerType,
  partner,
  agingRow,
  asOf,
  onClose,
  onSettlePayment,
}: PartnerArApDrawerProps) {
  return (
    <Drawer
      title={
        partner
          ? `${partner.code} — ${partner.name}${partner.taxCode ? ` (MST: ${partner.taxCode})` : ''}`
          : 'Chi tiết công nợ đối tượng'
      }
      width={720}
      open={open}
      onClose={onClose}
    >
      {partner && (
        <PartnerArApDrawerContent
          partnerType={partnerType}
          partner={partner}
          agingRow={agingRow}
          asOf={asOf}
          open={open}
          onClose={onClose}
          onSettlePayment={onSettlePayment}
        />
      )}
    </Drawer>
  );
}
