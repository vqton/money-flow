import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import { UomTab } from './UomTab';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useQuery: vi.fn(),
    useMutation: vi.fn(),
    useQueryClient: () => ({ invalidateQueries: vi.fn() }),
  };
});

const mockedUseQuery = vi.mocked(useQuery);
const mockedUseMutation = vi.mocked(useMutation);

describe('UomTab behavioral states', () => {
  it('renders loading state', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: true,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<UomTab />);
    expect(html).toContain('ant-spin');
  });

  it('renders active and inactive UOMs with Sửa and Ngừng sử dụng actions', () => {
    mockedUseQuery.mockReturnValue({
      data: [
        { id: 1, code: 'CAI', name: 'Cái', is_active: true },
        { id: 2, code: 'THUNG', name: 'Thùng', is_active: false },
      ],
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<UomTab />);
    expect(html).toContain('CAI');
    expect(html).toContain('Đang sử dụng');
    expect(html).toContain('Ngừng sử dụng');
    expect(html).toContain('Kích hoạt lại');
    expect(html).toContain('Sửa');
  });

  it('renders error alert without fallback on query failure', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('UOM_ERR'),
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<UomTab />);
    expect(html).toContain('UOM_ERR');
  });
});
