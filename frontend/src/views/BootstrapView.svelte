<script lang="ts">
  import { apiRequest, ApiClientError } from '../api/client';
  import { t } from '../lib/i18n.svelte';

  interface Props {
    onBootstrapped: (username: string) => void;
    onSwitchToLogin: () => void;
  }

  let { onBootstrapped, onSwitchToLogin }: Props = $props();

  let adminUser = $state('admin');
  let adminPass = $state('');
  let confirmPass = $state('');
  let err = $state('');

  async function createAdmin() {
    err = '';
    if (!adminUser.trim() || adminPass.length < 6) {
      err = 'Tên đăng nhập bắt buộc và mật khẩu tối thiểu 6 ký tự.';
      return;
    }
    if (adminPass !== confirmPass) {
      err = 'Mật khẩu xác nhận không khớp.';
      return;
    }
    try {
      await apiRequest('/api/v1/auth/bootstrap', {
        method: 'POST',
        body: { username: adminUser.trim(), password: adminPass },
      });
    } catch (e) {
      if (e instanceof ApiClientError && e.status !== 409) {
        err = `${e.body.code}: ${e.body.message}`;
        return;
      }
    }
    localStorage.setItem('mf_bootstrapped', '1');
    onBootstrapped(adminUser.trim());
  }
</script>

<section class="max-w-md mx-auto mt-14 bg-white border border-[#e2e8f0] border-t-4 border-t-[#4f46e5] rounded-xl p-6 shadow-sm">
  <h2 class="text-lg font-semibold text-[#0f172a] mt-0 mb-1">Khởi tạo hệ thống (Day-0)</h2>
  <p class="text-xs text-[#64748b] mb-5">Tạo tài khoản Quản trị hệ thống đầu tiên</p>

  {#if err}
    <div role="alert" class="mb-3 rounded-lg bg-red-50 border border-red-200 px-3 py-2 text-sm text-red-700">{err}</div>
  {/if}

  <div class="flex flex-col gap-3">
    <label class="flex flex-col gap-1 text-sm font-medium text-slate-700">
      {t('username')}
      <input class="rounded-lg border border-slate-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-600" placeholder={t('username')} bind:value={adminUser} />
    </label>
    <label class="flex flex-col gap-1 text-sm font-medium text-slate-700">
      {t('password')}
      <input class="rounded-lg border border-slate-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-600" type="password" placeholder={t('password')} bind:value={adminPass} />
    </label>
    <label class="flex flex-col gap-1 text-sm font-medium text-slate-700">
      Xác nhận mật khẩu
      <input class="rounded-lg border border-slate-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-600" type="password" placeholder="Nhập lại mật khẩu" bind:value={confirmPass} />
    </label>
    <button onclick={createAdmin} class="mt-2 w-full rounded-lg bg-[#4f46e5] px-4 py-2 text-sm font-semibold text-white hover:bg-[#4338ca] transition cursor-pointer">
      Tạo Quản trị viên &amp; Tiếp tục
    </button>
    <button onclick={onSwitchToLogin} class="text-sm text-blue-600 hover:underline bg-transparent border-none cursor-pointer py-1">
      Đã khởi tạo? {t('login')}
    </button>
  </div>
</section>
