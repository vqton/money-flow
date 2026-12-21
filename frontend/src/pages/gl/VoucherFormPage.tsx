import { useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Space, Table, Typography, message } from 'antd';
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { glApi, type PeriodDto } from '../../api/client';

const MAX_FRACTION_DIGITS = 4;
const MAX_INTEGER_DIGITS = 14;
const MAX_SCALED_AMOUNT = 99_999_999_999_999_9999n; // NUMERIC(18,4) max: 14 integer + 4 fraction digits

export interface VoucherLineInput {
  key: string;
  accountCode: string;
  debit: string;
  credit: string;
}

/**
 * Parses a non-negative decimal string strictly into scaled `BigInt` (scale = 4, `NUMERIC(18,4)`).
 * Rejects scientific notation, negative signs, >4 fractional digits, >14 integer digits, or empty strings.
 */
export function parseDecimalScaled(raw: string): bigint | null {
  const trimmed = raw.trim();
  if (!/^\d+(\.\d+)?$/.test(trimmed)) {
    return null;
  }
  const [intPartRaw, fracPart = ''] = trimmed.split('.');
  if (fracPart.length > MAX_FRACTION_DIGITS) {
    return null;
  }
  const intPart = intPartRaw.replace(/^0+(?=\d)/, '');
  if (intPart.length > MAX_INTEGER_DIGITS) {
    return null;
  }
  const paddedFrac = fracPart.padEnd(MAX_FRACTION_DIGITS, '0');
  const scaled = BigInt(`${intPart}${paddedFrac}`);
  return scaled <= MAX_SCALED_AMOUNT ? scaled : null;
}

/** Formats a scaled `BigInt` (scale = 4) into a readable Vietnamese decimal string without float conversion. */
export function formatScaledDecimal(scaled: bigint): string {
  const intVal = scaled / 10_000n;
  const fracVal = scaled % 10_000n;
  const intFormatted = intVal.toString().replace(/\B(?=(\d{3})+(?!\d))/g, '.');
  if (fracVal === 0n) {
    return intFormatted;
  }
  const fracTrimmed = fracVal.toString().padStart(4, '0').replace(/0+$/, '');
  return `${intFormatted},${fracTrimmed}`;
}

export function resolvePostingPeriodStatus(
  postingDate: string,
  periods: PeriodDto[],
): { state: 'OPEN' | 'CLOSED' | 'UNMATCHED' | 'INVALID_DATE'; periodCode?: string } {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(postingDate)) {
    return { state: 'INVALID_DATE' };
  }
  const matched = periods.find(
    (p) => postingDate >= p.start_date && postingDate <= p.end_date,
  );
  if (!matched) {
    return { state: 'UNMATCHED' };
  }
  return {
    state: matched.is_closed ? 'CLOSED' : 'OPEN',
    periodCode: matched.period_code,
  };
}

export function validateVoucherLines(lines: VoucherLineInput[]): {
  valid: boolean;
  totalDebit: string;
  totalCredit: string;
  error?: string;
} {
  if (lines.length < 2) {
    return { valid: false, totalDebit: '0', totalCredit: '0', error: 'Chứng từ phải có ít nhất 2 dòng Nợ/Có.' };
  }
  let sumDebit = 0n;
  let sumCredit = 0n;
  for (const line of lines) {
    if (!line.accountCode.trim()) {
      return { valid: false, totalDebit: '0', totalCredit: '0', error: 'Mỗi dòng phải có Số TK.' };
    }
    const d = parseDecimalScaled(line.debit);
    const c = parseDecimalScaled(line.credit);
    if (d === null || c === null) {
      return {
        valid: false,
        totalDebit: '0',
        totalCredit: '0',
        error: 'Số tiền không hợp lệ (chỉ nhập số >= 0, tối đa 14 chữ số nguyên và 4 chữ số thập phân).',
      };
    }
    if ((d === 0n && c === 0n) || (d > 0n && c > 0n)) {
      return { valid: false, totalDebit: '0', totalCredit: '0', error: 'Mỗi dòng chỉ ghi Nợ hoặc Có (> 0).' };
    }
    sumDebit += d;
    sumCredit += c;
    if (sumDebit > MAX_SCALED_AMOUNT || sumCredit > MAX_SCALED_AMOUNT) {
      return {
        valid: false,
        totalDebit: formatScaledDecimal(sumDebit),
        totalCredit: formatScaledDecimal(sumCredit),
        error: 'Tổng số tiền vượt quá giới hạn NUMERIC(18,4).',
      };
    }
  }
  const totalDebit = formatScaledDecimal(sumDebit);
  const totalCredit = formatScaledDecimal(sumCredit);
  if (sumDebit <= 0n || sumDebit !== sumCredit) {
    return { valid: false, totalDebit, totalCredit, error: 'Tổng Nợ phải bằng Tổng Có và > 0.' };
  }
  return { valid: true, totalDebit, totalCredit };
}

export interface VoucherFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export function VoucherFormPage({ periods = [], onCancel, onSaved }: VoucherFormPageProps) {
  const queryClient = useQueryClient();
  const [idempotencyKey, setIdempotencyKey] = useState(() => crypto.randomUUID());
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [description, setDescription] = useState('');
  const [lines, setLines] = useState<VoucherLineInput[]>([
    { key: '1', accountCode: '642', debit: '2000000', credit: '0' },
    { key: '2', accountCode: '1111', debit: '0', credit: '2000000' },
  ]);

  const saveMutation = useMutation({
    mutationFn: () =>
      glApi.createVoucher({
        posting_date: postingDate,
        description,
        idempotency_key: idempotencyKey,
        lines: lines.map((l) => ({
          account_code: l.accountCode.trim(),
          debit: l.debit.trim(),
          credit: l.credit.trim(),
        })),
      }),
    onSuccess: async () => {
      setIdempotencyKey(crypto.randomUUID());
      await queryClient.invalidateQueries({ queryKey: ['gl', 'vouchers'] });
      void message.success('Đã ghi sổ chứng từ');
      onSaved();
    },
    onError: (err: Error) => {
      void message.error(err.message);
    },
  });

  const validation = validateVoucherLines(lines);
  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const isPeriodBlocked = periodStatus.state === 'CLOSED';

  const updateLine = (key: string, field: keyof VoucherLineInput, value: string) => {
    setLines((prev) => prev.map((l) => (l.key === key ? { ...l, [field]: value } : l)));
  };

  const addLine = () => {
    setLines((prev) => [
      ...prev,
      { key: crypto.randomUUID(), accountCode: '', debit: '0', credit: '0' },
    ]);
  };

  const removeLine = (key: string) => {
    setLines((prev) => prev.filter((l) => l.key !== key));
  };

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Lập Chứng từ Kế toán</Typography.Title>}
      extra={
        <Space>
          <Button onClick={onCancel}>Quay lại</Button>
          <Button
            type="primary"
            disabled={!validation.valid || isPeriodBlocked || periodStatus.state !== 'OPEN'}
            loading={saveMutation.isPending}
            onClick={() => saveMutation.mutate()}
          >
            Ghi sổ
          </Button>
        </Space>
      }
    >
      {periodStatus.state === 'CLOSED' && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Kỳ kế toán ${periodStatus.periodCode ?? ''} đã khóa — không thể ghi sổ chứng từ cho ngày ${postingDate}.`}
        />
      )}
      {periodStatus.state === 'UNMATCHED' && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không có kỳ kế toán nào bao phủ ngày hạch toán ${postingDate}.`}
        />
      )}
      {periodStatus.state === 'INVALID_DATE' && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message="Ngày hạch toán không hợp lệ (định dạng YYYY-MM-DD)."
        />
      )}

      <Form layout="inline" style={{ marginBottom: 16 }}>
        <Form.Item label="Ngày HT">
          <Input type="date" value={postingDate} onChange={(e) => setPostingDate(e.target.value)} />
        </Form.Item>
        <Form.Item label="Diễn giải">
          <Input
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder="Nội dung chứng từ..."
            style={{ width: 320 }}
          />
        </Form.Item>
      </Form>

      <Table
        rowKey="key"
        dataSource={lines}
        pagination={false}
        columns={[
          {
            title: 'Số TK',
            dataIndex: 'accountCode',
            width: 140,
            render: (v: string, r) => (
              <Input value={v} onChange={(e) => updateLine(r.key, 'accountCode', e.target.value)} />
            ),
          },
          {
            title: 'Nợ (VND)',
            dataIndex: 'debit',
            width: 200,
            render: (v: string, r) => (
              <InputNumber<string>
                stringMode
                min="0"
                value={v}
                style={{ width: '100%' }}
                onChange={(val) => updateLine(r.key, 'debit', val ?? '')}
              />
            ),
          },
          {
            title: 'Có (VND)',
            dataIndex: 'credit',
            width: 200,
            render: (v: string, r) => (
              <InputNumber<string>
                stringMode
                min="0"
                value={v}
                style={{ width: '100%' }}
                onChange={(val) => updateLine(r.key, 'credit', val ?? '')}
              />
            ),
          },
          {
            title: '',
            width: 60,
            render: (_, r) => (
              <Button type="text" danger icon={<DeleteOutlined />} onClick={() => removeLine(r.key)} />
            ),
          },
        ]}
      />

      <div style={{ marginTop: 12, display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <Button icon={<PlusOutlined />} onClick={addLine}>
          Thêm dòng
        </Button>
        <Typography.Text strong>
          Tổng Nợ: {validation.totalDebit} đ | Tổng Có: {validation.totalCredit} đ
        </Typography.Text>
      </div>

      {!validation.valid && validation.error && (
        <Alert type="warning" showIcon style={{ marginTop: 12 }} message={validation.error} />
      )}
    </Card>
  );
}
