// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/d8/cov.h

// "RLCV" in memory.
pub const kMagic: u32 = 0x56434c52;

pub const kVersion: u32 = 1;

// The offset of the data. It is a multiple of 8, so a reader can read the
// data in 8-byte words.
pub const kHeaderSize: u32 = 256;

// The size of the shared memory that Redline creates. Without SHM_ID, d8 maps
// an anonymous region of this size.
pub const kShmSize: u32 = 0x400000;

pub const kMaxRegions: u32 = 8;

pub const kMaxBuildIdSize: u32 = 32;

// The instrumentation of d8 (sanitizer_coverage_flags).
pub type Mode = u32;
pub mod mode {
    pub const kNone: u32 = 0;
    pub const kTracePcGuard: u32 = 1;
    pub const kInlineBoolFlag: u32 = 2;
    pub const kInline8bitCounters: u32 = 3;
}

// The kind of the edges of a region.
pub type RegionKind = u32;
pub mod region_kind {
    pub const kCode: u32 = 1;
    pub const kBuiltins: u32 = 2;
    pub const kOptimized: u32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Region {
    pub kind: u32,
    pub first: u32,
    pub count: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Header {
    pub magic: u32,
    pub version: u32,
    pub header_size: u32,
    pub shm_size: u32,
    pub mode: u32,
    pub bits_per_edge: u32,
    pub num_edges: u32,
    pub max_edges: u32,
    pub flags: u32,
    pub num_regions: u32,
    pub build_id_size: u32,
    pub reserved: u32,
    pub build_id: [u8; kMaxBuildIdSize as usize],
    pub regions: [Region; kMaxRegions as usize],
}

#[inline]
pub unsafe fn BitsPerEdge(mode: Mode) -> u32 { (if mode == mode::kInline8bitCounters { 8i32 } else { 1i32 }) as u32 }

// The largest edge index that fits into the data of a shared memory of
// `shm_size` bytes. A reader reads the data in 8-byte words, so one word at
// the end stays free.
#[inline]
pub unsafe fn MaxEdges(shm_size: usize, bits_per_edge: u32) -> u32 {
    if bits_per_edge == 0 || shm_size < (kHeaderSize + 16) as usize {
        return 0;
    }
    let edges: usize =
        rt::div(shm_size.wrapping_sub(kHeaderSize as usize).wrapping_sub(8).wrapping_mul(8), bits_per_edge as usize)
            .wrapping_sub(1);
    if edges > 0x7fffffff { 0x7fffffff } else { edges as u32 }
}
