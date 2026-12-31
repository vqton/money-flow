import { describe, expect, it } from 'vitest';
import viteConfig from '../vite.config';

describe('vite.config.ts dev boot stability', () => {
  it('pins IPv4 host, disables dev browser cache, preserves proxy/preview, and pre-bundles core deps', () => {
    const cfg = viteConfig as {
      server?: {
        host?: string;
        port?: number;
        headers?: Record<string, string>;
        proxy?: Record<string, string>;
      };
      preview?: { headers?: Record<string, string> };
      optimizeDeps?: { include?: string[] };
    };

    expect(cfg.server?.host).toBe('127.0.0.1');
    expect(cfg.server?.port).toBe(5173);
    expect(cfg.server?.headers?.['Cache-Control']).toBe('no-store');
    expect(cfg.server?.proxy).toEqual({
      '/api': 'http://127.0.0.1:8080',
      '/health': 'http://127.0.0.1:8080',
    });
    expect(cfg.preview?.headers).toBeUndefined();
    expect(cfg.optimizeDeps?.include).toEqual(
      expect.arrayContaining([
        'react',
        'react-dom',
        'react-router-dom',
        'antd',
        '@ant-design/icons',
        '@tanstack/react-query',
      ]),
    );
  });
});
