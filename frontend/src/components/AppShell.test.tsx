import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { AppShell, resolveMenuSelection } from './AppShell';
import type { AuthMe, ClientCompany } from '../api/client';

function renderShell(ui: React.ReactElement) {
  const qc = new QueryClient();
  return renderToStaticMarkup(<QueryClientProvider client={qc}>{ui}</QueryClientProvider>);
}

const baseMe: AuthMe = {
  user_id: 1,
  username: 'acc_staff',
  full_name: 'Kế toán viên A',
  role: 'ACCOUNTANT',
  is_system_admin: false,
  active_company_id: '0109998888',
};

const clients: ClientCompany[] = [
  {
    company_id: '0109998888',
    legal_name: 'Công ty Minh Tâm',
    status: 'ACTIVE',
    database_name: 'accounting_client_0109998888',
  },
];

describe('AppShell ERP navigation & IA', () => {
  it('maps sub-routes to parent menu keys and groups', () => {
    expect(resolveMenuSelection('ACC-PUR-002')).toEqual({
      selectedKey: 'ACC-PUR-001',
      openGroup: 'ops-daily',
    });
    expect(resolveMenuSelection('ACC-GL-003')).toEqual({
      selectedKey: 'ACC-GL-001',
      openGroup: 'gl-tax-rep',
    });
    expect(resolveMenuSelection('ACC-CASH-002')).toEqual({
      selectedKey: 'ACC-CASH-001',
      openGroup: 'ops-daily',
    });
    expect(resolveMenuSelection('FIRM-CLI-002')).toEqual({
      selectedKey: 'FIRM-CLI-001',
      openGroup: 'firm-ops',
    });
    expect(resolveMenuSelection('ACC-DASH-001')).toEqual({
      selectedKey: 'ACC-DASH-001',
      openGroup: null,
    });
    expect(resolveMenuSelection('AUTH-002')).toEqual({
      selectedKey: 'AUTH-002',
      openGroup: null,
    });
  });

  it('hides Platform Admin group from non-admin users in Firm plane', () => {
    const html = renderShell(
      <AppShell
        me={baseMe}
        clients={clients}
        activeRoute="FIRM-DASH-001"
        activePeriod="2026-12"
        periods={[]}
        breadcrumb={['Văn phòng', 'Tổng quan']}
        onNavigate={vi.fn()}
        onSwitchClient={vi.fn()}
        onChangePeriod={vi.fn()}
        onLogout={vi.fn()}
      >
        <div>Body</div>
      </AppShell>,
    );
    expect(html).toContain('Điều hành Văn phòng');
    expect(html).not.toContain('Quản trị Hệ thống');
    expect(html).not.toContain('CSDL &amp; Sao lưu SHA-256');
  });

  it('renders Platform Admin group for system admin in Firm plane', () => {
    const html = renderShell(
      <AppShell
        me={{ ...baseMe, is_system_admin: true }}
        clients={clients}
        activeRoute="FIRM-OPS-001"
        activePeriod="2026-12"
        periods={[]}
        breadcrumb={['Văn phòng', 'Quản trị Hệ thống', 'CSDL & Sao lưu SHA-256']}
        onNavigate={vi.fn()}
        onSwitchClient={vi.fn()}
        onChangePeriod={vi.fn()}
        onLogout={vi.fn()}
      >
        <div>Body</div>
      </AppShell>,
    );
    expect(html).toContain('Quản trị Hệ thống');
    expect(html).toContain('CSDL &amp; Sao lưu SHA-256');
    expect(html).toContain('Cài đặt Văn phòng');
  });

  it('renders 5-pillar Client menu, Quick Create CTA, Workspace Switcher, and Command Palette trigger', () => {
    const html = renderShell(
      <AppShell
        me={baseMe}
        clients={clients}
        activeRoute="ACC-DASH-001"
        activePeriod="2026-12"
        periods={[{ period_code: '2026-12', is_closed: false }]}
        regimeLabel="TT99/2025"
        enableConstruction={true}
        enableServices={true}
        breadcrumb={['Khách hàng', 'Bàn làm việc']}
        onNavigate={vi.fn()}
        onSwitchClient={vi.fn()}
        onChangePeriod={vi.fn()}
        onLogout={vi.fn()}
      >
        <div>Client Body</div>
      </AppShell>,
    );
    expect(html).toContain('Lập nhanh');
    expect(html).toContain('Ctrl+K');
    expect(html).toContain('Văn phòng');
    expect(html).toContain('Khách hàng');
    expect(html).toContain('Nghiệp vụ hàng ngày');
    expect(html).toContain('Tài sản · Lương · Dự án');
    expect(html).toContain('Tổng hợp · Thuế · BCTC');
    expect(html).toContain('Danh mục &amp; Thiết lập');
    expect(html).toContain('TT99/2025');
    expect(html).toContain('Kế toán viên A');
  });

  it('shows enabled industry modules and hides disabled ones inside Tài sản · Lương · Dự án', () => {
    const enabledHtml = renderShell(
      <AppShell
        me={baseMe}
        clients={clients}
        activeRoute="ACC-AST-001"
        activePeriod="2026-12"
        periods={[]}
        enableConstruction={true}
        enableServices={true}
        breadcrumb={['Khách hàng', 'Tài sản · Lương · Dự án']}
        onNavigate={vi.fn()}
        onSwitchClient={vi.fn()}
        onChangePeriod={vi.fn()}
        onLogout={vi.fn()}
      >
        <div>Body</div>
      </AppShell>,
    );
    expect(enabledHtml).toContain('Xây lắp');
    expect(enabledHtml).toContain('Dịch vụ');

    const disabledHtml = renderShell(
      <AppShell
        me={baseMe}
        clients={[{ ...clients[0], status: 'ONBOARDING' }]}
        activeRoute="ACC-AST-001"
        activePeriod="2026-12"
        periods={[]}
        enableConstruction={false}
        enableServices={false}
        breadcrumb={['Khách hàng', 'Tài sản · Lương · Dự án']}
        onNavigate={vi.fn()}
        onSwitchClient={vi.fn()}
        onChangePeriod={vi.fn()}
        onLogout={vi.fn()}
      >
        <div>Body</div>
      </AppShell>,
    );
    expect(disabledHtml).toContain('ant-segmented-item-disabled');
    expect(disabledHtml).not.toContain('Xây lắp');
    expect(disabledHtml).not.toContain('Dịch vụ');
  });
});
