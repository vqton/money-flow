import { useMemo, useState } from 'react';
import { Alert, Button, Form, Input, Modal, Space, Table, Tag, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi, type UomDto } from '../../api/client';

export function UomTab() {
  const queryClient = useQueryClient();
  const [search, setSearch] = useState('');
  const [modalOpen, setModalOpen] = useState(false);
  const [editingUom, setEditingUom] = useState<UomDto | null>(null);
  const [togglingId, setTogglingId] = useState<number | null>(null);
  const [form] = Form.useForm<{ code: string; name: string }>();

  const uomsQuery = useQuery({
    queryKey: ['mdm', 'uoms'],
    queryFn: mdmApi.listUoms,
    retry: false,
  });

  const saveMutation = useMutation({
    mutationFn: (values: { code: string; name: string }) => {
      if (editingUom) {
        return mdmApi.updateUom(editingUom.id, { name: values.name.trim() });
      }
      return mdmApi.createUom({
        code: values.code.trim().toUpperCase(),
        name: values.name.trim(),
      });
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['mdm', 'uoms'] });
      setModalOpen(false);
      setEditingUom(null);
      form.resetFields();
      void message.success(editingUom ? 'Đã cập nhật đơn vị tính' : 'Đã thêm đơn vị tính');
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const toggleActiveMutation = useMutation({
    mutationFn: (uom: UomDto) => {
      setTogglingId(uom.id);
      return mdmApi.updateUom(uom.id, { is_active: !uom.is_active });
    },
    onSuccess: async (updated) => {
      await queryClient.invalidateQueries({ queryKey: ['mdm', 'uoms'] });
      void message.success(
        updated.is_active ? `Đã kích hoạt lại ${updated.code}` : `Đã ngừng sử dụng ${updated.code}`,
      );
    },
    onError: (err: Error) => void message.error(err.message),
    onSettled: () => setTogglingId(null),
  });

  const uoms = Array.isArray(uomsQuery.data) ? uomsQuery.data : [];
  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) return uoms;
    return uoms.filter(
      (u) => u.code.toLowerCase().includes(q) || u.name.toLowerCase().includes(q),
    );
  }, [uoms, search]);

  return (
    <Space direction="vertical" size={16} style={{ width: '100%' }}>
      {uomsQuery.isError && (
        <Alert
          type="error"
          showIcon
          message={`Không tải được danh mục đơn vị tính: ${(uomsQuery.error as Error).message}`}
        />
      )}

      <Space wrap style={{ width: '100%', justifyContent: 'space-between' }}>
        <Input.Search
          allowClear
          placeholder="Tìm mã hoặc tên đơn vị tính..."
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          style={{ width: 280 }}
        />
        <Button
          type="primary"
          icon={<PlusOutlined />}
          onClick={() => {
            setEditingUom(null);
            form.resetFields();
            setModalOpen(true);
          }}
        >
          Thêm đơn vị tính
        </Button>
      </Space>

      <Table<UomDto & { _rowKey: string }>
        rowKey="_rowKey"
        size="small"
        loading={uomsQuery.isLoading}
        pagination={false}
        dataSource={filtered.map((u) => ({ ...u, _rowKey: `uom-${u.id}` }))}
        locale={{ emptyText: 'Chưa có đơn vị tính.' }}
        columns={[
          { title: 'Mã ĐVT', dataIndex: 'code', width: 140 },
          { title: 'Tên đơn vị tính', dataIndex: 'name' },
          {
            title: 'Trạng thái',
            dataIndex: 'is_active',
            width: 150,
            render: (active: boolean) =>
              active ? <Tag color="green">Đang sử dụng</Tag> : <Tag>Ngừng sử dụng</Tag>,
          },
          {
            title: 'Thao tác',
            key: 'actions',
            width: 210,
            render: (_, row) => (
              <Space size={6}>
                <Button
                  size="small"
                  onClick={() => {
                    setEditingUom(row);
                    form.setFieldsValue({ code: row.code, name: row.name });
                    setModalOpen(true);
                  }}
                >
                  Sửa
                </Button>
                <Button
                  size="small"
                  loading={toggleActiveMutation.isPending && togglingId === row.id}
                  onClick={() => toggleActiveMutation.mutate(row)}
                >
                  {row.is_active ? 'Ngừng sử dụng' : 'Kích hoạt lại'}
                </Button>
              </Space>
            ),
          },
        ]}
      />

      <Modal
        title={editingUom ? `Sửa Đơn vị tính — ${editingUom.code}` : 'Thêm Đơn vị tính'}
        open={modalOpen}
        destroyOnHidden
        onCancel={() => {
          setModalOpen(false);
          setEditingUom(null);
          form.resetFields();
        }}
        onOk={() => form.submit()}
        confirmLoading={saveMutation.isPending}
      >
        <Form
          form={form}
          layout="vertical"
          onFinish={(values) => saveMutation.mutate(values)}
        >
          <Form.Item name="code" label="Mã đơn vị tính" rules={[{ required: true, max: 32 }]}>
            <Input disabled={editingUom !== null} maxLength={32} placeholder="VD: CAI, HOP, KG" />
          </Form.Item>
          <Form.Item name="name" label="Tên đơn vị tính" rules={[{ required: true, max: 120 }]}>
            <Input maxLength={120} placeholder="VD: Cái, Hộp, Kilogram" />
          </Form.Item>
        </Form>
      </Modal>
    </Space>
  );
}
