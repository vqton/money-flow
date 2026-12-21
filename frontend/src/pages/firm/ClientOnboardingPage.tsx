import { useState } from 'react';
import { Alert, Button, Card, Form, Input, Result, Select, Space, Steps, Typography, message } from 'antd';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { firmApi } from '../../api/client';

export interface ClientOnboardingPageProps {
  onCancel: () => void;
  onComplete: () => void;
}

export function ClientOnboardingPage({ onCancel, onComplete }: ClientOnboardingPageProps) {
  const queryClient = useQueryClient();
  const [step, setStep] = useState(0);
  const [mst, setMst] = useState('');
  const [legalName, setLegalName] = useState('');
  const [regime, setRegime] = useState('TT99_2025');
  const [industry, setIndustry] = useState('TRADING');
  const isValidMst = /^\d{10}(-\d{3})?$/.test(mst.trim());

  const registerMutation = useMutation({
    mutationFn: () =>
      firmApi.registerClient({
        company_id: mst.trim(),
        legal_name: legalName.trim(),
      }),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['firm', 'clients'] });
      void message.success('Đã đăng ký hồ sơ khách hàng (Chờ cấp phát)');
      onComplete();
    },
    onError: (err: Error) => {
      void message.error(err.message);
    },
  });

  const steps = [
    { title: 'Pháp lý & MST' },
    { title: 'Chế độ KT' },
    { title: 'Cấp phát CSDL (Chờ xử lý)' },
    { title: 'Danh mục & Số dư' },
    { title: 'Đăng ký hồ sơ' },
  ];

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Tiếp nhận Khách hàng mới</Typography.Title>}
      extra={<Button onClick={onCancel}>Hủy</Button>}
    >
      <Steps current={step} items={steps} style={{ marginBottom: 24 }} />

      {step === 0 && (
        <Form layout="vertical" style={{ maxWidth: 520 }}>
          <Form.Item
            label="Mã số thuế (MST)"
            required
            validateStatus={mst.trim() && !isValidMst ? 'error' : undefined}
            help={mst.trim() && !isValidMst ? 'MST phải gồm 10 chữ số hoặc 10-3 chữ số (VD: 0312345678)' : undefined}
          >
            <Input
              placeholder="VD: 0312345678"
              value={mst}
              onChange={(e) => setMst(e.target.value)}
            />
          </Form.Item>
          <Form.Item label="Tên doanh nghiệp" required>
            <Input
              placeholder="VD: Công ty TNHH Thương mại Minh Phát"
              value={legalName}
              onChange={(e) => setLegalName(e.target.value)}
            />
          </Form.Item>
          <Form.Item label="Ngành nghề chính">
            <Select
              value={industry}
              onChange={setIndustry}
              options={[
                { value: 'TRADING', label: 'Thương mại / Bán buôn / Bán lẻ' },
                { value: 'CONSTRUCTION', label: 'Xây lắp' },
                { value: 'SERVICES', label: 'Dịch vụ' },
              ]}
            />
          </Form.Item>
        </Form>
      )}

      {step === 1 && (
        <Form layout="vertical" style={{ maxWidth: 520 }}>
          <Form.Item label="Chế độ kế toán áp dụng" required>
            <Select
              value={regime}
              onChange={setRegime}
              options={[
                { value: 'TT99_2025', label: 'Thông tư 99/2025/TT-BTC' },
                { value: 'TT133_2016', label: 'Thông tư 133/2016/TT-BTC (DNNVV)' },
              ]}
            />
          </Form.Item>
          <Alert
            type="info"
            showIcon
            message="Chế độ kế toán được xác định độc lập với ngành nghề kinh doanh."
          />
        </Form>
      )}

      {step === 2 && (
        <Alert
          type="info"
          showIcon
          message={`CSDL dự kiến: accounting_client_${mst || 'mst'} (Chờ cấp phát)`}
          description="Bước tiếp nhận chỉ đăng ký hồ sơ ở trạng thái Chờ cấp phát; việc cấp phát CSDL và kích hoạt được thực hiện riêng bởi quản trị hệ thống."
        />
      )}

      {step === 3 && (
        <Alert
          type="info"
          showIcon
          message="Khởi tạo Hệ thống Tài khoản & Số dư đầu kỳ"
          description="Sau khi kích hoạt, bạn có thể nhập số dư đầu kỳ tại Thiết lập > Số dư Đầu kỳ."
        />
      )}

      {step === 4 && (
        <Result
          status="info"
          title="Hồ sơ sẵn sàng đăng ký (Chờ cấp phát)"
          subTitle={`MST: ${mst || '—'} | ${legalName || '—'} | Trạng thái sau đăng ký: Chờ cấp phát (Chưa cấp phát CSDL hay kích hoạt)`}
          extra={[
            <Button
              type="primary"
              key="done"
              loading={registerMutation.isPending}
              onClick={() => registerMutation.mutate()}
            >
              Đăng ký hồ sơ
            </Button>,
          ]}
        />
      )}

      {step < 4 && (
        <Space style={{ marginTop: 24 }}>
          {step > 0 && <Button onClick={() => setStep(step - 1)}>Quay lại</Button>}
          <Button
            type="primary"
            disabled={step === 0 && (!isValidMst || !legalName.trim())}
            onClick={() => setStep(step + 1)}
          >
            Tiếp tục
          </Button>
        </Space>
      )}
    </Card>
  );
}
