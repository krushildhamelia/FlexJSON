import React, { useEffect, useMemo, useRef, useState } from 'react';
import * as Dialog from '@radix-ui/react-dialog';
import * as Tabs from '@radix-ui/react-tabs';
import {
  BookOpen,
  Check,
  Download,
  Plus,
  RefreshCw,
  RotateCcw,
  Save,
  Search,
  Sparkles,
  Trash2,
  Upload,
  X,
  AlertCircle,
} from 'lucide-react';
import { useStore } from './store';
import {
  type CustomFixField,
  DEFAULT_QUICKFIX_BASE_URL,
  type FixDictionaryData,
  OFFICIAL_FIX_SPECS,
} from './fixDictionaryStorage';

const FIX_FIELD_TYPES = [
  'STRING',
  'INT',
  'FLOAT',
  'PRICE',
  'QTY',
  'AMT',
  'PERCENTAGE',
  'BOOLEAN',
  'CHAR',
  'UTCTIMESTAMP',
  'UTCDATEONLY',
  'UTCTIMEONLY',
  'LOCALMKTDATE',
  'CURRENCY',
  'EXCHANGE',
  'SEQNUM',
  'LENGTH',
  'DATA',
  'NUMINGROUP',
];

function parseEnumText(text: string): Record<string, string> {
  const out: Record<string, string> = {};
  for (const line of text.split(/[\n,;]+/)) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    const eq = trimmed.indexOf('=');
    if (eq > 0) {
      const k = trimmed.slice(0, eq).trim();
      const v = trimmed.slice(eq + 1).trim();
      if (k) out[k] = v;
    }
  }
  return out;
}

function formatEnumText(values: Record<string, string>): string {
  return Object.entries(values)
    .map(([k, v]) => `${k}=${v}`)
    .join('\n');
}

export const FixDictionaryModal: React.FC = () => {
  const {
    dictModalOpen,
    dictModalTab,
    closeDictModal,
    openDictModal,
    dictionariesSummary,
    customFields,
    fetchingStatus,
    prefillUnknownTags,
    parseResult,
    fetchDefaultDictionaries,
    uploadDictionaryXml,
    saveUpdatedDictionary,
    removeDictionary,
    exportDictionaryXml,
    getDictionaryDetails,
    saveCustomFields,
  } = useStore();

  const [baseUrl, setBaseUrl] = useState(DEFAULT_QUICKFIX_BASE_URL);
  const [statusMsg, setStatusMsg] = useState<{ type: 'ok' | 'err'; text: string } | null>(null);
  const [uploadOverrideId, setUploadOverrideId] = useState('');
  const fileInputRef = useRef<HTMLInputElement>(null);

  // Custom field editor state
  const [editingIdx, setEditingIdx] = useState<number | null>(null);
  const [cfTag, setCfTag] = useState('');
  const [cfName, setCfName] = useState('');
  const [cfType, setCfType] = useState('STRING');
  const [cfTarget, setCfTarget] = useState('*');
  const [cfEnumsText, setCfEnumsText] = useState('');
  const [cfGroupMembersText, setCfGroupMembersText] = useState('');

  // Inspector state
  const [inspectDictId, setInspectDictId] = useState('FIX.4.4');
  const [inspectSearch, setInspectSearch] = useState('');
  const [inspectSection, setInspectSection] = useState<'fields' | 'messages'>('fields');
  const [inspectData, setInspectData] = useState<FixDictionaryData | null>(null);

  // Collect all unknown tags currently visible in parseResult + prefillUnknownTags
  const detectedUnknownTags = useMemo(() => {
    const map = new Map<number, { tag: number; sampleValue: string }>();
    for (const u of prefillUnknownTags) {
      map.set(u.tag, { tag: u.tag, sampleValue: u.sampleValue });
    }
    if (parseResult) {
      for (const frag of parseResult.fragments) {
        for (const u of frag.meta?.unknownFixTags ?? []) {
          if (!map.has(u.tag)) {
            map.set(u.tag, { tag: u.tag, sampleValue: u.sampleValue });
          }
        }
      }
    }
    return Array.from(map.values()).sort((a, b) => a.tag - b.tag);
  }, [prefillUnknownTags, parseResult]);

  useEffect(() => {
    if (dictModalOpen && dictModalTab === 'inspector') {
      setInspectData(getDictionaryDetails(inspectDictId));
    }
  }, [dictModalOpen, dictModalTab, inspectDictId, dictionariesSummary, customFields, getDictionaryDetails]);

  useEffect(() => {
    if (dictModalOpen && prefillUnknownTags.length > 0 && !cfTag) {
      setCfTag(String(prefillUnknownTags[0].tag));
      setCfName(`CustomTag${prefillUnknownTags[0].tag}`);
    }
  }, [dictModalOpen, prefillUnknownTags, cfTag]);

  const handleFetchAll = async (ids?: string[]) => {
    setStatusMsg(null);
    const res = await fetchDefaultDictionaries(baseUrl, ids);
    if (res.failed.length === 0) {
      setStatusMsg({
        type: 'ok',
        text: `Fetched & saved ${res.succeeded.length} QuickFIX XML dictionaries (${res.succeeded.join(', ')})`,
      });
    } else {
      setStatusMsg({
        type: 'err',
        text: `Fetched ${res.succeeded.length}, failed ${res.failed.length}: ${res.failed
          .map((f) => `${f.id} (${f.error})`)
          .join('; ')}`,
      });
    }
  };

  const handleUploadFile = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    setStatusMsg(null);
    try {
      const xml = await file.text();
      const dict = await uploadDictionaryXml(xml, uploadOverrideId);
      setUploadOverrideId('');
      setStatusMsg({
        type: 'ok',
        text: `Uploaded & saved dictionary "${dict.id}" (${Object.keys(dict.fieldsByTag).length} fields, ${Object.keys(dict.messages).length} messages)`,
      });
    } catch (err) {
      setStatusMsg({
        type: 'err',
        text: `Failed to parse XML dictionary: ${err instanceof Error ? err.message : String(err)}`,
      });
    } finally {
      if (fileInputRef.current) fileInputRef.current.value = '';
    }
  };

  const handleDownloadXml = (id: string) => {
    try {
      const xml = exportDictionaryXml(id);
      const blob = new Blob([xml], { type: 'application/xml;charset=utf-8' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `${id.replace(/[^a-zA-Z0-9._-]/g, '_')}.xml`;
      a.click();
      URL.revokeObjectURL(url);
      setStatusMsg({ type: 'ok', text: `Exported ${id} as QuickFIX XML.` });
    } catch (err) {
      setStatusMsg({
        type: 'err',
        text: `Export failed: ${err instanceof Error ? err.message : String(err)}`,
      });
    }
  };

  const handleBakeAndSave = async (id: string) => {
    try {
      const dict = await saveUpdatedDictionary(id);
      setStatusMsg({
        type: 'ok',
        text: `Saved updated dictionary "${dict.id}" (${Object.keys(dict.fieldsByTag).length} fields) to local storage.`,
      });
    } catch (err) {
      setStatusMsg({
        type: 'err',
        text: `Save failed: ${err instanceof Error ? err.message : String(err)}`,
      });
    }
  };

  const resetCustomForm = () => {
    setEditingIdx(null);
    setCfTag('');
    setCfName('');
    setCfType('STRING');
    setCfTarget('*');
    setCfEnumsText('');
    setCfGroupMembersText('');
  };

  const handleSaveCustomField = async (e: React.FormEvent) => {
    e.preventDefault();
    const tagNum = parseInt(cfTag.trim(), 10);
    if (!Number.isFinite(tagNum) || tagNum <= 0) {
      setStatusMsg({ type: 'err', text: 'Tag number must be a positive integer.' });
      return;
    }
    const cleanName = cfName.trim();
    if (!cleanName) {
      setStatusMsg({ type: 'err', text: 'Field name is required.' });
      return;
    }

    const groupMemberTags =
      cfType === 'NUMINGROUP'
        ? cfGroupMembersText
            .split(/[\s,;]+/)
            .map((s) => parseInt(s.trim(), 10))
            .filter((n) => Number.isFinite(n) && n > 0)
        : [];

    const entry: CustomFixField = {
      tag: tagNum,
      name: cleanName,
      fieldType: cfType,
      values: parseEnumText(cfEnumsText),
      targetDictionary: cfTarget || '*',
      groupMemberTags,
    };

    const next = [...customFields];
    if (editingIdx !== null && editingIdx >= 0 && editingIdx < next.length) {
      next[editingIdx] = entry;
    } else {
      const existingIdx = next.findIndex(
        (f) => f.tag === entry.tag && f.targetDictionary === entry.targetDictionary
      );
      if (existingIdx >= 0) {
        next[existingIdx] = entry;
      } else {
        next.push(entry);
      }
    }

    await saveCustomFields(next);
    setStatusMsg({
      type: 'ok',
      text: `Saved custom field ${entry.name} (${entry.tag}) for ${entry.targetDictionary === '*' ? 'all dictionaries' : entry.targetDictionary}.`,
    });
    resetCustomForm();
  };

  const handleEditCustomField = (idx: number) => {
    const f = customFields[idx];
    setEditingIdx(idx);
    setCfTag(String(f.tag));
    setCfName(f.name);
    setCfType(f.fieldType);
    setCfTarget(f.targetDictionary);
    setCfEnumsText(formatEnumText(f.values || {}));
    setCfGroupMembersText((f.groupMemberTags || []).join(', '));
  };

  const handleDeleteCustomField = async (idx: number) => {
    const next = customFields.filter((_, i) => i !== idx);
    await saveCustomFields(next);
    if (editingIdx === idx) resetCustomForm();
  };

  const filteredInspectFields = useMemo(() => {
    if (!inspectData) return [];
    const q = inspectSearch.trim().toLowerCase();
    const list = Object.values(inspectData.fieldsByTag).sort((a, b) => a.tag - b.tag);
    if (!q) return list.slice(0, 500);
    return list
      .filter(
        (f) =>
          String(f.tag).includes(q) ||
          f.name.toLowerCase().includes(q) ||
          f.fieldType.toLowerCase().includes(q)
      )
      .slice(0, 500);
  }, [inspectData, inspectSearch]);

  const filteredInspectMessages = useMemo(() => {
    if (!inspectData) return [];
    const q = inspectSearch.trim().toLowerCase();
    const list = Object.values(inspectData.messages).sort((a, b) =>
      a.msgType.localeCompare(b.msgType)
    );
    if (!q) return list;
    return list.filter(
      (m) =>
        m.msgType.toLowerCase().includes(q) ||
        m.name.toLowerCase().includes(q) ||
        m.msgCat.toLowerCase().includes(q)
    );
  }, [inspectData, inspectSearch]);

  return (
    <Dialog.Root open={dictModalOpen} onOpenChange={(open) => !open && closeDictModal()}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 bg-black/50 backdrop-blur-xs z-40" />
        <Dialog.Content className="fixed left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 w-[92vw] max-w-4xl h-[82vh] max-h-[88vh] flex flex-col bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded-xl shadow-2xl z-50 overflow-hidden text-slate-900 dark:text-slate-100">
          {/* Header */}
          <div className="flex items-center justify-between px-5 py-3.5 border-b border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-800/60">
            <div className="flex items-center gap-2.5">
              <BookOpen size={18} className="text-primary-600 dark:text-primary-400" />
              <div>
                <Dialog.Title className="text-sm font-bold">
                  FIX Dictionaries & Custom Fields
                </Dialog.Title>
                <Dialog.Description className="text-[11px] text-slate-500">
                  Fetch official QuickFIX XMLs, upload modified dictionaries, define custom fields, and export updated XMLs.
                </Dialog.Description>
              </div>
            </div>
            <Dialog.Close asChild>
              <button
                className="p-1.5 rounded-md hover:bg-slate-200 dark:hover:bg-slate-700 text-slate-500 cursor-pointer"
                aria-label="Close"
              >
                <X size={16} />
              </button>
            </Dialog.Close>
          </div>

          {/* Status Banner */}
          {(statusMsg || fetchingStatus) && (
            <div
              className={`px-5 py-2 text-xs flex items-center justify-between border-b ${
                fetchingStatus
                  ? 'bg-blue-50 dark:bg-blue-950/40 text-blue-700 dark:text-blue-300 border-blue-200 dark:border-blue-800'
                  : statusMsg?.type === 'ok'
                  ? 'bg-emerald-50 dark:bg-emerald-950/40 text-emerald-700 dark:text-emerald-300 border-emerald-200 dark:border-emerald-800'
                  : 'bg-red-50 dark:bg-red-950/40 text-red-700 dark:text-red-300 border-red-200 dark:border-red-800'
              }`}
            >
              <span className="flex items-center gap-2">
                {fetchingStatus ? (
                  <RefreshCw size={13} className="animate-spin" />
                ) : statusMsg?.type === 'ok' ? (
                  <Check size={13} />
                ) : (
                  <AlertCircle size={13} />
                )}
                {fetchingStatus || statusMsg?.text}
              </span>
              {!fetchingStatus && (
                <button
                  onClick={() => setStatusMsg(null)}
                  className="text-[10px] underline opacity-75 hover:opacity-100 cursor-pointer"
                >
                  Dismiss
                </button>
              )}
            </div>
          )}

          {/* Tabs */}
          <Tabs.Root
            value={dictModalTab}
            onValueChange={(v) =>
              openDictModal(v as 'dictionaries' | 'custom' | 'inspector', prefillUnknownTags)
            }
            className="flex-1 flex flex-col min-h-0"
          >
            <Tabs.List className="flex gap-1 px-5 pt-2.5 border-b border-slate-200 dark:border-slate-800 bg-slate-50/50 dark:bg-slate-900">
              <Tabs.Trigger
                value="dictionaries"
                className="px-3.5 py-2 text-xs font-semibold rounded-t-md border-b-2 border-transparent data-[state=active]:border-primary-600 data-[state=active]:text-primary-600 dark:data-[state=active]:text-primary-400 text-slate-500 hover:text-slate-800 dark:hover:text-slate-200 cursor-pointer"
              >
                Dictionaries ({dictionariesSummary.length})
              </Tabs.Trigger>
              <Tabs.Trigger
                value="custom"
                className="px-3.5 py-2 text-xs font-semibold rounded-t-md border-b-2 border-transparent data-[state=active]:border-primary-600 data-[state=active]:text-primary-600 dark:data-[state=active]:text-primary-400 text-slate-500 hover:text-slate-800 dark:hover:text-slate-200 cursor-pointer flex items-center gap-1.5"
              >
                Custom Fields ({customFields.length})
                {detectedUnknownTags.length > 0 && (
                  <span className="px-1.5 py-0.5 text-[10px] rounded-full bg-amber-100 dark:bg-amber-900/60 text-amber-700 dark:text-amber-300">
                    {detectedUnknownTags.length} unknown
                  </span>
                )}
              </Tabs.Trigger>
              <Tabs.Trigger
                value="inspector"
                className="px-3.5 py-2 text-xs font-semibold rounded-t-md border-b-2 border-transparent data-[state=active]:border-primary-600 data-[state=active]:text-primary-600 dark:data-[state=active]:text-primary-400 text-slate-500 hover:text-slate-800 dark:hover:text-slate-200 cursor-pointer"
              >
                Field & Message Inspector
              </Tabs.Trigger>
            </Tabs.List>

            {/* Tab 1: Dictionaries */}
            <Tabs.Content
              value="dictionaries"
              className="flex-1 overflow-y-auto p-5 space-y-4 outline-none"
            >
              {/* Fetch Defaults + Upload Cards */}
              <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                <div className="p-3.5 rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-950/50 space-y-2.5">
                  <div className="flex items-center justify-between">
                    <h3 className="text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-300">
                      Fetch Default XML Dictionaries
                    </h3>
                  </div>
                  <p className="text-[11px] text-slate-500">
                    Downloads full official QuickFIX XML specs (FIX 4.0–4.4, 5.0–5.0SP2, FIXT 1.1) and saves them locally.
                  </p>
                  <input
                    type="text"
                    value={baseUrl}
                    onChange={(e) => setBaseUrl(e.target.value)}
                    placeholder="QuickFIX XML spec base URL"
                    className="w-full px-2.5 py-1.5 text-xs font-mono bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded outline-none focus:ring-1 focus:ring-primary-500"
                  />
                  <div className="flex items-center gap-2">
                    <button
                      onClick={() => handleFetchAll()}
                      disabled={Boolean(fetchingStatus)}
                      className="px-3 py-1.5 text-xs font-semibold bg-primary-600 hover:bg-primary-700 disabled:opacity-50 text-white rounded-md flex items-center gap-1.5 cursor-pointer"
                    >
                      <RefreshCw size={13} className={fetchingStatus ? 'animate-spin' : ''} />
                      Fetch All Defaults
                    </button>
                    <button
                      onClick={() => handleFetchAll(['FIX.4.4', 'FIXT.1.1', 'FIX.5.0SP2'])}
                      disabled={Boolean(fetchingStatus)}
                      className="px-2.5 py-1.5 text-xs font-medium bg-slate-200 hover:bg-slate-300 dark:bg-slate-800 dark:hover:bg-slate-700 rounded-md cursor-pointer"
                    >
                      Fetch 4.4 + 5.0SP2 + FIXT.1.1
                    </button>
                  </div>
                </div>

                <div className="p-3.5 rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-950/50 space-y-2.5">
                  <h3 className="text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-300">
                    Upload Modified XML Dictionary
                  </h3>
                  <p className="text-[11px] text-slate-500">
                    Upload any custom or modified QuickFIX `.xml` dictionary file. Optionally override its target version ID.
                  </p>
                  <input
                    type="text"
                    value={uploadOverrideId}
                    onChange={(e) => setUploadOverrideId(e.target.value)}
                    placeholder="Optional version override (e.g. FIX.4.4, FIXT.1.1)"
                    className="w-full px-2.5 py-1.5 text-xs font-mono bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded outline-none focus:ring-1 focus:ring-primary-500"
                  />
                  <div>
                    <input
                      ref={fileInputRef}
                      type="file"
                      accept=".xml,text/xml,application/xml"
                      onChange={handleUploadFile}
                      className="hidden"
                    />
                    <button
                      onClick={() => fileInputRef.current?.click()}
                      className="px-3 py-1.5 text-xs font-semibold bg-slate-800 hover:bg-slate-900 dark:bg-slate-700 dark:hover:bg-slate-600 text-white rounded-md flex items-center gap-1.5 cursor-pointer"
                    >
                      <Upload size={13} />
                      Upload QuickFIX XML File
                    </button>
                  </div>
                </div>
              </div>

              {/* Dictionaries List */}
              <div className="border border-slate-200 dark:border-slate-800 rounded-lg overflow-hidden">
                <table className="w-full text-left text-xs">
                  <thead className="bg-slate-100 dark:bg-slate-800/80 text-[11px] uppercase text-slate-500">
                    <tr>
                      <th className="px-3 py-2">Version ID</th>
                      <th className="px-3 py-2">Source</th>
                      <th className="px-3 py-2">Fields</th>
                      <th className="px-3 py-2">Messages</th>
                      <th className="px-3 py-2 text-right">Actions</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-slate-200 dark:divide-slate-800">
                    {dictionariesSummary.map((d) => {
                      const isOfficial = OFFICIAL_FIX_SPECS.some((s) => s.id === d.id);
                      return (
                        <tr key={d.id} className="hover:bg-slate-50 dark:hover:bg-slate-800/40">
                          <td className="px-3 py-2 font-mono font-semibold">{d.id}</td>
                          <td className="px-3 py-2">
                            <span
                              className={`px-2 py-0.5 rounded-full text-[10px] font-semibold ${
                                d.source === 'official'
                                  ? 'bg-emerald-100 dark:bg-emerald-900/50 text-emerald-700 dark:text-emerald-300'
                                  : d.source === 'uploaded'
                                  ? 'bg-blue-100 dark:bg-blue-900/50 text-blue-700 dark:text-blue-300'
                                  : d.source === 'modified'
                                  ? 'bg-amber-100 dark:bg-amber-900/50 text-amber-700 dark:text-amber-300'
                                  : 'bg-slate-100 dark:bg-slate-800 text-slate-600 dark:text-slate-400'
                              }`}
                            >
                              {d.source}
                            </span>
                          </td>
                          <td className="px-3 py-2 font-mono">{d.fieldCount}</td>
                          <td className="px-3 py-2 font-mono">{d.messageCount}</td>
                          <td className="px-3 py-2">
                            <div className="flex items-center justify-end gap-1.5">
                              {isOfficial && (
                                <button
                                  onClick={() => handleFetchAll([d.id])}
                                  disabled={Boolean(fetchingStatus)}
                                  title="Fetch official XML for this version"
                                  className="px-2 py-1 text-[11px] rounded bg-slate-100 hover:bg-slate-200 dark:bg-slate-800 dark:hover:bg-slate-700 flex items-center gap-1 cursor-pointer"
                                >
                                  <RefreshCw size={11} />
                                  Fetch
                                </button>
                              )}
                              <button
                                onClick={() => handleBakeAndSave(d.id)}
                                title="Save dictionary with custom fields to local storage"
                                className="px-2 py-1 text-[11px] rounded bg-primary-50 hover:bg-primary-100 dark:bg-primary-950/50 dark:hover:bg-primary-900/60 text-primary-700 dark:text-primary-300 flex items-center gap-1 cursor-pointer"
                              >
                                <Save size={11} />
                                Save
                              </button>
                              <button
                                onClick={() => handleDownloadXml(d.id)}
                                title="Download updated dictionary as QuickFIX XML"
                                className="px-2 py-1 text-[11px] rounded bg-slate-100 hover:bg-slate-200 dark:bg-slate-800 dark:hover:bg-slate-700 flex items-center gap-1 cursor-pointer"
                              >
                                <Download size={11} />
                                XML
                              </button>
                              <button
                                onClick={() => {
                                  setInspectDictId(d.id);
                                  openDictModal('inspector');
                                }}
                                className="px-2 py-1 text-[11px] rounded bg-slate-100 hover:bg-slate-200 dark:bg-slate-800 dark:hover:bg-slate-700 cursor-pointer"
                              >
                                Inspect
                              </button>
                              {d.source !== 'builtin' && (
                                <button
                                  onClick={() => removeDictionary(d.id)}
                                  title="Reset to built-in baseline / delete"
                                  className="p-1 rounded text-red-500 hover:bg-red-50 dark:hover:bg-red-950/40 cursor-pointer"
                                >
                                  <RotateCcw size={12} />
                                </button>
                              )}
                            </div>
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              </div>
            </Tabs.Content>

            {/* Tab 2: Custom Fields */}
            <Tabs.Content
              value="custom"
              className="flex-1 overflow-y-auto p-5 space-y-4 outline-none"
            >
              {detectedUnknownTags.length > 0 && (
                <div className="p-3 rounded-lg bg-amber-50 dark:bg-amber-950/30 border border-amber-200 dark:border-amber-800 space-y-2">
                  <div className="flex items-center gap-1.5 text-xs font-semibold text-amber-800 dark:text-amber-300">
                    <Sparkles size={14} />
                    Detected Unknown FIX Tags in Current Input (click to prefill):
                  </div>
                  <div className="flex flex-wrap gap-1.5">
                    {detectedUnknownTags.map((u) => (
                      <button
                        key={u.tag}
                        onClick={() => {
                          setEditingIdx(null);
                          setCfTag(String(u.tag));
                          setCfName(`CustomField_${u.tag}`);
                        }}
                        className="px-2 py-1 text-[11px] font-mono rounded bg-white dark:bg-slate-900 border border-amber-300 dark:border-amber-700 hover:border-primary-500 cursor-pointer"
                      >
                        Tag {u.tag} (sample: {u.sampleValue})
                      </button>
                    ))}
                  </div>
                </div>
              )}

              <form
                onSubmit={handleSaveCustomField}
                className="p-4 rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-950/50 space-y-3"
              >
                <div className="flex items-center justify-between">
                  <h3 className="text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-300">
                    {editingIdx !== null ? 'Edit Custom Field' : 'Define Custom FIX Field'}
                  </h3>
                  {editingIdx !== null && (
                    <button
                      type="button"
                      onClick={resetCustomForm}
                      className="text-xs text-slate-500 hover:text-slate-800 cursor-pointer"
                    >
                      Cancel Edit
                    </button>
                  )}
                </div>

                <div className="grid grid-cols-1 sm:grid-cols-4 gap-2.5">
                  <div>
                    <label className="block text-[11px] font-medium text-slate-500 mb-1">
                      Tag Number
                    </label>
                    <input
                      type="number"
                      min={1}
                      required
                      value={cfTag}
                      onChange={(e) => setCfTag(e.target.value)}
                      placeholder="e.g. 9001"
                      className="w-full px-2.5 py-1.5 text-xs font-mono bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded outline-none focus:ring-1 focus:ring-primary-500"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-medium text-slate-500 mb-1">
                      Field Name
                    </label>
                    <input
                      type="text"
                      required
                      value={cfName}
                      onChange={(e) => setCfName(e.target.value)}
                      placeholder="e.g. DeskStrategy"
                      className="w-full px-2.5 py-1.5 text-xs font-mono bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded outline-none focus:ring-1 focus:ring-primary-500"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-medium text-slate-500 mb-1">
                      Type
                    </label>
                    <select
                      value={cfType}
                      onChange={(e) => setCfType(e.target.value)}
                      className="w-full px-2.5 py-1.5 text-xs font-mono bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded outline-none focus:ring-1 focus:ring-primary-500"
                    >
                      {FIX_FIELD_TYPES.map((t) => (
                        <option key={t} value={t}>
                          {t}
                        </option>
                      ))}
                    </select>
                  </div>
                  <div>
                    <label className="block text-[11px] font-medium text-slate-500 mb-1">
                      Target Dictionary
                    </label>
                    <select
                      value={cfTarget}
                      onChange={(e) => setCfTarget(e.target.value)}
                      className="w-full px-2.5 py-1.5 text-xs font-mono bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded outline-none focus:ring-1 focus:ring-primary-500"
                    >
                      <option value="*">All Dictionaries (*)</option>
                      {dictionariesSummary.map((d) => (
                        <option key={d.id} value={d.id}>
                          {d.id}
                        </option>
                      ))}
                    </select>
                  </div>
                </div>

                {cfType === 'NUMINGROUP' && (
                  <div>
                    <label className="block text-[11px] font-medium text-slate-500 mb-1">
                      Repeating Group Member Tags (comma-separated, first tag is group delimiter)
                    </label>
                    <input
                      type="text"
                      value={cfGroupMembersText}
                      onChange={(e) => setCfGroupMembersText(e.target.value)}
                      placeholder="e.g. 9002, 9003, 9004"
                      className="w-full px-2.5 py-1.5 text-xs font-mono bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded outline-none focus:ring-1 focus:ring-primary-500"
                    />
                  </div>
                )}

                <div>
                  <label className="block text-[11px] font-medium text-slate-500 mb-1">
                    Enum Value Mappings (optional, one per line: <code>code=DESCRIPTION</code>)
                  </label>
                  <textarea
                    rows={2}
                    value={cfEnumsText}
                    onChange={(e) => setCfEnumsText(e.target.value)}
                    placeholder={'A=ALGO\nM=MANUAL'}
                    className="w-full px-2.5 py-1.5 text-xs font-mono bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded outline-none focus:ring-1 focus:ring-primary-500 resize-y"
                  />
                </div>

                <div className="flex items-center justify-end gap-2">
                  <button
                    type="submit"
                    className="px-3.5 py-1.5 text-xs font-semibold bg-primary-600 hover:bg-primary-700 text-white rounded-md flex items-center gap-1.5 cursor-pointer"
                  >
                    <Plus size={13} />
                    {editingIdx !== null ? 'Update Custom Field' : 'Add & Save Custom Field'}
                  </button>
                </div>
              </form>

              {/* Saved Custom Fields Table */}
              <div className="border border-slate-200 dark:border-slate-800 rounded-lg overflow-hidden">
                <table className="w-full text-left text-xs">
                  <thead className="bg-slate-100 dark:bg-slate-800/80 text-[11px] uppercase text-slate-500">
                    <tr>
                      <th className="px-3 py-2">Tag</th>
                      <th className="px-3 py-2">Name</th>
                      <th className="px-3 py-2">Type</th>
                      <th className="px-3 py-2">Target</th>
                      <th className="px-3 py-2">Enums / Group</th>
                      <th className="px-3 py-2 text-right">Actions</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-slate-200 dark:divide-slate-800">
                    {customFields.length === 0 ? (
                      <tr>
                        <td colSpan={6} className="px-3 py-6 text-center text-slate-400">
                          No custom fields defined yet. Add unknown or proprietary FIX tags above.
                        </td>
                      </tr>
                    ) : (
                      customFields.map((cf, idx) => (
                        <tr key={`${cf.tag}-${cf.targetDictionary}-${idx}`}>
                          <td className="px-3 py-2 font-mono font-bold">{cf.tag}</td>
                          <td className="px-3 py-2 font-mono">{cf.name}</td>
                          <td className="px-3 py-2 font-mono text-slate-500">{cf.fieldType}</td>
                          <td className="px-3 py-2 font-mono">{cf.targetDictionary}</td>
                          <td className="px-3 py-2 text-[11px] text-slate-500">
                            {Object.keys(cf.values || {}).length > 0 && (
                              <span>{Object.keys(cf.values).length} enums </span>
                            )}
                            {cf.groupMemberTags?.length > 0 && (
                              <span>group: [{cf.groupMemberTags.join(', ')}]</span>
                            )}
                          </td>
                          <td className="px-3 py-2 text-right space-x-1">
                            <button
                              onClick={() => handleEditCustomField(idx)}
                              className="px-2 py-1 text-[11px] rounded bg-slate-100 hover:bg-slate-200 dark:bg-slate-800 dark:hover:bg-slate-700 cursor-pointer"
                            >
                              Edit
                            </button>
                            <button
                              onClick={() => handleDeleteCustomField(idx)}
                              className="p-1 text-red-500 hover:bg-red-50 dark:hover:bg-red-950/40 rounded cursor-pointer"
                            >
                              <Trash2 size={12} />
                            </button>
                          </td>
                        </tr>
                      ))
                    )}
                  </tbody>
                </table>
              </div>
            </Tabs.Content>

            {/* Tab 3: Inspector */}
            <Tabs.Content
              value="inspector"
              className="flex-1 flex flex-col min-h-0 p-5 gap-3 outline-none"
            >
              <div className="flex flex-wrap items-center gap-2">
                <select
                  value={inspectDictId}
                  onChange={(e) => setInspectDictId(e.target.value)}
                  className="px-2.5 py-1.5 text-xs font-mono bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded outline-none"
                >
                  {dictionariesSummary.map((d) => (
                    <option key={d.id} value={d.id}>
                      {d.id} ({d.fieldCount} fields)
                    </option>
                  ))}
                </select>

                <div className="flex rounded-md border border-slate-200 dark:border-slate-700 overflow-hidden text-xs">
                  <button
                    onClick={() => setInspectSection('fields')}
                    className={`px-3 py-1.5 cursor-pointer ${
                      inspectSection === 'fields'
                        ? 'bg-primary-600 text-white font-semibold'
                        : 'bg-white dark:bg-slate-900 text-slate-600 dark:text-slate-300'
                    }`}
                  >
                    Fields
                  </button>
                  <button
                    onClick={() => setInspectSection('messages')}
                    className={`px-3 py-1.5 cursor-pointer ${
                      inspectSection === 'messages'
                        ? 'bg-primary-600 text-white font-semibold'
                        : 'bg-white dark:bg-slate-900 text-slate-600 dark:text-slate-300'
                    }`}
                  >
                    Messages
                  </button>
                </div>

                <div className="flex-1 min-w-[180px] relative">
                  <Search
                    size={13}
                    className="absolute left-2.5 top-1/2 -translate-y-1/2 text-slate-400"
                  />
                  <input
                    type="text"
                    value={inspectSearch}
                    onChange={(e) => setInspectSearch(e.target.value)}
                    placeholder="Search tag, name, or type..."
                    className="w-full pl-8 pr-3 py-1.5 text-xs bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 rounded outline-none focus:ring-1 focus:ring-primary-500"
                  />
                </div>

                <button
                  onClick={() => handleDownloadXml(inspectDictId)}
                  className="px-2.5 py-1.5 text-xs font-medium bg-slate-100 hover:bg-slate-200 dark:bg-slate-800 dark:hover:bg-slate-700 rounded flex items-center gap-1.5 cursor-pointer"
                >
                  <Download size={12} />
                  Export XML
                </button>
              </div>

              <div className="flex-1 overflow-y-auto border border-slate-200 dark:border-slate-800 rounded-lg">
                {inspectSection === 'fields' ? (
                  <table className="w-full text-left text-xs">
                    <thead className="bg-slate-100 dark:bg-slate-800/80 text-[11px] uppercase text-slate-500 sticky top-0">
                      <tr>
                        <th className="px-3 py-2 w-20">Tag</th>
                        <th className="px-3 py-2">Name</th>
                        <th className="px-3 py-2 w-36">Type</th>
                        <th className="px-3 py-2">Enums</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-200 dark:divide-slate-800">
                      {filteredInspectFields.length === 0 ? (
                        <tr>
                          <td colSpan={4} className="px-3 py-8 text-center text-slate-400">
                            {inspectData ? 'No matching fields found.' : 'Unable to load dictionary fields.'}
                          </td>
                        </tr>
                      ) : (
                        filteredInspectFields.map((f) => (
                          <tr key={f.tag}>
                            <td className="px-3 py-1.5 font-mono font-bold">{f.tag}</td>
                            <td className="px-3 py-1.5 font-mono">
                              {f.name}
                              {f.isCustom && (
                                <span className="ml-1.5 px-1.5 py-0.5 text-[9px] rounded bg-amber-100 dark:bg-amber-900/50 text-amber-700 dark:text-amber-300">
                                  CUSTOM
                                </span>
                              )}
                            </td>
                            <td className="px-3 py-1.5 font-mono text-slate-500">{f.fieldType}</td>
                            <td className="px-3 py-1.5 text-[11px] text-slate-500 font-mono">
                              {Object.entries(f.values || {})
                                .slice(0, 6)
                                .map(([k, v]) => `${k}=${v}`)
                                .join(', ')}
                              {Object.keys(f.values || {}).length > 6 && ' ...'}
                            </td>
                          </tr>
                        ))
                      )}
                    </tbody>
                  </table>
                ) : (
                  <table className="w-full text-left text-xs">
                    <thead className="bg-slate-100 dark:bg-slate-800/80 text-[11px] uppercase text-slate-500 sticky top-0">
                      <tr>
                        <th className="px-3 py-2 w-24">MsgType</th>
                        <th className="px-3 py-2">Name</th>
                        <th className="px-3 py-2 w-24">Category</th>
                        <th className="px-3 py-2 w-24">Items</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-200 dark:divide-slate-800">
                      {filteredInspectMessages.length === 0 ? (
                        <tr>
                          <td colSpan={4} className="px-3 py-8 text-center text-slate-400">
                            {inspectData ? 'No matching messages found.' : 'Unable to load dictionary messages.'}
                          </td>
                        </tr>
                      ) : (
                        filteredInspectMessages.map((m) => (
                          <tr key={m.msgType}>
                            <td className="px-3 py-1.5 font-mono font-bold">{m.msgType}</td>
                            <td className="px-3 py-1.5 font-mono">{m.name}</td>
                            <td className="px-3 py-1.5 text-slate-500">{m.msgCat}</td>
                            <td className="px-3 py-1.5 font-mono text-slate-500">
                              {m.items?.length ?? 0}
                            </td>
                          </tr>
                        ))
                      )}
                    </tbody>
                  </table>
                )}
              </div>
            </Tabs.Content>
          </Tabs.Root>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
};
