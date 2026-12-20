// Copyright 2024 The Centipede Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/common/sha1.cc, third_party/fuzztest/src/common/sha1.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sha1nfo {
    pub buffer: [u32; 16],
    pub state: [u32; 5],
    pub byteCount: u32,
    pub bufferOffset: u8,
    pub keyBuffer: [u8; 64],
    pub innerHash: [u8; 20],
}

// public API - prototypes - TODO: doxygen

// code

/// *
pub unsafe fn sha1_init(s: *mut sha1nfo) {
    (*s).state[0] = 0x67452301;
    (*s).state[1] = 0xefcdab89;
    (*s).state[2] = 0x98badcfe;
    (*s).state[3] = 0x10325476;
    (*s).state[4] = 0xc3d2e1f0;
    (*s).byteCount = 0;
    (*s).bufferOffset = 0;
}

pub unsafe fn sha1_rol32(number: u32, bits: u8) -> u32 {
    number.wrapping_shl(bits as u32) | number.wrapping_shr(32i32.wrapping_sub(bits as i32) as u32)
}

pub unsafe fn sha1_hashBlock(s: *mut sha1nfo) {
    let mut t: u32 = 0;
    let mut a = (*s).state[0];
    let mut b = (*s).state[1];
    let mut c = (*s).state[2];
    let mut d = (*s).state[3];
    let mut e = (*s).state[4];
    let mut i: u8 = 0;
    while i < 80 {
        if i >= 16 {
            t = *(&raw mut (*s).buffer as *mut u32).offset(((i as i32).wrapping_add(13) & 15) as isize)
                ^ *(&raw mut (*s).buffer as *mut u32).offset(((i as i32).wrapping_add(8) & 15) as isize)
                ^ *(&raw mut (*s).buffer as *mut u32).offset(((i as i32).wrapping_add(2) & 15) as isize)
                ^ *(&raw mut (*s).buffer as *mut u32).offset((i & 15) as isize);
            *(&raw mut (*s).buffer as *mut u32).offset((i & 15) as isize) = sha1_rol32(t, 1);
        }
        if i < 20 {
            t = (d ^ (b & (c ^ d))).wrapping_add(0x5a827999);
        } else if i < 40 {
            t = (b ^ c ^ d).wrapping_add(0x6ed9eba1);
        } else if i < 60 {
            t = ((b & c) | (d & (b | c))).wrapping_add(0x8f1bbcdc);
        } else {
            t = (b ^ c ^ d).wrapping_add(0xca62c1d6);
        }
        t = t.wrapping_add(
            sha1_rol32(a, 5)
                .wrapping_add(e)
                .wrapping_add(*(&raw mut (*s).buffer as *mut u32).offset((i & 15) as isize)),
        );
        e = d;
        d = c;
        c = sha1_rol32(b, 30);
        b = a;
        a = t;
        i = i.wrapping_add(1);
    }
    let p_1 = &raw mut (*s).state[0];
    *p_1 = (*p_1).wrapping_add(a);
    let p_2 = &raw mut (*s).state[1];
    *p_2 = (*p_2).wrapping_add(b);
    let p_3 = &raw mut (*s).state[2];
    *p_3 = (*p_3).wrapping_add(c);
    let p_4 = &raw mut (*s).state[3];
    *p_4 = (*p_4).wrapping_add(d);
    let p_5 = &raw mut (*s).state[4];
    *p_5 = (*p_5).wrapping_add(e);
}

pub unsafe fn sha1_addUncounted(s: *mut sha1nfo, data: u8) {
    let b = &raw mut (*s).buffer as *mut u8;
    *b.offset(((*s).bufferOffset ^ 3) as isize) = data;
    (*s).bufferOffset = (*s).bufferOffset.wrapping_add(1);
    if (*s).bufferOffset == 64 {
        sha1_hashBlock(s);
        (*s).bufferOffset = 0;
    }
}

/// *
pub unsafe fn sha1_writebyte(s: *mut sha1nfo, data: u8) {
    (*s).byteCount = (*s).byteCount.wrapping_add(1);
    sha1_addUncounted(s, data);
}

/// *
pub unsafe fn sha1_write(s: *mut sha1nfo, mut data: *const i8, mut len: usize) {
    while {
        let v_1 = len;
        len = v_1.wrapping_sub(1);
        v_1
    } != 0
    {
        sha1_writebyte(s, *data as u8);
        data = data.add(1);
    }
}

pub unsafe fn sha1_pad(s: *mut sha1nfo) {
    // Implement SHA-1 padding (fips180-2 §5.1.1)

    // Pad with 0x80 followed by 0x00 until the end of the block
    sha1_addUncounted(s, 0x80);
    while (*s).bufferOffset != 56 {
        sha1_addUncounted(s, 0);
    }
    // Append length in the last 8 bytes
    sha1_addUncounted(s, 0); // We're only using 32 bit lengths
    sha1_addUncounted(s, 0); // But SHA-1 supports 64 bit lengths
    sha1_addUncounted(s, 0); // So zero pad the top bits
    sha1_addUncounted(s, ((*s).byteCount >> 29) as u8); // Shifting to multiply by 8
    sha1_addUncounted(s, ((*s).byteCount >> 21) as u8); // as SHA-1 supports bitstreams as well as
    sha1_addUncounted(s, ((*s).byteCount >> 13) as u8); // byte.
    sha1_addUncounted(s, ((*s).byteCount >> 5) as u8);
    sha1_addUncounted(s, ((*s).byteCount << 3) as u8);
}

/// *
pub unsafe fn sha1_result(s: *mut sha1nfo) -> *mut u8 {
    // Pad to complete the last block
    sha1_pad(s);
    // Swap byte order back
    let mut i: i32 = 0;
    while i < 5 {
        *(&raw mut (*s).state as *mut u32).offset(i as isize) =
            ((*(&raw mut (*s).state as *mut u32).offset(i as isize) << 24) & 0xff000000)
                | ((*(&raw mut (*s).state as *mut u32).offset(i as isize) << 8) & 0x00ff0000)
                | ((*(&raw mut (*s).state as *mut u32).offset(i as isize) >> 8) & 0x0000ff00)
                | ((*(&raw mut (*s).state as *mut u32).offset(i as isize) >> 24) & 0x000000ff);
        i = i.wrapping_add(1);
    }
    // Return pointer to hash (20 characters)
    &raw mut (*s).state as *mut u8
}

/// Computes the SHA1 hash of the data given by `data` and `len`, and writes the
/// result to `out`. `out` must have at least `kShaDigestLength` bytes of space.
pub unsafe fn SHA1(data: *const u8, len: usize, out: *mut u8) {
    rt::local!(s, sha1nfo);
    sha1_init(s);
    sha1_write(s, data as *const i8, len);
    rt::memcpy_inline(out as *mut rt::c_void, sha1_result(s) as *const rt::c_void, kShaDigestLength);
}

pub const kShaDigestLength: usize = 20;
