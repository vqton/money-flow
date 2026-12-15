import { render, screen, fireEvent } from '@testing-library/svelte';
import { describe, it, expect, vi, beforeEach } from 'vitest';
import MasterDataView from './MasterDataView.svelte';

describe('MasterDataView', () => {
  beforeEach(() => {
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue({
        ok: true,
        status: 200,
        json: async () => [],
      }),
    );
  });

  it('switches from hub to detail view when clicking a category card', async () => {
    render(MasterDataView, {
      props: { token: 'test-token', companyId: '0312345678' },
    });
    const card = screen.getByText('1. Khách hàng (AR - 131)');
    await fireEvent.click(card);
    expect(screen.getByText('Quay lại Danh mục')).toBeTruthy();
  });
});
