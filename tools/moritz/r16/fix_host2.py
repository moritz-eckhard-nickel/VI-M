# The remaining host.rs hunks of the r17 merge (after fix_host.py).
import re
P = 'E:/gta6/try-wt/crates/victory-gpu/src/host.rs'
L = open(P, encoding='utf-8').read().split('\n')

hunks = []
i = 0
while i < len(L):
    if re.match(r'<{7}( |$)', L[i]):
        j = next(k for k in range(i, len(L)) if re.match(r'\|{7}( |$)', L[k]))
        k = next(k for k in range(j, len(L)) if L[k] == '=======')
        e = next(m for m in range(k, len(L)) if re.match(r'>{7}( |$)', L[m]))
        hunks.append((i, e, L[i + 1:j], L[k + 1:e]))
        i = e + 1
    else:
        i += 1
assert len(hunks) == 27, len(hunks)


def res(n, o, t):
    n -= 1
    _, _, ours, theirs = hunks[n]
    if n == 0: return theirs
    if n == 1: return ['        sweep_spare_chunks();', '        crate::texback::sweep_read_backs();']
    if n == 2:
        out = [l.replace('    } else {', '    } else if !reclaimed {') if l == '    } else {' else l for l in ours]
        assert '    } else if !reclaimed {' in out
        return out
    if n == 3:
        return ['        "memory now: committed {} MB, the card\'s own {} MB in use of a budget of {} MB, the PC\'s shared with the card {} MB in use; \\',
                '         working-set trims {}{}",']
    if n == 4:
        return ['        crate::residency::TRIMS.load(Ordering::Relaxed),', '        breakdown']
    if n in (5, 6, 7, 8, 9, 21): return ours
    if n == 10:
        assert ours[-1].strip().startswith('// SAFETY: the blob'), ours[-1]
        assert theirs[-1].strip().startswith('// SAFETY: the blobs'), theirs[-1]
        return ours[:-1] + theirs[:-1] + [ours[-1]]
    if n == 11:
        return theirs + [l for l in ours if 'cfg(feature = "diagnostics")' in l or 'send_runs::RECORD' in l]
    if n == 12:
        assert 'looked.iter(&declared)' in theirs[0]
        return [theirs[0]] + ours[1:]
    if n in (13, 14, 17, 18, 22): return theirs
    if n == 15:
        out = []
        for l in theirs:
            if l.strip() == 'if card_batch() && capture.is_none() {':
                out.append(l.replace('if card_batch() && capture.is_none() {',
                                     'if let Some(batch) = shared.batch.as_ref().filter(|_| capture.is_none()) {'))
            else:
                out.append(l)
        assert any('shared.batch.as_ref()' in l for l in out)
        return out
    if n == 16:
        return [ours[0], theirs[1]]
    if n == 19:
        return [
            '                        ask_inline(&batch.ranges);',
            '                    } else if own.is_some() {',
            '                        let asked_more = {',
            '                            let _phase = gaps::submit_phase(gaps::SubmitPhase::AskInline);',
            '                            crate::watch::ask_more(&batch.ranges)',
            '                        };',
            '                        if asked_more {',
            '                            ASKED_FIRST[2].fetch_add(1, Ordering::Relaxed);',
            '                        }',
        ]
    if n == 20:
        return [l.replace('"host submission");', '"host submission", None);') for l in theirs]
    if n == 23:
        return ['        crate::book::made(&buffer, || "an upload buffer".into());',
                '        crate::cardmem::resource(&buffer, crate::cardmem::Owner::Uploads);',
                '        crate::residency::placed(&buffer, size);',
                '        Ok((buffer, data.cast()))']
    if n == 24:
        # ours' frame lines, then upstream's placement ledger block
        a = theirs.index('        {')
        b = theirs.index('        }', a)
        return ours[:2] + theirs[a:b + 1] + ours[2:]
    if n == 25: return ours + theirs
    if n == 26: return theirs[:4]
    raise SystemExit(n)


out = []
last = 0
for n, (s, e, o, t) in enumerate(hunks, 1):
    out += L[last:s]
    out += res(n, o, t)
    last = e + 1
out += L[last:]
open(P, 'w', encoding='utf-8').write('\n'.join(out))
print('resolved', len(hunks))
