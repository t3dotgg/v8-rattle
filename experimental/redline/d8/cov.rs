// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/d8/cov.h

// The coverage interface of a d8 built with v8_redline=true. It has the layout
// of the shared memory between d8 and Redline, and the functions that V8 and
// d8 call.
// cov.cc writes the shared memory. Redline reads it (exec/coverage.cc).
// https://clang.llvm.org/docs/SanitizerCoverage.html

// The layout of the shared memory. All modes of the compiler instrumentation
// use this layout:
//
//   0    Header  the fields of Header, then zeros up to kHeaderSize
//   256  data    one bit per edge (trace-pc-guard and inline-bool-flag), or
//                one byte per edge (inline-8bit-counters)
//
// Edge indices start at 1. Index 0 is not an edge. The parent creates the
// shared memory and gives its name in the environment variable SHM_ID. d8
// writes the header before it sends HELO. The parent clears the data before
// each execution and reads it after the execution.

/// "RLCV" in memory.
pub const kMagic: u32 = 0x56434c52;

pub const kVersion: u32 = 1;

/// The offset of the data. It is a multiple of 8, so a reader can read the
/// data in 8-byte words.
pub const kHeaderSize: u32 = 256;

/// The size of the shared memory that Redline creates. Without SHM_ID, d8 maps
/// an anonymous region of this size.
pub const kShmSize: u32 = 0x400000;

pub const kMaxRegions: u32 = 8;

pub const kMaxBuildIdSize: u32 = 32;

/// The instrumentation of d8 (sanitizer_coverage_flags).
pub type Mode = u32;
pub mod mode {
    /// no instrumentation
    pub const kNone: u32 = 0;
    /// trace-pc-guard: one bit per edge
    pub const kTracePcGuard: u32 = 1;
    /// inline-bool-flag: one bit per edge
    pub const kInlineBoolFlag: u32 = 2;
    /// inline-8bit-counters: one byte per edge
    pub const kInline8bitCounters: u32 = 3;
}

/// The kind of the edges of a region.
pub type RegionKind = u32;
pub mod region_kind {
    /// The edges of the C++ code.
    pub const kCode: u32 = 1;
    /// The basic blocks of the builtins (--fuzzilli-enable-builtins-coverage).
    pub const kBuiltins: u32 = 2;
    /// The features of optimized code
    /// (--fuzzilli-enable-optimized-code-coverage).
    pub const kOptimized: u32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Region {
    /// a RegionKind
    pub kind: u32,
    /// the index of the first edge
    pub first: u32,
    /// the number of edges
    pub count: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Header {
    /// kMagic
    pub magic: u32,
    /// kVersion
    pub version: u32,
    /// the offset of the data (kHeaderSize)
    pub header_size: u32,
    /// the size of the shared memory of d8
    pub shm_size: u32,
    /// a Mode
    pub mode: u32,
    /// BitsPerEdge(mode)
    pub bits_per_edge: u32,
    /// the edges of all regions
    pub num_edges: u32,
    /// MaxEdges(shm_size, bits_per_edge)
    pub max_edges: u32,
    /// the kFlag* bits
    pub flags: u32,
    /// the entries of `regions` that d8 uses
    pub num_regions: u32,
    /// the bytes of `build_id` that d8 uses
    pub build_id_size: u32,
    pub reserved: u32,
    /// the GNU build ID of d8
    pub build_id: [u8; kMaxBuildIdSize as usize],
    /// in the order of their edges
    pub regions: [Region; kMaxRegions as usize],
}

const _: () = assert!(size_of::<Header>() <= kHeaderSize as usize);

const _: () = assert!(kHeaderSize % 8 == 0);

#[inline]
pub unsafe fn BitsPerEdge(mode: Mode) -> u32 { (if mode == mode::kInline8bitCounters { 8i32 } else { 1i32 }) as u32 }

/// The largest edge index that fits into the data of a shared memory of
/// `shm_size` bytes. A reader reads the data in 8-byte words, so one word at
/// the end stays free.
#[inline]
pub unsafe fn MaxEdges(shm_size: usize, bits_per_edge: u32) -> u32 {
    if bits_per_edge == 0 || shm_size < (kHeaderSize + 16) as usize {
        return 0;
    }
    let edges = ((shm_size - kHeaderSize as usize - 8).wrapping_mul(8) / bits_per_edge as usize).wrapping_sub(1);
    if edges > 0x7fffffff { 0x7fffffff } else { edges as u32 }
}
