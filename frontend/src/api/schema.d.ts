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
    UomItem: {
      code: string;
      name: string;
      is_active: boolean;
    };
    PurchaseSummary: {
      id: string;
      date: string;
      invoice_no: string;
      supplier: string;
      total: string;
      status: 'DRAFT' | 'POSTED' | 'REVERSED';
    };
    SalesSummary: {
      id: string;
      date: string;
      invoice_no: string;
      customer: string;
      total: string;
      status: 'DRAFT' | 'POSTED' | 'REVERSED';
    };
    InventoryMovement: {
      id: string;
      date: string;
      doc_no: string;
      kind: string;
      warehouse: string;
      status: 'DRAFT' | 'POSTED' | 'REVERSED';
    };
  };
}
