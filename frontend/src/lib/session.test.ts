import { describe, expect, it } from 'vitest';
import { canAccessPlatformAdmin, canAccessTab } from './session.svelte';

describe('session RBAC', () => {
  it('separates platform admin access from client accounting roles', () => {
    expect(canAccessPlatformAdmin('platform_admin')).toBe(true);
    expect(canAccessPlatformAdmin('none')).toBe(false);
  });

  it('enforces least-privilege for viewer and clerk', () => {
    expect(canAccessTab('viewer', 'reports')).toBe(true);
    expect(canAccessTab('viewer', 'gl')).toBe(false);
    expect(canAccessTab('viewer', 'admin')).toBe(false);

    expect(canAccessTab('clerk', 'gl')).toBe(true);
    expect(canAccessTab('clerk', 'close')).toBe(false);
    expect(canAccessTab('clerk', 'admin')).toBe(false);
  });
});
