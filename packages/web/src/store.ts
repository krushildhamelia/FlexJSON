import { create } from 'zustand';
import {
  parse_with_options,
  register_fix_dictionary_xml,
  register_fix_dictionary_json,
  remove_fix_dictionary,
  set_custom_fix_fields,
  export_fix_dictionary_xml,
  get_fix_dictionaries_summary,
  get_fix_dictionary_details,
} from 'core-wasm';
import {
  type CustomFixField,
  DEFAULT_QUICKFIX_BASE_URL,
  type FixDictionaryData,
  type FixDictionarySummary,
  OFFICIAL_FIX_SPECS,
  deleteDictionaryFromStorage,
  loadCustomFieldsFromStorage,
  loadSavedDictionaries,
  saveCustomFieldsToStorage,
  saveDictionaryToStorage,
} from './fixDictionaryStorage';

export interface UnknownFixTag {
  tag: number;
  sampleValue: string;
  count: number;
}

export interface FragmentMeta {
  format: 'json' | 'xml' | 'fix';
  rootName?: string;
  fixVersion?: string;
  fixAppVersion?: string;
  fixMsgType?: string;
  fixMsgName?: string;
  unknownFixTags?: UnknownFixTag[];
}

export interface ParseResult {
  fragments: NormalizedFragment[];
  warnings: ParseWarning[];
  errors: ParseError[];
}

export interface NormalizedFragment {
  index: number;
  source: Fragment;
  tree: ParseNode;
  json: string;
  meta?: FragmentMeta;
}

export interface Fragment {
  raw: string;
  startOffset: number;
  endOffset: number;
  startLine: number;
  startCol: number;
  type: string;
}

export type QuoteStyle = 'double' | 'single' | 'backtick' | 'none' | 'literal';

export type ParseNode =
  | { kind: 'object'; children: MemberNode[]; raw: string }
  | { kind: 'array'; elements: ParseNode[]; raw: string }
  | { kind: 'string'; value: string; quoteStyle: QuoteStyle; raw: string }
  | { kind: 'number'; value: number; raw: string }
  | { kind: 'boolean'; value: boolean; raw: string }
  | { kind: 'null'; raw: string };

export interface MemberNode {
  key: ParseNode;
  separator: string;
  value: ParseNode;
  raw: string;
}

export interface ParseWarning {
  fragmentIndex: number;
  offset: number;
  line: number;
  col: number;
  code: string;
  message: string;
}

export type ParseError =
  | { UnmatchedBracket: string }
  | { UnexpectedToken: string }
  | { InvalidEscape: string }
  | { DuplicateKey: string }
  | { MaxFragmentSize: string }
  | { Encoding: string };

export type FormatPreference = 'compact' | 'pretty' | 'canonical';
export type InputFormat = 'auto' | 'json' | 'xml' | 'fix';

export interface FixParseOptions {
  includeTagNumbers: boolean;
  includeEnumDescriptions: boolean;
  sectioned: boolean;
  fixVersionOverride: string | null;
  fixAppVersionOverride: string | null;
}

interface State {
  input: string;
  inputFormat: InputFormat;
  fixOptions: FixParseOptions;
  parseResult: ParseResult | null;
  formatPreference: FormatPreference;
  errorCount: number;
  warningCount: number;

  dictionariesSummary: FixDictionarySummary[];
  customFields: CustomFixField[];
  dictionariesInitialized: boolean;
  fetchingStatus: string | null;
  dictModalOpen: boolean;
  dictModalTab: 'dictionaries' | 'custom' | 'inspector';
  prefillUnknownTags: UnknownFixTag[];
}

interface Actions {
  setInput: (input: string) => void;
  setInputFormat: (format: InputFormat) => void;
  setFixOptions: (patch: Partial<FixParseOptions>) => void;
  setFormatPreference: (pref: FormatPreference) => void;
  parseInput: (text?: string) => void;
  clear: () => void;

  openDictModal: (
    tab?: 'dictionaries' | 'custom' | 'inspector',
    prefillTags?: UnknownFixTag[]
  ) => void;
  closeDictModal: () => void;
  initDictionaries: () => Promise<void>;
  refreshDictionariesSummary: () => void;
  fetchDefaultDictionaries: (
    baseUrl?: string,
    targetIds?: string[]
  ) => Promise<{ succeeded: string[]; failed: { id: string; error: string }[] }>;
  uploadDictionaryXml: (xml: string, overrideId?: string) => Promise<FixDictionaryData>;
  saveUpdatedDictionary: (id: string) => Promise<FixDictionaryData>;
  removeDictionary: (id: string) => Promise<void>;
  exportDictionaryXml: (id: string) => string;
  getDictionaryDetails: (id: string) => FixDictionaryData | null;
  saveCustomFields: (fields: CustomFixField[]) => Promise<void>;
}

function runWasmParse(
  text: string,
  inputFormat: InputFormat,
  fixOptions: FixParseOptions
): ParseResult {
  const optionsJson = JSON.stringify({
    format: inputFormat,
    fixOptions: {
      includeTagNumbers: fixOptions.includeTagNumbers,
      includeEnumDescriptions: fixOptions.includeEnumDescriptions,
      sectioned: fixOptions.sectioned,
      fixVersionOverride: fixOptions.fixVersionOverride || null,
      fixAppVersionOverride: fixOptions.fixAppVersionOverride || null,
    },
  });
  return parse_with_options(text, optionsJson) as ParseResult;
}

export const useStore = create<State & Actions>((set, get) => ({
  input: '',
  inputFormat: 'auto',
  fixOptions: {
    includeTagNumbers: false,
    includeEnumDescriptions: true,
    sectioned: false,
    fixVersionOverride: null,
    fixAppVersionOverride: null,
  },
  parseResult: null,
  formatPreference: 'pretty',
  errorCount: 0,
  warningCount: 0,

  dictionariesSummary: [],
  customFields: [],
  dictionariesInitialized: false,
  fetchingStatus: null,
  dictModalOpen: false,
  dictModalTab: 'dictionaries',
  prefillUnknownTags: [],

  setInput: (input) => set({ input }),

  setInputFormat: (inputFormat) => {
    set({ inputFormat });
    const { input, fixOptions } = get();
    if (input.trim()) {
      const result = runWasmParse(input, inputFormat, fixOptions);
      set({
        parseResult: result,
        errorCount: result.errors.length,
        warningCount: result.warnings.length,
      });
    }
  },

  setFixOptions: (patch) => {
    const nextFixOptions = { ...get().fixOptions, ...patch };
    set({ fixOptions: nextFixOptions });
    const { input, inputFormat } = get();
    if (input.trim()) {
      const result = runWasmParse(input, inputFormat, nextFixOptions);
      set({
        parseResult: result,
        errorCount: result.errors.length,
        warningCount: result.warnings.length,
      });
    }
  },

  setFormatPreference: (pref) => set({ formatPreference: pref }),

  parseInput: (textArg) => {
    const text = textArg !== undefined ? textArg : get().input;
    const { inputFormat, fixOptions } = get();
    try {
      const result = runWasmParse(text, inputFormat, fixOptions);
      set({
        input: text,
        parseResult: result,
        errorCount: result.errors.length,
        warningCount: result.warnings.length,
      });
    } catch (e) {
      console.error('Parse failed', e);
    }
  },

  clear: () =>
    set({
      input: '',
      parseResult: null,
      errorCount: 0,
      warningCount: 0,
    }),

  openDictModal: (tab = 'dictionaries', prefillTags = []) =>
    set({
      dictModalOpen: true,
      dictModalTab: tab,
      prefillUnknownTags: prefillTags,
    }),

  closeDictModal: () => set({ dictModalOpen: false }),

  refreshDictionariesSummary: () => {
    try {
      const summary = get_fix_dictionaries_summary() as FixDictionarySummary[];
      set({ dictionariesSummary: summary });
    } catch (e) {
      console.error('Failed to read FIX dictionaries summary', e);
    }
  },

  initDictionaries: async () => {
    if (get().dictionariesInitialized) return;
    try {
      const [savedDicts, savedCustom] = await Promise.all([
        loadSavedDictionaries(),
        loadCustomFieldsFromStorage(),
      ]);

      for (const d of savedDicts) {
        try {
          register_fix_dictionary_json(JSON.stringify(d));
        } catch (err) {
          console.warn('Failed to register saved dictionary', d.id, err);
        }
      }

      if (savedCustom.length > 0) {
        set_custom_fix_fields(JSON.stringify(savedCustom));
      }

      const summary = get_fix_dictionaries_summary() as FixDictionarySummary[];
      set({
        customFields: savedCustom,
        dictionariesSummary: summary,
        dictionariesInitialized: true,
      });

      if (get().input.trim()) {
        get().parseInput();
      }
    } catch (e) {
      console.error('Failed to initialize FIX dictionaries', e);
      get().refreshDictionariesSummary();
      set({ dictionariesInitialized: true });
    }
  },

  fetchDefaultDictionaries: async (
    baseUrl = DEFAULT_QUICKFIX_BASE_URL,
    targetIds
  ) => {
    const cleanBase = baseUrl.replace(/\/+$/, '');
    const specs = targetIds
      ? OFFICIAL_FIX_SPECS.filter((s) => targetIds.includes(s.id))
      : OFFICIAL_FIX_SPECS;

    const succeeded: string[] = [];
    const failed: { id: string; error: string }[] = [];

    for (let i = 0; i < specs.length; i++) {
      const spec = specs[i];
      set({
        fetchingStatus: `Fetching ${spec.id} (${i + 1}/${specs.length})...`,
      });
      try {
        const res = await fetch(`${cleanBase}/${spec.fileName}`);
        if (!res.ok) {
          throw new Error(`HTTP ${res.status} ${res.statusText}`);
        }
        const xml = await res.text();
        const dict = register_fix_dictionary_xml(xml, spec.id) as FixDictionaryData;
        dict.source = 'official';
        register_fix_dictionary_json(JSON.stringify(dict));
        await saveDictionaryToStorage(dict);
        succeeded.push(spec.id);
      } catch (err) {
        failed.push({
          id: spec.id,
          error: err instanceof Error ? err.message : String(err),
        });
      }
    }

    set({ fetchingStatus: null });
    get().refreshDictionariesSummary();
    if (get().input.trim()) {
      get().parseInput();
    }
    return { succeeded, failed };
  },

  uploadDictionaryXml: async (xml, overrideId) => {
    const dict = register_fix_dictionary_xml(
      xml,
      overrideId?.trim() || undefined
    ) as FixDictionaryData;
    dict.source = 'uploaded';
    register_fix_dictionary_json(JSON.stringify(dict));
    await saveDictionaryToStorage(dict);
    get().refreshDictionariesSummary();
    if (get().input.trim()) {
      get().parseInput();
    }
    return dict;
  },

  saveUpdatedDictionary: async (id) => {
    const xml = export_fix_dictionary_xml(id);
    const dict = register_fix_dictionary_xml(xml, id) as FixDictionaryData;
    dict.source = 'modified';
    register_fix_dictionary_json(JSON.stringify(dict));
    await saveDictionaryToStorage(dict);
    get().refreshDictionariesSummary();
    if (get().input.trim()) {
      get().parseInput();
    }
    return dict;
  },

  removeDictionary: async (id) => {
    remove_fix_dictionary(id);
    await deleteDictionaryFromStorage(id);
    get().refreshDictionariesSummary();
    if (get().input.trim()) {
      get().parseInput();
    }
  },

  exportDictionaryXml: (id) => {
    return export_fix_dictionary_xml(id);
  },

  getDictionaryDetails: (id) => {
    try {
      return get_fix_dictionary_details(id) as FixDictionaryData;
    } catch (e) {
      console.error('Failed to get dictionary details for', id, e);
      return null;
    }
  },

  saveCustomFields: async (fields) => {
    set_custom_fix_fields(JSON.stringify(fields));
    await saveCustomFieldsToStorage(fields);
    set({ customFields: fields });
    get().refreshDictionariesSummary();
    if (get().input.trim()) {
      get().parseInput();
    }
  },
}));
