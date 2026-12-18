export interface ApiErrorBody {
  code: string;
  message: string;
}

export class ApiClientError extends Error {
  status: number;
  code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

export async function apiFetch<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    ...init,
    credentials: 'include',
    headers: {
      'Content-Type': 'application/json',
      ...(init?.headers ?? {}),
    },
  });

  if (!res.ok) {
    let code = 'HTTP_ERROR';
    let message = res.statusText;
    try {
      const body = (await res.json()) as ApiErrorBody;
      code = body.code ?? code;
      message = body.message ?? message;
    } catch {
      // ignore non-JSON error body
    }
    throw new ApiClientError(res.status, code, message);
  }

  if (res.status === 204) {
    return undefined as T;
  }
  return (await res.json()) as T;
}

export interface AuthMe {
  user_id: number;
  username: string;
  full_name: string;
  active_company_id: string | null;
}

export interface ClientCompany {
  company_id: string;
  legal_name: string;
  status: 'ONBOARDING' | 'ACTIVE' | 'SUSPENDED';
  database_name: string;
}

export const authApi = {
  me: () => apiFetch<AuthMe>('/api/v1/auth/me'),
  login: (username: string, password: string) =>
    apiFetch<AuthMe>('/api/v1/auth/login', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    }),
  logout: () => apiFetch<void>('/api/v1/auth/logout', { method: 'POST' }),
};

export const firmApi = {
  listClients: () => apiFetch<ClientCompany[]>('/api/v1/firm/clients'),
  switchClient: (companyId: string) =>
    apiFetch<{ active_company_id: string }>(
      `/api/v1/firm/clients/${encodeURIComponent(companyId)}/switch`,
      { method: 'POST' },
    ),
};
