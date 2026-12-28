//! Writes bootable 880 KB Amiga floppy images (the original file system, which
//! every Kickstart can read).

const BLOCK: usize = 512;
const BLOCKS: usize = 1760;
const ROOT: usize = 880;

pub struct Disk {
    d: Vec<u8>,
    used: Vec<bool>,
}

fn upper(c: u8) -> u8 {
    c.to_ascii_uppercase()
}

impl Disk {
    pub fn new(label: &str) -> Disk {
        let mut k = Disk { d: vec![0; BLOCK * BLOCKS], used: vec![false; BLOCKS] };
        k.used[..2].fill(true);
        k.used[ROOT] = true;
        k.used[ROOT + 1] = true;
        k.put(ROOT, 0, 2);
        k.put(ROOT, 12, 72);
        k.put(ROOT, 312, u32::MAX);
        k.put(ROOT, 316, ROOT as u32 + 1);
        k.name(ROOT, label);
        k.put(ROOT, 508, 1);
        k
    }

    fn put(&mut self, b: usize, at: usize, v: u32) {
        self.d[b * BLOCK + at..][..4].copy_from_slice(&v.to_be_bytes());
    }
    fn get(&self, b: usize, at: usize) -> u32 {
        u32::from_be_bytes(self.d[b * BLOCK + at..][..4].try_into().unwrap())
    }
    fn name(&mut self, b: usize, n: &str) {
        let n = &n.as_bytes()[..n.len().min(30)];
        self.d[b * BLOCK + 432] = n.len() as u8;
        self.d[b * BLOCK + 433..][..n.len()].copy_from_slice(n);
    }
    fn alloc(&mut self) -> Result<usize, String> {
        let b = (ROOT..BLOCKS).chain(2..ROOT).find(|b| !self.used[*b]).ok_or("the disk is full")?;
        self.used[b] = true;
        Ok(b)
    }
    fn checksum(&mut self, b: usize, at: usize) {
        self.put(b, at, 0);
        let s = (0..128).fold(0u32, |s, i| s.wrapping_add(self.get(b, i * 4)));
        self.put(b, at, s.wrapping_neg());
    }
    fn slot(name: &str) -> usize {
        let h = name.bytes().fold(name.len() as u32, |h, c| (h * 13 + upper(c) as u32) & 0x7ff);
        24 + h as usize % 72 * 4
    }
    fn find(&self, dir: usize, name: &str) -> Option<usize> {
        let mut b = self.get(dir, Self::slot(name)) as usize;
        while b != 0 {
            let n = self.d[b * BLOCK + 432] as usize;
            if self.d[b * BLOCK + 433..][..n].eq_ignore_ascii_case(name.as_bytes()) {
                return Some(b);
            }
            b = self.get(b, 496) as usize;
        }
        None
    }
    fn link(&mut self, dir: usize, b: usize, name: &str) {
        let s = Self::slot(name);
        let old = self.get(dir, s);
        self.put(b, 496, old);
        self.put(dir, s, b as u32);
        self.put(b, 500, dir as u32);
    }

    /// Add a file; the directories of its path are made when needed.
    pub fn add(&mut self, path: &str, data: &[u8]) -> Result<(), String> {
        let mut dir = ROOT;
        let mut parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        let file = parts.pop().ok_or("a file name is needed")?;
        for p in parts {
            dir = match self.find(dir, p) {
                Some(b) => b,
                None => {
                    let b = self.alloc()?;
                    self.put(b, 0, 2);
                    self.put(b, 4, b as u32);
                    self.name(b, p);
                    self.put(b, 508, 2);
                    self.link(dir, b, p);
                    b
                }
            };
        }
        if file.len() > 30 || self.find(dir, file).is_some() {
            return Err(format!("{path}: the name is too long or already on the disk"));
        }
        let head = self.alloc()?;
        self.put(head, 0, 2);
        self.put(head, 4, head as u32);
        self.put(head, 324, data.len() as u32);
        self.name(head, file);
        self.put(head, 508, -3i32 as u32);
        self.link(dir, head, file);
        let (mut table, mut n, mut prev) = (head, 0, 0);
        for (i, part) in data.chunks(488).enumerate() {
            if n == 72 {
                let e = self.alloc()?;
                self.put(e, 0, 16);
                self.put(e, 4, e as u32);
                self.put(e, 500, head as u32);
                self.put(e, 508, -3i32 as u32);
                self.put(table, 504, e as u32);
                table = e;
                n = 0;
            }
            let b = self.alloc()?;
            self.put(b, 0, 8);
            self.put(b, 4, head as u32);
            self.put(b, 8, i as u32 + 1);
            self.put(b, 12, part.len() as u32);
            self.d[b * BLOCK + 24..][..part.len()].copy_from_slice(part);
            if prev == 0 {
                self.put(head, 16, b as u32);
            } else {
                self.put(prev, 16, b as u32);
            }
            prev = b;
            self.put(table, 308 - n * 4, b as u32);
            n += 1;
            self.put(table, 8, n as u32);
        }
        Ok(())
    }

    /// Checksums, the free block map and the boot block.
    pub fn finish(mut self) -> Vec<u8> {
        for b in 2..BLOCKS {
            if self.used[b] && b != ROOT + 1 {
                self.checksum(b, 20);
            }
        }
        for b in 2..BLOCKS {
            if !self.used[b] {
                let at = 4 + (b - 2) / 32 * 4;
                let v = self.get(ROOT + 1, at) | 1 << ((b - 2) % 32);
                self.put(ROOT + 1, at, v);
            }
        }
        self.checksum(ROOT + 1, 0);
        // the standard boot code: find dos.library and return its start address
        let code: [u16; 13] =
            [0x43FA, 0x0018, 0x4EAE, 0xFFA0, 0x4A80, 0x670A, 0x2040, 0x2068, 0x0016, 0x7000, 0x4E75, 0x70FF, 0x4E75];
        self.d[..4].copy_from_slice(b"DOS\0");
        self.put(0, 8, ROOT as u32);
        for (i, w) in code.iter().enumerate() {
            self.d[12 + i * 2..][..2].copy_from_slice(&w.to_be_bytes());
        }
        self.d[38..50].copy_from_slice(b"dos.library\0");
        let mut s = 0u32;
        for i in 0..256 {
            let (v, c) = s.overflowing_add(u32::from_be_bytes(self.d[i * 4..][..4].try_into().unwrap()));
            s = v + c as u32;
        }
        self.put(0, 4, !s);
        self.d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_layout() {
        let mut k = Disk::new("Test");
        let data: Vec<u8> = (0..100_000).map(|i| (i * 7) as u8).collect();
        k.add("s/startup-sequence", b"prog\n").unwrap();
        k.add("prog", &data).unwrap();
        assert!(k.add("PROG", b"x").is_err());
        let head = k.find(ROOT, "prog").unwrap();
        let d = k.finish();
        let l = |b: usize, at: usize| u32::from_be_bytes(d[b * 512 + at..][..4].try_into().unwrap()) as usize;
        // follow the chain of data blocks
        let (mut b, mut got) = (l(head, 16), vec![]);
        while b != 0 {
            assert_eq!((0..128).fold(0u32, |s, i| s.wrapping_add(l(b, i * 4) as u32)), 0);
            got.extend_from_slice(&d[b * 512 + 24..][..l(b, 12)]);
            b = l(b, 16);
        }
        assert_eq!(got, data);
        assert_eq!(l(head, 324), data.len());
        assert_ne!(l(head, 504), 0, "a long file needs extension blocks");
    }
}
