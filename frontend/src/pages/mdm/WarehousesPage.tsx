import { useState } from 'react';
import { Alert, Button, Card, Drawer, Form, Input, Table, Typography, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi } from '../../api/client';

export function WarehousesPage() {
  const queryClient = useQueryClient();
  const { data: warehouses = [], isLoading, isError, error } = useQuery({
    queryKey: ['mdm', 'warehouses'],
    queryFn: mdmApi.listWarehouses,
    retry: false,
  });
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [form] = Form.useForm<{ code: string; name: string; address: string }>();

  const createMutation = useMutation({
    mutationFn: (values: { code: string; name: string; address: string }) =>
      mdmApi.createWarehouse(values),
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
      title={<Typography.Title level={4} style={{ margin: 0 }}>Kho hàng</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={() => setDrawerOpen(true)}>
          Thêm kho
        </Button>
      }
    >
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh mục kho: ${(error as Error).message}`}
        />
      )}
      <Table
        rowKey="code"
        loading={isLoading}
        dataSource={warehouses}
        pagination={false}
        columns={[
          { title: 'Mã kho', dataIndex: 'code', key: 'code', width: 140 },
          { title: 'Tên kho', dataIndex: 'name', key: 'name' },
          { title: 'Địa chỉ', dataIndex: 'address', key: 'address' },
          { title: 'Trạng thái', dataIndex: 'status', key: 'status', width: 130 },
        ]}
      />
      <Drawer title="Thêm Kho hàng" open={drawerOpen} onClose={() => setDrawerOpen(false)} width={400}>
        <Form form={form} layout="vertical" onFinish={(v) => createMutation.mutate(v)}>
          <Form.Item name="code" label="Mã kho" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="name" label="Tên kho" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="address" label="Địa chỉ">
            <Input />
          </Form.Item>
          <Button type="primary" htmlType="submit" loading={createMutation.isPending} block>
            Lưu kho hàng
          </Button>
        </Form>
      </Drawer>
    </Card>
  );
}
