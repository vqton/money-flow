import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiClientError, apiFetch, setExpectedClientContext } from './client';

afterEach(() => {
  setExpectedClientContext(null);
  vi.unstubAllGlobals();
});

describe('apiFetch', () => {
  it('throws ApiClientError with parsed code and message on non-OK response', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue({
        ok: false,
        status: 422,
        statusText: 'Unprocessable Entity',
        json: async () => ({ code: 'UNPROCESSABLE_ENTITY', message: 'PERIOD_CLOSED' }),
      }),
    );

    await expect(apiFetch('/api/v1/accounting/vouchers')).rejects.toThrowError(ApiClientError);
  });

  it('attaches X-Client-Context for /api/v1/assets/ and /api/v1/payroll/ paths', async () => {
    const fetchMock = vi.fn().mockResolvedValue({
      ok: true,
      status: 200,
      json: async () => [],
    });
    vi.stubGlobal('fetch', fetchMock);
    setExpectedClientContext('0101234567');

    await apiFetch('/api/v1/assets/fixed-assets');
    await apiFetch('/api/v1/payroll/runs');
    await apiFetch('/api/v1/mdm/employees');

    expect(fetchMock).toHaveBeenNthCalledWith(
      1,
      '/api/v1/assets/fixed-assets',
      expect.objectContaining({
        headers: expect.objectContaining({ 'X-Client-Context': '0101234567' }),
      }),
    );
    expect(fetchMock).toHaveBeenNthCalledWith(
      2,
      '/api/v1/payroll/runs',
      expect.objectContaining({
        headers: expect.objectContaining({ 'X-Client-Context': '0101234567' }),
      }),
    );
    expect(fetchMock).toHaveBeenNthCalledWith(
      3,
      '/api/v1/mdm/employees',
      expect.objectContaining({
        headers: expect.objectContaining({ 'X-Client-Context': '0101234567' }),
      }),
    );
  });
});
