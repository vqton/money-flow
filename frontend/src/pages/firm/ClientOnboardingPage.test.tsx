import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { ClientOnboardingPage } from './ClientOnboardingPage';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useMutation: () => ({ mutate: vi.fn(), isPending: false }),
  };
});

describe('ClientOnboardingPage honest registration UX', () => {
  it('displays pending provisioning wording and does not claim activation prematurely', () => {
    const qc = new QueryClient();
    const html = renderToStaticMarkup(
      <QueryClientProvider client={qc}>
        <ClientOnboardingPage onCancel={() => {}} onComplete={() => {}} />
      </QueryClientProvider>,
    );
    expect(html).toContain('Đăng ký hồ sơ');
    expect(html).toContain('Chờ xử lý');
    expect(html).not.toContain('Hoàn tất &amp; Kích hoạt');
  });
});
