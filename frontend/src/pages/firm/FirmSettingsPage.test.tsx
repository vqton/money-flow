import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { FirmSettingsPage } from './FirmSettingsPage';

const useQueryMock = vi.fn();

vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => useQueryMock(opts),
  useMutation: () => ({ mutate: vi.fn(), isPending: false }),
  useQueryClient: () => ({ invalidateQueries: vi.fn() }),
}));

describe('FirmSettingsPage', () => {
  it('renders loading state', () => {
    useQueryMock.mockReturnValue({ isLoading: true, isError: false, data: undefined });
    const html = renderToStaticMarkup(<FirmSettingsPage />);
    expect(html).toContain('ant-spin');
  });

  it('renders error Alert without fallback', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('SETTINGS_LOAD_FAILED'),
      data: undefined,
    });
    const html = renderToStaticMarkup(<FirmSettingsPage />);
    expect(html).toContain('SETTINGS_LOAD_FAILED');
  });

  it('renders settings form and RBAC / Policy tabs', () => {
    useQueryMock.mockImplementation((opts: { queryKey: string[] }) => {
      if (opts.queryKey[1] === 'settings') {
        return {
          isLoading: false,
          isError: false,
          data: {
            firm_name: 'Văn phòng Kế toán Minh Tâm',
            backup_dir: './backups',
            default_regime: 'TT99_2025',
          },
        };
      }
      return { isLoading: false, isError: false, data: [] };
    });

    const html = renderToStaticMarkup(<FirmSettingsPage />);
    expect(html).toContain('Thông tin Văn phòng');
    expect(html).toContain('Nhân sự &amp; Phân quyền');
    expect(html).toContain('Chính sách Thuế &amp; Tham số Pháp định');
  });
});
