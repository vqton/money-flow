import { render, screen, fireEvent } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import PracticeView from './PracticeView.svelte';

describe('PracticeView', () => {
  it('renders empty state and admin shortcut when no companies assigned', async () => {
    const onOpenAdmin = vi.fn();
    render(PracticeView, {
      props: {
        token: 'tok',
        companyId: '',
        companies: [],
        canAdmin: true,
        onOpenAdmin,
        onStatus: vi.fn(),
        onError: vi.fn(),
      },
    });

    expect(screen.getByText('Chưa được phân công khách hàng nào.')).toBeTruthy();
    const btn = screen.getByText('Quản trị Công ty');
    await fireEvent.click(btn);
    expect(onOpenAdmin).toHaveBeenCalledOnce();
  });

  it('renders assigned clients and calls onSelectCompany', async () => {
    const onSelectCompany = vi.fn();
    render(PracticeView, {
      props: {
        token: 'tok',
        companyId: '0101234567',
        companies: [
          { id: '0101234567', name: 'Công ty A', regime: 'TT99' },
          { id: '0209876543', name: 'Công ty B', regime: 'TT133' },
        ],
        onSelectCompany,
        onStatus: vi.fn(),
        onError: vi.fn(),
      },
    });

    expect(screen.getByText('Công ty A')).toBeTruthy();
    expect(screen.getByText('Công ty B')).toBeTruthy();
    await fireEvent.click(screen.getByText('Mở sổ'));
    expect(onSelectCompany).toHaveBeenCalledWith('0209876543');
  });
});
