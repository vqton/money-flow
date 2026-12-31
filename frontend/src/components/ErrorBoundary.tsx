import { Component, type ErrorInfo, type ReactNode } from 'react';
import { Button, Card, Result } from 'antd';

interface ErrorBoundaryProps {
  children: ReactNode;
}

interface ErrorBoundaryState {
  hasError: boolean;
  errorMessage: string;
}

export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = {
    hasError: false,
    errorMessage: '',
  };

  static getDerivedStateFromError(error: unknown): ErrorBoundaryState {
    const message =
      error instanceof Error
        ? error.message
        : typeof error === 'string'
          ? error
          : '';
    return {
      hasError: true,
      errorMessage: message || 'Lỗi không xác định',
    };
  }

  componentDidCatch(error: unknown, info: ErrorInfo): void {
    console.error('Uncaught UI error:', error, info.componentStack);
  }

  render() {
    if (this.state.hasError) {
      return (
        <div
          style={{
            minHeight: '100vh',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            padding: 24,
            background: '#f8fafc',
          }}
        >
          <Card style={{ maxWidth: 520, width: '100%' }}>
            <Result
              status="error"
              title="Đã xảy ra lỗi hiển thị"
              subTitle={this.state.errorMessage || 'Ứng dụng gặp sự cố ngoài ý muốn.'}
              extra={
                <Button type="primary" onClick={() => window.location.reload()}>
                  Tải lại trang
                </Button>
              }
            />
          </Card>
        </div>
      );
    }
    return this.props.children;
  }
}
