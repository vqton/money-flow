<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import type { CompanyOption } from '../lib/session.svelte';

  interface Props {
    token: string | null;
    companyId: string;
    companies?: CompanyOption[];
    canAdmin?: boolean;
    onSelectCompany?: (id: string) => void;
    onOpenAdmin?: () => void;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let {
    token,
    companyId,
    companies = [],
    canAdmin = false,
    onSelectCompany,
    onOpenAdmin,
    onStatus,
    onError,
  }: Props = $props();

  interface PracticeTask {
    id: number;
    title: string;
    aml_flagged: boolean;
    status: string;
  }

  let title = $state('');
  let amlFlagged = $state(false);
  let tasks = $state<PracticeTask[]>([]);

  async function createTask() {
    if (!companyId) return;
    onError('');
    try {
      const res = await apiRequest<PracticeTask>(
        `/api/v1/companies/${companyId}/practice/tasks`,
        {
          method: 'POST',
          token,
          companyId,
          body: JSON.stringify({
            title,
            aml_flagged: amlFlagged,
          }),
        },
      );
      onStatus(`Task #${res.id} created (AML: ${res.aml_flagged})`);
      title = '';
      amlFlagged = false;
      await loadTasks();
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Create practice task failed');
    }
  }

  async function loadTasks() {
    if (!companyId) return;
    onError('');
    try {
      tasks = await apiRequest<PracticeTask[]>(
        `/api/v1/companies/${companyId}/practice/tasks`,
        { token, companyId },
      );
      onStatus(`Loaded ${tasks.length} practice task(s)`);
    } catch (e) {
      onError(e instanceof ApiClientError ? `${e.body.code}: ${e.body.message}` : 'Load practice tasks failed');
    }
  }
</script>

<section style="display: flex; flex-direction: column; gap: 1rem; max-width: 720px;">
  <div style="border: 1px solid #e2e8f0; border-radius: 0.75rem; padding: 1rem; background: #fff;">
    <h3 style="margin: 0 0 0.5rem 0;">Khách hàng được phân công</h3>
    {#if companies.length === 0}
      <p style="margin: 0 0 0.5rem 0; color: #64748b; font-size: 0.875rem;">
        Chưa được phân công khách hàng nào.
      </p>
      {#if canAdmin && onOpenAdmin}
        <button onclick={onOpenAdmin}>Quản trị Công ty</button>
      {:else}
        <p style="margin: 0; color: #64748b; font-size: 0.8rem;">
          Liên hệ Quản trị viên để được phân công khách hàng.
        </p>
      {/if}
    {:else}
      <table style="width: 100%; border-collapse: collapse; font-size: 0.875rem;">
        <thead>
          <tr style="text-align: left; border-bottom: 1px solid #e2e8f0;">
            <th style="padding: 0.4rem;">MST</th>
            <th style="padding: 0.4rem;">Tên đơn vị</th>
            <th style="padding: 0.4rem;">Chế độ</th>
            <th style="padding: 0.4rem;"></th>
          </tr>
        </thead>
        <tbody>
          {#each companies as c (c.id)}
            <tr style="border-bottom: 1px solid #f1f5f9;">
              <td style="padding: 0.4rem; font-family: monospace;">{c.id}</td>
              <td style="padding: 0.4rem;">{c.name}</td>
              <td style="padding: 0.4rem;">{c.regime ?? 'TT99'}</td>
              <td style="padding: 0.4rem; text-align: right;">
                {#if onSelectCompany}
                  <button onclick={() => onSelectCompany(c.id)}>
                    {c.id === companyId ? 'Đang mở' : 'Mở sổ'}
                  </button>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </div>

  <h3>Quản lý Công việc &amp; AML</h3>

  <div style="display: flex; flex-direction: column; gap: 0.4rem;">
    <input placeholder="Tiêu đề công việc" bind:value={title} />
    <label>
      <input type="checkbox" bind:checked={amlFlagged} />
      Cảnh báo AML
    </label>
    <div style="display: flex; gap: 0.5rem;">
      <button onclick={createTask}>Tạo công việc</button>
      <button onclick={loadTasks}>Tải lại danh sách</button>
    </div>
  </div>

  {#if tasks.length > 0}
    <ul>
      {#each tasks as task (task.id)}
        <li>
          #{task.id} {task.title} [{task.status}]{task.aml_flagged ? ' [AML FLAGGED]' : ''}
        </li>
      {/each}
    </ul>
  {/if}
</section>
