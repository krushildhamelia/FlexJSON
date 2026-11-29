export interface FixFieldDef {
  tag: number;
  name: string;
  fieldType: string;
  values: Record<string, string>;
  isCustom?: boolean;
}

export interface FixMessageDef {
  name: string;
  msgType: string;
  msgCat: string;
  items: unknown[];
}

export interface FixDictionaryData {
  id: string;
  fixType: string;
  major: number;
  minor: number;
  servicePack: number;
  source: string; // 'builtin' | 'official' | 'uploaded' | 'modified'
  fieldsByTag: Record<string, FixFieldDef>;
  fieldsByName: Record<string, number>;
  header: unknown[];
  trailer: unknown[];
  messages: Record<string, FixMessageDef>;
  components: Record<string, unknown[]>;
}

export interface FixDictionarySummary {
  id: string;
  fixType: string;
  major: number;
  minor: number;
  servicePack: number;
  source: string;
  fieldCount: number;
  messageCount: number;
  componentCount: number;
}

export interface CustomFixField {
  tag: number;
  name: string;
  fieldType: string;
  values: Record<string, string>;
  targetDictionary: string; // '*' or specific id like 'FIX.4.4'
  groupMemberTags: number[];
}

export interface OfficialFixSpecEntry {
  id: string;
  label: string;
  fileName: string;
}

export const DEFAULT_QUICKFIX_BASE_URL =
  'https://raw.githubusercontent.com/quickfix/quickfix/master/spec';

export const OFFICIAL_FIX_SPECS: OfficialFixSpecEntry[] = [
  { id: 'FIX.4.0', label: 'FIX 4.0', fileName: 'FIX40.xml' },
  { id: 'FIX.4.1', label: 'FIX 4.1', fileName: 'FIX41.xml' },
  { id: 'FIX.4.2', label: 'FIX 4.2', fileName: 'FIX42.xml' },
  { id: 'FIX.4.3', label: 'FIX 4.3', fileName: 'FIX43.xml' },
  { id: 'FIX.4.4', label: 'FIX 4.4', fileName: 'FIX44.xml' },
  { id: 'FIX.5.0', label: 'FIX 5.0', fileName: 'FIX50.xml' },
  { id: 'FIX.5.0SP1', label: 'FIX 5.0 SP1', fileName: 'FIX50SP1.xml' },
  { id: 'FIX.5.0SP2', label: 'FIX 5.0 SP2', fileName: 'FIX50SP2.xml' },
  { id: 'FIXT.1.1', label: 'FIXT 1.1 (FIX.T.1.1)', fileName: 'FIXT11.xml' },
];

const DB_NAME = 'flexjson_fix_db';
const DB_VERSION = 1;
const STORE_DICTS = 'dictionaries';
const STORE_META = 'meta';
const CUSTOM_FIELDS_KEY = 'custom_fix_fields';
const LOCALSTORAGE_CUSTOM_KEY = 'flexjson.customFixFields';

function openDb(): Promise<IDBDatabase | null> {
  if (typeof indexedDB === 'undefined') return Promise.resolve(null);
  return new Promise((resolve) => {
    const req = indexedDB.open(DB_NAME, DB_VERSION);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains(STORE_DICTS)) {
        db.createObjectStore(STORE_DICTS, { keyPath: 'id' });
      }
      if (!db.objectStoreNames.contains(STORE_META)) {
        db.createObjectStore(STORE_META, { keyPath: 'key' });
      }
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => resolve(null);
  });
}

export async function loadSavedDictionaries(): Promise<FixDictionaryData[]> {
  const db = await openDb();
  if (!db) return [];
  return new Promise((resolve) => {
    const tx = db.transaction(STORE_DICTS, 'readonly');
    const store = tx.objectStore(STORE_DICTS);
    const req = store.getAll();
    req.onsuccess = () => resolve((req.result as FixDictionaryData[]) || []);
    req.onerror = () => resolve([]);
  });
}

export async function saveDictionaryToStorage(dict: FixDictionaryData): Promise<void> {
  const db = await openDb();
  if (!db) return;
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE_DICTS, 'readwrite');
    const store = tx.objectStore(STORE_DICTS);
    store.put(dict);
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
  });
}

export async function deleteDictionaryFromStorage(id: string): Promise<void> {
  const db = await openDb();
  if (!db) return;
  return new Promise((resolve) => {
    const tx = db.transaction(STORE_DICTS, 'readwrite');
    tx.objectStore(STORE_DICTS).delete(id);
    tx.oncomplete = () => resolve();
    tx.onerror = () => resolve();
  });
}

export async function loadCustomFieldsFromStorage(): Promise<CustomFixField[]> {
  const db = await openDb();
  if (db) {
    const fromIdb = await new Promise<CustomFixField[] | null>((resolve) => {
      const tx = db.transaction(STORE_META, 'readonly');
      const req = tx.objectStore(STORE_META).get(CUSTOM_FIELDS_KEY);
      req.onsuccess = () => resolve(req.result?.value ?? null);
      req.onerror = () => resolve(null);
    });
    if (Array.isArray(fromIdb)) return fromIdb;
  }
  try {
    const raw = localStorage.getItem(LOCALSTORAGE_CUSTOM_KEY);
    if (raw) return JSON.parse(raw) as CustomFixField[];
  } catch {
    // ignore
  }
  return [];
}

export async function saveCustomFieldsToStorage(fields: CustomFixField[]): Promise<void> {
  try {
    localStorage.setItem(LOCALSTORAGE_CUSTOM_KEY, JSON.stringify(fields));
  } catch {
    // ignore
  }
  const db = await openDb();
  if (!db) return;
  return new Promise((resolve) => {
    const tx = db.transaction(STORE_META, 'readwrite');
    tx.objectStore(STORE_META).put({ key: CUSTOM_FIELDS_KEY, value: fields });
    tx.oncomplete = () => resolve();
    tx.onerror = () => resolve();
  });
}
