import { describe, expect, it } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { ErrorBoundary } from './ErrorBoundary';

describe('ErrorBoundary', () => {
  it('renders children transparently when no error occurs', () => {
    const html = renderToStaticMarkup(
      <ErrorBoundary>
        <div>Nội dung bình thường</div>
      </ErrorBoundary>,
    );
    expect(html).toContain('Nội dung bình thường');
  });

  it('derives error state and renders recovery UI when getDerivedStateFromError triggers', () => {
    const derived = ErrorBoundary.getDerivedStateFromError(new Error('BOOT_CRASH_TEST'));
    expect(derived).toEqual({ hasError: true, errorMessage: 'BOOT_CRASH_TEST' });

    const boundary = new ErrorBoundary({ children: null });
    boundary.state = derived;
    const html = renderToStaticMarkup(boundary.render() as React.ReactElement);
    expect(html).toContain('Đã xảy ra lỗi hiển thị');
    expect(html).toContain('BOOT_CRASH_TEST');
    expect(html).toContain('Tải lại trang');
  });

  it('handles empty Error messages and non-Error throws without crashing', () => {
    expect(ErrorBoundary.getDerivedStateFromError(new Error(''))).toEqual({
      hasError: true,
      errorMessage: 'Lỗi không xác định',
    });
    expect(ErrorBoundary.getDerivedStateFromError(null)).toEqual({
      hasError: true,
      errorMessage: 'Lỗi không xác định',
    });
    expect(ErrorBoundary.getDerivedStateFromError('RAW_STRING_THROW')).toEqual({
      hasError: true,
      errorMessage: 'RAW_STRING_THROW',
    });
  });
});
