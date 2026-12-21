import { Tag } from 'antd';
import {
  CheckCircleOutlined,
  ClockCircleOutlined,
  LockOutlined,
  StopOutlined,
  UnlockOutlined,
} from '@ant-design/icons';

export type StatusKind =
  | 'ACTIVE'
  | 'ONBOARDING'
  | 'SUSPENDED'
  | 'OPEN'
  | 'CLOSED'
  | 'DRAFT'
  | 'POSTED'
  | 'REVERSED'
  | 'VOIDED';

const STATUS_MAP: Record<
  StatusKind,
  { color: string; label: string; icon: React.ReactNode }
> = {
  ACTIVE: { color: 'success', label: 'Đang hoạt động', icon: <CheckCircleOutlined /> },
  ONBOARDING: { color: 'processing', label: 'Chờ hoàn tất', icon: <ClockCircleOutlined /> },
  SUSPENDED: { color: 'error', label: 'Tạm ngưng', icon: <StopOutlined /> },
  OPEN: { color: 'success', label: 'Đang mở', icon: <UnlockOutlined /> },
  CLOSED: { color: 'error', label: 'Đã khóa', icon: <LockOutlined /> },
  DRAFT: { color: 'default', label: 'Nháp', icon: <ClockCircleOutlined /> },
  POSTED: { color: 'success', label: 'Đã ghi sổ', icon: <CheckCircleOutlined /> },
  REVERSED: { color: 'warning', label: 'Đã đảo', icon: <StopOutlined /> },
  VOIDED: { color: 'error', label: 'Đã hủy (Void)', icon: <StopOutlined /> },
};

export function StatusBadge({ status }: { status: StatusKind }) {
  const cfg = STATUS_MAP[status];
  return (
    <Tag color={cfg.color} icon={cfg.icon}>
      {cfg.label}
    </Tag>
  );
}
