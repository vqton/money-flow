<script lang="ts">
  import { formatVnd } from '../lib/format';

  export interface GridColumn {
    key: string;
    label: string;
    align?: 'left' | 'right';
  }

  interface Props {
    columns: GridColumn[];
    rows: Record<string, unknown>[];
    searchable?: boolean;
    emptyText?: string;
  }

  let { columns, rows, searchable = true, emptyText = 'Không có dữ liệu.' }: Props = $props();
  let query = $state('');
  let sortKey = $state<string | null>(null);
  let sortDir = $state<'asc' | 'desc'>('asc');

  function toggleSort(key: string) {
    if (sortKey === key) {
      sortDir = sortDir === 'asc' ? 'desc' : 'asc';
    } else {
      sortKey = key;
      sortDir = 'asc';
    }
  }

  let filtered = $derived(
    !query.trim()
      ? rows
      : rows.filter((r) =>
          columns.some((c) => String(r[c.key] ?? '').toLowerCase().includes(query.trim().toLowerCase())),
        ),
  );

  let sorted = $derived(
    !sortKey
      ? filtered
      : [...filtered].sort((a, b) => {
          const av = String(a[sortKey!] ?? '');
          const bv = String(b[sortKey!] ?? '');
          const cmp = av.localeCompare(bv, undefined, { numeric: true });
          return sortDir === 'asc' ? cmp : -cmp;
        }),
  );
</script>

<div class="space-y-2">
  {#if searchable}
    <div class="flex justify-end">
      <input class="erp-input w-64" placeholder="Tìm kiếm..." bind:value={query} />
    </div>
  {/if}

  <div class="overflow-x-auto rounded-lg border border-slate-200">
    <table class="erp-table">
      <thead>
        <tr>
          {#each columns as col}
            <th
              class="{col.align === 'right' ? 'text-right' : 'text-left'} cursor-pointer select-none hover:bg-slate-100"
              onclick={() => toggleSort(col.key)}
            >
              {col.label}
              {#if sortKey === col.key}
                <span class="ml-1 text-indigo-600">{sortDir === 'asc' ? '▲' : '▼'}</span>
              {/if}
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#if sorted.length === 0}
          <tr>
            <td colspan={columns.length} class="text-center text-slate-500 py-6">{emptyText}</td>
          </tr>
        {:else}
          {#each sorted as row}
            <tr>
              {#each columns as col}
                <td class={col.align === 'right' ? 'text-right' : 'text-left'}>
                  {col.align === 'right' ? formatVnd(row[col.key]) : (row[col.key] ?? '')}
                </td>
              {/each}
            </tr>
          {/each}
        {/if}
      </tbody>
    </table>
  </div>
</div>
