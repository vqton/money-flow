import { useState } from 'react';
import { Button, Card, Checkbox, Form, Input, Select, Typography, message } from 'antd';

export interface CompanySetupPageProps {
  companyId: string;
  legalName: string;
}

export function CompanySetupPage({ companyId, legalName }: CompanySetupPageProps) {
  const [name, setName] = useState(legalName);
  const [regime, setRegime] = useState('TT99_2025');
  const [costing, setCosting] = useState('WEIGHTED_AVG_PERIODIC');
  const [blockNegativeStock, setBlockNegativeStock] = useState(true);
  const [enableConstruction, setEnableConstruction] = useState(false);
  const [enableServices, setEnableServices] = useState(false);

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Thông tin Doanh nghiệp & Chế độ</Typography.Title>}>
      <Form layout="vertical" style={{ maxWidth: 600 }}>
        <Form.Item label="Mã số thuế (MST)">
          <Input value={companyId} disabled />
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
        <Button type="primary" onClick={() => void message.success('Đã lưu cấu hình doanh nghiệp')}>
          Lưu cấu hình
        </Button>
      </Form>
    </Card>
  );
}
