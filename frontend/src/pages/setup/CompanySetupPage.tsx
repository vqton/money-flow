import { useEffect, useState } from 'react';
import { Alert, Button, Card, Checkbox, Form, Input, Select, Spin, Typography, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { setupApi } from '../../api/client';

export interface CompanySetupPageProps {
  companyId: string;
  legalName: string;
}

export function CompanySetupPage({ companyId, legalName }: CompanySetupPageProps) {
  const queryClient = useQueryClient();
  const { data: config, isLoading, isError, error } = useQuery({
    queryKey: ['accounting', 'config', companyId],
    queryFn: setupApi.getConfig,
    enabled: Boolean(companyId),
    retry: false,
  });

  const [name, setName] = useState(legalName);
  const [regime, setRegime] = useState('TT99_2025');
  const [costing, setCosting] = useState('WEIGHTED_AVG_PERIODIC');
  const [blockNegativeStock, setBlockNegativeStock] = useState(true);
  const [enableConstruction, setEnableConstruction] = useState(false);
  const [enableServices, setEnableServices] = useState(false);

  useEffect(() => {
    if (config) {
      setName(config.legal_name);
      setRegime(config.regime);
      setCosting(config.costing_method);
      setBlockNegativeStock(config.block_negative_stock);
      setEnableConstruction(config.enable_construction);
      setEnableServices(config.enable_services);
    }
  }, [config]);

  const saveMutation = useMutation({
    mutationFn: () =>
      setupApi.updateConfig({
        legal_name: name,
        regime,
        costing_method: costing,
        block_negative_stock: blockNegativeStock,
        enable_construction: enableConstruction,
        enable_services: enableServices,
      }),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'config', companyId] });
      void message.success('Đã lưu cấu hình doanh nghiệp');
    },
    onError: (err: Error) => {
      void message.error(err.message);
    },
  });

  if (isLoading) {
    return (
      <Card>
        <Spin />
      </Card>
    );
  }

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Thông tin Doanh nghiệp & Chế độ</Typography.Title>}>
      {isError && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được cấu hình từ máy chủ (${(error as Error).message}). Đang hiển thị thông tin cơ bản.`}
        />
      )}
      <Form layout="vertical" style={{ maxWidth: 600 }}>
        <Form.Item label="Mã số thuế (MST)">
          <Input value={config?.company_id ?? companyId} disabled />
        </Form.Item>
        <Form.Item label="Tên doanh nghiệp" required>
          <Input value={name} onChange={(e) => setName(e.target.value)} />
        </Form.Item>
        <Form.Item label="Chế độ kế toán">
          <Select
            value={regime}
            onChange={setRegime}
            options={[
              { value: 'TT99_2025', label: 'Thông tư 99/2025/TT-BTC' },
              { value: 'TT133_2016', label: 'Thông tư 133/2016/TT-BTC' },
            ]}
          />
        </Form.Item>
        <Form.Item label="Phương pháp tính giá xuất kho">
          <Select
            value={costing}
            onChange={setCosting}
            options={[
              { value: 'WEIGHTED_AVG_PERIODIC', label: 'Bình quân gia quyền cuối kỳ' },
              { value: 'WEIGHTED_AVG_MOVING', label: 'Bình quân gia quyền liên hoàn' },
            ]}
          />
        </Form.Item>
        <Form.Item>
          <Checkbox
            checked={blockNegativeStock}
            onChange={(e) => setBlockNegativeStock(e.target.checked)}
          >
            Chặn xuất âm kho (mặc định)
          </Checkbox>
        </Form.Item>
        <Form.Item label="Phân hệ mở rộng (ẩn mặc định với Thương mại)">
          <Checkbox
            checked={enableConstruction}
            onChange={(e) => setEnableConstruction(e.target.checked)}
          >
            Kích hoạt Xây lắp
          </Checkbox>
          <Checkbox
            checked={enableServices}
            onChange={(e) => setEnableServices(e.target.checked)}
          >
            Kích hoạt Dịch vụ
          </Checkbox>
        </Form.Item>
        <Button type="primary" loading={saveMutation.isPending} onClick={() => saveMutation.mutate()}>
          Lưu cấu hình
        </Button>
      </Form>
    </Card>
  );
}
