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
    PartnerBalance: {
      id: number;
      code: string;
      name: string;
      tax_code: string | null;
      balance: string;
    };
    ArApReconciliation: {
      ar_subledger_balance: string;
      ap_subledger_balance: string;
    };
    ArApSummary: {
      ar: components['schemas']['PartnerBalance'][];
      ap: components['schemas']['PartnerBalance'][];
      ar_subledger_total: string;
      ar_gl_balance: string;
      ar_reconciled: boolean;
      ap_subledger_total: string;
      ap_gl_balance: string;
      ap_reconciled: boolean;
    };
    VatSummary: {
      period_code: string;
      output_vat: string;
      input_vat: string;
      net_vat_payable: string;
    };
    IncomeStatement: {
      period_code: string;
      revenue: string;
      cogs: string;
      gross_profit: string;
      operating_expenses: string;
      net_profit: string;
    };
    BalanceSheet: {
      as_of: string;
      total_assets: string;
      total_liabilities: string;
      total_equity: string;
      is_balanced: boolean;
    };
  };
}
