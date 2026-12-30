import { describe, expect, it, vi } from 'vitest';
import {
  isValidVietnameseTaxCode,
  lookupVietQrBusiness,
  splitVietnameseAddress,
} from './vietqr';

describe('vietqr tax code lookup & 2-level address parser', () => {
  it('validates 10-digit and 13-digit MST formats', () => {
    expect(isValidVietnameseTaxCode('0316794479')).toBe(true);
    expect(isValidVietnameseTaxCode('0316794479-001')).toBe(false);
    expect(isValidVietnameseTaxCode('0316794479001')).toBe(true);
    expect(isValidVietnameseTaxCode('12345')).toBe(false);
  });

  it('splits full address into province and wardStreet and strips trailing Việt Nam', () => {
    const parsed = splitVietnameseAddress(
      'I.102D, Nhà A, Khu CNPM, Phường Linh Trung, Thành phố Thủ Đức, Thành phố Hồ Chí Minh, Việt Nam',
    );
    expect(parsed.province).toBe('Thành phố Hồ Chí Minh');
    expect(parsed.wardStreet).toBe(
      'I.102D, Nhà A, Khu CNPM, Phường Linh Trung, Thành phố Thủ Đức',
    );

    expect(splitVietnameseAddress('Số 10 Đường Láng')).toEqual({
      province: '',
      wardStreet: 'Số 10 Đường Láng',
    });
  });

  it('parses successful VietQR business response', async () => {
    const mockFetch = vi.fn().mockResolvedValue({
      ok: true,
      json: async () => ({
        code: '00',
        desc: 'Success',
        data: {
          id: '0316794479',
          name: 'CÔNG TY TNHH CASSO',
          shortName: 'CASSO',
          address: 'Phường Linh Trung, Thành phố Hồ Chí Minh, Việt Nam',
        },
      }),
    });

    const result = await lookupVietQrBusiness('0316794479', mockFetch as unknown as typeof fetch);
    expect(result).toEqual({
      taxCode: '0316794479',
      name: 'CÔNG TY TNHH CASSO',
      shortName: 'CASSO',
      province: 'Thành phố Hồ Chí Minh',
      wardStreet: 'Phường Linh Trung',
    });
  });

  it('handles offline TypeError and invalid MST gracefully', async () => {
    await expect(lookupVietQrBusiness('123')).rejects.toThrow('10 hoặc 13 chữ số');

    const offlineFetch = vi.fn().mockRejectedValue(new TypeError('Failed to fetch'));
    await expect(
      lookupVietQrBusiness('0316794479', offlineFetch as unknown as typeof fetch),
    ).rejects.toThrow('offline');
  });
});
