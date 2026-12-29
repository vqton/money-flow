import { Alert, Card, Table, Tag, Typography } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { industriesApi, type ServiceContractDto } from '../../api/client';
import { formatVnd, getErrorMessage } from '../reporting/format';

export function ServiceContractsPage() {
  const contractsQuery = useQuery({
    queryKey: ['service-contracts'],
    queryFn: () => industriesApi.listContracts(),
  });

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Hợp đồng & Doanh thu Dịch vụ</Typography.Title>}>
      {contractsQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 12 }}
          message={`Không tải được hợp đồng dịch vụ: ${getErrorMessage(contractsQuery.error)}`}
        />
      )}
      <Table<ServiceContractDto>
        rowKey="id"
        loading={contractsQuery.isLoading}
        dataSource={contractsQuery.data ?? []}
        locale={{ emptyText: 'Chưa có hợp đồng dịch vụ.' }}
        columns={[
          { title: 'Mã HĐ', dataIndex: 'code', width: 140 },
          { title: 'Mã KH', dataIndex: 'customer_id', width: 90 },
          { title: 'Nội dung dịch vụ', dataIndex: 'title' },
          {
            title: 'Giá trị HĐ',
            dataIndex: 'contract_value',
            align: 'right',
            render: (v: string) => formatVnd(v),
          },
          { title: 'Trạng thái', dataIndex: 'status', width: 140, render: (s: string) => <Tag color="blue">{s}</Tag> },
        ]}
      />
    </Card>
  );
}
