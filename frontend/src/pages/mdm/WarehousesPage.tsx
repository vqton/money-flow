import { useState } from 'react';
import { Alert, Button, Card, Drawer, Form, Input, Table, Tabs, Typography, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi, type CreateWarehouseRequest } from '../../api/client';
import { UomTab } from './UomTab';

export function WarehousesPage() {
  const queryClient = useQueryClient();
  const { data: warehouses = [], isLoading, isError, error } = useQuery({
    queryKey: ['mdm', 'warehouses'],
    queryFn: mdmApi.listWarehouses,
    retry: false,
  });
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [form] = Form.useForm<CreateWarehouseRequest>();

  const createMutation = useMutation({
    mutationFn: (values: CreateWarehouseRequest) => mdmApi.createWarehouse(values),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['mdm', 'warehouses'] });
      setDrawerOpen(false);
      form.resetFields();
      void message.success('Đã thêm kho hàng');
    },
    onError: (err: Error) => void message.error(err.message),
  });

  return (
    <Card
      styles={{
        header: { flexWrap: 'wrap', gap: 8 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      title={<Typography.Title level={4} style={{ margin: 0 }}>Kho hàng &amp; Đơn vị tính</Typography.Title>}
    >
      <Tabs
        items={[
          {
            key: 'warehouses',
            label: 'Kho hàng',
            children: (
              <>
                <div style={{ display: 'flex', justifyContent: 'flex-end', marginBottom: 12 }}>
                  <Button type="primary" icon={<PlusOutlined />} onClick={() => setDrawerOpen(true)}>
                    Thêm kho
                  </Button>
                </div>
                {isError && (
                  <Alert
                    type="error"
                    showIcon
                    style={{ marginBottom: 16 }}
                    message={`Không tải được danh mục kho: ${(error as Error).message}`}
                  />
                )}
                <Table
                  rowKey="id"
                  loading={isLoading}
                  dataSource={warehouses}
                  pagination={false}
                  columns={[
                    { title: 'Mã kho', dataIndex: 'code', key: 'code', width: 140 },
                    { title: 'Tên kho', dataIndex: 'name', key: 'name' },
                  ]}
                />
                <Drawer
                  title="Thêm Kho hàng"
                  open={drawerOpen}
                  destroyOnHidden
                  onClose={() => setDrawerOpen(false)}
                  width={400}
                >
                  <Form form={form} layout="vertical" onFinish={(v) => createMutation.mutate(v)}>
                    <Form.Item name="code" label="Mã kho" rules={[{ required: true }]}>
                      <Input />
                    </Form.Item>
                    <Form.Item name="name" label="Tên kho" rules={[{ required: true }]}>
                      <Input />
                    </Form.Item>
                    <Button type="primary" htmlType="submit" loading={createMutation.isPending} block>
                      Lưu kho hàng
                    </Button>
                  </Form>
                </Drawer>
              </>
            ),
          },
          {
            key: 'uoms',
            label: 'Đơn vị tính (ĐVT)',
            children: <UomTab />,
          },
        ]}
      />
    </Card>
  );
}
