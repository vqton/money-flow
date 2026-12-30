import { describe, expect, it } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { ApiClientError } from '../api/client';
import { LoginPage, mapLoginError } from './LoginPage';

describe('LoginPage MISA AMIS UX & error mapping', () => {
  it('renders MoneyFlow branding, statutory badge, and backed login controls', () => {
    const html = renderToStaticMarkup(<LoginPage onSuccess={() => {}} />);
    expect(html).toContain('MoneyFlow Kế toán');
    expect(html).toContain('TT99/2025 · TT133/2016 · Luật 88/2015');
    expect(html).toContain('Đăng nhập hệ thống');
    expect(html).toContain('Tên đăng nhập');
    expect(html).toContain('Mật khẩu');
    expect(html).toContain('Đăng nhập');
    expect(html).toContain('Tài khoản do Quản trị viên nội bộ cấp');
    // Honest UI: no unbacked QR / Google / self-signup links
    expect(html).not.toContain('Google');
    expect(html).not.toContain('Đăng ký dùng thử');
  });

  it('maps 401, 429, and generic errors cleanly', () => {
    expect(mapLoginError(new ApiClientError(401, 'UNAUTHORIZED', 'bad creds'))).toBe(
      'Sai tên đăng nhập hoặc mật khẩu',
    );
    expect(mapLoginError(new ApiClientError(429, 'RATE_LIMITED', 'too many'))).toContain(
      'tạm khóa',
    );
    expect(mapLoginError(new Error('Network down'))).toBe('Network down');
  });
});
