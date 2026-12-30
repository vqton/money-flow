import { useMemo, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  Drawer,
  Form,
  Input,
  Row,
  Segmented,
  Space,
  Statistic,
  Table,
  Tabs,
  Tag,
  Typography,
  message,
} from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  type CreatePartnerRequest,
  type PartnerDto,
  mdmApi,
  treasuryApi,
} from '../../api/client';
import { formatScaled4, parseSignedScaled4 } from '../../utils/decimalMoney';

type PartnerTab = 'CUSTOMER' | 'SUPPLIER';
type PartnerFilter = 'ALL' | 'WITH_BALANCE' | 'NO_MST';

interface PartnerGridRow extends PartnerDto {
  _rowKey: string;
  balanceScaled: bigint;
  balanceFormatted: string;
}

export function PartnersPage() {
  const queryClient = useQueryClient();
  const [tab, setTab] = useState<PartnerTab>('CUSTOMER');
  const [search, setSearch] = useState('');
  const [filter, setFilter] = useState<PartnerFilter>('ALL');
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [form] = Form.useForm<CreatePartnerRequest>();

  const customersQuery = useQuery({
    queryKey: ['mdm', 'customers'],
    queryFn: mdmApi.listCustomers,
    enabled: tab === 'CUSTOMER',
    retry: false,
  });

  const suppliersQuery = useQuery({
    queryKey: ['mdm', 'suppliers'],
    queryFn: mdmApi.listSuppliers,
    enabled: tab === 'SUPPLIER',
    retry: false,
  });

  const summaryQuery = useQuery({
    queryKey: ['treasury', 'ar-ap-summary'],
    queryFn: treasuryApi.arApSummary,
    retry: false,
  });

  const activeQuery = tab === 'CUSTOMER' ? customersQuery : suppliersQuery;
  const rows: PartnerDto[] = activeQuery.data ?? [];

  const balanceByPartnerId = useMemo(() => {
    const map = new Map<number, bigint>();
    const list =
      tab === 'CUSTOMER'
        ? (summaryQuery.data?.ar ?? [])
        : (summaryQuery.data?.ap ?? []);
    for (const item of list) {
      map.set(item.id, parseSignedScaled4(item.balance));
    }
    return map;
  }, [tab, summaryQuery.data]);

  const enriched: PartnerGridRow[] = useMemo(
    () =>
      rows.map((p) => {
        const bal = balanceByPartnerId.get(p.id) ?? 0n;
        return {
          ...p,
          _rowKey: `${tab}-${p.id}`,
          balanceScaled: bal,
          balanceFormatted: formatScaled4(bal),
        };
      }),
    [rows, balanceByPartnerId, tab],
  );

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return enriched.filter((p) => {
      const matchSearch =
        !q ||
        p.code.toLowerCase().includes(q) ||
        (p.tax_code ?? '').includes(q) ||
        p.name.toLowerCase().includes(q);
      if (!matchSearch) return false;
      if (filter === 'WITH_BALANCE') return p.balanceScaled > 0n;
      if (filter === 'NO_MST') return !p.tax_code || p.tax_code.trim() === '';
      return true;
    });
  }, [enriched, search, filter]);

  const withMstCount = enriched.filter((p) => Boolean(p.tax_code?.trim())).length;
  const withDebtCount = enriched.filter((p) => p.balanceScaled > 0n).length;
  const totalBalance = enriched.reduce((sum, p) => sum + p.balanceScaled, 0n);

  const createMutation = useMutation({
    mutationFn: (values: CreatePartnerRequest) =>
      tab === 'CUSTOMER' ? mdmApi.createCustomer(values) : mdmApi.createSupplier(values),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: ['mdm', tab === 'CUSTOMER' ? 'customers' : 'suppliers'],
        }),
        queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] }),
      ]);
      setDrawerOpen(false);
      form.resetFields();
      void message.success(
        tab === 'CUSTOMER' ? 'Đã thêm khách hàng (TK 131)' : 'Đã thêm nhà cung cấp (TK 331)',
      );
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const handleAdd = (values: CreatePartnerRequest) => {
    if (rows.some((p) => p.code.toLowerCase() === values.code.trim().toLowerCase())) {
      void message.error(`Mã "${values.code}" đã tồn tại`);
      return;
    }
    createMutation.mutate({
      code: values.code.trim(),
      name: values.name.trim(),
      tax_code: values.tax_code?.trim() || null,
    });
  };

  const accountCode = tab === 'CUSTOMER' ? '131' : '331';

  return (
    <Card
      styles={{
        header: { flexWrap: 'wrap', gap: 8 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      title={
        <Typography.Title level={4} style={{ margin: 0 }}>
          Khách hàng (TK 131) &amp; Nhà cung cấp (TK 331)
        </Typography.Title>
      }
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={() => setDrawerOpen(true)}>
          {tab === 'CUSTOMER' ? 'Thêm khách hàng' : 'Thêm nhà cung cấp'}
        </Button>
      }
    >
      <Tabs
        activeKey={tab}
        onChange={(k) => {
          setTab(k as PartnerTab);
          setFilter('ALL');
          form.resetFields();
        }}
        items={[
          { key: 'CUSTOMER', label: 'Khách hàng (TK 131)' },
          { key: 'SUPPLIER', label: 'Nhà cung cấp (TK 331)' },
        ]}
      />

      {activeQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh sách ${tab === 'CUSTOMER' ? 'khách hàng' : 'nhà cung cấp'}: ${(activeQuery.error as Error).message}`}
        />
      )}
      {summaryQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được số dư công nợ ${accountCode}: ${(summaryQuery.error as Error).message}`}
        />
      )}

      <Row gutter={[16, 12]} style={{ marginBottom: 16 }}>
        <Col xs={12} sm={6}>
          <Statistic
            title={tab === 'CUSTOMER' ? 'Tổng khách hàng' : 'Tổng nhà cung cấp'}
            value={enriched.length}
            formatter={(v) => String(v)}
          />
        </Col>
        <Col xs={12} sm={6}>
          <Statistic title="Có MST" value={withMstCount} formatter={(v) => String(v)} />
        </Col>
        <Col xs={12} sm={6}>
          <Statistic title="Đang có công nợ" value={withDebtCount} formatter={(v) => String(v)} />
        </Col>
        <Col xs={12} sm={6}>
          <Statistic
            title={`Tổng dư nợ (${accountCode})`}
            value={formatScaled4(totalBalance)}
            suffix="đ"
            formatter={(v) => String(v)}
          />
        </Col>
      </Row>

      <Space wrap style={{ marginBottom: 16, width: '100%', justifyContent: 'space-between' }}>
        <Input.Search
          placeholder="Tìm theo mã, MST hoặc tên..."
          allowClear
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          style={{ width: 300 }}
        />
        <Segmented
          value={filter}
          onChange={(v) => setFilter(v as PartnerFilter)}
          options={[
            { label: 'Toàn bộ', value: 'ALL' },
            { label: 'Còn công nợ > 0', value: 'WITH_BALANCE' },
            { label: 'Chưa có MST', value: 'NO_MST' },
          ]}
        />
      </Space>

      <Table<PartnerGridRow>
        rowKey="_rowKey"
        size="small"
        loading={activeQuery.isLoading}
        dataSource={filtered}
        pagination={{ pageSize: 20 }}
        scroll={{ x: 700 }}
        columns={[
          { title: 'Mã ĐT', dataIndex: 'code', key: 'code', width: 120 },
          {
            title: 'MST',
            dataIndex: 'tax_code',
            key: 'tax_code',
            width: 140,
            render: (v: string | null) => v ?? '—',
          },
          { title: 'Tên đối tượng', dataIndex: 'name', key: 'name' },
          {
            title: 'TK công nợ',
            key: 'accountCode',
            width: 105,
            align: 'center',
            render: () => <Tag color="geekblue">{accountCode}</Tag>,
          },
          {
            title: `Dư nợ hiện tại (${accountCode})`,
            dataIndex: 'balanceFormatted',
            key: 'balance',
            width: 180,
            align: 'right',
            render: (val: string) => <Typography.Text strong>{val} đ</Typography.Text>,
          },
        ]}
      />

      <Drawer
        title={tab === 'CUSTOMER' ? 'Thêm Khách hàng (TK 131)' : 'Thêm Nhà cung cấp (TK 331)'}
        open={drawerOpen}
        onClose={() => {
          setDrawerOpen(false);
          form.resetFields();
        }}
        width={420}
      >
        <Form form={form} layout="vertical" onFinish={handleAdd}>
          <Form.Item name="code" label="Mã đối tượng" rules={[{ required: true, max: 32 }]}>
            <Input maxLength={32} placeholder={tab === 'CUSTOMER' ? 'VD: KH-001' : 'VD: NCC-001'} />
          </Form.Item>
          <Form.Item name="tax_code" label="Mã số thuế (10 hoặc 13 chữ số)">
            <Input placeholder="VD: 0109998888" />
          </Form.Item>
          <Form.Item name="name" label="Tên đối tượng" rules={[{ required: true }]}>
            <Input placeholder="Tên doanh nghiệp hoặc cá nhân" />
          </Form.Item>
          <Button type="primary" htmlType="submit" loading={createMutation.isPending} block>
            {tab === 'CUSTOMER' ? 'Lưu khách hàng' : 'Lưu nhà cung cấp'}
          </Button>
        </Form>
      </Drawer>
    </Card>
  );
}
