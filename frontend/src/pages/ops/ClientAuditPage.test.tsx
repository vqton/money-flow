import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { ClientAuditPage } from './ClientAuditPage';

const mockUseQuery = vi.fn();

vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => mockUseQuery(opts),
}));

describe('ClientAuditPage', () => {
  it('renders recorded audit log rows', () => {
    mockUseQuery.mockReturnValue({
      isLoading: false,
      isError: false,
      data: [
        {
          id: 10,
          actor_user_id: 1,
          actor_username: 'admin_dev',
          action: 'POST_VOUCHER',
          entity_type: 'voucher',
          entity_id: '55',
          details: { voucher_number: 'JV-202609-000001' },
          created_at: '2026-09-01T10:00:00Z',
        },
      ],
    });
    const html = renderToStaticMarkup(<ClientAuditPage />);
    expect(html).toContain('admin_dev');
    expect(html).toContain('POST_VOUCHER');
    expect(html).toContain('voucher #55');
  });

  it('renders error alert on audit query failure', () => {
    mockUseQuery.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('Audit failed'),
    });
    const html = renderToStaticMarkup(<ClientAuditPage />);
    expect(html).toContain('Không tải được nhật ký thao tác');
  });
});
