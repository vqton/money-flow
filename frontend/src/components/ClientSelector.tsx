import { Select } from 'antd';
import { useQueryClient } from '@tanstack/react-query';
import type { ClientCompany } from '../api/client';

export interface ClientSelectorProps {
  clients: ClientCompany[];
  activeCompanyId: string | null;
  loading?: boolean;
  onSwitch: (companyId: string) => Promise<void> | void;
}

export function ClientSelector({
  clients,
  activeCompanyId,
  loading,
  onSwitch,
}: ClientSelectorProps) {
  const queryClient = useQueryClient();

  const handleChange = async (companyId: string) => {
    await queryClient.cancelQueries();
    queryClient.clear();
    await onSwitch(companyId);
  };

  return (
    <Select
      aria-label="Chọn khách hàng"
      style={{ minWidth: 280 }}
      placeholder="Chọn khách hàng (MST)"
      value={activeCompanyId ?? undefined}
      loading={loading}
      showSearch
      optionFilterProp="label"
      onChange={(val) => void handleChange(val)}
      options={clients.map((c) => ({
        value: c.company_id,
        label: `${c.company_id} — ${c.legal_name}`,
      }))}
    />
  );
}
