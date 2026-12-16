import { render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import SetupView from './SetupView.svelte';

describe('SetupView', () => {
  it('renders accounting regime as read-only', () => {
    render(SetupView, {
      props: {
        token: null,
        companyId: '0101234567',
        onStatus: vi.fn(),
        onError: vi.fn(),
      },
    });

    expect(screen.getByText('Chế độ kế toán (cố định theo đơn vị)')).toBeTruthy();
    expect(screen.getByText('TT 99/2025/TT-BTC (Doanh nghiệp)')).toBeTruthy();
  });
});
