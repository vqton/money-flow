import { describe, expect, it } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { TaxReferenceTab } from './TaxReferenceTab';

describe('TaxReferenceTab read-only statutory schedule', () => {
  it('renders VAT 0%/5%/8%/10%/KCT with 01/GTGT indicators and 5-tier PIT brackets', () => {
    const html = renderToStaticMarkup(<TaxReferenceTab />);
    expect(html).toContain('KCT');
    expect(html).toContain('8%');
    expect(html).toContain('Chỉ tiêu [26]');
    expect(html).toContain('Chỉ tiêu [32a]');
    expect(html).toContain('109/2025/QH15');
    expect(html).toContain('35%');
  });
});
