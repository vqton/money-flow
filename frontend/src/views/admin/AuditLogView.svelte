<script lang="ts">
  import { apiRequest, ApiClientError } from '../../api/client';
  import DataGrid from '../../components/DataGrid.svelte';

  interface Props {
    token: string | null;
    companyId: string;
    onError: (msg: string) => void;
  }
  let { token, companyId, onError }: Props = $props();

  let rows = $state<Record<string, unknown>[]>([]);

  async function load() {
    if (!token || !companyId) return;
    try {
      rows = await apiRequest<Record<string, unknown>[]>(`/api/v1/admin/audit-logs?company_id=${companyId}`, {
        token,
        companyId,
      });
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể tải nhật ký');
    }
  }

  $effect(() => {
    void token;
    void companyId;
    void load();
  });
</script>

<DataGrid
  columns={[
    { key: 'created_at', label: 'Thời gian' },
    { key: 'actor', label: 'Người thực hiện' },
    { key: 'action', label: 'Hành động' },
    { key: 'entity_type', label: 'Đối tượng' },
    { key: 'entity_id', label: 'Mã' },
  ]}
  {rows}
/>
