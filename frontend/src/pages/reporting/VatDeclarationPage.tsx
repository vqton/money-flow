import { useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  Form,
  Input,
  InputNumber,
  Row,
  Select,
  Space,
  Spin,
  Statistic,
  Table,
  Tabs,
  Tag,
  Typography,
  message,
} from 'antd';
import { useMutation, useQuery } from '@tanstack/react-query';
import {
  reportingApi,
  taxApi,
  type CitProvisionDto,
  type VatLedgerRowDto,
} from '../../api/client';
import { DECIMAL_RE, formatVnd, getErrorMessage, makeIdempotencyKey, toPeriodCode } from './format';

export function VatDeclarationPage({ activePeriod }: { activePeriod: string }) {
  const periodCode = toPeriodCode(activePeriod);
  const defaultTaxYear = /^\d{4}/.test(periodCode) ? Number(periodCode.slice(0, 4)) : new Date().getFullYear();
  const [taxYear, setTaxYear] = useState<number>(defaultTaxYear);
  const [direction, setDirection] = useState<'ALL' | 'INPUT' | 'OUTPUT'>('ALL');
  const [citKey, setCitKey] = useState<string>(makeIdempotencyKey);
  const [citResult, setCitResult] = useState<CitProvisionDto | null>(null);
  const [citForm] = Form.useForm();

  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['reporting', 'vat-summary', periodCode],
    queryFn: () => reportingApi.vatSummary(periodCode),
    enabled: Boolean(periodCode),
  });

  const ledgerQuery = useQuery({
    queryKey: ['tax', 'vat-ledger', periodCode, direction],
    queryFn: () => taxApi.vatLedger(periodCode, direction === 'ALL' ? undefined : direction),
    enabled: Boolean(periodCode),
  });

  const citMutation = useMutation({
    mutationFn: (vals: {
      non_deductible_expenses: string;
      loss_carryforward: string;
      tax_rate: string;
    }) =>
      taxApi.postCitProvision({
        period_code: periodCode,
        non_deductible_expenses: vals.non_deductible_expenses.trim() || '0',
        loss_carryforward: vals.loss_carryforward.trim() || '0',
        tax_rate: vals.tax_rate.trim() || '0.20',
        idempotency_key: citKey,
      }),
    onSuccess: (res) => {
      setCitResult(res);
      setCitKey(makeIdempotencyKey());
      void message.success(`Đã tạm tính thuế TNDN kỳ ${res.period_code}`);
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Thuế GTGT &amp; TNDN ({periodCode})</Typography.Title>}
      styles={{
        header: { flexWrap: 'wrap', gap: 8, paddingTop: 12, paddingBottom: 12 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      extra={
        <Space wrap>
          <InputNumber
            aria-label="Năm quyết toán"
            min={2000}
            max={2100}
            value={taxYear}
            onChange={(v) => {
              if (typeof v === 'number' && Number.isInteger(v)) setTaxYear(v);
            }}
            style={{ width: 96 }}
          />
          <Button
            type="primary"
            disabled={!periodCode}
            onClick={() => {
              void taxApi
                .downloadHtkkVatXml(periodCode)
                .then(() => message.success(`Đã xuất XML HTKK 01/GTGT (${periodCode})`))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất XML HTKK (01/GTGT)
          </Button>
          <Button
            disabled={!taxYear || taxYear < 2000 || taxYear > 2100}
            onClick={() => {
              void taxApi
                .downloadHtkkCit03TndnXml(taxYear)
                .then(() => message.success(`Đã xuất XML HTKK 03/TNDN (${taxYear})`))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất XML 03/TNDN
          </Button>
          <Button
            disabled={!taxYear || taxYear < 2000 || taxYear > 2100}
            onClick={() => {
              void taxApi
                .downloadHtkkPit05QttXml(taxYear)
                .then(() => message.success(`Đã xuất XML HTKK 05/QTT-TNCN (${taxYear})`))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất XML 05/QTT-TNCN
          </Button>
        </Space>
      }
    >
      <Tabs
        items={[
          {
            key: 'summary',
            label: 'Tổng hợp Thuế GTGT',
            children: (
              <>
                {isError && (
                  <Alert
                    type="error"
                    showIcon
                    style={{ marginBottom: 16 }}
                    message={`Không tải được dữ liệu thuế GTGT: ${getErrorMessage(error)}`}
                  />
                )}
                {isLoading && <Spin />}
                {!isLoading && !isError && !data && (
                  <Typography.Text type="secondary">Chưa có dữ liệu thuế GTGT trong kỳ.</Typography.Text>
                )}
                {data && (
                  <>
                    <Alert
                      type="info"
                      showIcon
                      style={{ marginBottom: 16 }}
                      message="Số liệu tổng hợp từ các chứng từ đã ghi sổ (TK 3331* đầu ra và TK 1331* đầu vào). Chưa thay thế tờ khai HTKK."
                    />
                    <Row gutter={16}>
                      <Col span={8}>
                        <Card>
                          <Statistic
                            title="Thuế GTGT đầu ra (3331*)"
                            value={formatVnd(data.output_vat)}
                            formatter={(v) => String(v)}
                            suffix="đ"
                          />
                        </Card>
                      </Col>
                      <Col span={8}>
                        <Card>
                          <Statistic
                            title="Thuế GTGT được khấu trừ (1331*)"
                            value={formatVnd(data.input_vat)}
                            formatter={(v) => String(v)}
                            suffix="đ"
                          />
                        </Card>
                      </Col>
                      <Col span={8}>
                        <Card>
                          <Statistic
                            title="Thuế GTGT còn phải nộp / khấu trừ"
                            value={formatVnd(data.net_vat_payable)}
                            formatter={(v) => String(v)}
                            suffix="đ"
                          />
                        </Card>
                      </Col>
                    </Row>
                  </>
                )}
              </>
            ),
          },
          {
            key: 'ledger',
            label: 'Bảng kê 01/GTGT',
            children: (
              <Space direction="vertical" style={{ width: '100%' }} size="middle">
                <Select
                  value={direction}
                  onChange={(v) => setDirection(v)}
                  style={{ width: 220 }}
                  options={[
                    { value: 'ALL', label: 'Tất cả hóa đơn GTGT' },
                    { value: 'INPUT', label: 'Đầu vào (133*)' },
                    { value: 'OUTPUT', label: 'Đầu ra (3331*)' },
                  ]}
                />
                {ledgerQuery.isError && (
                  <Alert type="error" showIcon message={getErrorMessage(ledgerQuery.error)} />
                )}
                <Table<VatLedgerRowDto>
                  rowKey={(r) => `${r.voucher_id}-${r.direction}`}
                  size="small"
                  loading={ledgerQuery.isLoading}
                  dataSource={ledgerQuery.data ?? []}
                  columns={[
                    { title: 'Số CT', dataIndex: 'voucher_number', width: 110 },
                    { title: 'Ngày HT', dataIndex: 'posting_date', width: 110 },
                    {
                      title: 'Loại',
                      dataIndex: 'direction',
                      width: 95,
                      render: (v: string) =>
                        v === 'OUTPUT' ? <Tag color="blue">Đầu ra</Tag> : <Tag color="green">Đầu vào</Tag>,
                    },
                    { title: 'Ký hiệu', dataIndex: 'invoice_serial', width: 100 },
                    { title: 'Số HĐ', dataIndex: 'invoice_no', width: 110 },
                    { title: 'Ngày HĐ', dataIndex: 'invoice_date', width: 110 },
                    { title: 'MST đối tác', dataIndex: 'partner_tax_code', width: 130 },
                    { title: 'Diễn giải', dataIndex: 'description' },
                    {
                      title: 'Tiền thuế GTGT',
                      dataIndex: 'vat_amount',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                  ]}
                />
              </Space>
            ),
          },
          {
            key: 'cit',
            label: 'Thuế TNDN tạm tính (8211/3334)',
            children: (
              <Space direction="vertical" style={{ width: '100%' }} size="middle">
                {citResult && (
                  <Alert
                    type="success"
                    showIcon
                    message={`Thuế TNDN kỳ ${citResult.period_code}: ${formatVnd(citResult.cit_amount)}`}
                    description={`Lợi nhuận KT: ${formatVnd(citResult.accounting_profit)} · ${
                      citResult.voucher_id ? `Chứng từ #${citResult.voucher_id}` : 'Không phát sinh thuế'
                    }${citResult.replayed ? ' · Idempotent replay' : ''}`}
                  />
                )}
                <Form
                  form={citForm}
                  layout="vertical"
                  style={{ maxWidth: 460 }}
                  initialValues={{
                    non_deductible_expenses: '0',
                    loss_carryforward: '0',
                    tax_rate: '0.20',
                  }}
                  onFinish={(vals) => citMutation.mutate(vals)}
                >
                  <Form.Item
                    name="non_deductible_expenses"
                    label="Chi phí không được trừ (VND)"
                    rules={[{ pattern: DECIMAL_RE, message: 'Số tiền không hợp lệ' }]}
                  >
                    <Input />
                  </Form.Item>
                  <Form.Item
                    name="loss_carryforward"
                    label="Chuyển lỗ các năm trước (VND)"
                    rules={[{ pattern: DECIMAL_RE, message: 'Số tiền không hợp lệ' }]}
                  >
                    <Input />
                  </Form.Item>
                  <Form.Item
                    name="tax_rate"
                    label="Thuế suất TNDN (VD: 0.20 = 20%)"
                    rules={[{ pattern: DECIMAL_RE, message: 'Thuế suất không hợp lệ' }]}
                  >
                    <Input />
                  </Form.Item>
                  <Button type="primary" htmlType="submit" loading={citMutation.isPending}>
                    Tính &amp; Hạch toán TNDN (8211/3334)
                  </Button>
                </Form>
              </Space>
            ),
          },
        ]}
      />
    </Card>
  );
}
