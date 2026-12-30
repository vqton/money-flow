export interface VietQrBusinessData {
  id: string;
  name: string;
  internationalName?: string;
  shortName?: string;
  address?: string;
}

export interface VietQrLookupResult {
  taxCode: string;
  name: string;
  shortName: string;
  province: string;
  wardStreet: string;
}

const VIETQR_BUSINESS_URL = 'https://api.vietqr.io/v2/business';

/** Validates a 10-digit or 13-digit Vietnamese Tax Code (`MST`). */
export function isValidVietnameseTaxCode(raw: string): boolean {
  return /^\d{10}(\d{3})?$/.test(raw.trim());
}

/**
 * Splits a full Vietnamese tax-registry address into the 2-level structure
 * required by Circular 99 / Decree 123 (`province` + `wardStreet`).
 */
export function splitVietnameseAddress(rawAddress?: string | null): {
  province: string;
  wardStreet: string;
} {
  const cleaned = (rawAddress ?? '').trim();
  if (!cleaned) {
    return { province: '', wardStreet: '' };
  }

  const parts = cleaned
    .split(',')
    .map((p) => p.trim())
    .filter((p) => p.length > 0);

  if (
    parts.length >= 2 &&
    (parts[parts.length - 1].toLowerCase() === 'việt nam' ||
      parts[parts.length - 1].toLowerCase() === 'vietnam')
  ) {
    parts.pop();
  }

  if (parts.length < 2) {
    return { province: '', wardStreet: parts[0] ?? cleaned };
  }

  const province = parts[parts.length - 1];
  const wardStreet = parts.slice(0, -1).join(', ');
  return { province, wardStreet };
}

/**
 * Fetches business registration details from VietQR (`GET /v2/business/{taxCode}`)
 * with a 5-second timeout and graceful Vietnamese error messages.
 */
export async function lookupVietQrBusiness(
  taxCodeRaw: string,
  fetchImpl: typeof fetch = fetch,
): Promise<VietQrLookupResult> {
  const taxCode = taxCodeRaw.trim();
  if (!isValidVietnameseTaxCode(taxCode)) {
    throw new Error('Mã số thuế phải gồm đúng 10 hoặc 13 chữ số.');
  }

  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 5000);

  try {
    const res = await fetchImpl(`${VIETQR_BUSINESS_URL}/${encodeURIComponent(taxCode)}`, {
      method: 'GET',
      signal: controller.signal,
    });
    if (!res.ok) {
      throw new Error(`VietQR trả về mã lỗi HTTP ${res.status}.`);
    }
    const json = (await res.json()) as {
      code?: string;
      desc?: string;
      data?: VietQrBusinessData | null;
    };
    if (json.code !== '00' || !json.data || !json.data.name) {
      throw new Error(json.desc || 'Không tìm thấy thông tin doanh nghiệp trên VietQR.');
    }
    const { province, wardStreet } = splitVietnameseAddress(json.data.address);
    return {
      taxCode: json.data.id || taxCode,
      name: json.data.name.trim(),
      shortName: (json.data.shortName ?? '').trim(),
      province,
      wardStreet,
    };
  } catch (err) {
    if (err instanceof Error && err.name === 'AbortError') {
      throw new Error('Quá thời gian kết nối VietQR (5s). Vui lòng nhập thông tin thủ công.');
    }
    if (err instanceof TypeError) {
      throw new Error('Không thể kết nối VietQR (offline). Vui lòng nhập thông tin thủ công.');
    }
    throw err;
  } finally {
    clearTimeout(timer);
  }
}
