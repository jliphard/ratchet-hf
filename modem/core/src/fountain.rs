//! A message as pieces: any sufficient set of them rebuilds it. Experimental.
//!
//! A message is cut into `k` blocks of one size. Piece number `n` is block
//! `n` itself while `n < k`, so a good path pays nothing; from `k` on it is a
//! combination of every block, with multipliers that follow from the
//! message's identifier and `n` alone. Sender and receiver share nothing
//! else. A receiver holding any `k` pieces whose combinations are
//! independent solves for the blocks, and in practice `k + 1` pieces are
//! enough: the arithmetic is over bytes (the field of 256 elements), where a
//! random combination repeats what is already held about once in 256 times.
//!
//! This is a dense random linear code. It suits messages of a few to a few
//! thousand pieces, which is what a slow radio link carries; solving costs
//! `k` squared operations on pieces.

use crate::rng::Rng;

/// Bytes of a message identifier: the start of the SHA-256 of its contents.
pub const ID_LEN: usize = 8;
/// Bytes of the label that travels with every piece.
pub const LABEL_LEN: usize = ID_LEN + 3 + 3;
/// The longest message, in bytes, and the highest piece number: 24 bits each.
pub const MAX: usize = (1 << 24) - 1;

pub type Id = [u8; ID_LEN];

// ---------------------------------------------------------------- SHA-256

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be,
    0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa,
    0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85,
    0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
    0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f,
    0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// The SHA-256 of `data`.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend(((data.len() as u64) * 8).to_be_bytes());
    for chunk in m.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, b) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K256[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (a, b) in h.iter_mut().zip(v) {
            *a = a.wrapping_add(b);
        }
    }
    let mut out = [0u8; 32];
    for (o, v) in out.chunks_exact_mut(4).zip(h) {
        o.copy_from_slice(&v.to_be_bytes());
    }
    out
}

/// A message's identifier: the same wherever and whenever it is sent.
pub fn id_of(message: &[u8]) -> Id {
    let mut id = [0u8; ID_LEN];
    id.copy_from_slice(&sha256(message)[..ID_LEN]);
    id
}

// ------------------------------------------------- arithmetic over bytes

/// Powers and logarithms in the field of 256 elements, polynomial 0x11D.
const fn tables() -> ([u8; 512], [u8; 256]) {
    let mut exp = [0u8; 512];
    let mut log = [0u8; 256];
    let mut x: u16 = 1;
    let mut i = 0;
    while i < 255 {
        exp[i] = x as u8;
        log[x as usize] = i as u8;
        x <<= 1;
        if x & 0x100 != 0 {
            x ^= 0x11D;
        }
        i += 1;
    }
    while i < 512 {
        exp[i] = exp[i - 255];
        i += 1;
    }
    (exp, log)
}

const TABLES: ([u8; 512], [u8; 256]) = tables();

fn mul(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        0
    } else {
        TABLES.0[TABLES.1[a as usize] as usize + TABLES.1[b as usize] as usize]
    }
}

fn inv(a: u8) -> u8 {
    TABLES.0[255 - TABLES.1[a as usize] as usize]
}

/// `to += c * from`, byte by byte.
fn add_scaled(to: &mut [u8], from: &[u8], c: u8) {
    if c == 0 {
        return;
    }
    let lc = TABLES.1[c as usize] as usize;
    for (t, &f) in to.iter_mut().zip(from) {
        if f != 0 {
            *t ^= TABLES.0[lc + TABLES.1[f as usize] as usize];
        }
    }
}

fn scale(row: &mut [u8], c: u8) {
    for v in row.iter_mut() {
        *v = mul(*v, c);
    }
}

// ------------------------------------------------------------- the label

/// What travels with every piece: which message, how long, which piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Label {
    pub id: Id,
    /// Bytes in the whole message.
    pub len: usize,
    pub piece: usize,
}

impl Label {
    pub fn bytes(&self) -> [u8; LABEL_LEN] {
        let mut b = [0u8; LABEL_LEN];
        b[..ID_LEN].copy_from_slice(&self.id);
        b[ID_LEN..ID_LEN + 3].copy_from_slice(&(self.len as u32).to_be_bytes()[1..]);
        b[ID_LEN + 3..].copy_from_slice(&(self.piece as u32).to_be_bytes()[1..]);
        b
    }

    /// None if there are too few bytes or the length is zero.
    pub fn parse(b: &[u8]) -> Option<Label> {
        if b.len() < LABEL_LEN {
            return None;
        }
        let n = |x: &[u8]| ((x[0] as usize) << 16) | ((x[1] as usize) << 8) | x[2] as usize;
        let mut id = [0u8; ID_LEN];
        id.copy_from_slice(&b[..ID_LEN]);
        let len = n(&b[ID_LEN..ID_LEN + 3]);
        (len > 0).then(|| Label { id, len, piece: n(&b[ID_LEN + 3..LABEL_LEN]) })
    }
}

/// Blocks a message of `len` bytes is cut into, at `size` bytes a block.
pub fn blocks(len: usize, size: usize) -> usize {
    ((len + size - 1) / size).max(1)
}

/// The multipliers of piece `n`: one for each of the `k` blocks.
fn multipliers(id: &Id, n: usize, k: usize) -> Vec<u8> {
    let mut row = vec![0u8; k];
    if n < k {
        row[n] = 1;
        return row;
    }
    let mut r = Rng::new(u64::from_be_bytes(*id) ^ (n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    loop {
        for chunk in row.chunks_mut(8) {
            let v = r.next_u64().to_le_bytes();
            chunk.copy_from_slice(&v[..chunk.len()]);
        }
        if row.iter().any(|&c| c != 0) {
            return row;
        }
    }
}

// ------------------------------------------------------------ the sender

/// A message held for sending as pieces of `size` bytes.
pub struct Sender {
    id: Id,
    len: usize,
    size: usize,
    blocks: Vec<Vec<u8>>,
}

impl Sender {
    /// None if the message is empty or longer than `MAX`, or `size` is zero.
    pub fn new(message: &[u8], size: usize) -> Option<Sender> {
        if message.is_empty() || message.len() > MAX || size == 0 {
            return None;
        }
        let blocks = message
            .chunks(size)
            .map(|c| {
                let mut b = c.to_vec();
                b.resize(size, 0);
                b
            })
            .collect();
        Some(Sender { id: id_of(message), len: message.len(), size, blocks })
    }

    pub fn id(&self) -> Id {
        self.id
    }

    /// Blocks in the message: the fewest pieces that can rebuild it.
    pub fn k(&self) -> usize {
        self.blocks.len()
    }

    /// Piece `n` with its label in front: `LABEL_LEN + size` bytes.
    pub fn piece(&self, n: usize) -> Vec<u8> {
        let mut out = Label { id: self.id, len: self.len, piece: n }.bytes().to_vec();
        let mut body = vec![0u8; self.size];
        for (block, &c) in self.blocks.iter().zip(&multipliers(&self.id, n, self.k())) {
            add_scaled(&mut body, block, c);
        }
        out.extend(body);
        out
    }
}

// ---------------------------------------------------------- the receiver

/// What a receiver holds of one message.
pub struct Receiver {
    id: Id,
    len: usize,
    size: usize,
    k: usize,
    /// For each block, the row whose first non-zero multiplier is that
    /// block's, scaled so that it is one: multipliers and contents.
    rows: Vec<Option<(Vec<u8>, Vec<u8>)>>,
    held: usize,
    seen: Vec<usize>,
}

/// What became of a piece handed to a receiver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Added {
    /// It told the receiver something it did not know.
    New,
    /// Its number had been taken before, or it repeats what is held.
    Known,
    /// It belongs to another message, or is the wrong size.
    Other,
}

impl Receiver {
    /// A receiver for the message a labelled piece belongs to.
    pub fn for_piece(piece: &[u8]) -> Option<Receiver> {
        let label = Label::parse(piece)?;
        let size = piece.len() - LABEL_LEN;
        if size == 0 {
            return None;
        }
        let k = blocks(label.len, size);
        Some(Receiver { id: label.id, len: label.len, size, k, rows: vec![None; k], held: 0, seen: Vec::new() })
    }

    pub fn id(&self) -> Id {
        self.id
    }

    pub fn k(&self) -> usize {
        self.k
    }

    /// Independent pieces held, of the `k` needed.
    pub fn held(&self) -> usize {
        self.held
    }

    pub fn complete(&self) -> bool {
        self.held == self.k
    }

    /// Takes a labelled piece.
    pub fn add(&mut self, piece: &[u8]) -> Added {
        let Some(label) = Label::parse(piece) else { return Added::Other };
        if label.id != self.id || label.len != self.len || piece.len() != LABEL_LEN + self.size {
            return Added::Other;
        }
        if self.complete() || self.seen.contains(&label.piece) {
            return Added::Known;
        }
        self.seen.push(label.piece);
        let mut m = multipliers(&self.id, label.piece, self.k);
        let mut body = piece[LABEL_LEN..].to_vec();
        // Take out of it everything the rows already held account for.
        for col in 0..self.k {
            if m[col] == 0 {
                continue;
            }
            match &self.rows[col] {
                Some((rm, rb)) => {
                    let c = m[col];
                    add_scaled(&mut m, rm, c);
                    add_scaled(&mut body, rb, c);
                }
                None => {
                    let c = inv(m[col]);
                    scale(&mut m, c);
                    scale(&mut body, c);
                    self.rows[col] = Some((m, body));
                    self.held += 1;
                    return Added::New;
                }
            }
        }
        Added::Known
    }

    /// The message, once complete and only if its contents give its
    /// identifier: a wrong piece cannot produce a wrong message.
    pub fn message(&self) -> Option<Vec<u8>> {
        if !self.complete() {
            return None;
        }
        // Back-substitute, last block first.
        let mut solved: Vec<Vec<u8>> = vec![Vec::new(); self.k];
        for col in (0..self.k).rev() {
            let (m, body) = self.rows[col].as_ref()?;
            let mut b = body.clone();
            for later in col + 1..self.k {
                add_scaled(&mut b, &solved[later], m[later]);
            }
            solved[col] = b;
        }
        let mut out: Vec<u8> = solved.concat();
        out.truncate(self.len);
        (id_of(&out) == self.id).then_some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(len: usize, seed: u64) -> Vec<u8> {
        let mut r = Rng::new(seed);
        (0..len).map(|_| r.next_u64() as u8).collect()
    }

    #[test]
    fn the_hash_is_sha_256() {
        let hex = |b: &[u8]| b.iter().map(|v| format!("{v:02x}")).collect::<String>();
        assert_eq!(hex(&sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let long = vec![b'a'; 1000];
        assert_eq!(hex(&sha256(&long)), "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
    }

    #[test]
    fn the_field_behaves() {
        for a in 1..=255u8 {
            assert_eq!(mul(a, inv(a)), 1);
            assert_eq!(mul(a, 1), a);
        }
        assert_eq!(mul(0, 77), 0);
        assert_eq!(mul(3, 7), 9);
        assert_eq!(mul(0x80, 2), 0x1D);
    }

    #[test]
    fn a_label_comes_back() {
        let l = Label { id: [1, 2, 3, 4, 5, 6, 7, 8], len: 70_000, piece: 1_000_000 };
        assert_eq!(Label::parse(&l.bytes()), Some(l));
        assert_eq!(Label::parse(&l.bytes()[..13]), None);
    }

    #[test]
    fn the_first_pieces_are_the_message_itself() {
        let msg = text(1000, 1);
        let s = Sender::new(&msg, 198).unwrap();
        assert_eq!(s.k(), 6);
        let joined: Vec<u8> = (0..s.k()).flat_map(|n| s.piece(n)[LABEL_LEN..].to_vec()).collect();
        assert_eq!(&joined[..1000], &msg[..]);
        let mut r = Receiver::for_piece(&s.piece(0)).unwrap();
        for n in 0..s.k() {
            assert_eq!(r.add(&s.piece(n)), Added::New);
        }
        assert_eq!(r.message().unwrap(), msg);
    }

    /// Pieces chosen at random from the first `span` numbers, in random order.
    fn rebuilds(msg: &[u8], size: usize, take: usize, span: usize, seed: u64) -> bool {
        let s = Sender::new(msg, size).unwrap();
        let mut r = Rng::new(seed);
        let mut numbers: Vec<usize> = (0..span).collect();
        for i in (1..numbers.len()).rev() {
            numbers.swap(i, (r.next_u64() % (i as u64 + 1)) as usize);
        }
        let mut rx = Receiver::for_piece(&s.piece(numbers[0])).unwrap();
        for &n in &numbers[..take] {
            rx.add(&s.piece(n));
        }
        rx.message().as_deref() == Some(msg)
    }

    #[test]
    fn any_k_plus_two_pieces_rebuild_it_and_k_plus_one_nearly_always() {
        let (mut plus1, mut plus2, mut runs) = (0, 0, 0);
        for (len, size) in [(50, 86), (1000, 198), (5000, 198), (5000, 86), (20_000, 421)] {
            let msg = text(len, len as u64);
            let k = blocks(len, size);
            for seed in 0..200u64 {
                runs += 1;
                plus1 += rebuilds(&msg, size, k + 1, 3 * k + 5, seed) as usize;
                plus2 += rebuilds(&msg, size, k + 2, 3 * k + 5, seed) as usize;
            }
        }
        println!("of {runs} runs: {plus1} rebuilt from k+1 pieces, {plus2} from k+2");
        assert!(plus1 * 1000 >= runs * 990, "{plus1} of {runs} from k+1");
        assert_eq!(plus2, runs, "{plus2} of {runs} from k+2");
    }

    #[test]
    fn too_few_pieces_give_nothing_and_repeats_add_nothing() {
        let msg = text(3000, 7);
        let s = Sender::new(&msg, 198).unwrap();
        let mut rx = Receiver::for_piece(&s.piece(40)).unwrap();
        for n in 40..40 + s.k() - 1 {
            assert_eq!(rx.add(&s.piece(n)), Added::New);
        }
        assert!(rx.message().is_none());
        assert_eq!(rx.add(&s.piece(41)), Added::Known);
        assert_eq!(rx.held(), s.k() - 1);
        assert_eq!(rx.add(&s.piece(9)), Added::New);
        assert_eq!(rx.message().unwrap(), msg);
    }

    #[test]
    fn another_message_or_a_damaged_piece_is_not_mistaken() {
        let msg = text(800, 3);
        let s = Sender::new(&msg, 100).unwrap();
        let other = Sender::new(&text(800, 4), 100).unwrap();
        let mut rx = Receiver::for_piece(&s.piece(0)).unwrap();
        assert_eq!(rx.add(&other.piece(0)), Added::Other);
        assert_eq!(rx.add(&s.piece(0)[..50]), Added::Other);
        // A piece whose contents are wrong but whose label is right: the
        // packet's own checksum should have stopped it. If it did not, the
        // message's hash does.
        let mut bad = s.piece(1);
        bad[LABEL_LEN + 3] ^= 0x40;
        rx.add(&bad);
        for n in 2..s.k() + 1 {
            rx.add(&s.piece(n));
        }
        assert!(rx.complete());
        assert!(rx.message().is_none());
    }
}
