import { openDB, type IDBPDatabase } from 'idb';

export interface EncryptedDraftRecord {
  local_id: string;
  entity_type: string;
  updated_at: string;
  iv: Uint8Array;
  payload_ciphertext: ArrayBuffer;
}

export interface OutboxRecord {
  command_id: string;
  company_id: string;
  entity_type: string;
  entity_id: string;
  expected_version: number;
  created_at: string;
  retry_count: number;
  status: 'PENDING' | 'SYNCING' | 'CONFLICT' | 'FAILED';
  iv: Uint8Array;
  payload_ciphertext: ArrayBuffer;
}

export async function openCompanyOfflineDb(userId: string, companyId: string): Promise<IDBPDatabase> {
  return openDB(`mf_offline_${userId}_${companyId}`, 1, {
    upgrade(db) {
      if (!db.objectStoreNames.contains('drafts')) {
        const drafts = db.createObjectStore('drafts', { keyPath: 'local_id' });
        drafts.createIndex('by_updated_at', 'updated_at');
        drafts.createIndex('by_entity_type', 'entity_type');
      }
      if (!db.objectStoreNames.contains('outbox')) {
        const outbox = db.createObjectStore('outbox', { keyPath: 'command_id' });
        outbox.createIndex('by_created_at', 'created_at');
        outbox.createIndex('by_status', 'status');
      }
      if (!db.objectStoreNames.contains('meta')) {
        db.createObjectStore('meta', { keyPath: 'key' });
      }
    },
  });
}
