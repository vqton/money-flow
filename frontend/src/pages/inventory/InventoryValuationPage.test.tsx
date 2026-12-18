import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useQuery } from '@tanstack/react-query';
import { InventoryValuationPage } from './InventoryValuationPage';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useQuery: vi.fn(),
  };
});

const mockedUseQuery = vi.mocked(useQuery);

describe('InventoryValuationPage behavioral states', () => {
  it('renders loading state and policy warning', () => {
    mockedUseQuery.mockReturnValue({
      data: [],
      isLoading: true,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<InventoryValuationPage />);
    expect(html).toContain('Chính sách tính giá xuất kho (Bình quân gia quyền) chưa được phê duyệt');
    expect(html).toContain('ant-spin');
  });

  it('renders API movement rows without fake monetary valuation', () => {
    mockedUseQuery.mockReturnValue({
      data: [{ id: '1', date: '2026-12-18', doc_no: 'PNK-0001', kind: 'IN', warehouse: 'KHO-TONG', status: 'POSTED' }],
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<InventoryValuationPage />);
    expect(html).toContain('PNK-0001');
    expect(html).toContain('KHO-TONG');
    expect(html).not.toContain('550.000');
    expect(html).not.toContain('11.000');
  });

  it('renders empty state when server returns no movements', () => {
    mockedUseQuery.mockReturnValue({
      data: [],
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<InventoryValuationPage />);
    expect(html).toContain('Chưa có phát sinh nhập/xuất kho trong kỳ.');
  });

  it('renders error alert when API fails', () => {
    mockedUseQuery.mockReturnValue({
      data: [],
      isLoading: false,
      isError: true,
      error: new Error('500 Internal Server Error'),
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<InventoryValuationPage />);
    expect(html).toContain('Không tải được dữ liệu kho: 500 Internal Server Error');
  });
});
