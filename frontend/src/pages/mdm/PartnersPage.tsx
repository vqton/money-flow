import { useState } from 'react';
import { Button, Card, Drawer, Form, Input, Select, Space, Table, Tabs, Typography, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi } from '../../api/client';

interface PartnerRow {
  code: string;
  mst: string;
  name: string;
  type: 'CUSTOMER' | 'SUPPLIER' | 'BOTH';
  phone: string;
}

const INITIAL_PARTNERS: PartnerRow[] = [
  { code: 'KH001', mst: '0311112222', name: 'Công ty TNHH Thương mại An Bình', type: 'CUSTOMER', phone: '02838112233' },
  { code: 'NCC001', mst: '0309998888', name: 'Công ty CP Phân phối Nam Việt', type: 'SUPPLIER', phone: '02839445566' },
];

export function PartnersPage() {
  const queryClient = useQueryClient();
  const { data: remotePartners } = useQuery({
    queryKey: ['mdm', 'partners'],
    queryFn: mdmApi.listPartners,
    retry: false,
  });
  const [localPartners, setLocalPartners] = useState<PartnerRow[]>(INITIAL_PARTNERS);
  const partners = remotePartners ?? localPartners;
  const [tab, setTab] = useState<'ALL' | 'CUSTOMER' | 'SUPPLIER'>('ALL');
  const [search, setSearch] = useState('');
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [form] = Form.useForm<PartnerRow>();

  const createMutation = useMutation({
    mutationFn: (values: PartnerRow) => mdmApi.createPartner(values),
    onSuccess: async (_, values) => {
      await queryClient.invalidateQueries({ queryKey: ['mdm', 'partners'] });
      setLocalPartners((prev) => [...prev, values]);
      setDrawerOpen(false);
      form.resetFields();
      void message.success('Đã thêm đối tượng');
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const filtered = partners.filter((p) => {
    const matchTab = tab === 'ALL' || p.type === tab || p.type === 'BOTH';
    const q = search.trim().toLowerCase();
    const matchSearch = !q || p.code.toLowerCase().includes(q) || p.mst.includes(q) || p.name.toLowerCase().includes(q);
    return matchTab && matchSearch;
  });

  const handleAdd = (values: PartnerRow) => {
    if (partners.some((p) => p.code.toLowerCase() === values.code.trim().toLowerCase())) {
      void message.error(`Mã đối tượng "${values.code}" đã tồn tại`);
      return;
    }
    createMutation.mutate(values);
  };

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Khách hàng & Nhà cung cấp</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={() => setDrawerOpen(true)}>
          Thêm đối tượng
        </Button>
      }
    >
      <Tabs
        activeKey={tab}
        onChange={(k) => setTab(k as 'ALL' | 'CUSTOMER' | 'SUPPLIER')}
        items={[
          { key: 'ALL', label: 'Tất cả' },
          { key: 'CUSTOMER', label: 'Khách hàng' },
          { key: 'SUPPLIER', label: 'Nhà cung cấp' },
        ]}
      />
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
        rowKey="code"
        dataSource={filtered}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Mã ĐT', dataIndex: 'code', key: 'code', width: 110 },
          { title: 'MST', dataIndex: 'mst', key: 'mst', width: 140 },
          { title: 'Tên đối tượng', dataIndex: 'name', key: 'name' },
          {
            title: 'Loại',
            dataIndex: 'type',
            key: 'type',
            width: 130,
            render: (t: PartnerRow['type']) =>
              t === 'CUSTOMER' ? 'Khách hàng' : t === 'SUPPLIER' ? 'Nhà cung cấp' : 'Cả hai',
          },
          { title: 'Điện thoại', dataIndex: 'phone', key: 'phone', width: 140 },
        ]}
      />
      <Drawer
        title="Thêm Khách hàng / Nhà cung cấp"
        open={drawerOpen}
        onClose={() => setDrawerOpen(false)}
        width={420}
      >
        <Form form={form} layout="vertical" onFinish={handleAdd} initialValues={{ type: 'CUSTOMER' }}>
          <Form.Item name="code" label="Mã đối tượng" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="mst" label="Mã số thuế">
            <Input />
          </Form.Item>
          <Form.Item name="name" label="Tên đối tượng" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="type" label="Loại đối tượng" rules={[{ required: true }]}>
            <Select
              options={[
                { value: 'CUSTOMER', label: 'Khách hàng' },
                { value: 'SUPPLIER', label: 'Nhà cung cấp' },
                { value: 'BOTH', label: 'Cả hai' },
              ]}
            />
          </Form.Item>
          <Form.Item name="phone" label="Điện thoại">
            <Input />
          </Form.Item>
          <Button type="primary" htmlType="submit" block>
            Lưu đối tượng
          </Button>
        </Form>
      </Drawer>
    </Card>
  );
}
