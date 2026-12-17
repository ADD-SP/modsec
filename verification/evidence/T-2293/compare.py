"""Compare preserved BEFORE and AFTER public readback; retain actual absence."""
import json
from pathlib import Path
p=Path(__file__).resolve().parent
before=json.loads((p/'before/records.json').read_text())
after=json.loads((p/'after/records.json').read_text())
assert {r['input']:r['sha256'] for r in before}=={r['input']:r['sha256'] for r in after}
b={r['input']:r for r in before}
summary={
 'before_sha':'34482c9ce239322e5d5be15df22922aa3a923cb2',
 'after_sha':'ff10853561a55c7d198bbbd4e310576c8c10c710',
 'inputs':len(after),'input_hashes_unchanged':True,
 'native_changed': [r['input'] for r in after if r['native']!=b[r['input']]['native']],
 'rust_changed': [r['input'] for r in after if r['rust']!=b[r['input']]['rust']],
 'after_load_differences':[r['input'] for r in after if not r['load_equal']],
 'after_exact_message_differences':[r['input'] for r in after if not r['messages_exact_equal']],
 'after_additional_absent_as_zero_differences':[r['input'] for r in after if not r['messages_equal_absent_as_zero']],
}
(p/'comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({k:(len(v) if k=='after_exact_message_differences' else v) for k,v in summary.items()},indent=2))
