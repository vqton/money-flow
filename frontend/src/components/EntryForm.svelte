<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    error?: string;
    submitting?: boolean;
    submitLabel?: string;
    onSubmit: () => void;
    onCancel?: () => void;
    children: Snippet;
  }

  let {
    title,
    error = '',
    submitting = false,
    submitLabel = 'Lưu',
    onSubmit,
    onCancel,
    children,
  }: Props = $props();
</script>

<form
  class="erp-card space-y-4"
  onsubmit={(e) => {
    e.preventDefault();
    onSubmit();
  }}
>
  <h3 class="text-base font-semibold text-slate-900 m-0">{title}</h3>

  {#if error}
    <div role="alert" class="rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-700">
      {error}
    </div>
  {/if}

  <div class="grid grid-cols-1 md:grid-cols-2 gap-3.5">
    {@render children()}
  </div>

  <div class="pt-3 border-t border-slate-200 flex justify-end gap-2">
    {#if onCancel}
      <button type="button" onclick={onCancel} class="erp-btn-secondary">Hủy</button>
    {/if}
    <button type="submit" disabled={submitting} class="erp-btn-primary">{submitLabel}</button>
  </div>
</form>
