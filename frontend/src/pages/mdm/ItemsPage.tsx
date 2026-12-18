import { useState } from 'react';
import { Alert, Button, Card, Drawer, Form, Input, Select, Table, Typography, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi } from '../../api/client';

interface ItemFormValues {
  code: string;
  name: string;
  uom: string;
  kind: 'GOODS' | 'SERVICE';
  inventory_account: string;
  vat_rate: string;
}

export function ItemsPage() {
  const queryClient = useQueryClient();
  const { data: items = [], isLoading, isError, error } = useQuery({
    queryKey: ['mdm', 'items'],
    queryFn: mdmApi.listItems,
    retry: false,
  });
  const [search, setSearch] = useState('');
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [form] = Form.useForm<ItemFormValues>();

  const createMutation = useMutation({
    mutationFn: (values: ItemFormValues) => mdmApi.createItem(values),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['mdm', 'items'] });
      setDrawerOpen(false);
      form.resetFields();
      void message.success('Đã thêm vật tư / hàng hóa');
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const filtered = items.filter((i) => {
    const q = search.trim().toLowerCase();
    return !q || i.code.toLowerCase().includes(q) || i.name.toLowerCase().includes(q);
  });

  const handleAdd = (values: ItemFormValues) => {
    if (items.some((i) => i.code.toLowerCase() === values.code.trim().toLowerCase())) {
      void message.error(`Mã hàng "${values.code}" đã tồn tại`);
      return;
    }
    createMutation.mutate(values);
  };

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Vật tư, Hàng hóa & Dịch vụ</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={() => setDrawerOpen(true)}>
          Thêm hàng hóa
        </Button>
      }
    >
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh mục hàng hóa: ${(error as Error).message}`}
        />
      )}
      <Input.Search
        placeholder="Tìm theo mã hoặc tên hàng..."
        allowClear
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        style={{ width: 320, marginBottom: 16 }}
      />
      <Table
        rowKey="code"
        loading={isLoading}
        dataSource={filtered}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Mã hàng', dataIndex: 'code', key: 'code', width: 120 },
          { title: 'Tên hàng hóa / Dịch vụ', dataIndex: 'name', key: 'name' },
          { title: 'ĐVT', dataIndex: 'uom', key: 'uom', width: 90 },
          { title: 'TK Kho', dataIndex: 'inventory_account', key: 'inventory_account', width: 100 },
          { title: 'Thuế GTGT', dataIndex: 'vat_rate', key: 'vat_rate', width: 110 },
        ]}
      />
      <Drawer title="Thêm Hàng hóa / Dịch vụ" open={drawerOpen} onClose={() => setDrawerOpen(false)} width={420}>
        <Form
          form={form}
          layout="vertical"
          onFinish={handleAdd}
          initialValues={{ kind: 'GOODS', inventory_account: '156', vat_rate: '10%' }}
        >
          <Form.Item name="code" label="Mã hàng" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="name" label="Tên hàng hóa / Dịch vụ" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="uom" label="Đơn vị tính" rules={[{ required: true }]}>
            <Input placeholder="Cái, Hộp, Kg..." />
          </Form.Item>
          <Form.Item name="kind" label="Loại">
            <Select options={[{ value: 'GOODS', label: 'Hàng hóa' }, { value: 'SERVICE', label: 'Dịch vụ' }]} />
          </Form.Item>
          <Form.Item name="inventory_account" label="TK Kho">
            <Input />
          </Form.Item>
          <Form.Item name="vat_rate" label="Thuế suất GTGT">
            <Select options={[{ value: '0%', label: '0%' }, { value: '8%', label: '8%' }, { value: '10%', label: '10%' }]} />
          </Form.Item>
          <Button type="primary" htmlType="submit" loading={createMutation.isPending} block>
            Lưu hàng hóa
          </Button>
        </Form>
      </Drawer>
    </Card>
  );
}
