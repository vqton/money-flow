import { useState } from 'react';
import { Button, Card, Drawer, Form, Input, Select, Table, Typography, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';

interface ItemRow {
  code: string;
  name: string;
  uom: string;
  kind: 'GOODS' | 'SERVICE';
  inventoryAccount: string;
  vatRate: string;
}

const INITIAL_ITEMS: ItemRow[] = [
  { code: 'HH001', name: 'Máy in laser Canon LBP2900', uom: 'Cái', kind: 'GOODS', inventoryAccount: '156', vatRate: '10%' },
  { code: 'DV001', name: 'Dịch vụ bảo trì thiết bị văn phòng', uom: 'Lần', kind: 'SERVICE', inventoryAccount: '—', vatRate: '8%' },
];

export function ItemsPage() {
  const [items, setItems] = useState<ItemRow[]>(INITIAL_ITEMS);
  const [search, setSearch] = useState('');
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [form] = Form.useForm<ItemRow>();

  const filtered = items.filter((i) => {
    const q = search.trim().toLowerCase();
    return !q || i.code.toLowerCase().includes(q) || i.name.toLowerCase().includes(q);
  });

  const handleAdd = (values: ItemRow) => {
    setItems((prev) => [...prev, values]);
    setDrawerOpen(false);
    form.resetFields();
    void message.success('Đã thêm vật tư / hàng hóa');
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
      <Input.Search
        placeholder="Tìm theo mã hoặc tên hàng..."
        allowClear
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        style={{ width: 320, marginBottom: 16 }}
      />
      <Table
        rowKey="code"
        dataSource={filtered}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Mã hàng', dataIndex: 'code', key: 'code', width: 120 },
          { title: 'Tên hàng hóa / Dịch vụ', dataIndex: 'name', key: 'name' },
          { title: 'ĐVT', dataIndex: 'uom', key: 'uom', width: 90 },
          { title: 'TK Kho', dataIndex: 'inventoryAccount', key: 'inventoryAccount', width: 100 },
          { title: 'Thuế GTGT', dataIndex: 'vatRate', key: 'vatRate', width: 110 },
        ]}
      />
      <Drawer title="Thêm Hàng hóa / Dịch vụ" open={drawerOpen} onClose={() => setDrawerOpen(false)} width={420}>
        <Form form={form} layout="vertical" onFinish={handleAdd} initialValues={{ kind: 'GOODS', inventoryAccount: '156', vatRate: '10%' }}>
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
          <Form.Item name="inventoryAccount" label="TK Kho">
            <Input />
          </Form.Item>
          <Form.Item name="vatRate" label="Thuế suất GTGT">
            <Select options={[{ value: '0%', label: '0%' }, { value: '8%', label: '8%' }, { value: '10%', label: '10%' }]} />
          </Form.Item>
          <Button type="primary" htmlType="submit" block>Lưu hàng hóa</Button>
        </Form>
      </Drawer>
    </Card>
  );
}
