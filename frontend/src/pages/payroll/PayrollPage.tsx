import { useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Form,
  Input,
  InputNumber,
  Modal,
  Select,
  Space,
  Table,
  Tabs,
  Tag,
  Typography,
  message,
} from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  payrollApi,
  type DepartmentDto,
  type EmployeeDto,
  type PayrollAdjustmentDto,
  type PayrollRunDto,
} from '../../api/client';
import {
  DECIMAL_RE,
  formatVnd,
  getErrorMessage,
  makeIdempotencyKey,
  toPeriodCode,
} from '../reporting/format';

export function PayrollPage({ activePeriod }: { activePeriod: string }) {
  const periodCode = toPeriodCode(activePeriod);
  const queryClient = useQueryClient();
  const [runKey, setRunKey] = useState<string>(makeIdempotencyKey);
  const [adjKey, setAdjKey] = useState<string>(makeIdempotencyKey);
  const [deptModalOpen, setDeptModalOpen] = useState(false);
  const [empModalOpen, setEmpModalOpen] = useState(false);
  const [adjModalOpen, setAdjModalOpen] = useState(false);
  const [deptForm] = Form.useForm();
  const [empForm] = Form.useForm();
  const [adjForm] = Form.useForm();

  const runsQuery = useQuery({
    queryKey: ['payroll-runs'],
    queryFn: () => payrollApi.listRuns(),
  });

  const adjustmentsQuery = useQuery({
    queryKey: ['payroll-adjustments'],
    queryFn: () => payrollApi.listAdjustments(),
  });

  const deptsQuery = useQuery({
    queryKey: ['mdm-departments'],
    queryFn: payrollApi.listDepartments,
  });

  const empsQuery = useQuery({
    queryKey: ['mdm-employees'],
    queryFn: payrollApi.listEmployees,
  });

  const runPayrollMutation = useMutation({
    mutationFn: () => payrollApi.runPayroll(periodCode, runKey),
    onSuccess: (res) => {
      setRunKey(makeIdempotencyKey());
      void message.success(
        `Đã hạch toán lương kỳ ${res.run.period_code} (Chứng từ #${res.run.voucher_id})${
          res.replayed ? ' · Idempotent replay' : ''
        }`,
      );
      void queryClient.invalidateQueries({ queryKey: ['payroll-runs'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const createAdjMutation = useMutation({
    mutationFn: payrollApi.createAdjustment,
    onSuccess: (res) => {
      setAdjKey(makeIdempotencyKey());
      setAdjModalOpen(false);
      adjForm.resetFields();
      void message.success(
        `Đã ghi nhận điều chỉnh lương (Chứng từ #${res.adjustment.voucher_id})${
          res.replayed ? ' · Idempotent replay' : ''
        }`,
      );
      void queryClient.invalidateQueries({ queryKey: ['payroll-adjustments'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const createDeptMutation = useMutation({
    mutationFn: (payload: { code: string; name: string; default_expense_account?: string }) =>
      payrollApi.createDepartment(payload),
    onSuccess: () => {
      void message.success('Đã thêm phòng ban');
      setDeptModalOpen(false);
      deptForm.resetFields();
      void queryClient.invalidateQueries({ queryKey: ['mdm-departments'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const createEmpMutation = useMutation({
    mutationFn: (payload: {
      code: string;
      full_name: string;
      department_id?: number | null;
      base_salary: string;
      insurance_salary: string;
      dependents_count: number;
    }) => payrollApi.createEmployee(payload),
    onSuccess: () => {
      void message.success('Đã thêm nhân viên');
      setEmpModalOpen(false);
      empForm.resetFields();
      void queryClient.invalidateQueries({ queryKey: ['mdm-employees'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Tiền lương &amp; BHXH (334/338/3335)</Typography.Title>}
    >
      <Tabs
        items={[
          {
            key: 'runs',
            label: 'Bảng lương theo kỳ',
            children: (
              <Space direction="vertical" style={{ width: '100%' }} size="middle">
                <Button
                  type="primary"
                  disabled={!periodCode}
                  loading={runPayrollMutation.isPending}
                  onClick={() => runPayrollMutation.mutate()}
                >
                  Tính &amp; Hạch toán lương {periodCode || '...'}
                </Button>

                {runsQuery.isError && (
                  <Alert type="error" showIcon message={getErrorMessage(runsQuery.error)} />
                )}

                <Table<PayrollRunDto>
                  rowKey="id"
                  size="small"
                  loading={runsQuery.isLoading}
                  dataSource={runsQuery.data ?? []}
                  columns={[
                    { title: 'Kỳ lương', dataIndex: 'period_code', width: 100 },
                    {
                      title: 'Chứng từ',
                      dataIndex: 'voucher_id',
                      width: 100,
                      render: (v: number) => `#${v}`,
                    },
                    {
                      title: 'Tổng lương Gross',
                      dataIndex: 'total_gross',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'BHXH DN (23.5%)',
                      dataIndex: 'total_employer_ins',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'BHXH NLĐ (10.5%)',
                      dataIndex: 'total_employee_ins',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Thuế TNCN (3335)',
                      dataIndex: 'total_pit',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Thực lĩnh (334)',
                      dataIndex: 'total_net',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                  ]}
                />
              </Space>
            ),
          },
          {
            key: 'adjustments',
            label: 'Điều chỉnh lương (Bù trừ)',
            children: (
              <Space direction="vertical" style={{ width: '100%' }} size="middle">
                <Space>
                  <Button type="primary" onClick={() => setAdjModalOpen(true)}>
                    Lập điều chỉnh lương
                  </Button>
                </Space>
                {adjustmentsQuery.isError && (
                  <Alert
                    type="error"
                    showIcon
                    message={getErrorMessage(adjustmentsQuery.error)}
                  />
                )}
                <Table<PayrollAdjustmentDto>
                  rowKey="id"
                  size="small"
                  loading={adjustmentsQuery.isLoading}
                  dataSource={adjustmentsQuery.data ?? []}
                  locale={{ emptyText: 'Chưa có bút toán điều chỉnh lương.' }}
                  columns={[
                    { title: 'Kỳ ĐC', dataIndex: 'period_code', width: 90 },
                    { title: 'Kỳ gốc', dataIndex: 'reference_period_code', width: 90 },
                    { title: 'Chứng từ', dataIndex: 'voucher_id', width: 95, render: (v: number) => `#${v}` },
                    {
                      title: 'Δ Gross',
                      dataIndex: 'delta_gross',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Δ TNCN (3335)',
                      dataIndex: 'delta_pit',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Δ Thực lĩnh (334)',
                      dataIndex: 'delta_net',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    { title: 'Lý do', dataIndex: 'reason' },
                  ]}
                />
              </Space>
            ),
          },
          {
            key: 'employees',
            label: 'Nhân viên & Phòng ban',
            children: (
              <Space direction="vertical" style={{ width: '100%' }} size="middle">
                <Space>
                  <Button type="primary" onClick={() => setEmpModalOpen(true)}>
                    Thêm nhân viên
                  </Button>
                  <Button onClick={() => setDeptModalOpen(true)}>Thêm phòng ban</Button>
                </Space>

                {(empsQuery.isError || deptsQuery.isError) && (
                  <Alert
                    type="error"
                    showIcon
                    message={getErrorMessage(empsQuery.error ?? deptsQuery.error)}
                  />
                )}

                <Table<EmployeeDto>
                  rowKey="id"
                  size="small"
                  loading={empsQuery.isLoading}
                  dataSource={empsQuery.data ?? []}
                  columns={[
                    { title: 'Mã NV', dataIndex: 'code', width: 100 },
                    { title: 'Họ và tên', dataIndex: 'full_name' },
                    {
                      title: 'Lương cơ bản',
                      dataIndex: 'base_salary',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Lương đóng BHXH',
                      dataIndex: 'insurance_salary',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    { title: 'Người PT', dataIndex: 'dependents_count', width: 90, align: 'right' },
                    {
                      title: 'Trạng thái',
                      dataIndex: 'is_active',
                      width: 100,
                      render: (v: boolean) => (v ? <Tag color="green">Đang làm</Tag> : <Tag>Nghỉ</Tag>),
                    },
                  ]}
                />

                <Table<DepartmentDto>
                  rowKey="id"
                  size="small"
                  loading={deptsQuery.isLoading}
                  dataSource={deptsQuery.data ?? []}
                  columns={[
                    { title: 'Mã PB', dataIndex: 'code', width: 110 },
                    { title: 'Tên phòng ban', dataIndex: 'name' },
                    { title: 'TK Chi phí mặc định', dataIndex: 'default_expense_account', width: 160 },
                  ]}
                />
              </Space>
            ),
          },
        ]}
      />

      <Modal
        title="Thêm Phòng ban"
        open={deptModalOpen}
        onCancel={() => setDeptModalOpen(false)}
        onOk={() => deptForm.submit()}
        confirmLoading={createDeptMutation.isPending}
      >
        <Form
          form={deptForm}
          layout="vertical"
          initialValues={{ default_expense_account: '642' }}
          onFinish={(vals: { code: string; name: string; default_expense_account: string }) => {
            createDeptMutation.mutate({
              code: vals.code.trim(),
              name: vals.name.trim(),
              default_expense_account: vals.default_expense_account.trim(),
            });
          }}
        >
          <Form.Item name="code" label="Mã phòng ban" rules={[{ required: true }]}>
            <Input placeholder="KT" />
          </Form.Item>
          <Form.Item name="name" label="Tên phòng ban" rules={[{ required: true }]}>
            <Input placeholder="Phòng Kế toán" />
          </Form.Item>
          <Form.Item name="default_expense_account" label="TK Chi phí (641/642/627)">
            <Input />
          </Form.Item>
        </Form>
      </Modal>

      <Modal
        title="Thêm Nhân viên"
        open={empModalOpen}
        onCancel={() => setEmpModalOpen(false)}
        onOk={() => empForm.submit()}
        confirmLoading={createEmpMutation.isPending}
      >
        <Form
          form={empForm}
          layout="vertical"
          initialValues={{ dependents_count: 0 }}
          onFinish={(vals: {
            code: string;
            full_name: string;
            department_id?: number;
            base_salary: string;
            insurance_salary: string;
            dependents_count: number;
          }) => {
            createEmpMutation.mutate({
              code: vals.code.trim(),
              full_name: vals.full_name.trim(),
              department_id: vals.department_id ?? null,
              base_salary: vals.base_salary.trim(),
              insurance_salary: vals.insurance_salary.trim(),
              dependents_count: vals.dependents_count ?? 0,
            });
          }}
        >
          <Form.Item name="code" label="Mã nhân viên" rules={[{ required: true }]}>
            <Input placeholder="NV-001" />
          </Form.Item>
          <Form.Item name="full_name" label="Họ và tên" rules={[{ required: true }]}>
            <Input placeholder="Nguyễn Văn A" />
          </Form.Item>
          <Form.Item name="department_id" label="Phòng ban">
            <Select
              allowClear
              options={(deptsQuery.data ?? []).map((d) => ({ value: d.id, label: `${d.code} - ${d.name}` }))}
            />
          </Form.Item>
          <Form.Item
            name="base_salary"
            label="Lương Gross (VND)"
            rules={[{ required: true }, { pattern: DECIMAL_RE, message: 'Số tiền không hợp lệ' }]}
          >
            <Input placeholder="20000000" />
          </Form.Item>
          <Form.Item
            name="insurance_salary"
            label="Mức lương đóng BHXH (VND)"
            rules={[{ required: true }, { pattern: DECIMAL_RE, message: 'Số tiền không hợp lệ' }]}
          >
            <Input placeholder="10000000" />
          </Form.Item>
          <Form.Item name="dependents_count" label="Số người phụ thuộc">
            <InputNumber min={0} max={20} style={{ width: '100%' }} />
          </Form.Item>
        </Form>
      </Modal>

      <Modal
        title="Lập điều chỉnh lương không phá hủy"
        open={adjModalOpen}
        onCancel={() => setAdjModalOpen(false)}
        onOk={() => adjForm.submit()}
        confirmLoading={createAdjMutation.isPending}
        okText="Ghi nhận điều chỉnh"
      >
        <Form
          form={adjForm}
          layout="vertical"
          initialValues={{
            period_code: periodCode,
            delta_gross: '0',
            delta_employer_ins: '0',
            delta_employee_ins: '0',
            delta_pit: '0',
            delta_net: '0',
            expense_account_code: '642',
          }}
          onFinish={(vals) => {
            createAdjMutation.mutate({
              period_code: vals.period_code.trim(),
              reference_period_code: vals.reference_period_code.trim(),
              delta_gross: vals.delta_gross.trim(),
              delta_employer_ins: vals.delta_employer_ins.trim(),
              delta_employee_ins: vals.delta_employee_ins.trim(),
              delta_pit: vals.delta_pit.trim(),
              delta_net: vals.delta_net.trim(),
              expense_account_code: vals.expense_account_code.trim(),
              reason: vals.reason.trim(),
              idempotency_key: adjKey,
            });
          }}
        >
          <Form.Item name="period_code" label="Kỳ hạch toán điều chỉnh (mở)" rules={[{ required: true }]}>
            <Input placeholder="2026-12" />
          </Form.Item>
          <Form.Item name="reference_period_code" label="Kỳ bảng lương gốc" rules={[{ required: true }]}>
            <Input placeholder="2026-11" />
          </Form.Item>
          <Form.Item
            name="delta_gross"
            label="Chênh lệch Gross"
            rules={[{ required: true }, { pattern: /^-?\d+(\.\d{1,4})?$/, message: 'Số tiền không hợp lệ' }]}
          >
            <Input />
          </Form.Item>
          <Form.Item
            name="delta_employer_ins"
            label="Chênh lệch BH Công ty"
            rules={[{ required: true }, { pattern: /^-?\d+(\.\d{1,4})?$/, message: 'Số tiền không hợp lệ' }]}
          >
            <Input />
          </Form.Item>
          <Form.Item
            name="delta_employee_ins"
            label="Chênh lệch BH NLĐ"
            rules={[{ required: true }, { pattern: /^-?\d+(\.\d{1,4})?$/, message: 'Số tiền không hợp lệ' }]}
          >
            <Input />
          </Form.Item>
          <Form.Item
            name="delta_pit"
            label="Chênh lệch Thuế TNCN (3335)"
            rules={[{ required: true }, { pattern: /^-?\d+(\.\d{1,4})?$/, message: 'Số tiền không hợp lệ' }]}
          >
            <Input />
          </Form.Item>
          <Form.Item
            name="delta_net"
            label="Chênh lệch Thực lĩnh (334)"
            rules={[{ required: true }, { pattern: /^-?\d+(\.\d{1,4})?$/, message: 'Số tiền không hợp lệ' }]}
          >
            <Input />
          </Form.Item>
          <Form.Item name="expense_account_code" label="TK Chi phí" rules={[{ required: true }]}>
            <Input />
          </Form.Item>
          <Form.Item name="reason" label="Lý do điều chỉnh" rules={[{ required: true }]}>
            <Input placeholder="Điều chỉnh biểu thuế TNCN / trần BH" />
          </Form.Item>
        </Form>
      </Modal>
    </Card>
  );
}
