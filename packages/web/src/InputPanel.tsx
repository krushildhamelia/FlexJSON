import React, { useRef } from 'react';
import { BookOpen, Play, X } from 'lucide-react';
import { type InputFormat, useStore } from './store';

const FORMAT_OPTIONS: { id: InputFormat; label: string }[] = [
  { id: 'auto', label: 'Auto' },
  { id: 'json', label: 'JSON' },
  { id: 'xml', label: 'XML' },
  { id: 'fix', label: 'FIX' },
];

const SAMPLE_XML = `<?xml version="1.0" encoding="UTF-8"?>
<ExecutionReport id="EX-2026-001" venue="NASDAQ">
  <OrderID>ORD-98421</OrderID>
  <Symbol>AAPL</Symbol>
  <Side>BUY</Side>
  <LeavesQty>0</LeavesQty>
  <Parties>
    <Party id="FIRM_A" role="EXECUTING_FIRM">
      <SubId type="PERSON">TRADER_01</SubId>
    </Party>
    <Party id="FIRM_B" role="CONTRA_FIRM" />
  </Parties>
</ExecutionReport>`;

const SAMPLE_FIX44 = `8=FIX.4.4|9=225|35=D|49=BUY_SIDE|56=SELL_SIDE|34=42|52=20261129-14:30:00.123|11=CL-1001|453=2|448=ALGO_DESK|447=D|452=1|802=1|523=JDOE|803=2|448=CLEARING_A|447=D|452=4|55=AAPL|54=1|38=250|40=2|44=198.75|59=0|9001=VWAP_STRAT|10=084|`;

const SAMPLE_FIXT11 = `8=FIXT.1.1\u00019=190\u000135=8\u00011128=9\u000149=EXCHANGE\u000156=CLIENT\u000134=108\u000152=20261129-14:35:10.500\u000137=EX999\u000111=CL-1001\u000117=EXEC-77\u0001150=F\u000139=2\u000155=MSFT\u000154=1\u000132=100\u000131=425.10\u0001151=0\u000114=100\u00016=425.10\u0001453=1\u0001448=EXEC_TRADER\u0001447=D\u0001452=12\u000110=199\u0001`;

export const InputPanel: React.FC = () => {
  const {
    input,
    inputFormat,
    fixOptions,
    parseResult,
    dictionariesSummary,
    setInput,
    setInputFormat,
    setFixOptions,
    parseInput,
    clear,
    openDictModal,
  } = useStore();
  const textareaRef = useRef<HTMLTextAreaElement>(null);

  const handleInput = (e: React.ChangeEvent<HTMLTextAreaElement>) => {
    const val = e.target.value;
    setInput(val);
    parseInput(val);
  };

  const hasFixFragments =
    inputFormat === 'fix' ||
    Boolean(parseResult?.fragments.some((f) => f.meta?.format === 'fix'));

  const showAppVersionSelect =
    fixOptions.fixVersionOverride === 'FIXT.1.1' ||
    Boolean(
      parseResult?.fragments.some(
        (f) => f.meta?.fixVersion === 'FIXT.1.1' || f.meta?.fixVersion === 'FIX.T.1.1'
      )
    );

  const loadSample = (sample: string, fmt: InputFormat) => {
    setInputFormat(fmt);
    setInput(sample);
    parseInput(sample);
  };

  return (
    <div className="flex flex-col gap-2 p-4 bg-white dark:bg-slate-900 border-b border-slate-200 dark:border-slate-800 shrink-0">
      {/* Mode & FIX Options Bar */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-2">
          <div className="flex items-center p-0.5 bg-slate-100 dark:bg-slate-800 rounded-lg border border-slate-200 dark:border-slate-700">
            {FORMAT_OPTIONS.map((opt) => (
              <button
                key={opt.id}
                onClick={() => setInputFormat(opt.id)}
                className={`px-2.5 py-1 text-xs font-semibold rounded-md transition-all cursor-pointer ${
                  inputFormat === opt.id
                    ? 'bg-white dark:bg-slate-700 text-primary-600 dark:text-primary-400 shadow-xs'
                    : 'text-slate-500 hover:text-slate-800 dark:hover:text-slate-200'
                }`}
              >
                {opt.label}
              </button>
            ))}
          </div>

          {hasFixFragments && (
            <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
              <button
                onClick={() =>
                  setFixOptions({ includeTagNumbers: !fixOptions.includeTagNumbers })
                }
                className={`px-2 py-1 rounded border transition-colors cursor-pointer ${
                  fixOptions.includeTagNumbers
                    ? 'bg-primary-50 dark:bg-primary-950/50 border-primary-300 dark:border-primary-700 text-primary-700 dark:text-primary-300 font-semibold'
                    : 'bg-slate-50 dark:bg-slate-800 border-slate-200 dark:border-slate-700 text-slate-600 dark:text-slate-400'
                }`}
                title="Include numeric FIX tag in JSON key names"
              >
                Tag #s
              </button>
              <button
                onClick={() =>
                  setFixOptions({
                    includeEnumDescriptions: !fixOptions.includeEnumDescriptions,
                  })
                }
                className={`px-2 py-1 rounded border transition-colors cursor-pointer ${
                  fixOptions.includeEnumDescriptions
                    ? 'bg-primary-50 dark:bg-primary-950/50 border-primary-300 dark:border-primary-700 text-primary-700 dark:text-primary-300 font-semibold'
                    : 'bg-slate-50 dark:bg-slate-800 border-slate-200 dark:border-slate-700 text-slate-600 dark:text-slate-400'
                }`}
                title="Append enum descriptions to coded FIX values"
              >
                Enum Names
              </button>
              <button
                onClick={() => setFixOptions({ sectioned: !fixOptions.sectioned })}
                className={`px-2 py-1 rounded border transition-colors cursor-pointer ${
                  fixOptions.sectioned
                    ? 'bg-primary-50 dark:bg-primary-950/50 border-primary-300 dark:border-primary-700 text-primary-700 dark:text-primary-300 font-semibold'
                    : 'bg-slate-50 dark:bg-slate-800 border-slate-200 dark:border-slate-700 text-slate-600 dark:text-slate-400'
                }`}
                title="Group into header / body / trailer objects"
              >
                Sections
              </button>
              <select
                value={fixOptions.fixVersionOverride || ''}
                onChange={(e) =>
                  setFixOptions({ fixVersionOverride: e.target.value || null })
                }
                className="px-2 py-1 rounded border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-slate-700 dark:text-slate-300 font-mono text-[11px] outline-none"
                title="Override FIX dictionary version"
              >
                <option value="">Dict: Auto (8=)</option>
                {dictionariesSummary.map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.id}
                  </option>
                ))}
              </select>

              {showAppVersionSelect && (
                <select
                  value={fixOptions.fixAppVersionOverride || ''}
                  onChange={(e) =>
                    setFixOptions({ fixAppVersionOverride: e.target.value || null })
                  }
                  className="px-2 py-1 rounded border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-slate-700 dark:text-slate-300 font-mono text-[11px] outline-none"
                  title="Override FIXT application dictionary version"
                >
                  <option value="">App: Auto (1128=)</option>
                  {dictionariesSummary
                    .filter((d) => !d.id.startsWith('FIXT'))
                    .map((d) => (
                      <option key={d.id} value={d.id}>
                        {d.id}
                      </option>
                    ))}
                </select>
              )}
            </div>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-1.5">
          <button
            onClick={() => loadSample(SAMPLE_XML, 'xml')}
            className="px-2 py-1 text-[11px] font-medium rounded bg-slate-100 hover:bg-slate-200 dark:bg-slate-800 dark:hover:bg-slate-700 text-slate-600 dark:text-slate-300 cursor-pointer"
          >
            XML Sample
          </button>
          <button
            onClick={() => loadSample(SAMPLE_FIX44, 'fix')}
            className="px-2 py-1 text-[11px] font-medium rounded bg-slate-100 hover:bg-slate-200 dark:bg-slate-800 dark:hover:bg-slate-700 text-slate-600 dark:text-slate-300 cursor-pointer"
          >
            FIX 4.4 Sample
          </button>
          <button
            onClick={() => loadSample(SAMPLE_FIXT11, 'fix')}
            className="px-2 py-1 text-[11px] font-medium rounded bg-slate-100 hover:bg-slate-200 dark:bg-slate-800 dark:hover:bg-slate-700 text-slate-600 dark:text-slate-300 cursor-pointer"
          >
            FIXT 1.1 Sample
          </button>
          <button
            onClick={() => openDictModal('dictionaries')}
            className="px-2.5 py-1 text-[11px] font-semibold rounded-md bg-primary-50 hover:bg-primary-100 dark:bg-primary-950/60 dark:hover:bg-primary-900/60 text-primary-700 dark:text-primary-300 border border-primary-200 dark:border-primary-800 flex items-center gap-1.5 cursor-pointer"
          >
            <BookOpen size={13} />
            FIX Dictionaries ({dictionariesSummary.length})
          </button>
        </div>
      </div>

      {/* Textarea */}
      <div className="relative">
        <textarea
          ref={textareaRef}
          value={input}
          onChange={handleInput}
          onKeyDown={(e) => {
            if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
              e.preventDefault();
              parseInput(input);
            }
          }}
          placeholder="Paste JSON-ish logs, XML documents, or FIX messages (| or \u0001 delimited)..."
          className="w-full h-[22vh] max-h-[28vh] p-4 pr-24 font-mono text-sm bg-slate-50 dark:bg-slate-950 border border-slate-300 dark:border-slate-700 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-transparent outline-none resize-none transition-all text-slate-900 dark:text-slate-100"
        />
        <div className="absolute top-2 right-4 flex gap-2">
          <button
            onClick={() => parseInput(input)}
            className="p-2 bg-primary-600 hover:bg-primary-700 text-white rounded-md shadow-sm transition-colors cursor-pointer flex items-center justify-center"
            title="Parse (Ctrl+Enter)"
          >
            <Play size={18} fill="currentColor" />
          </button>
          <button
            onClick={clear}
            className="p-2 bg-slate-200 hover:bg-slate-300 dark:bg-slate-800 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-300 rounded-md shadow-sm transition-colors cursor-pointer flex items-center justify-center"
            title="Clear"
          >
            <X size={18} />
          </button>
        </div>
      </div>
    </div>
  );
};
