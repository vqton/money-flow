import { Alert, Card, Col, Row, Spin, Statistic, Tag, Typography } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { tradingApi } from '../../api/client';

export function TradingReconciliationCard() {
  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['trading', 'reconciliation'],
    queryFn: tradingApi.reconciliation,
  });

  return (
    <Card
      style={{ marginBottom: 16 }}
      title={<Typography.Title level={5} style={{ margin: 0 }}>Đối chiếu Sổ Kho & Sổ cái (TK 156)</Typography.Title>}
      extra={
        data && (
          <Tag color={data.is_reconciled ? 'green' : 'red'}>
            {data.is_reconciled ? 'Khớp số liệu' : 'Lệch số liệu'}
          </Tag>
        )
      }
    >
      {isLoading && <Spin />}
      {isError && (
        <Alert
          type="error"
          showIcon
          message={`Không tải được đối chiếu kho: ${(error as Error).message}`}
        />
      )}
      {data && (
        <Row gutter={16}>
          <Col span={8}>
            <Statistic
              title="Giá trị Sổ chi tiết Kho"
              value={data.inventory_subledger_value}
              formatter={(v) => String(v)}
              suffix="đ"
            />
          </Col>
          <Col span={8}>
            <Statistic
              title="Số dư Sổ cái (TK Kho)"
              value={data.inventory_gl_balance}
              formatter={(v) => String(v)}
              suffix="đ"
            />
          </Col>
          <Col span={8}>
            <Statistic
              title="Chênh lệch"
              value={data.difference}
              formatter={(v) => String(v)}
              suffix="đ"
            />
          </Col>
        </Row>
      )}
    </Card>
  );
}
