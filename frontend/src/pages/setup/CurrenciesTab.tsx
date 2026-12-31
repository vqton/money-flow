import { useMemo, useState } from 'react';
import {
  Alert,
  Button,
  Checkbox,
  Form,
  Input,
  InputNumber,
  Modal,
  Radio,
  Select,
  Space,
  Table,
  Tag,
  Typography,
  message,
} from 'antd';
import { CloudDownloadOutlined, PlusOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  mdmApi,
  type ExchangeRateDto,
  type UpsertExchangeRateRequest,
  type VcbExchangeRatesResponseDto,
  type VcbRateQuoteDto,
} from '../../api/client';
import { parseDecimalScaled } from '../gl/VoucherFormPage';
import { formatVnd, getErrorMessage } from '../reporting/format';

export type VcbRateBasis = 'TRANSFER' | 'SELL' | 'AVERAGE';

export function pickVcbRate(quote: VcbRateQuoteDto, basis: VcbRateBasis): string | null {
  if (basis === 'TRANSFER') return quote.buy_transfer;
  if (basis === 'SELL') return quote.sell;
  return quote.average_rate;
}

interface CurrencyConfigRow {
  _rowKey: string;
  code: 'VND' | 'USD' | 'EUR' | 'JPY';
  name: string;
  decimals: number;
  gainAccount: string;
  lossAccount: string;
  revalAccount: string;
  isFunctional: boolean;
}

const CURRENCY_CONFIG: CurrencyConfigRow[] = [
  {
    _rowKey: 'cur-VND',
    code: 'VND',
    name: 'Việt Nam Đồng (Đồng tiền hạch toán)',
    decimals: 0,
    gainAccount: '—',
    lossAccount: '—',
    revalAccount: '—',
    isFunctional: true,
  },
  {
    _rowKey: 'cur-USD',
    code: 'USD',
    name: 'Đô la Mỹ',
    decimals: 2,
    gainAccount: '515',
    lossAccount: '635',
    revalAccount: '4131',
    isFunctional: false,
  },
  {
    _rowKey: 'cur-EUR',
    code: 'EUR',
    name: 'Euro',
    decimals: 2,
    gainAccount: '515',
    lossAccount: '635',
    revalAccount: '4131',
    isFunctional: false,
  },
  {
    _rowKey: 'cur-JPY',
    code: 'JPY',
    name: 'Yên Nhật',
    decimals: 0,
    gainAccount: '515',
    lossAccount: '635',
    revalAccount: '4131',
    isFunctional: false,
  },
];

export function VcbSyncContent({
  vcbDate,
  onChangeDate,
  onFetch,
  isFetching,
  vcbBasis,
  onChangeBasis,
  vcbError,
  rates,
  selectedCodes,
  onToggleCode,
}: {
  vcbDate: string;
  onChangeDate: (date: string) => void;
  onFetch: () => void;
  isFetching: boolean;
  vcbBasis: VcbRateBasis;
  onChangeBasis: (basis: VcbRateBasis) => void;
  vcbError: string | null;
  rates: VcbRateQuoteDto[];
  selectedCodes: string[];
  onToggleCode: (code: string, checked: boolean) => void;
}) {
  return (
    <Space direction="vertical" size={14} style={{ width: '100%' }}>
      <Space wrap style={{ width: '100%', justifyContent: 'space-between' }}>
        <Space wrap>
          <Typography.Text>Ngày tỷ giá:</Typography.Text>
          <Input
            type="date"
            aria-label="Ngày tỷ giá VCB"
            value={vcbDate}
            onChange={(e) => onChangeDate(e.target.value)}
            style={{ width: 155 }}
          />
          <Button type="primary" loading={isFetching} onClick={onFetch}>
            Tải tỷ giá VCB
          </Button>
        </Space>
        <Radio.Group
          value={vcbBasis}
          onChange={(e) => onChangeBasis(e.target.value as VcbRateBasis)}
          optionType="button"
          size="small"
          options={[
            { value: 'TRANSFER', label: 'Mua CK' },
            { value: 'SELL', label: 'Bán ra' },
            { value: 'AVERAGE', label: 'Bình quân CK/Bán' },
          ]}
        />
      </Space>

      {vcbError && <Alert type="warning" showIcon message={vcbError} />}

      <Table<VcbRateQuoteDto>
        rowKey="currency_code"
        size="small"
        pagination={{ pageSize: 8 }}
        loading={isFetching}
        dataSource={rates}
        locale={{ emptyText: 'Chọn ngày và nhấn "Tải tỷ giá VCB" để tra cứu.' }}
        columns={[
          {
            title: 'Chọn',
            key: 'select',
            width: 60,
            render: (_, r) => (
              <Checkbox
                checked={selectedCodes.includes(r.currency_code)}
                onChange={(e) => onToggleCode(r.currency_code, e.target.checked)}
              />
            ),
          },
          { title: 'Mã NT', dataIndex: 'currency_code', width: 80 },
          { title: 'Tên ngoại tệ', dataIndex: 'currency_name' },
          {
            title: 'Mua TM',
            dataIndex: 'buy_cash',
            align: 'right',
            render: (v: string | null) => (v ? formatVnd(v) : '—'),
          },
          {
            title: 'Mua CK',
            dataIndex: 'buy_transfer',
            align: 'right',
            render: (v: string | null) => (v ? formatVnd(v) : '—'),
          },
          {
            title: 'Bán ra',
            dataIndex: 'sell',
            align: 'right',
            render: (v: string | null) => (v ? formatVnd(v) : '—'),
          },
          {
            title: 'Áp dụng',
            key: 'picked',
            align: 'right',
            render: (_, r) => {
              const val = pickVcbRate(r, vcbBasis);
              return val ? <Typography.Text strong>{formatVnd(val)}</Typography.Text> : '—';
            },
          },
        ]}
      />
    </Space>
  );
}

export function CurrenciesTab() {
  const queryClient = useQueryClient();
  const [filterCurrency, setFilterCurrency] = useState<string | undefined>(undefined);
  const [modalOpen, setModalOpen] = useState(false);
  const [vcbModalOpen, setVcbModalOpen] = useState(false);
  const [vcbDate, setVcbDate] = useState(() => new Date().toLocaleDateString('en-CA'));
  const [vcbBasis, setVcbBasis] = useState<VcbRateBasis>('TRANSFER');
  const [vcbData, setVcbData] = useState<VcbExchangeRatesResponseDto | null>(null);
  const [vcbError, setVcbError] = useState<string | null>(null);
  const [selectedCodes, setSelectedCodes] = useState<string[]>(['USD', 'EUR', 'JPY']);
  const [form] = Form.useForm<UpsertExchangeRateRequest>();

  const ratesQuery = useQuery({
    queryKey: ['mdm', 'exchange-rates', filterCurrency ?? 'ALL'],
    queryFn: () => mdmApi.listExchangeRates(filterCurrency),
    retry: false,
  });

  const upsertMutation = useMutation({
    mutationFn: (payload: UpsertExchangeRateRequest) => mdmApi.upsertExchangeRate(payload),
    onSuccess: async (saved) => {
      await queryClient.invalidateQueries({ queryKey: ['mdm', 'exchange-rates'] });
      setModalOpen(false);
      form.resetFields();
      void message.success(`Đã lưu tỷ giá ${saved.currency_code} ngày ${saved.rate_date}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const fetchVcbMutation = useMutation({
    mutationFn: (date: string) => mdmApi.fetchVcbRates(date),
    onSuccess: (res) => {
      setVcbError(null);
      setVcbData(res);
      if (res.rates.length === 0) {
        setVcbError(`Vietcombank chưa công bố tỷ giá cho ngày ${res.date}.`);
      }
    },
    onError: (err: unknown) => {
      setVcbData(null);
      setVcbError(getErrorMessage(err));
    },
  });

  const savableQuotes = useMemo(
    () =>
      (vcbData?.rates ?? []).filter(
        (r) => selectedCodes.includes(r.currency_code) && pickVcbRate(r, vcbBasis) !== null,
      ),
    [vcbData, selectedCodes, vcbBasis],
  );

  const saveVcbBatchMutation = useMutation({
    mutationFn: async () => {
      if (!vcbData) return 0;
      let savedCount = 0;
      for (const quote of savableQuotes) {
        const picked = pickVcbRate(quote, vcbBasis);
        if (!picked) continue;
        await mdmApi.upsertExchangeRate({
          currency_code: quote.currency_code,
          rate_date: vcbData.date,
          rate: picked,
        });
        savedCount += 1;
      }
      return savedCount;
    },
    onSuccess: (count) => {
      setVcbModalOpen(false);
      void message.success(`Đã lưu ${count} tỷ giá từ Vietcombank.`);
    },
    onError: (err: unknown) => void message.error(getErrorMessage(err)),
    onSettled: async () => {
      await queryClient.invalidateQueries({ queryKey: ['mdm', 'exchange-rates'] });
    },
  });

  const allRates = Array.isArray(ratesQuery.data) ? ratesQuery.data : [];
  const rates = filterCurrency
    ? allRates.filter((r) => r.currency_code.toUpperCase() === filterCurrency)
    : allRates;

  const latestByCurrency = useMemo(() => {
    const map = new Map<string, ExchangeRateDto>();
    for (const r of allRates) {
      if (!map.has(r.currency_code)) {
        map.set(r.currency_code, r);
      }
    }
    return map;
  }, [allRates]);

  const handleFinish = (values: UpsertExchangeRateRequest) => {
    const rateRaw = String(values.rate ?? '').trim();
    const scaled = parseDecimalScaled(rateRaw);
    if (scaled === null || scaled <= 0n) {
      void message.error('Tỷ giá quy đổi phải là số dương hợp lệ (> 0)');
      return;
    }
    upsertMutation.mutate({
      currency_code: values.currency_code,
      rate_date: values.rate_date,
      rate: rateRaw,
    });
  };

  return (
    <Space direction="vertical" size={16} style={{ width: '100%' }}>
      {ratesQuery.isError && (
        <Alert
          type="error"
          showIcon
          message={`Không tải được bảng tỷ giá quy đổi: ${(ratesQuery.error as Error).message}`}
        />
      )}

      <Typography.Title level={5} style={{ margin: 0 }}>
        Danh mục Loại tiền & Tài khoản Chênh lệch tỷ giá (TT99 / TT133)
      </Typography.Title>
      <Table<CurrencyConfigRow>
        rowKey="_rowKey"
        size="small"
        pagination={false}
        dataSource={CURRENCY_CONFIG}
        columns={[
          {
            title: 'Mã NT',
            dataIndex: 'code',
            width: 90,
            render: (v: string, r) =>
              r.isFunctional ? <Tag color="blue">{v}</Tag> : <Tag>{v}</Tag>,
          },
          { title: 'Tên loại tiền', dataIndex: 'name' },
          { title: 'Số lẻ', dataIndex: 'decimals', width: 80, align: 'center' },
          { title: 'TK Lãi TG', dataIndex: 'gainAccount', width: 95, align: 'center' },
          { title: 'TK Lỗ TG', dataIndex: 'lossAccount', width: 95, align: 'center' },
          { title: 'TK Đánh giá', dataIndex: 'revalAccount', width: 105, align: 'center' },
          {
            title: 'Tỷ giá gần nhất',
            key: 'latestRate',
            width: 170,
            align: 'right',
            render: (_, r) => {
              if (r.isFunctional) return '1';
              const latest = latestByCurrency.get(r.code);
              return latest ? `${formatVnd(latest.rate)} (${latest.rate_date})` : 'Chưa khai báo';
            },
          },
        ]}
      />

      <Space wrap style={{ width: '100%', justifyContent: 'space-between', marginTop: 8 }}>
        <Space>
          <Typography.Title level={5} style={{ margin: 0 }}>
            Lịch sử Tỷ giá quy đổi theo ngày
          </Typography.Title>
          <Select
            allowClear
            placeholder="Tất cả ngoại tệ"
            value={filterCurrency}
            onChange={setFilterCurrency}
            style={{ width: 160 }}
            options={[
              { value: 'USD', label: 'USD — Đô la Mỹ' },
              { value: 'EUR', label: 'EUR — Euro' },
              { value: 'JPY', label: 'JPY — Yên Nhật' },
            ]}
          />
        </Space>
        <Space>
          <Button
            icon={<CloudDownloadOutlined />}
            onClick={() => {
              const today = new Date().toLocaleDateString('en-CA');
              setVcbDate(today);
              setVcbError(null);
              setVcbData(null);
              setVcbModalOpen(true);
            }}
          >
            Lấy tỷ giá VCB
          </Button>
          <Button
            type="primary"
            icon={<PlusOutlined />}
            onClick={() => {
              form.setFieldsValue({
                currency_code: 'USD',
                rate_date: new Date().toLocaleDateString('en-CA'),
                rate: '',
              });
              setModalOpen(true);
            }}
          >
            Cập nhật tỷ giá
          </Button>
        </Space>
      </Space>

      <Table<ExchangeRateDto & { _rowKey: string }>
        rowKey="_rowKey"
        size="small"
        loading={ratesQuery.isLoading}
        pagination={false}
        dataSource={rates.map((r) => ({ ...r, _rowKey: `fx-${r.id}` }))}
        locale={{ emptyText: 'Chưa có tỷ giá quy đổi được lưu.' }}
        columns={[
          { title: 'Ngoại tệ', dataIndex: 'currency_code', width: 100 },
          { title: 'Ngày hiệu lực', dataIndex: 'rate_date', width: 140 },
          {
            title: 'Tỷ giá quy đổi (VND)',
            dataIndex: 'rate',
            align: 'right',
            render: (v: string) => formatVnd(v),
          },
        ]}
      />

      <Modal
        title="Cập nhật Tỷ giá quy đổi"
        open={modalOpen}
        destroyOnHidden
        onCancel={() => {
          setModalOpen(false);
          form.resetFields();
        }}
        onOk={() => form.submit()}
        confirmLoading={upsertMutation.isPending}
      >
        <Form form={form} layout="vertical" onFinish={handleFinish}>
          <Form.Item name="currency_code" label="Ngoại tệ" rules={[{ required: true }]}>
            <Select
              options={[
                { value: 'USD', label: 'USD — Đô la Mỹ' },
                { value: 'EUR', label: 'EUR — Euro' },
                { value: 'JPY', label: 'JPY — Yên Nhật' },
              ]}
            />
          </Form.Item>
          <Form.Item name="rate_date" label="Ngày hiệu lực" rules={[{ required: true }]}>
            <Input type="date" />
          </Form.Item>
          <Form.Item name="rate" label="Tỷ giá quy đổi sang VND" rules={[{ required: true }]}>
            <InputNumber stringMode style={{ width: '100%' }} placeholder="25450" />
          </Form.Item>
        </Form>
      </Modal>

      <Modal
        title="Đồng bộ Tỷ giá Vietcombank (VCB)"
        open={vcbModalOpen}
        width={760}
        destroyOnHidden
        onCancel={() => setVcbModalOpen(false)}
        okText="Lưu tỷ giá đã chọn"
        okButtonProps={{
          disabled: !vcbData || savableQuotes.length === 0,
        }}
        confirmLoading={saveVcbBatchMutation.isPending}
        onOk={() => saveVcbBatchMutation.mutate()}
      >
        <VcbSyncContent
          vcbDate={vcbDate}
          onChangeDate={setVcbDate}
          onFetch={() => fetchVcbMutation.mutate(vcbDate)}
          isFetching={fetchVcbMutation.isPending}
          vcbBasis={vcbBasis}
          onChangeBasis={setVcbBasis}
          vcbError={vcbError}
          rates={vcbData?.rates ?? []}
          selectedCodes={selectedCodes}
          onToggleCode={(code, checked) => {
            setSelectedCodes((prev) =>
              checked ? [...new Set([...prev, code])] : prev.filter((c) => c !== code),
            );
          }}
        />
      </Modal>
    </Space>
  );
}
