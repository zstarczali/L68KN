"""An .lha archive for the Amiga, packed with -lh5-: write(path, {name: bytes}, mtime).

The headers are those of level 0, as LhA on the Amiga writes them."""
import heapq, struct, time

DICT, LONGEST, CHAIN = 8192, 256, 24


class Bits:
    def __init__(self):
        self.out, self.acc, self.n = bytearray(), 0, 0

    def put(self, n, v):
        self.acc = self.acc << n | v
        self.n += n
        while self.n >= 8:
            self.n -= 8
            self.out.append(self.acc >> self.n & 255)
        self.acc &= (1 << self.n) - 1

    def done(self):
        if self.n:
            self.put(8 - self.n, 0)
        return bytes(self.out)


def lengths(freq):
    """Huffman code lengths of at most 16 bits; at least two symbols are used."""
    f = [n for n in freq]
    while True:
        heap = [(n, i, None) for i, n in enumerate(f) if n]
        heapq.heapify(heap)
        k = len(f)
        while len(heap) > 1:
            a, b = heapq.heappop(heap), heapq.heappop(heap)
            heapq.heappush(heap, (a[0] + b[0], k, (a, b)))
            k += 1
        out, todo = [0] * len(f), [(heap[0], 0)]
        while todo:
            (n, i, kids), depth = todo.pop()
            if kids:
                todo += [(kids[0], depth + 1), (kids[1], depth + 1)]
            else:
                out[i] = depth
        if max(out) <= 16:
            return out
        f = [n and (n >> 1 | 1) for n in f]


def codes(lens):
    out, code = [0] * len(lens), 0
    for bits in range(1, 17):
        for i, n in enumerate(lens):
            if n == bits:
                out[i] = code
                code += 1
        code <<= 1
    return out


def small_tree(b, freq, nbit, special):
    """The tree for the lengths of the big one, or for the distances -> lengths, codes."""
    used = [i for i, n in enumerate(freq) if n]
    if len(used) < 2:
        b.put(nbit, 0)
        b.put(nbit, used[0] if used else 0)
        return [0] * len(freq), [0] * len(freq)
    lens = lengths(freq)
    n = max(used) + 1
    b.put(nbit, n)
    i = 0
    while i < n:
        k = lens[i]
        i += 1
        if k <= 6:
            b.put(3, k)
        else:
            b.put(k - 3, (1 << (k - 3)) - 2)
        if i == special:
            z = 0
            while z < 3 and i < n and lens[i] == 0:
                z += 1
                i += 1
            b.put(2, z)
    return lens, codes(lens)


def big_tree(b, freq):
    used = [i for i, n in enumerate(freq) if n]
    if len(used) < 2:
        small_tree(b, [0] * 19, 5, 3)
        b.put(9, 0)
        b.put(9, used[0])
        return [0] * len(freq), [0] * len(freq)
    lens = lengths(freq)
    n = max(used) + 1
    items, i = [], 0                    # (symbol, bits behind it, value)
    while i < n:
        if lens[i]:
            items.append((lens[i] + 2, 0, 0))
            i += 1
            continue
        z = i
        while lens[i] == 0:
            i += 1
        z = i - z
        if z == 19:
            items.append((0, 0, 0))
            z = 18
        if z >= 20:
            items.append((2, 9, z - 20))
        elif z >= 3:
            items.append((1, 4, z - 3))
        else:
            items += [(0, 0, 0)] * z
    tf = [0] * 19
    for s, _, _ in items:
        tf[s] += 1
    tl, tc = small_tree(b, tf, 5, 3)
    b.put(9, n)
    for s, bits, v in items:
        b.put(tl[s], tc[s])
        b.put(bits, v)
    return lens, codes(lens)


def matches(d):
    """-> (literal, -1) or (length + 253, distance - 1)"""
    out, chains, i, n = [], {}, 0, len(d)

    def find(i):
        best, dist = 2, 0
        for p in reversed(chains.get(d[i:i + 3], ())):
            if i - p > DICT:
                break
            if d[p + best:p + best + 1] != d[i + best:i + best + 1]:
                continue
            k, most = 3, min(LONGEST, n - i)
            while k + 16 <= most and d[p + k:p + k + 16] == d[i + k:i + k + 16]:
                k += 16
            while k < most and d[p + k] == d[i + k]:
                k += 1
            if k > best:
                best, dist = k, i - p
                if k == most:
                    break
        return best, dist

    def enter(i):
        c = chains.setdefault(d[i:i + 3], [])
        c.append(i)
        if len(c) > 2 * CHAIN:
            del c[:CHAIN]

    nxt = None
    while i < n:
        k, dist = nxt or (find(i) if i + 3 <= n else (2, 0))
        nxt = None
        enter(i)
        if dist and k < 32 and i + 4 <= n:
            nxt = find(i + 1)
            if nxt[0] <= k or not nxt[1]:
                nxt = None
        if not dist or nxt:             # a better one begins at the next byte
            out.append((d[i], -1))
            i += 1
            continue
        out.append((k + 253, dist - 1))
        for j in range(i + 1, i + k):
            enter(j)
        i += k
    return out


def lh5(d):
    b, m = Bits(), matches(d)
    for a in range(0, len(m), 32000):
        part = m[a:a + 32000]
        cf, pf = [0] * 510, [0] * 14
        for c, p in part:
            cf[c] += 1
            if p >= 0:
                pf[p.bit_length()] += 1
        b.put(16, len(part))
        cl, cc = big_tree(b, cf)
        pl, pc = small_tree(b, pf, 4, -1)
        for c, p in part:
            b.put(cl[c], cc[c])
            if p >= 0:
                k = p.bit_length()
                b.put(pl[k], pc[k])
                if k > 1:
                    b.put(k - 1, p - (1 << (k - 1)))
    return b.done()


TABLE = []
for v in range(256):
    for _ in range(8):
        v = v >> 1 ^ 0xA001 if v & 1 else v >> 1
    TABLE.append(v)


def crc(d):
    c = 0
    for x in d:
        c = c >> 8 ^ TABLE[(c ^ x) & 255]
    return c


def write(path, files, mtime):
    t = time.localtime(mtime)
    stamp = (t[0] - 1980) << 25 | t[1] << 21 | t[2] << 16 | t[3] << 11 | t[4] << 5 | t[5] // 2
    with open(path, "wb") as f:
        for name, d in files.items():
            packed, method = lh5(d) if d else b"", b"-lh5-"
            if len(packed) >= len(d):
                packed, method = d, b"-lh0-"
            n = name.encode("latin-1")
            h = method + struct.pack("<IIIBBB", len(packed), len(d), stamp, 0, 0, len(n)) + n + struct.pack("<H", crc(d))
            f.write(bytes([len(h), sum(h) & 255]) + h + packed)
        f.write(b"\0")
