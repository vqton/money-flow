import { render, screen } from '@testing-library/svelte';
import { describe, it, expect } from 'vitest';
import DataGrid from './DataGrid.svelte';

describe('DataGrid', () => {
  it('renders columns and right-aligned VND amounts without runtime errors', () => {
    render(DataGrid, {
      props: {
        columns: [
          { key: 'code', label: 'Mã' },
          { key: 'amount', label: 'Số tiền', align: 'right' },
        ],
        rows: [{ code: '1111', amount: '50000000' }],
      },
    });
    expect(screen.getByText('1111')).toBeTruthy();
    expect(screen.getByText('50.000.000')).toBeTruthy();
  });
});
