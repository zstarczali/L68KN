"""Write IFF pictures (ILBM)."""
import struct

def chunk(name, data):
    return name + struct.pack(">I", len(data)) + data + b"\0" * (len(data) & 1)

def packbits(row):
    """ByteRun1"""
    res, i = b"", 0
    while i < len(row):
        n = 1
        while i + n < len(row) and n < 128 and row[i + n] == row[i]:
            n += 1
        if n > 1:
            res += bytes([257 - n, row[i]])
            i += n
            continue
        j = i + 1
        while j < len(row) and j - i < 128 and (j + 1 >= len(row) or row[j] != row[j + 1]):
            j += 1
        res += bytes([j - i - 1]) + row[i:j]
        i = j
    return res

def ilbm(path, w, h, planes, pixels, palette, masking=0, packed=True, clear=0, camg=0, mask=None):
    body = b""
    for y in range(h):
        rows = [[p >> k & 1 for p in pixels[y * w:y * w + w]] for k in range(planes)]
        if masking == 1:
            rows.append(mask[y * w:y * w + w])
        for bits in rows:
            bits = bits + [0] * (-w % 16)
            row = bytes(int("".join(map(str, bits[i:i + 8])), 2) for i in range(0, len(bits), 8))
            body += packbits(row) if packed else row
    bmhd = struct.pack(">HHhhBBBBHBBhh", w, h, 0, 0, planes, masking, int(packed), 0, clear, 10, 11, 320, 256)
    data = b"ILBM" + chunk(b"BMHD", bmhd) + chunk(b"ANNO", b"odd") + chunk(b"CMAP", bytes(sum(palette, ())))
    data += chunk(b"CAMG", struct.pack(">I", camg)) + chunk(b"BODY", body)
    open(path, "wb").write(chunk(b"FORM", data))
