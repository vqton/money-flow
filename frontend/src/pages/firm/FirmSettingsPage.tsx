import { useEffect, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  DatePicker,
  Form,
  Input,
  Modal,
  Row,
  Select,
  Space,
  Spin,
  Statistic,
  Switch,
  Table,
  Tabs,
  Tag,
  Typography,
  message,
} from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  firmSettingsApi,
  firmUsersApi,
  policyParamsApi,
  type FirmSettingsDto,
  type ProviderRole,
  type ProviderUserDto,
  type StatutoryPolicyParamDto,
} from '../../api/client';
import { DECIMAL_RE, formatVnd, getErrorMessage } from '../reporting/format';

const ROLE_LABELS: Record<ProviderRole, { label: string; color: string }> = {
  ADMIN: { label: 'Quản trị viên (ADMIN)', color: 'red' },
  CHIEF_ACCOUNTANT: { label: 'Kế toán trưởng', color: 'blue' },
  ACCOUNTANT: { label: 'Kế toán viên', color: 'green' },
};

export function FirmSettingsPage() {
  const queryClient = useQueryClient();
  const [settingsForm] = Form.useForm<FirmSettingsDto>();
  const [userForm] = Form.useForm();
  const [policyForm] = Form.useForm();
  const [userModalOpen, setUserModalOpen] = useState(false);
  const [policyModalOpen, setPolicyModalOpen] = useState(false);
  const [policyAsOf, setPolicyAsOf] = useState('');

  const settingsQuery = useQuery({
    queryKey: ['firm', 'settings'],
    queryFn: firmSettingsApi.get,
  });

  const usersQuery = useQuery({
    queryKey: ['firm', 'users'],
    queryFn: firmUsersApi.list,
  });

  const policyQuery = useQuery({
    queryKey: ['firm', 'policy-params', policyAsOf || 'ALL'],
    queryFn: () => policyParamsApi.list(policyAsOf || undefined),
  });

  useEffect(() => {
    if (settingsQuery.data) {
      settingsForm.setFieldsValue(settingsQuery.data);
    }
  }, [settingsQuery.data, settingsForm]);

  const saveSettingsMutation = useMutation({
    mutationFn: (payload: FirmSettingsDto) => firmSettingsApi.update(payload),
    onSuccess: () => {
      void message.success('Đã lưu cài đặt văn phòng');
      void queryClient.invalidateQueries({ queryKey: ['firm', 'settings'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const createUserMutation = useMutation({
    mutationFn: (payload: { username: string; password: string; full_name: string; role: ProviderRole }) =>
      firmUsersApi.create(payload),
    onSuccess: () => {
      void message.success('Đã tạo tài khoản nhân viên');
      setUserModalOpen(false);
      userForm.resetFields();
      void queryClient.invalidateQueries({ queryKey: ['firm', 'users'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const updateUserMutation = useMutation({
    mutationFn: ({ id, role, is_active }: { id: number; role?: ProviderRole; is_active?: boolean }) =>
      firmUsersApi.update(id, { role, is_active }),
    onSuccess: () => {
      void message.success('Đã cập nhật phân quyền');
      void queryClient.invalidateQueries({ queryKey: ['firm', 'users'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const createPolicyMutation = useMutation({
    mutationFn: (payload: {
      param_key: string;
      param_value: string;
      effective_from: string;
      effective_to?: string | null;
      legal_basis: string;
      description: string;
    }) => policyParamsApi.create(payload),
    onSuccess: () => {
      void message.success('Đã thêm tham số pháp lý');
      setPolicyModalOpen(false);
      policyForm.resetFields();
      void queryClient.invalidateQueries({ queryKey: ['firm', 'policy-params'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Cài đặt Văn phòng &amp; Phân quyền (RBAC)</Typography.Title>}>
      <Tabs
        items={[
          {
            key: 'settings',
            label: 'Thông tin Văn phòng',
            children: (
              <>
                {settingsQuery.isError && (
                  <Alert type="error" showIcon style={{ marginBottom: 16 }} message={getErrorMessage(settingsQuery.error)} />
                )}
                {settingsQuery.isLoading ? (
                  <Spin />
                ) : (
                  <Form
                    form={settingsForm}
                    layout="vertical"
                    style={{ maxWidth: 520 }}
                    onFinish={(vals) => saveSettingsMutation.mutate(vals)}
                  >
                    <Form.Item name="firm_name" label="Tên đơn vị dịch vụ kế toán" rules={[{ required: true }]}>
                      <Input />
                    </Form.Item>
                    <Form.Item name="backup_dir" label="Thư mục lưu trữ sao lưu" rules={[{ required: true }]}>
                      <Input />
                    </Form.Item>
                    <Form.Item name="default_regime" label="Chế độ kế toán mặc định" rules={[{ required: true }]}>
                      <Select
                        options={[
                          { value: 'TT99_2025', label: 'Thông tư 99/2025/TT-BTC' },
                          { value: 'TT133_2016', label: 'Thông tư 133/2016/TT-BTC' },
                        ]}
                      />
                    </Form.Item>
                    <Button type="primary" htmlType="submit" loading={saveSettingsMutation.isPending}>
                      Lưu cài đặt
                    </Button>
                  </Form>
                )}
              </>
            ),
          },
          {
            key: 'users',
            label: 'Nhân sự & Phân quyền',
            children: (
              <>
                <Button type="primary" style={{ marginBottom: 16 }} onClick={() => setUserModalOpen(true)}>
                  Thêm nhân viên
                </Button>
                {usersQuery.isError && (
                  <Alert type="error" showIcon style={{ marginBottom: 16 }} message={getErrorMessage(usersQuery.error)} />
                )}
                <Table<ProviderUserDto>
                  rowKey="id"
                  size="small"
                  loading={usersQuery.isLoading}
                  dataSource={usersQuery.data ?? []}
                  columns={[
                    { title: 'Tên đăng nhập', dataIndex: 'username', width: 150 },
                    { title: 'Họ và tên', dataIndex: 'full_name' },
                    {
                      title: 'Vai trò',
                      dataIndex: 'role',
                      width: 220,
                      render: (role: ProviderRole, record) => (
                        <Select
                          value={role}
                          size="small"
                          style={{ width: 200 }}
                          onChange={(nextRole) => updateUserMutation.mutate({ id: record.id, role: nextRole })}
                          options={[
                            { value: 'ADMIN', label: 'Quản trị viên (ADMIN)' },
                            { value: 'CHIEF_ACCOUNTANT', label: 'Kế toán trưởng' },
                            { value: 'ACCOUNTANT', label: 'Kế toán viên' },
                          ]}
                        />
                      ),
                    },
                    {
                      title: 'Trạng thái',
                      dataIndex: 'is_active',
                      width: 120,
                      render: (active: boolean, record) => (
                        <Switch
                          checked={active}
                          onChange={(checked) => updateUserMutation.mutate({ id: record.id, is_active: checked })}
                        />
                      ),
                    },
                    {
                      title: 'Quyền',
                      dataIndex: 'role',
                      width: 160,
                      render: (role: ProviderRole) => <Tag color={ROLE_LABELS[role].color}>{ROLE_LABELS[role].label}</Tag>,
                    },
                  ]}
                />
              </>
            ),
          },
          {
            key: 'policy',
            label: 'Chính sách Thuế & Tham số Pháp định',
            children: (() => {
              const policyList = Array.isArray(policyQuery.data) ? policyQuery.data : [];
              const refDate = policyAsOf || new Date().toLocaleDateString('en-CA');
              const findActiveParam = (key: string) =>
                policyList.find(
                  (p) =>
                    p.param_key === key &&
                    p.effective_from <= refDate &&
                    (!p.effective_to || refDate <= p.effective_to),
                );
              const vatReduced = findActiveParam('VAT_REDUCED_RATE');
              const pitPersonal = findActiveParam('PIT_PERSONAL_DEDUCTION');
              const citStandard = findActiveParam('CIT_STANDARD_RATE');

              return (
                <Space direction="vertical" size={16} style={{ width: '100%' }}>
                  <Space wrap style={{ width: '100%', justifyContent: 'space-between' }}>
                    <Space wrap>
                      <Typography.Text>Xem hiệu lực tại ngày:</Typography.Text>
                      <Input
                        type="date"
                        aria-label="Xem hiệu lực tại ngày"
                        value={policyAsOf}
                        onChange={(e) => setPolicyAsOf(e.target.value)}
                        style={{ width: 155 }}
                      />
                      {policyAsOf && (
                        <Button onClick={() => setPolicyAsOf('')}>Hiện tất cả lịch sử</Button>
                      )}
                    </Space>
                    <Button type="primary" onClick={() => setPolicyModalOpen(true)}>
                      Thêm tham số mới
                    </Button>
                  </Space>

                  <Row gutter={[16, 12]}>
                    <Col xs={24} sm={8}>
                      <Card size="small">
                        <Statistic
                          title="Thuế GTGT giảm (VAT_REDUCED_RATE)"
                          value={vatReduced ? `${vatReduced.param_value}%` : 'Chưa cấu hình'}
                          formatter={(v) => String(v)}
                        />
                      </Card>
                    </Col>
                    <Col xs={24} sm={8}>
                      <Card size="small">
                        <Statistic
                          title="Giảm trừ bản thân TNCN"
                          value={pitPersonal ? `${formatVnd(pitPersonal.param_value)} đ` : '—'}
                          formatter={(v) => String(v)}
                        />
                      </Card>
                    </Col>
                    <Col xs={24} sm={8}>
                      <Card size="small">
                        <Statistic
                          title="Thuế suất TNDN chuẩn"
                          value={citStandard ? `${citStandard.param_value}%` : '20% (mặc định)'}
                          formatter={(v) => String(v)}
                        />
                      </Card>
                    </Col>
                  </Row>

                  {policyQuery.isError && (
                    <Alert
                      type="error"
                      showIcon
                      message={getErrorMessage(policyQuery.error)}
                    />
                  )}
                  <Table<StatutoryPolicyParamDto>
                    rowKey="id"
                    size="small"
                    loading={policyQuery.isLoading}
                    dataSource={policyList}
                    columns={[
                      { title: 'Mã tham số', dataIndex: 'param_key', width: 210 },
                      {
                        title: 'Giá trị',
                        dataIndex: 'param_value',
                        align: 'right',
                        width: 130,
                        render: (v: string) => formatVnd(v),
                      },
                      { title: 'Hiệu lực từ', dataIndex: 'effective_from', width: 110 },
                      {
                        title: 'Đến ngày',
                        dataIndex: 'effective_to',
                        width: 120,
                        render: (v: string | null) => v ?? 'Không giới hạn',
                      },
                      {
                        title: 'Trạng thái',
                        key: 'status',
                        width: 125,
                        render: (_, row) => {
                          if (row.effective_from > refDate) {
                            return <Tag color="blue">Sắp áp dụng</Tag>;
                          }
                          if (row.effective_to && row.effective_to < refDate) {
                            return <Tag>Hết hiệu lực</Tag>;
                          }
                          return <Tag color="green">Đang hiệu lực</Tag>;
                        },
                      },
                      { title: 'Căn cứ pháp lý', dataIndex: 'legal_basis', width: 170 },
                      { title: 'Mô tả', dataIndex: 'description' },
                    ]}
                  />
                </Space>
              );
            })(),
          },
        ]}
      />

      <Modal
        title="Thêm Tài khoản Nhân viên"
        open={userModalOpen}
        destroyOnHidden
        onCancel={() => setUserModalOpen(false)}
        onOk={() => userForm.submit()}
        confirmLoading={createUserMutation.isPending}
      >
        <Form
          form={userForm}
          layout="vertical"
          initialValues={{ role: 'ACCOUNTANT' }}
          onFinish={(vals) => createUserMutation.mutate(vals)}
        >
          <Form.Item name="username" label="Tên đăng nhập" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="full_name" label="Họ và tên" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="password" label="Mật khẩu (>= 8 ký tự)" rules={[{ required: true, min: 8 }]}>
            <Input.Password />
          </Form.Item>
          <Form.Item name="role" label="Vai trò" rules={[{ required: true }]}>
            <Select
              options={[
                { value: 'ACCOUNTANT', label: 'Kế toán viên' },
                { value: 'CHIEF_ACCOUNTANT', label: 'Kế toán trưởng' },
                { value: 'ADMIN', label: 'Quản trị viên (ADMIN)' },
              ]}
            />
          </Form.Item>
        </Form>
      </Modal>

      <Modal
        title="Thêm Tham số Pháp lý"
        open={policyModalOpen}
        destroyOnHidden
        onCancel={() => setPolicyModalOpen(false)}
        onOk={() => policyForm.submit()}
        confirmLoading={createPolicyMutation.isPending}
      >
        <Form
          form={policyForm}
          layout="vertical"
          onFinish={(vals: {
            param_key: string;
            param_value: string;
            effective_from: { format: (f: string) => string };
            effective_to?: { format: (f: string) => string } | null;
            legal_basis: string;
            description: string;
          }) => {
            createPolicyMutation.mutate({
              param_key: vals.param_key,
              param_value: vals.param_value.trim(),
              effective_from: vals.effective_from.format('YYYY-MM-DD'),
              effective_to: vals.effective_to ? vals.effective_to.format('YYYY-MM-DD') : null,
              legal_basis: vals.legal_basis.trim(),
              description: vals.description.trim(),
            });
          }}
        >
          <Form.Item name="param_key" label="Mã tham số" rules={[{ required: true }]}>
            <Select
              options={[
                { value: 'PIT_PERSONAL_DEDUCTION', label: 'PIT_PERSONAL_DEDUCTION (Giảm trừ bản thân)' },
                { value: 'PIT_DEPENDENT_DEDUCTION', label: 'PIT_DEPENDENT_DEDUCTION (Giảm trừ NPT)' },
                { value: 'VAT_REDUCED_RATE', label: 'VAT_REDUCED_RATE (Thuế suất GTGT giảm)' },
                { value: 'CIT_STANDARD_RATE', label: 'CIT_STANDARD_RATE (Thuế suất TNDN)' },
                { value: 'INSURANCE_BASE_REF_SALARY', label: 'INSURANCE_BASE_REF_SALARY (Lương tham chiếu BHXH)' },
                { value: 'INSURANCE_CAP_MULTIPLIER', label: 'INSURANCE_CAP_MULTIPLIER (Hệ số trần BHXH)' },
              ]}
            />
          </Form.Item>
          <Form.Item
            name="param_value"
            label="Giá trị (Decimal)"
            rules={[{ required: true }, { pattern: DECIMAL_RE, message: 'Giá trị số không hợp lệ' }]}
          >
            <Input placeholder="15500000" />
          </Form.Item>
          <Form.Item name="effective_from" label="Hiệu lực từ ngày" rules={[{ required: true }]}>
            <DatePicker style={{ width: '100%' }} format="YYYY-MM-DD" />
          </Form.Item>
          <Form.Item name="effective_to" label="Đến ngày (bỏ trống nếu không giới hạn)">
            <DatePicker style={{ width: '100%' }} format="YYYY-MM-DD" />
          </Form.Item>
          <Form.Item name="legal_basis" label="Căn cứ pháp lý" rules={[{ required: true }]}>
            <Input placeholder="NQ .../2027/QH15" />
          </Form.Item>
          <Form.Item name="description" label="Mô tả" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
        </Form>
      </Modal>
    </Card>
  );
}
