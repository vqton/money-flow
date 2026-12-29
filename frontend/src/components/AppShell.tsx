import { useState } from 'react';
import { Breadcrumb, Button, Layout, Menu, Space, Tag, Typography } from 'antd';
import {
  BankOutlined,
  BookOutlined,
  CalendarOutlined,
  DashboardOutlined,
  LogoutOutlined,
  SettingOutlined,
  TeamOutlined,
  UserAddOutlined,
} from '@ant-design/icons';
import type { AuthMe, ClientCompany } from '../api/client';
import { ClientSelector } from './ClientSelector';
import { PeriodSelector, type AccountingPeriodOption } from './PeriodSelector';

const { Header, Sider, Content } = Layout;

export type RouteKey =
  | 'FIRM-DASH-001'
  | 'FIRM-CLI-001'
  | 'FIRM-CLI-002'
  | 'FIRM-ONB-001'
  | 'ACC-DASH-001'
  | 'ACC-SET-001'
  | 'ACC-SET-002'
  | 'ACC-SET-003'
  | 'ACC-SET-004'
  | 'ACC-MDM-001'
  | 'ACC-MDM-002'
  | 'ACC-MDM-003'
  | 'ACC-GL-001'
  | 'ACC-GL-002'
  | 'ACC-GL-003'
  | 'ACC-GL-004'
  | 'ACC-GL-005'
  | 'ACC-GL-006'
  | 'ACC-GL-007'
  | 'ACC-AST-001'
  | 'ACC-PAY-001'
  | 'ACC-CASH-001'
  | 'ACC-CASH-002'
  | 'ACC-PUR-001'
  | 'ACC-PUR-002'
  | 'ACC-PUR-003'
  | 'ACC-SAL-001'
  | 'ACC-SAL-002'
  | 'ACC-SAL-003'
  | 'ACC-INV-001'
  | 'ACC-INV-002'
  | 'ACC-INV-004'
  | 'ACC-ARAP-001'
  | 'ACC-TAX-001'
  | 'ACC-REP-001'
  | 'AUTH-002'
  | 'FIRM-OPS-001'
  | 'FIRM-AUD-001'
  | 'FIRM-SET-001'
  | 'ACC-DOC-001'
  | 'ACC-AUD-001'
  | 'ACC-CON-001'
  | 'ACC-SVC-001';

export interface AppShellProps {
  me: AuthMe;
  clients: ClientCompany[];
  clientsLoading?: boolean;
  activeRoute: RouteKey;
  activePeriod: string;
  periods: AccountingPeriodOption[];
  regimeLabel?: string;
  enableConstruction?: boolean;
  enableServices?: boolean;
  breadcrumb: string[];
  onNavigate: (route: RouteKey) => void;
  onSwitchClient: (companyId: string) => Promise<void> | void;
  onChangePeriod: (periodCode: string) => void;
  onLogout: () => void;
  children: React.ReactNode;
}

export function AppShell({
  me,
  clients,
  clientsLoading,
  activeRoute,
  activePeriod,
  periods,
  regimeLabel = 'TT99/2025',
  enableConstruction = false,
  enableServices = false,
  breadcrumb,
  onNavigate,
  onSwitchClient,
  onChangePeriod,
  onLogout,
  children,
}: AppShellProps) {
  const [collapsed, setCollapsed] = useState(false);
  const isFirmPlane = activeRoute.startsWith('FIRM-') || activeRoute === 'AUTH-002';
  const activeClient = clients.find((c) => c.company_id === me.active_company_id);

  const menuItems = isFirmPlane
    ? [
        { key: 'FIRM-DASH-001', icon: <DashboardOutlined />, label: 'Tổng quan Văn phòng' },
        { key: 'FIRM-CLI-001', icon: <TeamOutlined />, label: 'Danh sách Khách hàng' },
        { key: 'FIRM-ONB-001', icon: <UserAddOutlined />, label: 'Tiếp nhận Khách hàng' },
        { key: 'FIRM-OPS-001', icon: <SettingOutlined />, label: 'Sức khỏe CSDL & Sao lưu' },
        { key: 'FIRM-AUD-001', icon: <BookOutlined />, label: 'Nhật ký Hệ thống' },
        ...(me.is_system_admin === true
          ? [{ key: 'FIRM-SET-001', icon: <SettingOutlined />, label: 'Cài đặt Văn phòng' }]
          : []),
        { key: 'AUTH-002', icon: <TeamOutlined />, label: 'Hồ sơ & Mật khẩu' },
        ...(activeClient?.status === 'ACTIVE'
          ? [{ key: 'ACC-DASH-001', icon: <BankOutlined />, label: 'Vào Bàn làm việc KH' }]
          : []),
      ]
    : [
        { key: 'ACC-DASH-001', icon: <DashboardOutlined />, label: 'Bàn làm việc' },
        {
          key: 'gl-group',
          icon: <BookOutlined />,
          label: 'Kế toán Tổng hợp',
          children: [
            { key: 'ACC-GL-001', label: 'Danh sách Chứng từ' },
            { key: 'ACC-GL-002', label: 'Lập Chứng từ' },
            { key: 'ACC-GL-004', label: 'Sổ cái & NKC' },
            { key: 'ACC-GL-005', label: 'Bảng cân đối TK' },
            { key: 'ACC-GL-006', label: 'Khóa sổ cuối kỳ' },
            { key: 'ACC-GL-007', label: 'Tỷ giá & Đánh giá lại' },
          ],
        },
        { key: 'ACC-AST-001', icon: <BookOutlined />, label: 'TSCĐ & CP trả trước' },
        { key: 'ACC-PAY-001', icon: <TeamOutlined />, label: 'Tiền lương & BHXH' },
        { key: 'ACC-CASH-001', icon: <BankOutlined />, label: 'Tiền mặt & Ngân hàng' },
        { key: 'ACC-PUR-001', icon: <BookOutlined />, label: 'Mua hàng' },
        { key: 'ACC-SAL-001', icon: <BookOutlined />, label: 'Bán hàng' },
        {
          key: 'inv-group',
          icon: <BookOutlined />,
          label: 'Kho',
          children: [
            { key: 'ACC-INV-001', label: 'Nhập / Xuất / Chuyển' },
            { key: 'ACC-INV-004', label: 'Tính giá BQGQ & Đối chiếu' },
          ],
        },
        { key: 'ACC-ARAP-001', icon: <TeamOutlined />, label: 'Công nợ' },
        {
          key: 'rep-group',
          icon: <BookOutlined />,
          label: 'Thuế & BCTC',
          children: [
            { key: 'ACC-TAX-001', label: 'Thuế GTGT' },
            { key: 'ACC-REP-001', label: 'Báo cáo Tài chính' },
          ],
        },
        { key: 'ACC-DOC-001', icon: <BookOutlined />, label: 'Kho Tài liệu' },
        { key: 'ACC-AUD-001', icon: <BookOutlined />, label: 'Nhật ký Thao tác' },
        ...(enableConstruction ? [{ key: 'ACC-CON-001', icon: <BookOutlined />, label: 'Xây lắp' }] : []),
        ...(enableServices ? [{ key: 'ACC-SVC-001', icon: <BookOutlined />, label: 'Dịch vụ' }] : []),
        {
          key: 'mdm-group',
          icon: <TeamOutlined />,
          label: 'Danh mục',
          children: [
            { key: 'ACC-MDM-001', label: 'Khách hàng & NCC' },
            { key: 'ACC-MDM-002', label: 'Vật tư & Hàng hóa' },
            { key: 'ACC-MDM-003', label: 'Kho hàng & ĐVT' },
          ],
        },
        {
          key: 'setup-group',
          icon: <SettingOutlined />,
          label: 'Thiết lập & Tài khoản',
          children: [
            { key: 'ACC-SET-001', icon: <BankOutlined />, label: 'Thông tin & Chế độ' },
            { key: 'ACC-SET-002', icon: <CalendarOutlined />, label: 'Kỳ kế toán' },
            { key: 'ACC-SET-003', icon: <BookOutlined />, label: 'Hệ thống Tài khoản' },
            { key: 'ACC-SET-004', icon: <BookOutlined />, label: 'Số dư Đầu kỳ' },
          ],
        },
        { key: 'FIRM-DASH-001', icon: <TeamOutlined />, label: 'Về Quản lý Văn phòng' },
      ];

  return (
    <Layout style={{ minHeight: '100vh' }}>
      <Sider
        collapsible
        collapsed={collapsed}
        onCollapse={setCollapsed}
        width={240}
        theme="light"
        style={{ borderRight: '1px solid #e2e8f0' }}
      >
        <div style={{ height: 56, display: 'flex', alignItems: 'center', padding: '0 16px', borderBottom: '1px solid #e2e8f0' }}>
          <Typography.Text strong style={{ color: '#4f46e5', fontSize: 16 }}>
            {collapsed ? 'AC' : 'accounting'}
          </Typography.Text>
        </div>
        <Menu
          mode="inline"
          selectedKeys={[activeRoute]}
          defaultOpenKeys={['setup-group']}
          items={menuItems}
          onClick={({ key }) => onNavigate(key as RouteKey)}
          style={{ borderRight: 0 }}
        />
      </Sider>

      <Layout>
        <Header
          style={{
            height: 'auto',
            minHeight: 56,
            lineHeight: 'normal',
            background: '#fff',
            borderBottom: '1px solid #e2e8f0',
            padding: '8px 20px',
            display: 'flex',
            flexWrap: 'wrap',
            justifyContent: 'space-between',
            alignItems: 'center',
            gap: 8,
            minWidth: 0,
          }}
        >
          <Space wrap size="small" style={{ minWidth: 0, flex: '1 1 auto' }}>
            <ClientSelector
              clients={clients}
              activeCompanyId={me.active_company_id}
              loading={clientsLoading}
              onSwitch={onSwitchClient}
            />
            {!isFirmPlane && me.active_company_id && (
              <>
                <PeriodSelector
                  periods={periods}
                  activePeriod={activePeriod}
                  onChange={onChangePeriod}
                />
                <Tag color="geekblue" style={{ marginInlineEnd: 0, whiteSpace: 'nowrap' }}>
                  {regimeLabel}
                </Tag>
              </>
            )}
          </Space>

          <Space size="small" style={{ flexShrink: 0, whiteSpace: 'nowrap' }}>
            <Typography.Text type="secondary" ellipsis style={{ maxWidth: 180, display: 'inline-block', verticalAlign: 'middle' }}>
              {me.full_name}
            </Typography.Text>
            <Button icon={<LogoutOutlined />} onClick={onLogout}>
              Đăng xuất
            </Button>
          </Space>
        </Header>

        <Content style={{ padding: 24, background: '#f8fafc' }}>
          <Breadcrumb
            style={{ marginBottom: 16 }}
            items={breadcrumb.map((title) => ({ title }))}
          />
          {children}
        </Content>
      </Layout>
    </Layout>
  );
}
