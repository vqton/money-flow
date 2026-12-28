import { useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  DatePicker,
  Form,
  Input,
  Row,
  Select,
  Space,
  Switch,
  Table,
  Typography,
  message,
} from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  fxApi,
  type ExchangeRateDto,
  type FxMonetaryItemPayload,
  type FxRevaluationDto,
} from '../../api/client';
import {
  DECIMAL_RE,
  formatVnd,
  getErrorMessage,
  isPositiveDecimal,
  makeIdempotencyKey,
  toPeriodCode,
} from '../reporting/format';

export function FxRevaluationPage({ activePeriod }: { activePeriod: string }) {
  const periodCode = toPeriodCode(activePeriod);
  const queryClient = useQueryClient();
  const [revalKey, setRevalKey] = useState<string>(makeIdempotencyKey);
  const [lastReval, setLastReval] = useState<FxRevaluationDto | null>(null);
  const [rateForm] = Form.useForm();
  const [revalForm] = Form.useForm();

  const ratesQuery = useQuery({
    queryKey: ['fx-rates'],
    queryFn: fxApi.listRates,
  });

  const upsertRateMutation = useMutation({
    mutationFn: (payload: { currency_code: string; rate_date: string; rate: string }) =>
      fxApi.upsertRate(payload),
    onSuccess: () => {
      void message.success('Đã cập nhật tỷ giá');
      rateForm.resetFields();
      void queryClient.invalidateQueries({ queryKey: ['fx-rates'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const revalueMutation = useMutation({
    mutationFn: (payload: {
      currency_code: string;
      closing_rate: string;
      monetary_items: FxMonetaryItemPayload[];
    }) => fxApi.revaluePeriod(periodCode, { ...payload, idempotency_key: revalKey }),
    onSuccess: (res) => {
      setLastReval(res);
      setRevalKey(makeIdempotencyKey());
      void message.success(`Đã đánh giá lại CLTG kỳ ${res.period_code}`);
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  return (
    <Space direction="vertical" style={{ width: '100%' }} size="large">
      <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Tỷ giá hối đoái</Typography.Title>}>
        {ratesQuery.isError && (
          <Alert
            type="error"
            showIcon
            style={{ marginBottom: 16 }}
            message={getErrorMessage(ratesQuery.error)}
          />
        )}

        <Row gutter={24}>
          <Col xs={24} lg={10}>
            <Form
              form={rateForm}
              layout="vertical"
              initialValues={{ currency_code: 'USD' }}
              onFinish={(vals: {
                currency_code: string;
                rate_date: { format: (f: string) => string };
                rate: string;
              }) => {
                upsertRateMutation.mutate({
                  currency_code: vals.currency_code.trim().toUpperCase(),
                  rate_date: vals.rate_date.format('YYYY-MM-DD'),
                  rate: vals.rate.trim(),
                });
              }}
            >
              <Form.Item name="currency_code" label="Loại tiền" rules={[{ required: true }]}>
                <Select
                  options={[
                    { value: 'USD', label: 'USD' },
                    { value: 'EUR', label: 'EUR' },
                    { value: 'JPY', label: 'JPY' },
                    { value: 'CNY', label: 'CNY' },
                  ]}
                />
              </Form.Item>
              <Form.Item name="rate_date" label="Ngày hiệu lực" rules={[{ required: true }]}>
                <DatePicker style={{ width: '100%' }} format="YYYY-MM-DD" />
              </Form.Item>
              <Form.Item
                name="rate"
                label="Tỷ giá (VND)"
                rules={[
                  { required: true },
                  {
                    validator: (_, v: string) =>
                      !v || isPositiveDecimal(v)
                        ? Promise.resolve()
                        : Promise.reject(new Error('Tỷ giá phải > 0')),
                  },
                ]}
              >
                <Input placeholder="25450" />
              </Form.Item>
              <Button type="primary" htmlType="submit" loading={upsertRateMutation.isPending}>
                Lưu tỷ giá
              </Button>
            </Form>
          </Col>

          <Col xs={24} lg={14}>
            <Table<ExchangeRateDto>
              rowKey="id"
              size="small"
              loading={ratesQuery.isLoading}
              dataSource={ratesQuery.data ?? []}
              columns={[
                { title: 'Ngoại tệ', dataIndex: 'currency_code', width: 100 },
                { title: 'Ngày', dataIndex: 'rate_date', width: 120 },
                {
                  title: 'Tỷ giá (VND)',
                  dataIndex: 'rate',
                  align: 'right',
                  render: (v: string) => formatVnd(v),
                },
              ]}
            />
          </Col>
        </Row>
      </Card>

      <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Đánh giá lại CLTG cuối kỳ (TK 413 - VAS 10)</Typography.Title>}>
        {lastReval && (
          <Alert
            type="success"
            showIcon
            style={{ marginBottom: 16 }}
            message={`CLTG ${lastReval.currency_code} kỳ ${lastReval.period_code}: ${formatVnd(lastReval.net_fx_diff)}`}
            description={
              <>
                {lastReval.voucher_id ? `Chứng từ #${lastReval.voucher_id}` : 'Không có chênh lệch'}
                {lastReval.replayed ? ' · Idempotent replay' : ''}
              </>
            }
          />
        )}

        <Form
          form={revalForm}
          layout="vertical"
          initialValues={{
            currency_code: 'USD',
            monetary_items: [{ account_code: '1122', is_asset: true, foreign_amount: '', book_vnd_amount: '' }],
          }}
          onFinish={(vals: {
            currency_code: string;
            closing_rate: string;
            monetary_items: FxMonetaryItemPayload[];
          }) => {
            revalueMutation.mutate({
              currency_code: vals.currency_code.trim().toUpperCase(),
              closing_rate: vals.closing_rate.trim(),
              monetary_items: vals.monetary_items.map((item) => ({
                account_code: item.account_code.trim(),
                is_asset: Boolean(item.is_asset),
                foreign_amount: item.foreign_amount.trim(),
                book_vnd_amount: item.book_vnd_amount.trim(),
              })),
            });
          }}
        >
          <Row gutter={16}>
            <Col xs={24} sm={8}>
              <Form.Item name="currency_code" label="Loại ngoại tệ" rules={[{ required: true }]}>
                <Input placeholder="USD" />
              </Form.Item>
            </Col>
            <Col xs={24} sm={8}>
              <Form.Item
                name="closing_rate"
                label="Tỷ giá cuối kỳ"
                rules={[
                  { required: true },
                  {
                    validator: (_, v: string) =>
                      !v || isPositiveDecimal(v)
                        ? Promise.resolve()
                        : Promise.reject(new Error('Tỷ giá cuối kỳ phải > 0')),
                  },
                ]}
              >
                <Input placeholder="25500" />
              </Form.Item>
            </Col>
          </Row>

          <Form.List name="monetary_items">
            {(fields, { add, remove }) => (
              <Space direction="vertical" style={{ width: '100%' }}>
                {fields.map(({ key, name, ...rest }) => (
                  <Space key={key} align="baseline" wrap>
                    <Form.Item {...rest} name={[name, 'account_code']} rules={[{ required: true }]}>
                      <Input placeholder="TK (1122/131/331)" style={{ width: 130 }} />
                    </Form.Item>
                    <Form.Item {...rest} name={[name, 'is_asset']} valuePropName="checked">
                      <Switch checkedChildren="Tài sản" unCheckedChildren="Nợ PT" />
                    </Form.Item>
                    <Form.Item
                      {...rest}
                      name={[name, 'foreign_amount']}
                      rules={[{ required: true }, { pattern: DECIMAL_RE, message: 'Số NT sai' }]}
                    >
                      <Input placeholder="Số dư ngoại tệ" style={{ width: 150 }} />
                    </Form.Item>
                    <Form.Item
                      {...rest}
                      name={[name, 'book_vnd_amount']}
                      rules={[{ required: true }, { pattern: DECIMAL_RE, message: 'Số VND sai' }]}
                    >
                      <Input placeholder="Giá trị sổ sách VND" style={{ width: 170 }} />
                    </Form.Item>
                    {fields.length > 1 && (
                      <Button danger onClick={() => remove(name)}>
                        Xóa
                      </Button>
                    )}
                  </Space>
                ))}
                <Button type="dashed" onClick={() => add({ account_code: '131', is_asset: true })}>
                  + Thêm khoản mục tiền tệ
                </Button>
              </Space>
            )}
          </Form.List>

          <Button
            type="primary"
            htmlType="submit"
            disabled={!periodCode}
            loading={revalueMutation.isPending}
            style={{ marginTop: 16 }}
          >
            Đánh giá lại CLTG kỳ {periodCode || '...'}
          </Button>
        </Form>
      </Card>
    </Space>
  );
}
