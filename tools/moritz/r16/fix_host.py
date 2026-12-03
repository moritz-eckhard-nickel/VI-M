# Resolves crates/victory-gpu/src/host.rs of the r17 upstream merge.
import re, sys
T = 'C:/Users/wcpbr/AppData/Local/Temp/'
P = 'E:/gta6/try-wt/crates/victory-gpu/src/host.rs'
UP = open(T + 'host_up.rs', encoding='utf-8').read().split('\n')
OURS = open(T + 'host_ours.rs', encoding='utf-8').read().split('\n')
L = open(P, encoding='utf-8').read().split('\n')


def find(lines, pred, start=0):
    for i in range(start, len(lines)):
        if pred(lines[i]):
            return i
    raise SystemExit('not found')


def starts(s):
    return lambda l: l.startswith(s)


def eq(s):
    return lambda l: l == s


def hunk_starts(lines):
    return [i for i, l in enumerate(lines) if re.match(r'<{7}( |$)', l)]


# --- Region A: sift helpers (hunks 23-25) ---------------------------------
hs = hunk_starts(L)
a = hs[22]
e25 = [i for i, l in enumerate(L) if re.match(r'>{7}( |$)', l)][24]
inl_from = find(OURS, starts('/// `VICTORY_REFRESH_INLINE=<n>`'))
inl_fn = find(OURS, starts('fn inline_refresh('))
inl_end = find(OURS, eq('}'), inl_fn)
ours_inline = OURS[inl_from:inl_fn] + [
    'fn inline_refresh<\'a>(n: usize, mut copies: impl Iterator<Item = &\'a crate::shadow::Shadow>) -> bool {',
    '    if n == 0 || n > refresh_inline() || !copies.all(|c| c.kernel_watched()) {',
    '        return false;',
    '    }',
    '    INLINE[0].fetch_add(1, Ordering::Relaxed);',
    '    INLINE[1].fetch_add(n as u64, Ordering::Relaxed);',
    '    true',
    '}',
    '',
]
s_from = find(UP, starts('/// [`front_sift`]: filters'))
s_fn = find(UP, starts('fn sift_spans('))
s_end = find(UP, eq('    spans'), s_fn)
L[a:e25 + 1] = ours_inline + UP[s_from:s_end + 1]

# --- Region B: refresh_front tail + refresh_front_spans (hunks 26-28) -----
hs = hunk_starts(L)
a = hs[22]
e28 = [i for i, l in enumerate(L) if re.match(r'>{7}( |$)', l)][24]
split6 = find(L, lambda l: l.strip().startswith('SPLIT[6].fetch_add(started.elapsed()'), e28)
end_b = split6 + 1
assert L[end_b] == '    }', L[end_b]
r_from = find(UP, starts('    /// Executes the span-filtering and parallel refresh portion'))
r_end = find(UP, eq('    }'), find(UP, lambda l: l.strip().startswith('SPLIT[6].fetch_add(started.elapsed()'), find(UP, starts('    fn refresh_front_spans<'))))
spans_fn = UP[r_from:r_end + 1]
# our VICTORY_REFRESH_INLINE in the new body
i3 = next(i for i, l in enumerate(spans_fn) if 'FLUSHES[3].fetch_add(self.front_dirty.len()' in l)
iw = next(i for i in range(i3, len(spans_fn)) if spans_fn[i] == '        });')
body = spans_fn[i3:iw + 1]
new_body = [
    '        let dirty = &self.front_dirty;',
    '        let spans = &self.spans;',
    '        if due.is_empty() && inline_refresh(dirty.len(), dirty.iter().map(|&(idx, _, _)| &*spans[idx].0)) {',
    '            for &(idx, from, to) in dirty {',
    '                Self::update(&spans[idx].0, from, to);',
    '            }',
    '        } else {',
]
for l in body:
    if l.strip() in ('let dirty = &self.front_dirty;', 'let spans = &self.spans;'):
        continue
    new_body.append(('    ' + l) if l else l)
new_body.append('        }')
spans_fn[i3:iw + 1] = new_body
L[a:end_b + 1] = [
    '        plan.finish();',
    '        self.refresh_front_spans(&mut due, |staging| staging.memory().1, &|staging| staging.refresh());',
    '    }',
    '',
] + spans_fn

# --- Region C: flush_all (hunks 29-33) ------------------------------------
fa = find(L, eq('    fn flush_all(&mut self) {'))
doc = find(L, starts('/// At a flush among the steps with very many refreshes'), fa)
assert L[doc - 3] == '    }' and L[doc - 2] == '}', (L[doc - 3], L[doc - 2])
u_fa = find(UP, eq('    fn flush_all(&mut self) {'))
u_doc = find(UP, starts('/// At a flush among the steps with very many refreshes'), u_fa)
flush_all = UP[u_fa:u_doc - 2]
assert flush_all[-1] == '    }'
out = []
for l in flush_all:
    if l == '        let check_noop = light && self.refreshes.len() > FEW && !sifted && !batch;':
        out.append(l)
        out.append('        // (`VICTORY_REFRESH_INLINE`: a few, all of them kernel write-watched, here.)')
        out.append('        let here = light')
        out.append('            && (4..=FEW).contains(&self.refreshes.len())')
        out.append('            && inline_refresh(self.refreshes.len(), self.refreshes.iter().map(|r| &*r.0));')
        continue
    if l == '        if wide_refresh() && self.refreshes.len() >= 4 {':
        out.append('        if wide_refresh() && self.refreshes.len() >= 4 && !here {')
        continue
    if l == '                let grain = if check_noop { MANY_CHUNK } else { crate::shadow::wide_chunk() };':
        out.append('                let grain = refresh_grain(if check_noop { MANY_CHUNK } else { crate::shadow::wide_chunk() });')
        continue
    out.append(l)
assert any('!here' in l for l in out) and any('refresh_grain(' in l for l in out)
L[fa:doc - 2] = out

open(P, 'w', encoding='utf-8').write('\n'.join(L))
print('regions done; hunks left:', len(hunk_starts(L)))
