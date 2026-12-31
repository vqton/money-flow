import { useCallback, useEffect, useState } from 'react';
import { Alert, Card, Col, Row, Statistic, Typography, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  authApi,
  firmApi,
  reportingApi,
  setExpectedClientContext,
  setupApi,
  type AuthMe,
} from '../api/client';
import { formatVnd, getErrorMessage } from './reporting/format';
import { AppShell, type RouteKey } from '../components/AppShell';
import type { AccountingPeriodOption } from '../components/PeriodSelector';
import { FirmDashboardPage } from './firm/FirmDashboardPage';
import { ClientListPage } from './firm/ClientListPage';
import { ClientDetailPage } from './firm/ClientDetailPage';
import { ClientOnboardingPage } from './firm/ClientOnboardingPage';
import { CompanySetupPage } from './setup/CompanySetupPage';
import { AccountingPeriodsPage } from './setup/AccountingPeriodsPage';
import { ChartOfAccountsPage } from './setup/ChartOfAccountsPage';
import { OpeningBalancesPage } from './setup/OpeningBalancesPage';
import { PartnersPage } from './mdm/PartnersPage';
import { ItemsPage } from './mdm/ItemsPage';
import { WarehousesPage } from './mdm/WarehousesPage';
import { VoucherListPage, type VoucherSummary } from './gl/VoucherListPage';
import { VoucherFormPage } from './gl/VoucherFormPage';
import { VoucherDetailPage } from './gl/VoucherDetailPage';
import { GeneralLedgerPage } from './gl/GeneralLedgerPage';
import { TrialBalancePage } from './gl/TrialBalancePage';
import { PeriodClosePage } from './gl/PeriodClosePage';
import { CashBankListPage } from './cash/CashBankListPage';
import { CashBankFormPage } from './cash/CashBankFormPage';
import { PurchaseListPage } from './trading/PurchaseListPage';
import { PurchaseFormPage } from './trading/PurchaseFormPage';
import { ServicePurchaseFormPage } from './trading/ServicePurchaseFormPage';
import { PurchaseReturnFormPage } from './trading/PurchaseReturnFormPage';
import { SalesListPage } from './trading/SalesListPage';
import { SalesFormPage } from './trading/SalesFormPage';
import { ServiceSaleFormPage } from './trading/ServiceSaleFormPage';
import { SalesReturnFormPage } from './trading/SalesReturnFormPage';
import { InventoryListPage } from './inventory/InventoryListPage';
import { InventoryFormPage } from './inventory/InventoryFormPage';
import { InventoryValuationPage } from './inventory/InventoryValuationPage';
import { TradingReconciliationCard } from './inventory/TradingReconciliationCard';
import { ArApSummaryPage } from './reporting/ArApSummaryPage';
import type { ArReceiptDraft } from './reporting/arHelpers';
import { VatDeclarationPage } from './reporting/VatDeclarationPage';
import { FinancialStatementsPage } from './reporting/FinancialStatementsPage';
import { ProfilePage } from './ProfilePage';
import { DbHealthPage } from './firm/DbHealthPage';
import { FirmAuditPage } from './firm/FirmAuditPage';
import { DocumentRepositoryPage } from './ops/DocumentRepositoryPage';
import { ClientAuditPage } from './ops/ClientAuditPage';
import { FirmSettingsPage } from './firm/FirmSettingsPage';
import { ConstructionProjectsPage } from './industries/ConstructionProjectsPage';
import { ServiceContractsPage } from './industries/ServiceContractsPage';
import { AssetsPrepaidPage } from './assets/AssetsPrepaidPage';
import { PayrollPage } from './payroll/PayrollPage';
import { FxRevaluationPage } from './gl/FxRevaluationPage';

interface WorkspacePageProps {
  me: AuthMe;
  onLogout: () => void;
}

const BREADCRUMBS: Record<RouteKey, string[]> = {
  'FIRM-DASH-001': ['Văn phòng', 'Điều hành Văn phòng', 'Tổng quan'],
  'FIRM-CLI-001': ['Văn phòng', 'Điều hành Văn phòng', 'Danh sách Khách hàng'],
  'FIRM-CLI-002': ['Văn phòng', 'Điều hành Văn phòng', 'Chi tiết Khách hàng'],
  'FIRM-ONB-001': ['Văn phòng', 'Điều hành Văn phòng', 'Tiếp nhận Khách hàng mới'],
  'ACC-DASH-001': ['Khách hàng', 'Bàn làm việc'],
  'ACC-SET-001': ['Khách hàng', 'Danh mục & Thiết lập', 'Thông tin & Chế độ'],
  'ACC-SET-002': ['Khách hàng', 'Danh mục & Thiết lập', 'Kỳ kế toán'],
  'ACC-SET-003': ['Khách hàng', 'Danh mục & Thiết lập', 'Hệ thống Tài khoản'],
  'ACC-SET-004': ['Khách hàng', 'Danh mục & Thiết lập', 'Số dư Đầu kỳ'],
  'ACC-MDM-001': ['Khách hàng', 'Danh mục & Thiết lập', 'Khách hàng & NCC'],
  'ACC-MDM-002': ['Khách hàng', 'Danh mục & Thiết lập', 'Vật tư & Hàng hóa'],
  'ACC-MDM-003': ['Khách hàng', 'Danh mục & Thiết lập', 'Kho hàng & ĐVT'],
  'ACC-GL-001': ['Khách hàng', 'Tổng hợp · Thuế · BCTC', 'Danh sách Chứng từ'],
  'ACC-GL-002': ['Khách hàng', 'Tổng hợp · Thuế · BCTC', 'Lập Chứng từ'],
  'ACC-GL-003': ['Khách hàng', 'Tổng hợp · Thuế · BCTC', 'Chi tiết Chứng từ'],
  'ACC-GL-004': ['Khách hàng', 'Tổng hợp · Thuế · BCTC', 'Sổ cái & NKC'],
  'ACC-GL-005': ['Khách hàng', 'Tổng hợp · Thuế · BCTC', 'Bảng cân đối TK'],
  'ACC-GL-006': ['Khách hàng', 'Tổng hợp · Thuế · BCTC', 'Khóa sổ cuối kỳ'],
  'ACC-GL-007': ['Khách hàng', 'Tổng hợp · Thuế · BCTC', 'Tỷ giá & Đánh giá lại'],
  'ACC-AST-001': ['Khách hàng', 'Tài sản · Lương · Dự án', 'TSCĐ & CP trả trước'],
  'ACC-PAY-001': ['Khách hàng', 'Tài sản · Lương · Dự án', 'Tiền lương & BHXH'],
  'ACC-CASH-001': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Tiền mặt & Ngân hàng'],
  'ACC-CASH-002': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Lập Phiếu Thu / Chi'],
  'ACC-PUR-001': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Mua hàng'],
  'ACC-PUR-002': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Lập Hóa đơn Mua'],
  'ACC-PUR-003': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Trả lại Hàng mua'],
  'ACC-PUR-004': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Mua dịch vụ'],
  'ACC-SAL-001': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Bán hàng'],
  'ACC-SAL-002': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Lập Hóa đơn Bán'],
  'ACC-SAL-003': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Trả lại Hàng bán (521)'],
  'ACC-SAL-004': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Bán dịch vụ'],
  'ACC-INV-001': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Kho: Nhập / Xuất / Chuyển'],
  'ACC-INV-002': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Lập Phiếu Kho'],
  'ACC-INV-004': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Kho: Tính giá BQGQ & Đối chiếu'],
  'ACC-ARAP-001': ['Khách hàng', 'Nghiệp vụ hàng ngày', 'Công nợ (131 / 331)'],
  'ACC-TAX-001': ['Khách hàng', 'Tổng hợp · Thuế · BCTC', 'Thuế GTGT · TNDN · TNCN'],
  'ACC-REP-001': ['Khách hàng', 'Tổng hợp · Thuế · BCTC', 'Báo cáo Tài chính'],
  'AUTH-002': ['Tài khoản', 'Hồ sơ & Đổi mật khẩu'],
  'FIRM-OPS-001': ['Văn phòng', 'Quản trị Hệ thống', 'CSDL & Sao lưu SHA-256'],
  'FIRM-AUD-001': ['Văn phòng', 'Quản trị Hệ thống', 'Nhật ký Hệ thống'],
  'FIRM-SET-001': ['Văn phòng', 'Quản trị Hệ thống', 'Cài đặt Văn phòng'],
  'ACC-DOC-001': ['Khách hàng', 'Danh mục & Thiết lập', 'Kho Tài liệu'],
  'ACC-AUD-001': ['Khách hàng', 'Danh mục & Thiết lập', 'Nhật ký Thao tác'],
  'ACC-CON-001': ['Khách hàng', 'Tài sản · Lương · Dự án', 'Xây lắp'],
  'ACC-SVC-001': ['Khách hàng', 'Tài sản · Lương · Dự án', 'Dịch vụ'],
};

export const ROUTE_PATHS: Record<RouteKey, string> = {
  'FIRM-DASH-001': '/firm',
  'FIRM-CLI-001': '/firm/clients',
  'FIRM-CLI-002': '/firm/clients/detail',
  'FIRM-ONB-001': '/firm/clients/new',
  'FIRM-OPS-001': '/firm/db-health',
  'FIRM-AUD-001': '/firm/audit',
  'FIRM-SET-001': '/firm/settings',
  'AUTH-002': '/profile',
  'ACC-DASH-001': '/',
  'ACC-SET-001': '/setup/company',
  'ACC-SET-002': '/setup/periods',
  'ACC-SET-003': '/setup/accounts',
  'ACC-SET-004': '/setup/opening-balances',
  'ACC-MDM-001': '/mdm/partners',
  'ACC-MDM-002': '/mdm/items',
  'ACC-MDM-003': '/mdm/warehouses',
  'ACC-GL-001': '/vouchers',
  'ACC-GL-002': '/vouchers/new',
  'ACC-GL-003': '/vouchers/detail',
  'ACC-GL-004': '/general-ledger',
  'ACC-GL-005': '/trial-balance',
  'ACC-GL-006': '/period-close',
  'ACC-GL-007': '/fx-revaluation',
  'ACC-AST-001': '/assets',
  'ACC-PAY-001': '/payroll',
  'ACC-CASH-001': '/cash-bank',
  'ACC-CASH-002': '/cash-bank/new',
  'ACC-PUR-001': '/purchases',
  'ACC-PUR-002': '/purchases/new',
  'ACC-PUR-003': '/purchase-returns/new',
  'ACC-PUR-004': '/service-purchases/new',
  'ACC-SAL-001': '/sales',
  'ACC-SAL-002': '/sales/new',
  'ACC-SAL-003': '/sales-returns/new',
  'ACC-SAL-004': '/service-sales/new',
  'ACC-INV-001': '/inventory',
  'ACC-INV-002': '/inventory/new',
  'ACC-INV-004': '/inventory/valuation',
  'ACC-ARAP-001': '/ar-ap',
  'ACC-TAX-001': '/tax/vat',
  'ACC-REP-001': '/reports',
  'ACC-DOC-001': '/documents',
  'ACC-AUD-001': '/audit',
  'ACC-CON-001': '/construction',
  'ACC-SVC-001': '/services',
};

export function resolveRouteFromPath(pathname: string, hasActiveClient: boolean): RouteKey {
  const clean = pathname.replace(/\/+$/, '') || '/';
  const matched = (Object.entries(ROUTE_PATHS) as Array<[RouteKey, string]>).find(
    ([, path]) => path === clean,
  );
  if (matched) return matched[0];
  return hasActiveClient ? 'ACC-DASH-001' : 'FIRM-DASH-001';
}

export function WorkspacePage({ me, onLogout }: WorkspacePageProps) {
  const queryClient = useQueryClient();
  const [activeCompanyId, setActiveCompanyId] = useState<string | null>(me.active_company_id);
  const [route, setRouteState] = useState<RouteKey>(() => {
    const initialPath = typeof window !== 'undefined' ? window.location.pathname : '/';
    return resolveRouteFromPath(initialPath, Boolean(me.active_company_id));
  });
  const setRoute = useCallback((next: RouteKey) => {
    setRouteState(next);
    if (typeof window !== 'undefined') {
      const targetPath = ROUTE_PATHS[next] ?? '/';
      if (window.location.pathname !== targetPath) {
        window.history.pushState({ route: next }, '', targetPath);
      }
    }
  }, []);
  const [selectedClientId, setSelectedClientId] = useState<string | null>(null);
  const [selectedVoucher, setSelectedVoucher] = useState<VoucherSummary | undefined>(undefined);
  const [arReceiptDraft, setArReceiptDraft] = useState<ArReceiptDraft | null>(null);
  const [activePeriod, setActivePeriod] = useState('2026-12');
  const [enableConstruction] = useState(true);
  const [enableServices] = useState(true);

  const { data: clients = [], isLoading: clientsLoading } = useQuery({
    queryKey: ['firm', 'clients'],
    queryFn: firmApi.listClients,
  });

  const { data: remotePeriods = [] } = useQuery({
    queryKey: ['accounting', 'periods', activeCompanyId],
    queryFn: setupApi.listPeriods,
    enabled: Boolean(activeCompanyId),
    retry: false,
  });

  const { data: companyProfile } = useQuery({
    queryKey: ['accounting', 'company-profile', activeCompanyId],
    queryFn: setupApi.getConfig,
    enabled: Boolean(activeCompanyId),
    retry: false,
  });

  const kpisQuery = useQuery({
    queryKey: ['reporting', 'dashboard-kpis', activeCompanyId],
    queryFn: () => reportingApi.dashboardKpis(),
    enabled: Boolean(activeCompanyId) && route === 'ACC-DASH-001',
    retry: false,
  });

  useEffect(() => {
    if (typeof window === 'undefined') return;
    const onPopState = () => {
      setRouteState(resolveRouteFromPath(window.location.pathname, Boolean(activeCompanyId)));
    };
    window.addEventListener('popstate', onPopState);
    return () => window.removeEventListener('popstate', onPopState);
  }, [activeCompanyId]);

  const periods: AccountingPeriodOption[] = remotePeriods.map((p) => ({
    period_code: p.period_code,
    is_closed: p.is_closed,
  }));

  useEffect(() => {
    setActiveCompanyId(me.active_company_id);
  }, [me.active_company_id]);

  useEffect(() => {
    setExpectedClientContext(activeCompanyId);
  }, [activeCompanyId]);

  useEffect(() => {
    if (remotePeriods.length > 0 && !remotePeriods.some((p) => p.period_code === activePeriod)) {
      const openPeriod = remotePeriods.find((p) => !p.is_closed) ?? remotePeriods[0];
      setActivePeriod(openPeriod.period_code);
    }
  }, [remotePeriods, activePeriod]);

  const switchMutation = useMutation({
    mutationFn: firmApi.switchClient,
    onMutate: async () => {
      await queryClient.cancelQueries();
    },
    onSuccess: async (res) => {
      await queryClient.cancelQueries();
      queryClient.clear();
      setActiveCompanyId(res.active_company_id);
      setSelectedVoucher(undefined);
      setArReceiptDraft(null);
      setSelectedClientId(null);
      setActivePeriod('');
      setExpectedClientContext(res.active_company_id);
      await queryClient.invalidateQueries({ queryKey: ['auth', 'me'] });
      setRoute('ACC-DASH-001');
      void message.success('Đã chuyển khách hàng');
    },
    onError: (err: Error) => {
      void message.error(err.message);
    },
  });

  const handleLogout = async () => {
    try {
      await authApi.logout();
    } finally {
      setSelectedVoucher(undefined);
      setArReceiptDraft(null);
      setExpectedClientContext(null);
      await queryClient.cancelQueries();
      queryClient.clear();
      onLogout();
    }
  };

  const activeClient = clients.find((c) => c.company_id === activeCompanyId);
  const detailClient = clients.find((c) => c.company_id === selectedClientId);
  const regimeLabel =
    companyProfile?.regime_code === 'TT133_2016' ? 'TT133/2016' : 'TT99/2025';

  return (
    <AppShell
      me={{ ...me, active_company_id: activeCompanyId }}
      clients={clients}
      clientsLoading={clientsLoading}
      activeRoute={route}
      activePeriod={activePeriod}
      regimeLabel={regimeLabel}
      periods={periods}
      enableConstruction={enableConstruction}
      enableServices={enableServices}
      breadcrumb={BREADCRUMBS[route]}
      onNavigate={setRoute}
      onSwitchClient={(id) => switchMutation.mutateAsync(id).then(() => undefined)}
      onChangePeriod={setActivePeriod}
      onLogout={() => void handleLogout()}
    >
      {route === 'FIRM-DASH-001' && (
        <FirmDashboardPage
          clients={clients}
          loading={clientsLoading}
          onNavigate={setRoute}
          onOpenClient={(id) => void switchMutation.mutate(id)}
        />
      )}
      {route === 'FIRM-CLI-001' && (
        <ClientListPage
          clients={clients}
          loading={clientsLoading}
          onCreateNew={() => setRoute('FIRM-ONB-001')}
          onSelectDetail={(id) => {
            setSelectedClientId(id);
            setRoute('FIRM-CLI-002');
          }}
          onOpenWorkspace={(id) => void switchMutation.mutate(id)}
        />
      )}
      {route === 'FIRM-CLI-002' && (
        <ClientDetailPage
          client={detailClient}
          onBack={() => setRoute('FIRM-CLI-001')}
          onOpenWorkspace={(id) => void switchMutation.mutate(id)}
        />
      )}
      {route === 'FIRM-ONB-001' && (
        <ClientOnboardingPage
          onCancel={() => setRoute('FIRM-CLI-001')}
          onComplete={() => setRoute('FIRM-CLI-001')}
        />
      )}
      {route === 'ACC-DASH-001' && (
        <div>
          <Typography.Title level={4} style={{ marginBottom: 16 }}>
            Bàn làm việc — {activeClient?.legal_name ?? 'Chưa chọn khách hàng'}
          </Typography.Title>
          {kpisQuery.isError && (
            <Alert
              type="error"
              showIcon
              style={{ marginBottom: 16 }}
              message={`Không tải được chỉ số tổng quan: ${getErrorMessage(kpisQuery.error)}`}
            />
          )}
          <Row gutter={[16, 16]}>
            <Col xs={24} sm={12} xl={6}>
              <Card loading={kpisQuery.isLoading}>
                <Statistic
                  title="Tiền mặt & Ngân hàng"
                  value={kpisQuery.data ? formatVnd(kpisQuery.data.cash_and_bank) : '—'}
                  formatter={(v) => String(v)}
                  valueStyle={{ fontSize: 20, wordBreak: 'break-word' }}
                  suffix={kpisQuery.data ? 'đ' : undefined}
                />
              </Card>
            </Col>
            <Col xs={24} sm={12} xl={6}>
              <Card loading={kpisQuery.isLoading}>
                <Statistic
                  title="Phải thu (131)"
                  value={kpisQuery.data ? formatVnd(kpisQuery.data.ar_total) : '—'}
                  formatter={(v) => String(v)}
                  valueStyle={{ fontSize: 20, wordBreak: 'break-word' }}
                  suffix={kpisQuery.data ? 'đ' : undefined}
                />
              </Card>
            </Col>
            <Col xs={24} sm={12} xl={6}>
              <Card loading={kpisQuery.isLoading}>
                <Statistic
                  title="Phải trả (331)"
                  value={kpisQuery.data ? formatVnd(kpisQuery.data.ap_total) : '—'}
                  formatter={(v) => String(v)}
                  valueStyle={{ fontSize: 20, wordBreak: 'break-word' }}
                  suffix={kpisQuery.data ? 'đ' : undefined}
                />
              </Card>
            </Col>
            <Col xs={24} sm={12} xl={6}>
              <Card loading={kpisQuery.isLoading}>
                <Statistic
                  title="Tồn kho (156)"
                  value={kpisQuery.data ? formatVnd(kpisQuery.data.inventory_total) : '—'}
                  formatter={(v) => String(v)}
                  valueStyle={{ fontSize: 20, wordBreak: 'break-word' }}
                  suffix={kpisQuery.data ? 'đ' : undefined}
                />
              </Card>
            </Col>
          </Row>
        </div>
      )}
      {route === 'ACC-SET-001' && (
        <CompanySetupPage
          key={activeClient?.company_id ?? 'none'}
          companyId={activeClient?.company_id ?? ''}
          legalName={activeClient?.legal_name ?? ''}
        />
      )}
      {route === 'ACC-SET-002' && (
        <AccountingPeriodsPage
          periods={periods}
          onTogglePeriod={() => {
            void queryClient.invalidateQueries({ queryKey: ['accounting', 'periods'] });
          }}
        />
      )}
      {route === 'ACC-SET-003' && (
        <ChartOfAccountsPage key={activeClient?.company_id ?? 'none'} />
      )}
      {route === 'ACC-SET-004' && (
        <OpeningBalancesPage key={activeClient?.company_id ?? 'none'} />
      )}
      {route === 'ACC-MDM-001' && (
        <PartnersPage key={activeClient?.company_id ?? 'none'} />
      )}
      {route === 'ACC-MDM-002' && <ItemsPage />}
      {route === 'ACC-MDM-003' && (
        <WarehousesPage key={activeClient?.company_id ?? 'none'} />
      )}
      {route === 'ACC-GL-001' && (
        <VoucherListPage
          key={activeClient?.company_id ?? 'none'}
          onCreateNew={() => setRoute('ACC-GL-002')}
          onViewDetail={(voucher) => {
            setSelectedVoucher(voucher);
            setRoute('ACC-GL-003');
          }}
        />
      )}
      {route === 'ACC-GL-002' && (
        <VoucherFormPage
          key={activeClient?.company_id ?? 'none'}
          periods={remotePeriods}
          onCancel={() => setRoute('ACC-GL-001')}
          onSaved={() => setRoute('ACC-GL-001')}
        />
      )}
      {route === 'ACC-GL-003' && (
        <VoucherDetailPage
          voucher={selectedVoucher}
          canVoid={me.role !== 'ACCOUNTANT'}
          onBack={() => setRoute('ACC-GL-001')}
        />
      )}
      {route === 'ACC-GL-004' && <GeneralLedgerPage activePeriod={activePeriod} />}
      {route === 'ACC-GL-005' && (
        <TrialBalancePage
          activePeriod={activePeriod}
          regimeCode={companyProfile?.regime_code}
        />
      )}
      {route === 'ACC-GL-006' && (
        <PeriodClosePage
          activePeriod={activePeriod}
          isClosed={Boolean(periods.find((p) => p.period_code === activePeriod)?.is_closed)}
          onLockPeriod={() => {
            void queryClient.invalidateQueries({ queryKey: ['accounting', 'periods'] });
          }}
          onNavigate={(path) => {
            const routeMap: Record<string, RouteKey> = {
              'trial-balance': 'ACC-GL-005',
              vouchers: 'ACC-GL-001',
              'inventory-valuation': 'ACC-INV-004',
              'ar-ap-summary': 'ACC-ARAP-001',
              'cash-bank-list': 'ACC-CASH-001',
              documents: 'ACC-DOC-001',
              periods: 'ACC-SET-002',
            };
            const target = routeMap[path];
            if (target) setRoute(target);
          }}
        />
      )}
      {route === 'ACC-CASH-001' && (
        <CashBankListPage
          key={activeClient?.company_id ?? 'none'}
          activePeriod={activePeriod}
          onCreateNew={() => {
            setArReceiptDraft(null);
            setRoute('ACC-CASH-002');
          }}
        />
      )}
      {route === 'ACC-CASH-002' && (
        <CashBankFormPage
          key={`${activeClient?.company_id ?? 'none'}-${arReceiptDraft?.partnerId ?? 'new'}-${arReceiptDraft?.invoiceId ?? '0'}`}
          periods={remotePeriods}
          initialDraft={arReceiptDraft}
          onCancel={() => {
            setArReceiptDraft(null);
            setRoute('ACC-CASH-001');
          }}
          onSaved={() => {
            setArReceiptDraft(null);
            setRoute('ACC-CASH-001');
          }}
        />
      )}
      {route === 'ACC-PUR-001' && (
        <PurchaseListPage
          onCreateNew={() => setRoute('ACC-PUR-002')}
          onPurchaseReturn={() => setRoute('ACC-PUR-003')}
        />
      )}
      {route === 'ACC-PUR-002' && (
        <PurchaseFormPage
          key={activeClient?.company_id ?? 'none'}
          periods={remotePeriods}
          onCancel={() => setRoute('ACC-PUR-001')}
          onSaved={() => setRoute('ACC-PUR-001')}
        />
      )}
      {route === 'ACC-PUR-003' && <PurchaseReturnFormPage periods={remotePeriods} onCancel={() => setRoute('ACC-PUR-001')} onSaved={() => setRoute('ACC-PUR-001')} />}
      {route === 'ACC-PUR-004' && (
        <ServicePurchaseFormPage
          key={activeClient?.company_id ?? 'none'}
          periods={remotePeriods}
          onCancel={() => setRoute('ACC-GL-001')}
          onSaved={() => setRoute('ACC-GL-001')}
        />
      )}
      {route === 'ACC-SAL-001' && (
        <SalesListPage
          onCreateNew={() => setRoute('ACC-SAL-002')}
          onSalesReturn={() => setRoute('ACC-SAL-003')}
        />
      )}
      {route === 'ACC-SAL-002' && <SalesFormPage key={activeClient?.company_id ?? 'none'} periods={remotePeriods} onCancel={() => setRoute('ACC-SAL-001')} onSaved={() => setRoute('ACC-SAL-001')} />}
      {route === 'ACC-SAL-003' && <SalesReturnFormPage periods={remotePeriods} onCancel={() => setRoute('ACC-SAL-001')} onSaved={() => setRoute('ACC-SAL-001')} />}
      {route === 'ACC-SAL-004' && (
        <ServiceSaleFormPage
          key={activeClient?.company_id ?? 'none'}
          periods={remotePeriods}
          onCancel={() => setRoute('ACC-GL-001')}
          onSaved={() => setRoute('ACC-GL-001')}
        />
      )}
      {route === 'ACC-INV-001' && <InventoryListPage key={activeClient?.company_id ?? 'none'} onCreateNew={() => setRoute('ACC-INV-002')} />}
      {route === 'ACC-INV-002' && <InventoryFormPage key={activeClient?.company_id ?? 'none'} periods={remotePeriods} onCancel={() => setRoute('ACC-INV-001')} onSaved={() => setRoute('ACC-INV-001')} />}
      {route === 'ACC-INV-004' && (
        <>
          <TradingReconciliationCard key={`rec-${activeClient?.company_id ?? 'none'}`} />
          <InventoryValuationPage key={`val-${activeClient?.company_id ?? 'none'}`} />
        </>
      )}
      {route === 'ACC-ARAP-001' && (
        <ArApSummaryPage
          key={activeClient?.company_id ?? 'none'}
          periods={remotePeriods}
          onCollectPayment={(draft) => {
            setArReceiptDraft(draft);
            setRoute('ACC-CASH-002');
          }}
        />
      )}
      {route === 'ACC-TAX-001' && <VatDeclarationPage activePeriod={activePeriod} />}
      {route === 'ACC-REP-001' && (
        <FinancialStatementsPage
          key={`${activeCompanyId ?? 'none'}-${activePeriod}`}
          activePeriod={activePeriod}
          onOpenGeneralLedger={() => setRoute('ACC-GL-004')}
        />
      )}
      {route === 'AUTH-002' && <ProfilePage me={me} />}
      {route === 'FIRM-OPS-001' &&
        (me.is_system_admin === true ? (
          <DbHealthPage
            key={activeCompanyId ?? 'none'}
            isSystemAdmin={me.is_system_admin}
            activeCompanyId={activeCompanyId}
          />
        ) : (
          <Alert type="warning" showIcon message="Chỉ Quản trị viên hệ thống mới có quyền truy cập mục này." />
        ))}
      {route === 'FIRM-AUD-001' &&
        (me.is_system_admin === true ? (
          <FirmAuditPage />
        ) : (
          <Alert type="warning" showIcon message="Chỉ Quản trị viên hệ thống mới có quyền truy cập mục này." />
        ))}
      {route === 'ACC-DOC-001' && <DocumentRepositoryPage />}
      {route === 'ACC-AUD-001' && <ClientAuditPage />}
      {route === 'FIRM-SET-001' &&
        (me.is_system_admin === true ? (
          <FirmSettingsPage />
        ) : (
          <Alert type="warning" showIcon message="Chỉ Quản trị viên hệ thống mới có quyền truy cập mục này." />
        ))}
      {route === 'ACC-CON-001' && <ConstructionProjectsPage />}
      {route === 'ACC-SVC-001' && <ServiceContractsPage />}
      {route === 'ACC-AST-001' && (
        <AssetsPrepaidPage
          key={activeClient?.company_id ?? 'none'}
          activePeriod={activePeriod}
        />
      )}
      {route === 'ACC-PAY-001' && <PayrollPage activePeriod={activePeriod} />}
      {route === 'ACC-GL-007' && <FxRevaluationPage activePeriod={activePeriod} />}
    </AppShell>
  );
}
