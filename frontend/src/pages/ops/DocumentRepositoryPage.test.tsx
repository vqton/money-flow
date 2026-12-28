import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { DocumentRepositoryPage } from './DocumentRepositoryPage';

const useQueryMock = vi.fn();
vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => useQueryMock(opts),
  useMutation: () => ({ mutate: vi.fn(), isPending: false }),
  useQueryClient: () => ({ invalidateQueries: vi.fn() }),
}));

describe('DocumentRepositoryPage', () => {
  it('renders error Alert without fallback', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('DOC_LOAD_FAILED'),
      data: undefined,
    });
    const html = renderToStaticMarkup(<DocumentRepositoryPage />);
    expect(html).toContain('DOC_LOAD_FAILED');
  });

  it('renders uploaded document row with download action', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: false,
      data: [
        {
          id: 5,
          doc_type: 'INVOICE',
          file_name: 'hoa-don-001.pdf',
          sha256_hex: 'a'.repeat(64),
          linked_voucher_id: 12,
          content_type: 'application/pdf',
          byte_size: 2048,
          has_file: true,
        },
      ],
    });
    const html = renderToStaticMarkup(<DocumentRepositoryPage />);
    expect(html).toContain('hoa-don-001.pdf');
    expect(html).toContain('Tải xuống');
  });
});
