import { useState } from 'react';
import { Alert, Button, Card, Drawer, Form, Input, Table, Typography, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi, type CreateItemRequest } from '../../api/client';

export function ItemsPage() {
  const queryClient = useQueryClient();
  const { data: items = [], isLoading, isError, error } = useQuery({
    queryKey: ['mdm', 'items'],
    queryFn: mdmApi.listItems,
    retry: false,
  });
  const [search, setSearch] = useState('');
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [form] = Form.useForm<CreateItemRequest>();

  const createMutation = useMutation({
    mutationFn: (values: CreateItemRequest) => mdmApi.createItem(values),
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
    return !q || i.sku.toLowerCase().includes(q) || i.name.toLowerCase().includes(q);
  });

  const handleAdd = (values: CreateItemRequest) => {
    if (items.some((i) => i.sku.toLowerCase() === values.sku.trim().toLowerCase())) {
      void message.error(`Mã SKU "${values.sku}" đã tồn tại`);
      return;
    }
    createMutation.mutate({
      sku: values.sku.trim(),
      name: values.name.trim(),
      uom: values.uom.trim(),
      gl_inventory_account: values.gl_inventory_account?.trim() || '156',
    });
  };

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Vật tư & Hàng hóa</Typography.Title>}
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
        placeholder="Tìm theo SKU hoặc tên hàng..."
        allowClear
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        style={{ width: 320, marginBottom: 16 }}
      />
      <Table
        rowKey="id"
        loading={isLoading}
        dataSource={filtered}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'SKU', dataIndex: 'sku', key: 'sku', width: 120 },
          { title: 'Tên hàng hóa', dataIndex: 'name', key: 'name' },
          { title: 'ĐVT', dataIndex: 'uom', key: 'uom', width: 90 },
          { title: 'TK Kho', dataIndex: 'gl_inventory_account', key: 'gl_inventory_account', width: 110 },
        ]}
      />
      <Drawer title="Thêm Hàng hóa" open={drawerOpen} onClose={() => setDrawerOpen(false)} width={420}>
        <Form
          form={form}
          layout="vertical"
          onFinish={handleAdd}
          initialValues={{ gl_inventory_account: '156' }}
        >
          <Form.Item name="sku" label="Mã SKU" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="name" label="Tên hàng hóa" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="uom" label="Đơn vị tính" rules={[{ required: true }]}>
            <Input placeholder="Cái, Hộp, Kg..." />
          </Form.Item>
          <Form.Item name="gl_inventory_account" label="TK Kho">
            <Input />
          </Form.Item>
          <Button type="primary" htmlType="submit" loading={createMutation.isPending} block>
            Lưu hàng hóa
          </Button>
        </Form>
      </Drawer>
    </Card>
  );
}
