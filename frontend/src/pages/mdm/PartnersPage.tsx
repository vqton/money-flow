import { useState } from 'react';
import { Alert, Button, Card, Drawer, Form, Input, Space, Table, Tabs, Typography, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi, type CreatePartnerRequest, type PartnerDto } from '../../api/client';

type PartnerTab = 'CUSTOMER' | 'SUPPLIER';

export function PartnersPage() {
  const queryClient = useQueryClient();
  const [tab, setTab] = useState<PartnerTab>('CUSTOMER');
  const [search, setSearch] = useState('');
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

  const activeQuery = tab === 'CUSTOMER' ? customersQuery : suppliersQuery;
  const rows: PartnerDto[] = activeQuery.data ?? [];

  const createMutation = useMutation({
    mutationFn: (values: CreatePartnerRequest) =>
      tab === 'CUSTOMER' ? mdmApi.createCustomer(values) : mdmApi.createSupplier(values),
    onSuccess: async () => {
      await queryClient.invalidateQueries({
        queryKey: ['mdm', tab === 'CUSTOMER' ? 'customers' : 'suppliers'],
      });
      setDrawerOpen(false);
      form.resetFields();
      void message.success(tab === 'CUSTOMER' ? 'Đã thêm khách hàng (TK 131)' : 'Đã thêm nhà cung cấp (TK 331)');
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const filtered = rows.filter((p) => {
    const q = search.trim().toLowerCase();
    return !q || p.code.toLowerCase().includes(q) || (p.tax_code ?? '').includes(q) || p.name.toLowerCase().includes(q);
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

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Khách hàng (TK 131) & Nhà cung cấp (TK 331)</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={() => setDrawerOpen(true)}>
          {tab === 'CUSTOMER' ? 'Thêm khách hàng' : 'Thêm nhà cung cấp'}
        </Button>
      }
    >
      <Tabs
        activeKey={tab}
        onChange={(k) => setTab(k as PartnerTab)}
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
      <Space style={{ marginBottom: 16 }}>
        <Input.Search
          placeholder="Tìm theo mã, MST hoặc tên..."
          allowClear
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          style={{ width: 320 }}
        />
      </Space>
      <Table
        rowKey="id"
        loading={activeQuery.isLoading}
        dataSource={filtered}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Mã ĐT', dataIndex: 'code', key: 'code', width: 120 },
          { title: 'MST', dataIndex: 'tax_code', key: 'tax_code', width: 140, render: (v: string | null) => v ?? '—' },
          { title: 'Tên đối tượng', dataIndex: 'name', key: 'name' },
        ]}
      />
      <Drawer
        title={tab === 'CUSTOMER' ? 'Thêm Khách hàng (TK 131)' : 'Thêm Nhà cung cấp (TK 331)'}
        open={drawerOpen}
        onClose={() => setDrawerOpen(false)}
        width={420}
      >
        <Form form={form} layout="vertical" onFinish={handleAdd}>
          <Form.Item name="code" label="Mã đối tượng" rules={[{ required: true, max: 32 }]}>
            <Input maxLength={32} />
          </Form.Item>
          <Form.Item name="tax_code" label="Mã số thuế">
            <Input />
          </Form.Item>
          <Form.Item name="name" label="Tên đối tượng" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Button type="primary" htmlType="submit" loading={createMutation.isPending} block>
            {tab === 'CUSTOMER' ? 'Lưu khách hàng' : 'Lưu nhà cung cấp'}
          </Button>
        </Form>
      </Drawer>
    </Card>
  );
}
