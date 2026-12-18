/**
 * Generated from docs/api/openapi.yaml (OpenAPI 3.1).
 * Do not edit manually; regenerate when openapi.yaml changes.
 */
export interface components {
  schemas: {
    LoginRequest: {
      username: string;
      password: string;
    };
    AuthMe: {
      user_id: number;
      username: string;
      full_name: string;
      active_company_id: string | null;
      is_system_admin?: boolean;
      tenant_role?: string | null;
    };
    ClientCompany: {
      company_id: string;
      legal_name: string;
      status: 'ONBOARDING' | 'ACTIVE' | 'SUSPENDED';
      database_name: string;
    };
    ApiError: {
      code: string;
      message: string;
    };
  };
}
