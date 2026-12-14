<script lang="ts">
  let online = $state(typeof navigator !== 'undefined' ? navigator.onLine : true);
</script>

<main style="font-family: system-ui, sans-serif; padding: 1.5rem;">
  <header style="display: flex; justify-content: space-between; align-items: center; border-bottom: 1px solid #e2e8f0; padding-bottom: 0.75rem;">
    <strong>money-flow</strong>
    <span>{online ? 'ONLINE' : 'OFFLINE'}</span>
  </header>
  <p style="margin-top: 1rem; color: #475569;">
    Audit-grade double-entry accounting PWA (Svelte 5 + Vite + idb).
  </p>
</main>
