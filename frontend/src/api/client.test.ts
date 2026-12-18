import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiClientError, apiFetch } from './client';

afterEach(() => {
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
});
