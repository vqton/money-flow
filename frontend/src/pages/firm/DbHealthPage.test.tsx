import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { DbHealthPage } from './DbHealthPage';

const useMutationMock = vi.fn<
  () => {
    mutate: ReturnType<typeof vi.fn>;
    isPending: boolean;
    isError: boolean;
    error: Error | null;
    data: unknown;
  }
>(() => ({
  mutate: vi.fn(),
  isPending: false,
  isError: false,
  error: null,
  data: undefined,
}));

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useMutation: () => useMutationMock(),
  };
});

describe('DbHealthPage client backup & restore', () => {
  it('blocks non-admin users from backup and restore controls', () => {
    const html = renderToStaticMarkup(<DbHealthPage isSystemAdmin={false} activeCompanyId="0109998888" />);
    expect(html).toContain('Quản trị viên hệ thống');
    expect(html).not.toContain('Sao lưu dữ liệu khách hàng');
    expect(html).not.toContain('Khôi phục từ bản sao lưu');
  });

  it('renders export, SHA-256 verify, and restore controls for system admin', () => {
    const html = renderToStaticMarkup(<DbHealthPage isSystemAdmin={true} activeCompanyId="0109998888" />);
    expect(html).toContain('0109998888');
    expect(html).toContain('Sao lưu dữ liệu khách hàng');
    expect(html).toContain('Kiểm tra toàn vẹn SHA-256');
    expect(html).toContain('Khôi phục từ bản sao lưu');
  });

  it('renders error Alert when backup or restore mutation fails', () => {
    useMutationMock.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: true,
      error: new Error('BACKUP_CHECKSUM_MISMATCH'),
      data: undefined,
    });
    const html = renderToStaticMarkup(<DbHealthPage isSystemAdmin={true} activeCompanyId="0109998888" />);
    expect(html).toContain('BACKUP_CHECKSUM_MISMATCH');
  });
});
