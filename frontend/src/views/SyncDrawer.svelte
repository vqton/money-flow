<script lang="ts">
  import { t } from '../lib/i18n.svelte';

  export interface SyncItem {
    id: string;
    label: string;
    status: 'pending' | 'conflict' | 'failed';
    error?: string;
  }

  interface Props {
    open: boolean;
    items: SyncItem[];
    onClose: () => void;
    onRetryAll: () => void;
    onDiscard: (id: string) => void;
  }

  let { open, items, onClose, onRetryAll, onDiscard }: Props = $props();
</script>

{#if open}
  <aside style="position: fixed; top: 0; right: 0; width: 340px; height: 100vh; background: #ffffff; border-left: 1px solid #cbd5e1; padding: 1rem; box-shadow: -4px 0 12px rgba(0,0,0,0.08); z-index: 50; overflow-y: auto;">
    <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.75rem;">
      <h3 style="margin: 0;">{t('syncQueue')} ({items.length})</h3>
      <button onclick={onClose}>&times;</button>
    </div>

    {#if items.length === 0}
      <p style="color: #64748b;">{t('noPendingSync')}</p>
    {:else}
      <button onclick={onRetryAll} style="margin-bottom: 0.75rem;">{t('retryAll')}</button>
      <ul style="list-style: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 0.5rem;">
        {#each items as item}
          <li style="border: 1px solid #e2e8f0; border-radius: 4px; padding: 0.5rem;">
            <div><strong>{item.label}</strong> ({item.status})</div>
            {#if item.error}
              <div style="color: #b91c1c; font-size: 0.85rem;">{item.error}</div>
            {/if}
            <button onclick={() => onDiscard(item.id)} style="margin-top: 0.25rem; font-size: 0.8rem;">{t('discard')}</button>
          </li>
        {/each}
      </ul>
    {/if}
  </aside>
{/if}
