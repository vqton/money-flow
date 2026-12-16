<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';

  interface Props {
    token: string | null;
    companyId: string;
    onStatus: (msg: string) => void;
    onError: (msg: string) => void;
  }
  let { token, companyId, onStatus, onError }: Props = $props();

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

<section style="display: flex; flex-direction: column; gap: 0.75rem; max-width: 520px;">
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
