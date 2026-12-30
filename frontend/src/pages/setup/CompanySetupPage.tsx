import { Alert, Card, Descriptions, Spin, Tabs, Typography } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { setupApi } from '../../api/client';
import { CurrenciesTab } from './CurrenciesTab';
import { TaxReferenceTab } from './TaxReferenceTab';

export interface CompanySetupPageProps {
  companyId: string;
  legalName: string;
}

export function CompanySetupPage({ companyId, legalName }: CompanySetupPageProps) {
  const { data: config, isLoading, isError, error } = useQuery({
    queryKey: ['accounting', 'company', companyId],
    queryFn: setupApi.getConfig,
    enabled: Boolean(companyId),
    retry: false,
  });

  if (isLoading) {
    return (
      <Card>
        <Spin />
      </Card>
    );
  }

  return (
    <Card
      styles={{
        header: { flexWrap: 'wrap', gap: 8 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      title={<Typography.Title level={4} style={{ margin: 0 }}>Thông tin Doanh nghiệp, Tiền tệ &amp; Biểu thuế</Typography.Title>}
    >
      <Tabs
        items={[
          {
            key: 'company',
            label: 'Thông tin & Chế độ',
            children: (
              <>
                {isError && (
                  <Alert
                    type="error"
                    showIcon
                    style={{ marginBottom: 16 }}
                    message={`Không tải được thông tin doanh nghiệp từ máy chủ: ${(error as Error).message}`}
                  />
                )}
                <Descriptions bordered column={1} style={{ maxWidth: 640 }}>
                  <Descriptions.Item label="Mã số thuế (MST)">{config?.company_id ?? companyId}</Descriptions.Item>
                  <Descriptions.Item label="Tên pháp nhân">{config?.legal_name ?? legalName}</Descriptions.Item>
                  <Descriptions.Item label="Chế độ kế toán">
                    {config?.regime_code === 'TT133_2016'
                      ? 'Thông tư 133/2016/TT-BTC'
                      : config?.regime_code === 'TT99_2025'
                        ? 'Thông tư 99/2025/TT-BTC'
                        : (config?.regime_code ?? '—')}
                  </Descriptions.Item>
                  <Descriptions.Item label="Tháng bắt đầu năm tài chính">
                    {config ? `Tháng ${config.fiscal_year_start_month}` : '—'}
                  </Descriptions.Item>
                  <Descriptions.Item label="Đồng tiền hạch toán">{config?.functional_currency ?? '—'}</Descriptions.Item>
                </Descriptions>
                <Alert
                  type="info"
                  showIcon
                  style={{ marginTop: 16, maxWidth: 640 }}
                  message="Chỉnh sửa cấu hình doanh nghiệp qua giao diện chưa được hỗ trợ ở phiên bản hiện tại."
                />
              </>
            ),
          },
          {
            key: 'currencies',
            label: 'Loại tiền & Tỷ giá',
            children: <CurrenciesTab />,
          },
          {
            key: 'tax-ref',
            label: 'Biểu thuế GTGT & TNCN',
            children: <TaxReferenceTab />,
          },
        ]}
      />
    </Card>
  );
}
