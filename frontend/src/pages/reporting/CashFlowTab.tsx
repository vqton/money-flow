import { Alert, Button, Space, Spin, Table, Tag, Typography } from 'antd';
import type { CashFlowStatementDto } from '../../api/client';
import { formatReportAmount, getErrorMessage, isZeroDecimal } from './format';

export interface CashFlowDisplayRow {
  code: string;
  name_vi: string;
  note_ref?: string;
  amount: string;
  is_section_header?: boolean;
  is_total: boolean;
  account_hint?: string;
}

const TOTAL_CF_CODES = new Set(['20', '30', '40', '50', '60', '70']);
const NOTE_CF_MAP: Record<string, string> = {
  '60': 'V.01',
  '70': 'V.01',
};

/** Organizes B 03-DN / B03-DNN lines into Operating, Investing, Financing, and Summary sections. */
export function buildCashFlowRows(
  data: CashFlowStatementDto,
  hideZeroRows: boolean,
): CashFlowDisplayRow[] {
  const opLines = data.lines.filter((l) => Number(l.code) >= 1 && Number(l.code) <= 20);
  const invLines = data.lines.filter((l) => Number(l.code) >= 21 && Number(l.code) <= 30);
  const finLines = data.lines.filter((l) => Number(l.code) >= 31 && Number(l.code) <= 40);
  const sumLines = data.lines.filter((l) => Number(l.code) >= 50);

  const mapLine = (l: { code: string; name_vi: string; amount: string }): CashFlowDisplayRow => ({
    code: l.code,
    name_vi: l.name_vi,
    note_ref: NOTE_CF_MAP[l.code],
    amount: l.amount,
    is_total: TOTAL_CF_CODES.has(l.code),
    account_hint: '111, 112 (Phương pháp trực tiếp)',
  });

  const filterDetail = (rows: CashFlowDisplayRow[]) =>
    hideZeroRows ? rows.filter((r) => r.is_total || !isZeroDecimal(r.amount)) : rows;

  const out: CashFlowDisplayRow[] = [];
  if (opLines.length > 0) {
    out.push({
      code: 'SEC-1',
      name_vi: 'I. Lưu chuyển tiền từ hoạt động kinh doanh',
      amount: '',
      is_section_header: true,
      is_total: true,
    });
    out.push(...filterDetail(opLines.map(mapLine)));
  }
  if (invLines.length > 0) {
    out.push({
      code: 'SEC-2',
      name_vi: 'II. Lưu chuyển tiền từ hoạt động đầu tư',
      amount: '',
      is_section_header: true,
      is_total: true,
    });
    out.push(...filterDetail(invLines.map(mapLine)));
  }
  if (finLines.length > 0) {
    out.push({
      code: 'SEC-3',
      name_vi: 'III. Lưu chuyển tiền từ hoạt động tài chính',
      amount: '',
      is_section_header: true,
      is_total: true,
    });
    out.push(...filterDetail(finLines.map(mapLine)));
  }
  out.push(...filterDetail(sumLines.map(mapLine)));
  return out;
}

export interface CashFlowTabProps {
  formLabel: string;
  data?: CashFlowStatementDto;
  isLoading: boolean;
  isError: boolean;
  error: unknown;
  hideZeroRows: boolean;
  negativeInParens: boolean;
  onJumpToNotes: () => void;
  onDrillDown: (row: CashFlowDisplayRow) => void;
}

export function CashFlowTab({
  formLabel,
  data,
  isLoading,
  isError,
  error,
  hideZeroRows,
  negativeInParens,
  onJumpToNotes,
  onDrillDown,
}: CashFlowTabProps) {
  if (isError) {
    return (
      <Alert
        type="error"
        showIcon
        style={{ marginBottom: 16 }}
        message={`Không tải được ${formLabel}: ${getErrorMessage(error)}`}
      />
    );
  }
  if (isLoading) return <Spin />;
  if (!data) {
    return <Typography.Text type="secondary">Chưa có dữ liệu Lưu chuyển tiền tệ.</Typography.Text>;
  }

  const rows = buildCashFlowRows(data, hideZeroRows);

  return (
    <Space direction="vertical" style={{ width: '100%' }} size="middle">
      <Alert
        type={data.is_reconciled ? 'success' : 'error'}
        showIcon
        message={
          data.is_reconciled
            ? `Đối chiếu tiền khớp: Tiền cuối kỳ (70) = ${formatReportAmount(data.closing_cash, negativeInParens)} đ`
            : `Cảnh báo lệch đối chiếu tiền: Cuối kỳ (70) = ${formatReportAmount(data.closing_cash, negativeInParens)} đ`
        }
        description={`Mẫu số ${formLabel} · Từ ${data.from_date} đến ${data.to_date}`}
      />
      <Space wrap>
        <Tag color="blue">HĐKD (20): {formatReportAmount(data.operating_cash_flow, negativeInParens)} đ</Tag>
        <Tag color="cyan">HĐĐT (30): {formatReportAmount(data.investing_cash_flow, negativeInParens)} đ</Tag>
        <Tag color="purple">HĐTC (40): {formatReportAmount(data.financing_cash_flow, negativeInParens)} đ</Tag>
        <Tag color={data.is_reconciled ? 'green' : 'red'}>
          Tiền cuối kỳ (70): {formatReportAmount(data.closing_cash, negativeInParens)} đ
        </Tag>
      </Space>
      <Table<CashFlowDisplayRow>
        rowKey="code"
        size="small"
        pagination={false}
        dataSource={rows}
        columns={[
          {
            title: 'Chỉ tiêu',
            dataIndex: 'name_vi',
            render: (name: string, r) => (
              <span
                style={{
                  paddingLeft: r.is_section_header || r.is_total ? 0 : 16,
                  fontWeight: r.is_total ? 600 : 400,
                }}
              >
                {name}
              </span>
            ),
          },
          {
            title: 'Mã số',
            dataIndex: 'code',
            width: 80,
            align: 'center' as const,
            render: (code: string, r) =>
              r.is_section_header ? null : (
                <span style={{ fontWeight: r.is_total ? 600 : 400 }}>{code}</span>
              ),
          },
          {
            title: 'Thuyết minh',
            dataIndex: 'note_ref',
            width: 110,
            align: 'center' as const,
            render: (noteRef?: string) =>
              noteRef ? (
                <Button type="link" size="small" onClick={onJumpToNotes}>
                  {noteRef}
                </Button>
              ) : null,
          },
          {
            title: 'Kỳ này (VND)',
            dataIndex: 'amount',
            width: 180,
            align: 'right' as const,
            render: (v: string, r) =>
              r.is_section_header ? null : (
                <Button
                  type="link"
                  size="small"
                  style={{
                    padding: 0,
                    fontVariantNumeric: 'tabular-nums',
                    fontWeight: r.is_total ? 600 : 400,
                  }}
                  onClick={() => onDrillDown(r)}
                >
                  {formatReportAmount(v, negativeInParens)}
                </Button>
              ),
          },
        ]}
      />
    </Space>
  );
}
