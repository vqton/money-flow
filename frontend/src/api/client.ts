export interface ApiErrorBody {
  code: string;
  message: string;
  field_path?: string | null;
  details?: unknown;
  request_id?: string | null;
}

export class ApiClientError extends Error {
  constructor(
    public readonly status: number,
    public readonly body: ApiErrorBody,
  ) {
    super(body.message);
  }
}

export interface RequestOptions {
  method?: 'GET' | 'POST' | 'PUT' | 'DELETE';
  token?: string | null;
  companyId?: string | null;
  idempotencyKey?: string;
  body?: unknown;
  timeoutMs?: number;
  fetchImpl?: typeof fetch;
}

export async function apiRequest<T>(path: string, opts: RequestOptions = {}): Promise<T> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), opts.timeoutMs ?? 15_000);
  const headers: Record<string, string> = { 'Content-Type': 'application/json' };
  if (opts.token) headers['Authorization'] = `Bearer ${opts.token}`;
  if (opts.companyId) headers['X-Company-Id'] = opts.companyId;
  if (opts.idempotencyKey) headers['Idempotency-Key'] = opts.idempotencyKey;

  const doFetch = opts.fetchImpl ?? fetch;
  try {
    const res = await doFetch(path, {
      method: opts.method ?? 'GET',
      headers,
      body: opts.body !== undefined ? JSON.stringify(opts.body) : undefined,
      signal: controller.signal,
    });
    if (!res.ok) {
      const errBody = (await res.json().catch(() => ({
        code: 'INTERNAL_ERROR',
        message: res.statusText || 'Request failed',
      }))) as ApiErrorBody;
      throw new ApiClientError(res.status, errBody);
    }
    if (res.status === 204) return undefined as T;
    return (await res.json()) as T;
  } finally {
    clearTimeout(timer);
  }
}
