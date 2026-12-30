import { useMemo, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Checkbox,
  Form,
  Input,
  Modal,
  Popconfirm,
  Segmented,
  Select,
  Space,
  Table,
  Tag,
  Typography,
  message,
} from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  type AccountDto,
  type UpsertAccountRequest,
  authApi,
  setupApi,
} from '../../api/client';

type AccountFilter = 'ALL' | 'DETAIL' | 'DEBT' | 'FX' | 'INACTIVE';

interface CoaTreeRow extends AccountDto {
  _rowKey: string;
  children?: CoaTreeRow[];
}

function buildAccountTree(accounts: AccountDto[]): CoaTreeRow[] {
  const byCode = new Map<string, CoaTreeRow>();
  for (const acc of accounts) {
    byCode.set(acc.account_code, { ...acc, _rowKey: acc.account_code });
  }
  const roots: CoaTreeRow[] = [];
  for (const node of byCode.values()) {
    if (node.parent_code && byCode.has(node.parent_code)) {
      const parent = byCode.get(node.parent_code)!;
      if (!parent.children) parent.children = [];
      parent.children.push(node);
    } else {
      roots.push(node);
    }
  }
  return roots;
}

const NORMAL_BALANCE_LABEL: Record<string, string> = {
  DEBIT: 'Dư Nợ',
  CREDIT: 'Dư Có',
  BOTH: 'Lưỡng tính',
};

export function ChartOfAccountsPage() {
  const queryClient = useQueryClient();
  const [search, setSearch] = useState('');
  const [filter, setFilter] = useState<AccountFilter>('ALL');
  const [modalOpen, setModalOpen] = useState(false);
  const [editingAccount, setEditingAccount] = useState<AccountDto | null>(null);
  const [form] = Form.useForm<UpsertAccountRequest>();

  const { data: me } = useQuery({
    queryKey: ['auth', 'me'],
    queryFn: authApi.me,
    retry: false,
  });
  const canEdit = me?.role === 'ADMIN' || me?.role === 'CHIEF_ACCOUNTANT';

  const { data: company } = useQuery({
    queryKey: ['accounting', 'company'],
    queryFn: setupApi.getConfig,
    retry: false,
  });

  const {
    data: accounts = [],
    isLoading,
    isError,
    error,
  } = useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: setupApi.listAccounts,
    retry: false,
  });

  const seedMutation = useMutation({
    mutationFn: setupApi.seedAccounts,
    onSuccess: (res) => {
      void message.success(`Đã nạp danh mục tài khoản chuẩn (${res.seeded} tài khoản)`);
      void queryClient.invalidateQueries({ queryKey: ['accounting', 'accounts'] });
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const upsertMutation = useMutation({
    mutationFn: async (vals: UpsertAccountRequest) => {
      if (editingAccount) {
        return setupApi.patchAccount(editingAccount.account_code, {
          name_vi: vals.name_vi,
          name_en: vals.name_en,
          is_debt_account: vals.is_debt_account,
          is_fx_tracked: vals.is_fx_tracked,
        });
      }
      return setupApi.upsertAccount(vals);
    },
    onSuccess: () => {
      void message.success(editingAccount ? 'Đã cập nhật tài khoản' : 'Đã thêm tài khoản');
      setModalOpen(false);
      setEditingAccount(null);
      form.resetFields();
      void queryClient.invalidateQueries({ queryKey: ['accounting', 'accounts'] });
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const toggleActiveMutation = useMutation({
    mutationFn: (acc: AccountDto) =>
      setupApi.patchAccount(acc.account_code, { is_active: !acc.is_active }),
    onSuccess: () => {
      void message.success('Đã cập nhật trạng thái tài khoản');
      void queryClient.invalidateQueries({ queryKey: ['accounting', 'accounts'] });
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const deleteMutation = useMutation({
    mutationFn: (code: string) => setupApi.deleteAccount(code),
    onSuccess: () => {
      void message.success('Đã xóa tài khoản');
      void queryClient.invalidateQueries({ queryKey: ['accounting', 'accounts'] });
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return accounts.filter((a) => {
      const matchesSearch =
        !q ||
        a.account_code.toLowerCase().includes(q) ||
        a.name_vi.toLowerCase().includes(q) ||
        (a.name_en ?? '').toLowerCase().includes(q);
      if (!matchesSearch) return false;
      if (filter === 'DETAIL') return a.is_detail;
      if (filter === 'DEBT') return a.is_debt_account;
      if (filter === 'FX') return a.is_fx_tracked;
      if (filter === 'INACTIVE') return !a.is_active;
      return true;
    });
  }, [accounts, search, filter]);

  const isFlatFilter = search.trim().length > 0 || filter !== 'ALL';
  const tableData: CoaTreeRow[] = useMemo(
    () =>
      isFlatFilter
        ? filtered.map((a) => ({ ...a, _rowKey: a.account_code }))
        : buildAccountTree(filtered),
    [filtered, isFlatFilter],
  );

  const openCreateModal = (parentAccount?: AccountDto) => {
    setEditingAccount(null);
    form.resetFields();
    form.setFieldsValue({
      parent_code: parentAccount?.account_code ?? null,
      normal_balance: (parentAccount?.normal_balance as 'DEBIT' | 'CREDIT' | 'BOTH') ?? 'DEBIT',
      is_debt_account: parentAccount?.is_debt_account ?? false,
      is_fx_tracked: parentAccount?.is_fx_tracked ?? false,
    });
    setModalOpen(true);
  };

  const openEditModal = (acc: AccountDto) => {
    setEditingAccount(acc);
    form.setFieldsValue({
      account_code: acc.account_code,
      name_vi: acc.name_vi,
      name_en: acc.name_en,
      normal_balance: (acc.normal_balance as 'DEBIT' | 'CREDIT' | 'BOTH') ?? 'DEBIT',
      parent_code: acc.parent_code,
      is_debt_account: acc.is_debt_account,
      is_fx_tracked: acc.is_fx_tracked,
    });
    setModalOpen(true);
  };

  const regimeBadge =
    company?.regime_code === 'TT133_2016'
      ? 'TT133/2016'
      : company?.regime_code === 'TT99_2025'
        ? 'TT99/2025'
        : null;

  return (
    <Card
      styles={{
        header: { flexWrap: 'wrap', gap: 8 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      title={
        <Space wrap>
          <Typography.Title level={4} style={{ margin: 0 }}>
            Hệ thống Tài khoản
          </Typography.Title>
          {regimeBadge && <Tag color="indigo">{regimeBadge}</Tag>}
          <Tag>{accounts.length} tài khoản</Tag>
        </Space>
      }
      extra={
        canEdit ? (
          <Space wrap>
            <Button
              loading={seedMutation.isPending}
              onClick={() => seedMutation.mutate()}
            >
              Nạp DM chuẩn
            </Button>
            <Button type="primary" onClick={() => openCreateModal()}>
              Thêm mới
            </Button>
          </Space>
        ) : null
      }
    >
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được hệ thống tài khoản: ${(error as Error).message}`}
        />
      )}

      <Space wrap style={{ marginBottom: 16, width: '100%', justifyContent: 'space-between' }}>
        <Input.Search
          placeholder="Tìm theo số tài khoản hoặc tên..."
          allowClear
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          style={{ width: 300 }}
        />
        <Segmented
          value={filter}
          onChange={(val) => setFilter(val as AccountFilter)}
          options={[
            { label: 'Tất cả', value: 'ALL' },
            { label: 'TK chi tiết', value: 'DETAIL' },
            { label: 'Công nợ', value: 'DEBT' },
            { label: 'Ngoại tệ', value: 'FX' },
            { label: 'Ngừng dùng', value: 'INACTIVE' },
          ]}
        />
      </Space>

      <Table<CoaTreeRow>
        rowKey="_rowKey"
        size="small"
        loading={isLoading}
        dataSource={tableData}
        pagination={false}
        scroll={{ x: 960 }}
        columns={[
          {
            title: 'Số TK',
            dataIndex: 'account_code',
            key: 'account_code',
            width: 140,
            render: (code: string, r) => (
              <Typography.Text strong={!r.is_detail}>{code}</Typography.Text>
            ),
          },
          {
            title: 'Tên tài khoản',
            dataIndex: 'name_vi',
            key: 'name_vi',
            render: (name: string, r) => (
              <Typography.Text strong={!r.is_detail}>{name}</Typography.Text>
            ),
          },
          {
            title: 'Tên tiếng Anh',
            dataIndex: 'name_en',
            key: 'name_en',
            responsive: ['lg'],
          },
          {
            title: 'Bậc',
            dataIndex: 'account_level',
            key: 'account_level',
            width: 65,
            align: 'center',
          },
          {
            title: 'Tính chất',
            dataIndex: 'normal_balance',
            key: 'normal_balance',
            width: 110,
            render: (val: string) => NORMAL_BALANCE_LABEL[val] ?? val,
          },
          {
            title: 'Loại',
            dataIndex: 'is_detail',
            key: 'is_detail',
            width: 105,
            render: (detail: boolean) =>
              detail ? <Tag color="blue">Chi tiết</Tag> : <Tag color="default">Tổng hợp</Tag>,
          },
          {
            title: 'Theo dõi',
            key: 'flags',
            width: 150,
            render: (_, r) => (
              <Space size={4} wrap>
                {r.is_debt_account && <Tag color="orange">Công nợ</Tag>}
                {r.is_fx_tracked && <Tag color="purple">Ngoại tệ</Tag>}
                {r.is_system && <Tag>Chuẩn</Tag>}
              </Space>
            ),
          },
          {
            title: 'Trạng thái',
            dataIndex: 'is_active',
            key: 'is_active',
            width: 105,
            render: (active: boolean) =>
              active ? <Tag color="green">Đang dùng</Tag> : <Tag color="red">Ngưng</Tag>,
          },
          ...(canEdit
            ? [
                {
                  title: 'Thao tác',
                  key: 'actions',
                  width: 210,
                  render: (_: unknown, r: CoaTreeRow) => (
                    <Space size={4}>
                      <Button size="small" type="link" onClick={() => openCreateModal(r)}>
                        +TK con
                      </Button>
                      <Button size="small" type="link" onClick={() => openEditModal(r)}>
                        Sửa
                      </Button>
                      <Button
                        size="small"
                        type="link"
                        onClick={() => toggleActiveMutation.mutate(r)}
                      >
                        {r.is_active ? 'Ngưng' : 'Mở'}
                      </Button>
                      {!r.is_system && (
                        <Popconfirm
                          title={`Xóa tài khoản ${r.account_code}?`}
                          onConfirm={() => deleteMutation.mutate(r.account_code)}
                        >
                          <Button size="small" type="link" danger>
                            Xóa
                          </Button>
                        </Popconfirm>
                      )}
                    </Space>
                  ),
                },
              ]
            : []),
        ]}
      />

      <Modal
        open={modalOpen}
        title={editingAccount ? `Sửa tài khoản ${editingAccount.account_code}` : 'Thêm tài khoản mới'}
        onCancel={() => {
          setModalOpen(false);
          setEditingAccount(null);
        }}
        onOk={() => form.submit()}
        confirmLoading={upsertMutation.isPending}
        destroyOnHidden
      >
        <Form form={form} layout="vertical" onFinish={(vals) => upsertMutation.mutate(vals)}>
          <Form.Item
            label="Số tài khoản"
            name="account_code"
            rules={[{ required: true, message: 'Nhập số tài khoản' }]}
          >
            <Input disabled={Boolean(editingAccount)} placeholder="VD: 11211" />
          </Form.Item>
          <Form.Item label="Tài khoản mẹ" name="parent_code">
            <Select
              allowClear
              showSearch
              disabled={Boolean(editingAccount)}
              placeholder="Để trống nếu là tài khoản bậc 1"
              options={accounts.map((a) => ({
                label: `${a.account_code} — ${a.name_vi}`,
                value: a.account_code,
              }))}
            />
          </Form.Item>
          <Form.Item
            label="Tên tài khoản (Tiếng Việt)"
            name="name_vi"
            rules={[{ required: true, message: 'Nhập tên tài khoản' }]}
          >
            <Input placeholder="VD: Tiền gửi ngân hàng Vietcombank" />
          </Form.Item>
          <Form.Item label="Tên tiếng Anh" name="name_en">
            <Input placeholder="Optional English name" />
          </Form.Item>
          <Form.Item
            label="Tính chất"
            name="normal_balance"
            rules={[{ required: true }]}
          >
            <Select
              disabled={Boolean(editingAccount)}
              options={[
                { label: 'Dư Nợ (DEBIT)', value: 'DEBIT' },
                { label: 'Dư Có (CREDIT)', value: 'CREDIT' },
                { label: 'Lưỡng tính (BOTH)', value: 'BOTH' },
              ]}
            />
          </Form.Item>
          <Space>
            <Form.Item name="is_debt_account" valuePropName="checked" noStyle>
              <Checkbox>Theo dõi công nợ (131/331)</Checkbox>
            </Form.Item>
            <Form.Item name="is_fx_tracked" valuePropName="checked" noStyle>
              <Checkbox>Theo dõi ngoại tệ</Checkbox>
            </Form.Item>
          </Space>
        </Form>
      </Modal>
    </Card>
  );
}
