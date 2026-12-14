import { describe, expect, it } from 'vitest';
import { ApiClientError, apiRequest } from './client';

function mockFetch(status: number, body: unknown): typeof fetch {
  return (async () =>
    new Response(JSON.stringify(body), {
      status,
      headers: { 'Content-Type': 'application/json' },
    })) as unknown as typeof fetch;
}

describe('apiRequest', () => {
  it('returns parsed JSON on 200', async () => {
    const res = await apiRequest<{ ok: boolean }>('/health', {
      fetchImpl: mockFetch(200, { ok: true }),
    });
    expect(res.ok).toBe(true);
  });

  it.each([
    [401, 'UNAUTHORIZED'],
    [403, 'FORBIDDEN'],
    [409, 'CONFLICT'],
    [422, 'PERIOD_CLOSED'],
  ])('throws ApiClientError on %i', async (status, code) => {
    await expect(
      apiRequest('/api/v1/test', {
        fetchImpl: mockFetch(status, { code, message: 'err' }),
      }),
    ).rejects.toMatchObject({ status, body: { code, message: 'err' } } satisfies Partial<ApiClientError>);
  });
});
