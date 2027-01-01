"""Minimal Rust lexer helpers: find the first string literal argument of given calls."""
import re

def _skip_str(s, i):
    if s[i] == 'r':
        j = i + 1; h = 0
        while s[j] == '#': h += 1; j += 1
        end = s.index('"' + '#' * h, j + 1)
        return end + 1 + h
    j = i + 1
    while True:
        c = s[j]
        if c == '\\': j += 2; continue
        if c == '"': return j + 1
        j += 1

def unescape(src):
    m = re.match(r'r(#*)"(.*)"\1$', src, re.S)
    if m: return m.group(2)
    b = src[1:-1]; out = []; i = 0
    while i < len(b):
        c = b[i]
        if c != '\\': out.append(c); i += 1; continue
        n = b[i + 1]
        if n in 'ntr0\\"\'':
            out.append({'n': '\n', 't': '\t', 'r': '\r', '0': '\0'}.get(n, n)); i += 2
        elif n == 'x': out.append(chr(int(b[i + 2:i + 4], 16))); i += 4
        elif n == 'u':
            e = b.index('}', i); out.append(chr(int(b[i + 3:e].replace('_', ''), 16))); i = e + 1
        elif n == '\n':
            i += 2
            while i < len(b) and b[i] in ' \t\n\r': i += 1
        else: raise ValueError(src)
    return ''.join(out)

def find_calls(s, heads):
    """Yield the unescaped first string-literal argument of every `head…(` call in s
    (comments skipped)."""
    i = 0; n = len(s)
    while i < n:
        if s.startswith('//', i):
            j = s.find('\n', i); i = n if j < 0 else j; continue
        if s.startswith('/*', i):
            i = s.index('*/', i) + 2; continue
        c = s[i]
        if c == '"' or (c == 'r' and re.match(r'r#*"', s[i:i + 10]) and not (i and (s[i - 1].isalnum() or s[i - 1] == '_'))):
            i = _skip_str(s, i); continue
        hit = next((h for h in heads if s.startswith(h, i) and not (i and (s[i - 1].isalnum() or s[i - 1] == '_'))), None)
        if hit:
            j = i + len(hit)
            while s[j] in ' \t\r\n': j += 1
            if s[j] == '"' or re.match(r'r#*"', s[j:j + 10]):
                e = _skip_str(s, j)
                yield unescape(s[j:e])
            i += len(hit); continue
        i += 1
