import { useEffect, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Form,
  Input,
  Modal,
  Select,
  Spin,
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
  type FirmSettingsDto,
  type ProviderRole,
  type ProviderUserDto,
} from '../../api/client';
import { getErrorMessage } from '../reporting/format';

const ROLE_LABELS: Record<ProviderRole, { label: string; color: string }> = {
  ADMIN: { label: 'Quản trị viên (ADMIN)', color: 'red' },
  CHIEF_ACCOUNTANT: { label: 'Kế toán trưởng', color: 'blue' },
  ACCOUNTANT: { label: 'Kế toán viên', color: 'green' },
};

export function FirmSettingsPage() {
  const queryClient = useQueryClient();
  const [settingsForm] = Form.useForm<FirmSettingsDto>();
  const [userForm] = Form.useForm();
  const [userModalOpen, setUserModalOpen] = useState(false);

  const settingsQuery = useQuery({
    queryKey: ['firm', 'settings'],
    queryFn: firmSettingsApi.get,
  });

  const usersQuery = useQuery({
    queryKey: ['firm', 'users'],
    queryFn: firmUsersApi.list,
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
        ]}
      />

      <Modal
        title="Thêm Tài khoản Nhân viên"
        open={userModalOpen}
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
    </Card>
  );
}
