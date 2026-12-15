<script lang="ts">
  import { apiRequest, ApiClientError } from '../../api/client';
  import DataGrid from '../../components/DataGrid.svelte';

  interface Props {
    token: string | null;
    onError: (msg: string) => void;
  }
  let { token, onError }: Props = $props();

  interface CompanyRow {
    id: string;
    name: string;
    status: string;
  }

  let rows = $state<CompanyRow[]>([]);

  async function load() {
    if (!token) return;
    try {
      rows = await apiRequest<CompanyRow[]>('/api/v1/admin/companies', { token });
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Không thể tải danh sách công ty');
    }
  }

  $effect(() => {
    void token;
    void load();
  });
</script>

<div class="space-y-3">
  <DataGrid
    columns={[
      { key: 'id', label: 'MST' },
      { key: 'name', label: 'Tên doanh nghiệp' },
      { key: 'status', label: 'Trạng thái' },
    ]}
    rows={rows as unknown as Record<string, unknown>[]}
  />
</div>
