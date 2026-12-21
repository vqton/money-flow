import { Alert, Button, Card, Col, Row, Spin, Statistic, Typography } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { reportingApi } from '../../api/client';
import { formatVnd, getErrorMessage, toPeriodCode } from './format';

export function VatDeclarationPage({ activePeriod }: { activePeriod: string }) {
  const periodCode = toPeriodCode(activePeriod);
  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['reporting', 'vat-summary', periodCode],
    queryFn: () => reportingApi.vatSummary(periodCode),
    enabled: Boolean(periodCode),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Tổng hợp Thuế GTGT ({periodCode})</Typography.Title>}
      extra={
        <Button disabled title="Xuất tờ khai HTKK XML chưa được triển khai">
          Xuất XML HTKK (Sắp có)
        </Button>
      }
    >
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được dữ liệu thuế GTGT: ${getErrorMessage(error)}`}
        />
      )}
      {isLoading && <Spin />}
      {!isLoading && !isError && !data && (
        <Typography.Text type="secondary">Chưa có dữ liệu thuế GTGT trong kỳ.</Typography.Text>
      )}
      {data && (
        <>
          <Alert
            type="info"
            showIcon
            style={{ marginBottom: 16 }}
            message="Số liệu tổng hợp từ các chứng từ đã ghi sổ (TK 3331* đầu ra và TK 1331* đầu vào). Chưa thay thế tờ khai HTKK."
          />
          <Row gutter={16}>
            <Col span={8}>
              <Card>
                <Statistic title="Thuế GTGT đầu ra (3331*)" value={formatVnd(data.output_vat)} suffix="đ" />
              </Card>
            </Col>
            <Col span={8}>
              <Card>
                <Statistic title="Thuế GTGT được khấu trừ (1331*)" value={formatVnd(data.input_vat)} suffix="đ" />
              </Card>
            </Col>
            <Col span={8}>
              <Card>
                <Statistic title="Thuế GTGT còn phải nộp / khấu trừ" value={formatVnd(data.net_vat_payable)} suffix="đ" />
              </Card>
            </Col>
          </Row>
        </>
      )}
    </Card>
  );
}
