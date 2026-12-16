export type UserRole = 'admin' | 'controller' | 'clerk' | 'viewer';
export type PlatformRole = 'platform_admin' | 'none';

export type NavTab =
  | 'dashboard'
  | 'gl'
  | 'cash'
  | 'apar'
  | 'inv'
  | 'tax'
  | 'practice'
  | 'close'
  | 'opening'
  | 'reports'
  | 'admin'
  | 'setup'
  | 'master'
  | 'bank';

export interface CompanyOption {
  id: string;
  name: string;
  regime?: string;
}

const ROLE_TABS: Record<UserRole, NavTab[]> = {
  admin: ['dashboard', 'gl', 'cash', 'apar', 'inv', 'tax', 'practice', 'close', 'opening', 'reports', 'admin', 'setup', 'master', 'bank'],
  controller: ['dashboard', 'gl', 'cash', 'apar', 'inv', 'tax', 'practice', 'close', 'opening', 'reports', 'setup', 'master', 'bank'],
  clerk: ['dashboard', 'gl', 'cash', 'apar', 'inv', 'tax', 'reports', 'master'],
  viewer: ['dashboard', 'reports'],
};

export function canAccessTab(role: UserRole, tab: NavTab): boolean {
  return ROLE_TABS[role]?.includes(tab) ?? false;
}

export function canAccessPlatformAdmin(platformRole: PlatformRole): boolean {
  return platformRole === 'platform_admin';
}
