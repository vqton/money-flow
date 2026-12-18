import { Select, Space } from 'antd';
import { StatusBadge } from './StatusBadge';

export interface AccountingPeriodOption {
  period_code: string;
  is_closed: boolean;
}

export interface PeriodSelectorProps {
  periods: AccountingPeriodOption[];
  activePeriod: string;
  onChange: (periodCode: string) => void;
}

export function PeriodSelector({
  periods,
  activePeriod,
  onChange,
}: PeriodSelectorProps) {
  const current = periods.find((p) => p.period_code === activePeriod);

  return (
    <Space size="small">
      <Select
        aria-label="Kỳ kế toán"
        style={{ width: 130 }}
        value={activePeriod}
        onChange={onChange}
        options={periods.map((p) => ({
          value: p.period_code,
          label: `Kỳ ${p.period_code}`,
        }))}
      />
      {current && <StatusBadge status={current.is_closed ? 'CLOSED' : 'OPEN'} />}
    </Space>
  );
}
