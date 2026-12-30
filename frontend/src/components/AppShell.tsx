import { useEffect, useMemo, useState } from 'react';
import {
  Avatar,
  Breadcrumb,
  Button,
  Drawer,
  Dropdown,
  Grid,
  Input,
  Layout,
  List,
  Menu,
  Modal,
  Segmented,
  Space,
  Tag,
  Typography,
} from 'antd';
import {
  AppstoreOutlined,
  AuditOutlined,
  BankOutlined,
  BarChartOutlined,
  BookOutlined,
  BuildOutlined,
  CalculatorOutlined,
  CalendarOutlined,
  DashboardOutlined,
  DownOutlined,
  FileAddOutlined,
  FileTextOutlined,
  FolderOpenOutlined,
  InboxOutlined,
  LogoutOutlined,
  MenuOutlined,
  PlusOutlined,
  SafetyCertificateOutlined,
  SearchOutlined,
  SettingOutlined,
  ShopOutlined,
  ShoppingCartOutlined,
  TeamOutlined,
  ToolOutlined,
  UserAddOutlined,
  UserOutlined,
} from '@ant-design/icons';
import type { MenuProps } from 'antd';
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
  | 'ACC-PUR-004'
  | 'ACC-SAL-001'
  | 'ACC-SAL-002'
  | 'ACC-SAL-003'
  | 'ACC-SAL-004'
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

const SUB_ROUTE_PARENT: Partial<Record<RouteKey, RouteKey>> = {
  'ACC-GL-003': 'ACC-GL-001',
  'ACC-CASH-002': 'ACC-CASH-001',
  'ACC-PUR-002': 'ACC-PUR-001',
  'ACC-PUR-003': 'ACC-PUR-001',
  'ACC-PUR-004': 'ACC-PUR-004',
  'ACC-SAL-002': 'ACC-SAL-001',
  'ACC-SAL-003': 'ACC-SAL-001',
  'ACC-SAL-004': 'ACC-SAL-004',
  'ACC-INV-002': 'ACC-INV-001',
  'FIRM-CLI-002': 'FIRM-CLI-001',
};

const ROUTE_GROUP_MAP: Partial<Record<RouteKey, string>> = {
  'FIRM-DASH-001': 'firm-ops',
  'FIRM-CLI-001': 'firm-ops',
  'FIRM-ONB-001': 'firm-ops',
  'FIRM-OPS-001': 'firm-admin',
  'FIRM-AUD-001': 'firm-admin',
  'FIRM-SET-001': 'firm-admin',
  'ACC-CASH-001': 'ops-daily',
  'ACC-PUR-001': 'ops-daily',
  'ACC-SAL-001': 'ops-daily',
  'ACC-INV-001': 'ops-daily',
  'ACC-INV-004': 'ops-daily',
  'ACC-ARAP-001': 'ops-daily',
  'ACC-AST-001': 'assets-payroll',
  'ACC-PAY-001': 'assets-payroll',
  'ACC-CON-001': 'assets-payroll',
  'ACC-SVC-001': 'assets-payroll',
  'ACC-GL-001': 'gl-tax-rep',
  'ACC-GL-002': 'gl-tax-rep',
  'ACC-GL-004': 'gl-tax-rep',
  'ACC-GL-005': 'gl-tax-rep',
  'ACC-GL-006': 'gl-tax-rep',
  'ACC-GL-007': 'gl-tax-rep',
  'ACC-TAX-001': 'gl-tax-rep',
  'ACC-REP-001': 'gl-tax-rep',
  'ACC-MDM-001': 'mdm-setup',
  'ACC-MDM-002': 'mdm-setup',
  'ACC-MDM-003': 'mdm-setup',
  'ACC-SET-001': 'mdm-setup',
  'ACC-SET-002': 'mdm-setup',
  'ACC-SET-003': 'mdm-setup',
  'ACC-SET-004': 'mdm-setup',
  'ACC-DOC-001': 'mdm-setup',
  'ACC-AUD-001': 'mdm-setup',
};

/** Maps detail/form sub-routes to their parent sidebar key and accordion group. */
export function resolveMenuSelection(route: RouteKey): {
  selectedKey: RouteKey;
  openGroup: string | null;
} {
  const selectedKey = SUB_ROUTE_PARENT[route] ?? route;
  if (selectedKey === 'ACC-DASH-001' || selectedKey === 'AUTH-002') {
    return { selectedKey, openGroup: null };
  }
  const openGroup = ROUTE_GROUP_MAP[selectedKey] ?? (route.startsWith('FIRM-') ? 'firm-ops' : 'ops-daily');
  return { selectedKey, openGroup };
}

interface CommandItem {
  key: RouteKey;
  label: string;
  group: string;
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
  const screens = Grid.useBreakpoint();
  const isMobile = screens.lg === false;
  const [collapsed, setCollapsed] = useState(false);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [cmdOpen, setCmdOpen] = useState(false);
  const [cmdQuery, setCmdQuery] = useState('');

  const isFirmPlane = activeRoute.startsWith('FIRM-') || activeRoute === 'AUTH-002';
  const activeClient = clients.find((c) => c.company_id === me.active_company_id);
  const canEnterClient = activeClient?.status === 'ACTIVE';
  const { selectedKey, openGroup } = resolveMenuSelection(activeRoute);
  const [openKeys, setOpenKeys] = useState<string[]>(() => (openGroup ? [openGroup] : []));

  useEffect(() => {
    if (openGroup) {
      setOpenKeys((prev) => (prev.includes(openGroup) ? prev : [openGroup]));
    }
  }, [openGroup]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setCmdOpen((v) => {
          if (!v) setCmdQuery('');
          return !v;
        });
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  const menuItems: MenuProps['items'] = useMemo(
    () =>
      isFirmPlane
        ? [
            {
              key: 'firm-ops',
              icon: <DashboardOutlined />,
              label: 'Điều hành Văn phòng',
              children: [
                { key: 'FIRM-DASH-001', icon: <DashboardOutlined />, label: 'Tổng quan Văn phòng' },
                { key: 'FIRM-CLI-001', icon: <TeamOutlined />, label: 'Danh sách Khách hàng' },
                { key: 'FIRM-ONB-001', icon: <UserAddOutlined />, label: 'Tiếp nhận Khách hàng' },
              ],
            },
            ...(me.is_system_admin === true
              ? [
                  {
                    key: 'firm-admin',
                    icon: <SafetyCertificateOutlined />,
                    label: 'Quản trị Hệ thống',
                    children: [
                      { key: 'FIRM-OPS-001', icon: <SafetyCertificateOutlined />, label: 'CSDL & Sao lưu SHA-256' },
                      { key: 'FIRM-AUD-001', icon: <AuditOutlined />, label: 'Nhật ký Hệ thống' },
                      { key: 'FIRM-SET-001', icon: <SettingOutlined />, label: 'Cài đặt Văn phòng' },
                    ],
                  },
                ]
              : []),
          ]
        : [
            { key: 'ACC-DASH-001', icon: <DashboardOutlined />, label: 'Bàn làm việc' },
            {
              key: 'ops-daily',
              icon: <ShoppingCartOutlined />,
              label: 'Nghiệp vụ hàng ngày',
              children: [
                { key: 'ACC-CASH-001', icon: <BankOutlined />, label: 'Tiền mặt & Ngân hàng' },
                { key: 'ACC-PUR-001', icon: <ShoppingCartOutlined />, label: 'Mua hàng' },
                { key: 'ACC-PUR-004', icon: <FileTextOutlined />, label: 'Mua dịch vụ' },
                { key: 'ACC-SAL-001', icon: <ShopOutlined />, label: 'Bán hàng' },
                { key: 'ACC-SAL-004', icon: <FileTextOutlined />, label: 'Bán dịch vụ' },
                { key: 'ACC-INV-001', icon: <InboxOutlined />, label: 'Kho: Nhập / Xuất / Chuyển' },
                { key: 'ACC-INV-004', icon: <CalculatorOutlined />, label: 'Kho: Tính giá BQGQ' },
                { key: 'ACC-ARAP-001', icon: <TeamOutlined />, label: 'Công nợ (131 / 331)' },
              ],
            },
            {
              key: 'assets-payroll',
              icon: <ToolOutlined />,
              label: 'Tài sản · Lương · Dự án',
              children: [
                { key: 'ACC-AST-001', icon: <ToolOutlined />, label: 'TSCĐ & CP trả trước' },
                { key: 'ACC-PAY-001', icon: <TeamOutlined />, label: 'Tiền lương & BHXH' },
                ...(enableConstruction
                  ? [{ key: 'ACC-CON-001', icon: <BuildOutlined />, label: 'Xây lắp' }]
                  : []),
                ...(enableServices
                  ? [{ key: 'ACC-SVC-001', icon: <AppstoreOutlined />, label: 'Dịch vụ' }]
                  : []),
              ],
            },
            {
              key: 'gl-tax-rep',
              icon: <BarChartOutlined />,
              label: 'Tổng hợp · Thuế · BCTC',
              children: [
                { key: 'ACC-GL-001', icon: <FileTextOutlined />, label: 'Danh sách Chứng từ' },
                { key: 'ACC-GL-002', icon: <FileAddOutlined />, label: 'Lập Chứng từ' },
                { key: 'ACC-GL-004', icon: <BookOutlined />, label: 'Sổ cái & NKC' },
                { key: 'ACC-GL-005', icon: <CalculatorOutlined />, label: 'Bảng cân đối TK' },
                { key: 'ACC-GL-007', icon: <BankOutlined />, label: 'Tỷ giá & Đánh giá lại' },
                { key: 'ACC-GL-006', icon: <CalendarOutlined />, label: 'Khóa sổ cuối kỳ' },
                { key: 'ACC-TAX-001', icon: <FileTextOutlined />, label: 'Thuế GTGT · TNDN · TNCN' },
                { key: 'ACC-REP-001', icon: <BarChartOutlined />, label: 'Báo cáo Tài chính' },
              ],
            },
            {
              key: 'mdm-setup',
              icon: <SettingOutlined />,
              label: 'Danh mục & Thiết lập',
              children: [
                { key: 'ACC-MDM-001', icon: <TeamOutlined />, label: 'Danh mục Đối tác' },
                { key: 'ACC-MDM-002', icon: <AppstoreOutlined />, label: 'Vật tư & Hàng hóa' },
                { key: 'ACC-MDM-003', icon: <InboxOutlined />, label: 'Kho hàng & ĐVT' },
                { key: 'ACC-SET-001', icon: <BankOutlined />, label: 'Thông tin & Chế độ' },
                { key: 'ACC-SET-002', icon: <CalendarOutlined />, label: 'Kỳ kế toán' },
                { key: 'ACC-SET-003', icon: <BookOutlined />, label: 'Hệ thống Tài khoản' },
                { key: 'ACC-SET-004', icon: <CalculatorOutlined />, label: 'Số dư Đầu kỳ' },
                { key: 'ACC-DOC-001', icon: <FolderOpenOutlined />, label: 'Kho Tài liệu' },
                { key: 'ACC-AUD-001', icon: <AuditOutlined />, label: 'Nhật ký Thao tác' },
              ],
            },
          ],
    [isFirmPlane, me.is_system_admin, enableConstruction, enableServices],
  );

  const commandItems: CommandItem[] = useMemo(() => {
    const firm: CommandItem[] = [
      { key: 'FIRM-DASH-001', label: 'Tổng quan Văn phòng', group: 'Văn phòng' },
      { key: 'FIRM-CLI-001', label: 'Danh sách Khách hàng', group: 'Văn phòng' },
      { key: 'FIRM-ONB-001', label: 'Tiếp nhận Khách hàng', group: 'Văn phòng' },
      ...(me.is_system_admin === true
        ? ([
            { key: 'FIRM-OPS-001', label: 'CSDL & Sao lưu SHA-256', group: 'Quản trị Hệ thống' },
            { key: 'FIRM-AUD-001', label: 'Nhật ký Hệ thống', group: 'Quản trị Hệ thống' },
            { key: 'FIRM-SET-001', label: 'Cài đặt Văn phòng', group: 'Quản trị Hệ thống' },
          ] as CommandItem[])
        : []),
      { key: 'AUTH-002', label: 'Hồ sơ & Đổi mật khẩu', group: 'Tài khoản' },
    ];
    if (!canEnterClient) return firm;
    const client: CommandItem[] = [
      { key: 'ACC-DASH-001', label: 'Bàn làm việc', group: 'Khách hàng' },
      { key: 'ACC-CASH-001', label: 'Tiền mặt & Ngân hàng', group: 'Nghiệp vụ' },
      { key: 'ACC-CASH-002', label: 'Lập Phiếu Thu / Chi công nợ', group: 'Lập nhanh' },
      { key: 'ACC-PUR-001', label: 'Mua hàng', group: 'Nghiệp vụ' },
      { key: 'ACC-PUR-002', label: 'Lập Hóa đơn Mua hàng', group: 'Lập nhanh' },
      { key: 'ACC-PUR-004', label: 'Mua dịch vụ', group: 'Lập nhanh' },
      { key: 'ACC-SAL-001', label: 'Bán hàng', group: 'Nghiệp vụ' },
      { key: 'ACC-SAL-002', label: 'Lập Hóa đơn Bán hàng', group: 'Lập nhanh' },
      { key: 'ACC-SAL-004', label: 'Bán dịch vụ', group: 'Lập nhanh' },
      { key: 'ACC-INV-001', label: 'Kho: Nhập / Xuất / Chuyển', group: 'Nghiệp vụ' },
      { key: 'ACC-INV-004', label: 'Kho: Tính giá BQGQ', group: 'Nghiệp vụ' },
      { key: 'ACC-ARAP-001', label: 'Công nợ (131 / 331)', group: 'Nghiệp vụ' },
      { key: 'ACC-AST-001', label: 'TSCĐ & CP trả trước', group: 'Tài sản & Lương' },
      { key: 'ACC-PAY-001', label: 'Tiền lương & BHXH', group: 'Tài sản & Lương' },
      ...(enableConstruction ? [{ key: 'ACC-CON-001', label: 'Xây lắp', group: 'Dự án' } as CommandItem] : []),
      ...(enableServices ? [{ key: 'ACC-SVC-001', label: 'Dịch vụ', group: 'Dự án' } as CommandItem] : []),
      { key: 'ACC-GL-001', label: 'Danh sách Chứng từ', group: 'Tổng hợp' },
      { key: 'ACC-GL-002', label: 'Lập Chứng từ kế toán (PKT)', group: 'Lập nhanh' },
      { key: 'ACC-GL-004', label: 'Sổ cái & NKC', group: 'Tổng hợp' },
      { key: 'ACC-GL-005', label: 'Bảng cân đối Tài khoản', group: 'Tổng hợp' },
      { key: 'ACC-GL-006', label: 'Khóa sổ cuối kỳ', group: 'Tổng hợp' },
      { key: 'ACC-GL-007', label: 'Tỷ giá & Đánh giá lại', group: 'Tổng hợp' },
      { key: 'ACC-TAX-001', label: 'Thuế GTGT · TNDN · TNCN', group: 'Thuế & BCTC' },
      { key: 'ACC-REP-001', label: 'Báo cáo Tài chính', group: 'Thuế & BCTC' },
      { key: 'ACC-MDM-001', label: 'Danh mục Đối tác (131/331)', group: 'Danh mục' },
      { key: 'ACC-MDM-002', label: 'Vật tư & Hàng hóa', group: 'Danh mục' },
      { key: 'ACC-MDM-003', label: 'Kho hàng & ĐVT', group: 'Danh mục' },
      { key: 'ACC-SET-001', label: 'Thông tin & Chế độ kế toán', group: 'Thiết lập' },
      { key: 'ACC-SET-002', label: 'Kỳ kế toán', group: 'Thiết lập' },
      { key: 'ACC-SET-003', label: 'Hệ thống Tài khoản', group: 'Thiết lập' },
      { key: 'ACC-SET-004', label: 'Số dư Đầu kỳ', group: 'Thiết lập' },
      { key: 'ACC-DOC-001', label: 'Kho Tài liệu', group: 'Hệ thống' },
      { key: 'ACC-AUD-001', label: 'Nhật ký Thao tác', group: 'Hệ thống' },
    ];
    return [...client, ...firm];
  }, [me.is_system_admin, canEnterClient, enableConstruction, enableServices]);

  const filteredCommands = useMemo(() => {
    const q = cmdQuery.trim().toLowerCase();
    if (!q) return commandItems.slice(0, 12);
    return commandItems.filter(
      (item) =>
        item.label.toLowerCase().includes(q) ||
        item.group.toLowerCase().includes(q) ||
        item.key.toLowerCase().includes(q),
    );
  }, [commandItems, cmdQuery]);

  const quickCreateMenu: MenuProps['items'] = [
    { key: 'ACC-GL-002', icon: <FileAddOutlined />, label: 'Chứng từ kế toán (PKT)' },
    { key: 'ACC-CASH-002', icon: <BankOutlined />, label: 'Phiếu Thu / Chi công nợ' },
    { key: 'ACC-PUR-002', icon: <ShoppingCartOutlined />, label: 'Hóa đơn Mua hàng' },
    { key: 'ACC-PUR-004', icon: <FileTextOutlined />, label: 'Hóa đơn Mua dịch vụ' },
    { key: 'ACC-SAL-002', icon: <ShopOutlined />, label: 'Hóa đơn Bán hàng' },
    { key: 'ACC-SAL-004', icon: <FileTextOutlined />, label: 'Hóa đơn Bán dịch vụ' },
    { key: 'ACC-INV-002', icon: <InboxOutlined />, label: 'Phiếu Nhập / Xuất / Chuyển kho' },
  ];

  const userMenu: MenuProps['items'] = [
    { key: 'AUTH-002', icon: <UserOutlined />, label: 'Hồ sơ & Đổi mật khẩu' },
    { type: 'divider' },
    { key: 'LOGOUT', icon: <LogoutOutlined />, label: 'Đăng xuất', danger: true },
  ];

  const handleMenuNavigate = (route: RouteKey) => {
    onNavigate(route);
    setDrawerOpen(false);
  };

  const siderBody = (isDrawer: boolean) => (
    <>
      <div
        style={{
          height: 56,
          display: 'flex',
          alignItems: 'center',
          justifyContent: !isDrawer && collapsed ? 'center' : 'space-between',
          padding: '0 16px',
          borderBottom: '1px solid #e2e8f0',
        }}
      >
        <Typography.Text strong style={{ color: '#4f46e5', fontSize: 16 }}>
          {!isDrawer && collapsed ? 'AC' : 'accounting'}
        </Typography.Text>
      </div>

      {!isFirmPlane && (
        <div style={{ padding: !isDrawer && collapsed ? '12px 10px 4px' : '12px 14px 4px' }}>
          <Dropdown
            trigger={['click']}
            menu={{
              items: quickCreateMenu,
              onClick: ({ key }) => handleMenuNavigate(key as RouteKey),
            }}
          >
            <Button type="primary" icon={<PlusOutlined />} block>
              {!isDrawer && collapsed ? null : 'Lập nhanh'}
            </Button>
          </Dropdown>
        </div>
      )}

      <Menu
        mode="inline"
        selectedKeys={[selectedKey]}
        openKeys={!isDrawer && collapsed ? undefined : openKeys}
        onOpenChange={(keys) => {
          const latest = keys.find((k) => !openKeys.includes(k));
          setOpenKeys(latest ? [latest] : keys.slice(-1));
        }}
        items={menuItems}
        onClick={({ key }) => handleMenuNavigate(key as RouteKey)}
        style={{ borderRight: 0, marginTop: 4 }}
      />
    </>
  );

  return (
    <Layout style={{ minHeight: '100vh' }}>
      {!isMobile ? (
        <Sider
          collapsible
          collapsed={collapsed}
          onCollapse={setCollapsed}
          width={248}
          collapsedWidth={64}
          theme="light"
          style={{ borderRight: '1px solid #e2e8f0' }}
        >
          {siderBody(false)}
        </Sider>
      ) : (
        <Drawer
          placement="left"
          aria-label="Menu điều hướng"
          open={drawerOpen}
          onClose={() => setDrawerOpen(false)}
          width={260}
          styles={{ body: { padding: 0 } }}
        >
          {siderBody(true)}
        </Drawer>
      )}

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
            {isMobile && (
              <Button icon={<MenuOutlined />} onClick={() => setDrawerOpen(true)} aria-label="Mở menu" />
            )}
            <Segmented
              value={isFirmPlane ? 'FIRM' : 'CLIENT'}
              options={[
                { label: 'Văn phòng', value: 'FIRM' },
                { label: 'Khách hàng', value: 'CLIENT', disabled: !canEnterClient },
              ]}
              onChange={(val) => {
                if (val === 'FIRM') {
                  onNavigate('FIRM-DASH-001');
                } else if (canEnterClient) {
                  onNavigate('ACC-DASH-001');
                }
              }}
            />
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
            <Button
              icon={<SearchOutlined />}
              onClick={() => {
                setCmdQuery('');
                setCmdOpen(true);
              }}
            >
              Tìm nhanh (Ctrl+K)
            </Button>
            <Dropdown
              trigger={['click']}
              menu={{
                items: userMenu,
                onClick: ({ key }) => {
                  if (key === 'LOGOUT') onLogout();
                  else onNavigate('AUTH-002');
                },
              }}
            >
              <Button type="text">
                <Space size={6}>
                  <Avatar size="small" icon={<UserOutlined />} style={{ backgroundColor: '#4f46e5' }} />
                  <Typography.Text ellipsis style={{ maxWidth: 150, display: 'inline-block' }}>
                    {me.full_name}
                  </Typography.Text>
                  <DownOutlined style={{ fontSize: 10 }} />
                </Space>
              </Button>
            </Dropdown>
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

      <Modal
        title="Đi tới nhanh chức năng (Ctrl+K)"
        open={cmdOpen}
        onCancel={() => setCmdOpen(false)}
        footer={null}
        destroyOnHidden
      >
        <Input
          autoFocus
          allowClear
          prefix={<SearchOutlined />}
          placeholder="Nhập tên chức năng hoặc mã màn hình..."
          value={cmdQuery}
          onChange={(e) => setCmdQuery(e.target.value)}
          onPressEnter={() => {
            if (filteredCommands[0]) {
              handleMenuNavigate(filteredCommands[0].key);
              setCmdOpen(false);
            }
          }}
          style={{ marginBottom: 12 }}
        />
        <List
          size="small"
          dataSource={filteredCommands}
          locale={{ emptyText: 'Không tìm thấy chức năng phù hợp.' }}
          renderItem={(item) => (
            <List.Item
              style={{ cursor: 'pointer' }}
              onClick={() => {
                handleMenuNavigate(item.key);
                setCmdOpen(false);
              }}
            >
              <Space style={{ width: '100%', justifyContent: 'space-between' }}>
                <Typography.Text>{item.label}</Typography.Text>
                <Tag>{item.group}</Tag>
              </Space>
            </List.Item>
          )}
        />
      </Modal>
    </Layout>
  );
}
