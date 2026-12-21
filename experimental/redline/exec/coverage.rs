// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/coverage.cc, experimental/redline/exec/coverage.h

use std::ptr;
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::d8::cov::{
    HEADER_SIZE, Header, MAGIC, MAX_BUILD_ID_SIZE, MAX_REGIONS, Region, RegionKind, SHM_SIZE, VERSION, bits_per_edge,
    max_edges, mode, region_kind,
};
use crate::imports::{__errno_location, close, ftruncate, getpid, mmap, munmap, shm_open, shm_unlink, strerror};
use crate::lib::algorithm::{fill, sort_wrap_iter, unique};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::string_fortified::{memcpy, memset};
use rt::{Place as _, Ptr, Text as _};

/// The edge coverage shared with one target process, plus the bookkeeping of
/// which features have been seen so far ("virgin bits").
///
/// The layout is that of experimental/redline/d8/cov.h: a POSIX shared memory
/// object named "shm_id_<pid>_<id>". The target writes a header at startup:
/// the mode, the number of edges, the regions and the build ID. The regions
/// are the code edges, the builtins blocks and the optimized code features.
/// One bit per edge follows (trace-pc-guard and inline-bool-flag), or one
/// byte per edge (inline-8bit-counters, the counters layout). A byte holds the
/// number of times the edge ran.
///
/// Edge indices start at 1. Index 0 is never reported. The parent must clear
/// the shared memory before each execution and read it afterwards.
///
/// In the counters layout, this class builds a derived bitmap after each
/// execution (refresh()). It has one bit per edge (the edge ran) plus eight
/// bucket bits for each watched edge (AFL's hit count buckets, see Bucket()).
/// A bucket bit is a "feature" like an edge: it can be new, and the corpus
/// can weigh it. All evaluation methods work on features, so the rest of
/// Redline sees one bitmap in both layouts.
///
/// Not thread-safe. One instance per ReprlChild.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMap {
    pub id: i32,
    pub shm_name: string,
    pub shmem: Ptr<u8>,
    pub header: Header,
    pub watch: CoverageMapWatch,
    pub counters_mode: bool,
    pub real_edges: u32,
    pub counted_edges: u32,
    pub num_edges: u32,
    /// bytes, multiple of 8
    pub bitmap_size: u32,
    /// bytes, multiple of 8
    pub edge_bitmap_size: u32,
    pub found_edges: u32,
    pub regions: vector<CoverageMapRegion, allocator<CoverageMapRegion>>,
    pub watched: vector<u32, allocator<u32>>,
    pub watch_runs: vector<WatchRun, allocator<WatchRun>>,
    pub derived: vector<u8, allocator<u8>>,
    pub virgin_bits: vector<u8, allocator<u8>>,
    pub crash_bits: vector<u8, allocator<u8>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMapRegion {
    pub kind: RegionKind,
    /// index of the first edge
    pub first: u32,
    pub count: u32,
}

/// What a feature index stands for.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FeatureKind {
    None,
    Code,
    Builtins,
    Optimized,
    Bucket,
}

/// The edges to watch with hit count buckets (counters layout only).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMapWatch {
    /// edge indices, any order
    pub edges: vector<u32, allocator<u32>>,
    /// all edges of the optimized code region
    pub optimized: bool,
}

impl rt::Destroy for CoverageMapWatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageMapWatch) { CoverageMapWatch::destroy(&*this) }
}

/// Runs of consecutive watched edges: the first edge, the index of this edge
/// in watched, and the length.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WatchRun {
    pub edge: u32,
    pub index: u32,
    pub length: u32,
}

impl CoverageMap {
    /// The size of the shared memory. The target maps the size that it gets.
    pub const SHM_SIZE: usize = SHM_SIZE as usize;

    /// Buckets per watched edge.
    pub const BUCKETS: u32 = 8;
}

impl CoverageMapWatch {
    #[inline]
    pub unsafe fn new() -> Self { Self { edges: vector::new(), optimized: true } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { edges: vector::new_copy(other.edges.p()), optimized: other.optimized }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { edges: vector::new_move(other.edges.p()), optimized: other.optimized }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.edges.assign_move(other.edges.p());
        self.m().optimized = other.optimized;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.edges.destroy(); }
}

impl CoverageMap {
    /// Value for the SHM_ID environment variable of the target.
    #[inline]
    pub unsafe fn shm_name(&self) -> Ptr<string> { self.shm_name.p() }

    /// Sets the edges to watch. Call before finish_initialization().
    #[inline]
    pub unsafe fn set_watch(&self, watch: Ptr<CoverageMapWatch>) { self.watch.assign_move(watch); }

    /// Size of the feature index space: the edges, plus the bucket features in
    /// the counters layout. Valid feature indices are 1..num_edges().
    #[inline]
    pub unsafe fn num_edges(&self) -> u32 { self.num_edges }

    /// Number of instrumented edges reported by the target.
    #[inline]
    pub unsafe fn real_edges(&self) -> u32 { self.real_edges }

    /// The header that the target wrote (valid after finish_initialization()).
    #[inline]
    pub unsafe fn header(&self) -> Ptr<Header> { self.header.p() }

    /// The edges that count for coverage_fraction(): all edges except the
    /// optimized code region (indices 1..counted_edges()).
    #[inline]
    pub unsafe fn counted_edges(&self) -> u32 { self.counted_edges }

    /// Number of distinct counted edges discovered so far (through
    /// evaluate_new_edges).
    #[inline]
    pub unsafe fn found_edges(&self) -> u32 { self.found_edges }

    #[inline]
    pub unsafe fn counters_mode(&self) -> bool { self.counters_mode }

    #[inline]
    pub unsafe fn regions(&self) -> Ptr<vector<CoverageMapRegion, allocator<CoverageMapRegion>>> { self.regions.p() }

    /// The watched edges, sorted. Watched edge j has the bucket features
    /// bucket_base() + BUCKETS * j + b, for b in [0, BUCKETS).
    #[inline]
    pub unsafe fn watched(&self) -> Ptr<vector<u32, allocator<u32>>> { self.watched.p() }

    #[inline]
    pub unsafe fn bucket_base(&self) -> u32 { self.real_edges.wrapping_add(1) }

    /// Raw access to the feature bitmap (bitmap_size() bytes, a multiple of 8),
    /// for coverage bookkeeping shared between several targets (see
    /// engine/shared_coverage.h).
    #[inline]
    pub unsafe fn bitmap(&self) -> Ptr<u8> { self.bits() }

    #[inline]
    pub unsafe fn bitmap_size(&self) -> u32 { self.bitmap_size }

    /// The data (bits or counters) starts after the header.
    #[inline]
    pub unsafe fn shm_edges_mut(&self) -> Ptr<u8> { self.shmem.offset(HEADER_SIZE as isize) }

    #[inline]
    pub unsafe fn shm_edges(&self) -> Ptr<u8> { self.shmem.offset(HEADER_SIZE as isize) }

    #[inline]
    pub unsafe fn shm_counters(&self) -> Ptr<u8> { self.shmem.offset(HEADER_SIZE as isize) }

    #[inline]
    pub unsafe fn shm_counters_mut(&self) -> Ptr<u8> { self.shmem.offset(HEADER_SIZE as isize) }

    /// The bitmap that the evaluation methods read.
    #[inline]
    pub unsafe fn bits(&self) -> Ptr<u8> { if self.counters_mode { self.derived.data() } else { self.shm_edges() } }
}

#[inline]
pub unsafe fn get_bit(bits: Ptr<u8>, index: u32) -> bool {
    ((*bits.offset((index / 8) as isize) as i32 >> (index % 8)) & 1) != 0
}

#[inline]
pub unsafe fn set_bit(bits: Ptr<u8>, index: u32) {
    *bits.offset((index / 8) as isize).m() |= (1u32 << (index % 8)) as u8;
}

#[inline]
pub unsafe fn clear_bit(bits: Ptr<u8>, index: u32) {
    *bits.offset((index / 8) as isize).m() &= !(1u32 << (index % 8)) as u8;
}

/// Bit b of the result is set if byte b of `word` (little-endian) is not zero.
#[inline]
pub unsafe fn non_zero_bytes(word: usize) -> u8 {
    let low7: usize = 0x7f7f7f7f7f7f7f7f;
    // The high bit of each byte: set if the byte is not zero.
    let high = (((word & low7) + low7) | word) & !low7;
    // Moves the 8 high bits into the top byte, in byte order.
    (((high >> 7) as u64).wrapping_mul(0x0102040810204080) >> 56) as u8
}

impl CoverageMap {
    /// Creates the shared memory object; `id` must be unique within this
    /// process (one per target child).
    pub unsafe fn create(id: i32, error: Ptr<string>) -> unique_ptr<Self, default_delete<Self>> {
        rt::object!(string, name = string_printf(c"/shm_id_%d_%d".p(), rt::va!(getpid(), id)));
        shm_unlink(name.c_str().raw());
        let fd = shm_open(name.c_str().raw(), 2 | 0o100 | 0o200 | 0o2000000, 0o400 | 0o200);
        if fd < 0 {
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"shm_open(%s) failed: %s".p(),
                        rt::va!(name.c_str(), Ptr::new(strerror(*__errno_location())))
                    )
                );
                error.assign_move(t);
            }
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        if ftruncate(fd, Self::SHM_SIZE as isize) != 0 {
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"ftruncate(%s) failed: %s".p(),
                        rt::va!(name.c_str(), Ptr::new(strerror(*__errno_location())))
                    )
                );
                error.assign_move(t);
            }
            close(fd);
            shm_unlink(name.c_str().raw());
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let mapping = Ptr::new(mmap(ptr::null_mut(), Self::SHM_SIZE, 1 | 2, 1, fd, 0));
        close(fd);
        if mapping == Ptr::new(usize::MAX as *mut rt::c_void) {
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"mmap(%s) failed: %s".p(),
                        rt::va!(name.c_str(), Ptr::new(strerror(*__errno_location())))
                    )
                );
                error.assign_move(t);
            }
            shm_unlink(name.c_str().raw());
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        memset(mapping.raw(), 0, Self::SHM_SIZE);
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        rt::scoped!(string, t = string::new_copy(name));
        p.construct(id, t.p(), mapping);
        unique_ptr::with_ptr(p)
    }

    pub unsafe fn construct(&self, id: i32, shm_name: Ptr<string>, mapping: Ptr<rt::c_void>) {
        self.m().id = id;
        self.m().shm_name = string::new_move(shm_name);
        self.m().shmem = mapping.cast();
        self.m().header = Header {
            magic: 0,
            version: 0,
            header_size: 0,
            shm_size: 0,
            mode: 0,
            bits_per_edge: 0,
            num_edges: 0,
            max_edges: 0,
            flags: 0,
            num_regions: 0,
            build_id_size: 0,
            reserved: 0,
            build_id: [0; MAX_BUILD_ID_SIZE as usize],
            regions: [Region { kind: 0, first: 0, count: 0 }; MAX_REGIONS as usize],
        };
        self.m().watch = CoverageMapWatch::new();
        self.m().counters_mode = false;
        self.m().real_edges = 0;
        self.m().counted_edges = 0;
        self.m().num_edges = 0;
        self.m().bitmap_size = 0;
        self.m().edge_bitmap_size = 0;
        self.m().found_edges = 0;
        self.m().regions = vector::<CoverageMapRegion, allocator<CoverageMapRegion>>::new();
        self.m().watched = vector::<u32, allocator<u32>>::new();
        self.m().watch_runs = vector::<WatchRun, allocator<WatchRun>>::new();
        self.m().derived = vector::<u8, allocator<u8>>::new();
        self.m().virgin_bits = vector::<u8, allocator<u8>>::new();
        self.m().crash_bits = vector::<u8, allocator<u8>>::new();
    }

    pub unsafe fn destroy(&self) {
        munmap(self.shmem.raw() as *mut rt::c_void, Self::SHM_SIZE);
        shm_unlink(self.shm_name.c_str().raw());
        self.crash_bits.destroy();
        self.virgin_bits.destroy();
        self.derived.destroy();
        self.watch_runs.destroy();
        self.watched.destroy();
        self.regions.destroy();
        self.watch.destroy();
        self.shm_name.destroy();
    }

    /// AFL's bucket of a non-zero hit count: 1, 2, 3, 4-7, 8-15, 16-31, 32-127,
    /// 128 or more.
    pub unsafe fn bucket(count: u8) -> u32 {
        if count <= 3 {
            return if count == 0 { 0 } else { count as u32 - 1 };
        }
        if count < 8 {
            return 3;
        }
        if count < 16 {
            return 4;
        }
        if count < 32 {
            return 5;
        }
        (if count < 128 { 6i32 } else { 7i32 }) as u32
    }
}

/// Checks the header that the target wrote. Returns an empty string if it is
/// valid, else the reason.
pub unsafe fn check_header(ret: Ptr<string>, header: Ptr<Header>) {
    if header.magic != MAGIC {
        *ret.m() = string::with_value(c"The target did not write the coverage header of Redline; is it built with v8_redline=true and coverage instrumentation (sanitizer_coverage_flags)?".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    if header.version != VERSION {
        string_printf(ret, c"The target writes version %u of the coverage header, but Redline reads version %u; rebuild Redline or the target".p(), rt::va!(header.version, VERSION));
        return;
    }
    let mode = header.mode;
    if mode != mode::TRACE_PC_GUARD && mode != mode::INLINE_BOOL_FLAG && mode != mode::INLINE8BIT_COUNTERS {
        *ret.m() = string::with_value(
            c"The target has no coverage instrumentation (sanitizer_coverage_flags)".p(),
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    if header.header_size != HEADER_SIZE
        || header.shm_size as usize != CoverageMap::SHM_SIZE
        || header.bits_per_edge != bits_per_edge(mode)
        || header.max_edges != max_edges(header.shm_size as usize, header.bits_per_edge)
        || header.num_edges == 0
        || header.num_edges > header.max_edges
        || header.num_regions > MAX_REGIONS
        || header.build_id_size > MAX_BUILD_ID_SIZE
    {
        *ret.m() = string::with_value(c"The target wrote an invalid coverage header".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    // The regions follow each other, from edge 1 to the last edge.
    let mut next: u32 = 1;
    let mut i: u32 = 0;
    while i < header.num_regions {
        let region = header.regions.p().cast::<Region>().offset(i as isize);
        if region.kind < region_kind::CODE
            || region.kind > region_kind::OPTIMIZED
            || region.first != next
            || region.count > header.num_edges.wrapping_sub(next).wrapping_add(1)
        {
            *ret.m() =
                string::with_value(c"The target wrote an invalid coverage region".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        next = next.wrapping_add(region.count);
        i += 1;
    }
    if next != header.num_edges.wrapping_add(1) {
        *ret.m() = string::with_value(
            c"The coverage regions of the target do not hold all edges".p(),
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
}

impl CoverageMap {
    /// Reads the header written by the target. Must be called after the target
    /// has started (i.e. after the REPRL handshake) and before any evaluation.
    /// Returns false if the header is missing or invalid, for example because
    /// the target is not instrumented.
    pub unsafe fn finish_initialization(&self, error: Ptr<string>) -> bool {
        rt::local!(header, Header);
        memcpy(header.raw() as *mut rt::c_void, self.shmem.raw() as *const rt::c_void, size_of::<Header>());
        rt::object!(string, problem = check_header(header));
        if !problem.empty() {
            error.assign_str_str_2(problem);
            return false;
        }
        if self.real_edges != 0 {
            // A new process of the same target must write the same header.
            if rt::memcmp(header.cast::<rt::c_void>(), self.header.p().cast::<rt::c_void>(), size_of::<Header>()) != 0 {
                {
                    rt::object!(
                        string,
                        t = string_printf(
                            c"The target changed its coverage header (%u -> %u edges); mixing binaries?".p(),
                            rt::va!(self.real_edges, header.num_edges)
                        )
                    );
                    error.assign_move(t);
                }
                return false;
            }
            return true;
        }
        self.m().header = *header;
        let real_edges = header.num_edges;
        let counters = header.bits_per_edge == 8;
        self.regions.clear();
        let mut i: u32 = 0;
        while i < header.num_regions {
            self.regions.push_back_move(CoverageMapRegion {
                kind: header.regions.p().cast::<Region>().offset(i as isize).kind,
                first: header.regions.p().cast::<Region>().offset(i as isize).first,
                count: header.regions.p().cast::<Region>().offset(i as isize).count,
            });
            i += 1;
        }
        self.m().counters_mode = counters;
        self.m().real_edges = real_edges;
        self.m().counted_edges = real_edges;
        // The optimized code features do not count for coverage_fraction(), in
        // both layouts. d8 puts them after all other edges.
        for region in rt::each(self.regions.begin_mut().__i, self.regions.end_mut().__i) {
            if region.kind == region_kind::OPTIMIZED
                && region.first.wrapping_add(region.count).wrapping_sub(1) == real_edges
            {
                self.m().counted_edges = region.first.wrapping_sub(1);
            }
        }
        self.watched.clear();
        if self.counters_mode {
            for region in rt::each(self.regions.begin_mut().__i, self.regions.end_mut().__i) {
                if region.kind != region_kind::OPTIMIZED {
                    continue;
                }
                if self.watch.optimized {
                    let mut i: u32 = 0;
                    while i < region.count {
                        self.watched.push_back_move(region.first.wrapping_add(i));
                        i += 1;
                    }
                }
            }
            for edge in rt::values(self.watch.edges.begin_mut().__i, self.watch.edges.end_mut().__i) {
                if edge != 0 && edge <= real_edges {
                    self.watched.push_back_copy(edge);
                }
            }
            sort_wrap_iter(self.watched.begin_mut(), self.watched.end_mut());
            self.watched.erase_wrap_iter(
                __wrap_iter::from_ptr(unique(self.watched.begin_mut(), self.watched.end_mut())),
                __wrap_iter::from_ptr(self.watched.end_mut()),
            );
            // Runs of consecutive watched edges, for refresh().
            self.watch_runs.clear();
            let mut j: u32 = 0;
            while (j as usize) < self.watched.size() {
                if !self.watch_runs.empty()
                    && self.watch_runs.back_mut().edge.wrapping_add(self.watch_runs.back_mut().length)
                        == *self.watched.index_mut(j as usize)
                {
                    let p = self.watch_runs.back_mut().length.p();
                    *p.m() = (*p).wrapping_add(1);
                } else {
                    self.watch_runs.push_back_move(WatchRun {
                        edge: *self.watched.index_mut(j as usize),
                        index: j,
                        length: 1,
                    });
                }
                j = j.wrapping_add(1);
            }
        } else if !self.watch.edges.empty() {
            error.assign_str_2(c"Watched edges need a d8 with coverage counters (sanitizer_coverage_flags=\"inline-8bit-counters,pc-table\")".p());
            return false;
        }
        let features = (real_edges as usize).wrapping_add((Self::BUCKETS as usize).wrapping_mul(self.watched.size()));
        if features >= 1 << 31 {
            error.assign_str_2(c"Too many watched edges".p());
            return false;
        }
        self.m().num_edges = features as u32;
        let round_up = |bits_needed: u32| -> u32 {
            let bytes = bits_needed.wrapping_add(7) / 8;
            // A multiple of 8 bytes, so that the scans can use 64-bit words.
            bytes + 7 - bytes.wrapping_sub(1) % 8
        };
        self.m().bitmap_size = round_up(self.num_edges.wrapping_add(1));
        self.m().edge_bitmap_size = round_up(self.real_edges.wrapping_add(1));
        self.derived.assign_usize(if self.counters_mode { self.bitmap_size } else { 0u32 } as usize, Ptr::to(&mut 0));
        self.virgin_bits.assign_usize(self.bitmap_size as usize, Ptr::to(&mut 0xff));
        self.crash_bits.assign_usize(self.bitmap_size as usize, Ptr::to(&mut 0xff));
        self.reset_state();
        true
    }

    /// The mode of the coverage instrumentation of the target, for example
    /// "inline-bool-flag".
    pub unsafe fn mode_name(&self) -> Ptr<i8> {
        match self.header.mode {
            mode::TRACE_PC_GUARD => return c"trace-pc-guard".p(),
            mode::INLINE_BOOL_FLAG => return c"inline-bool-flag".p(),
            mode::INLINE8BIT_COUNTERS => return c"inline-8bit-counters".p(),
            mode::NONE => {}
            _ => {}
        }
        c"none".p()
    }

    /// The GNU build ID of the target in hex, or an empty string.
    pub unsafe fn build_id(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _hex = rt::guard(ret);
        let mut i: u32 = 0;
        while i < self.header.build_id_size {
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"%02x".p(),
                        rt::va!(*self.header.build_id.p().cast::<u8>().offset(i as isize) as i32)
                    )
                );
                ret.add_assign(t);
            }
            i += 1;
        }
        core::mem::forget(_hex);
    }

    /// found_edges() / (counted_edges() + 1): the same ratio Fuzzilli reports.
    pub unsafe fn coverage_fraction(&self) -> f64 {
        if self.counted_edges == 0 {
            return 0.0;
        }
        self.found_edges as f64 / self.counted_edges.wrapping_add(1) as f64
    }

    pub unsafe fn kind_of(&self, feature: u32) -> FeatureKind {
        if feature == 0 || feature > self.num_edges {
            return FeatureKind::None;
        }
        if feature > self.real_edges {
            return FeatureKind::Bucket;
        }
        for region in rt::each(self.regions.begin().__i, self.regions.end().__i) {
            if feature >= region.first && feature.wrapping_sub(region.first) < region.count {
                match region.kind {
                    region_kind::CODE => return FeatureKind::Code,
                    region_kind::BUILTINS => return FeatureKind::Builtins,
                    region_kind::OPTIMIZED => return FeatureKind::Optimized,
                    _ => {}
                }
            }
        }
        FeatureKind::Code
    }

    /// The edge of a bucket feature, or the feature itself for an edge.
    pub unsafe fn edge_of(&self, feature: u32) -> u32 {
        if feature <= self.real_edges {
            return feature;
        }
        let j = feature.wrapping_sub(self.bucket_base()) / Self::BUCKETS;
        if (j as usize) < self.watched.size() { *self.watched.index(j as usize) } else { 0 }
    }

    /// Zeroes the shared memory. Call before every execution.
    pub unsafe fn clear_bitmap(&self) {
        if self.bitmap_size == 0 {
            return;
        }
        if self.counters_mode {
            memset(self.shm_counters_mut().raw() as *mut rt::c_void, 0, self.real_edges as usize + 1);
            memset(self.derived.data_mut().raw() as *mut rt::c_void, 0, self.derived.size());
        } else {
            memset(self.shm_edges_mut().raw() as *mut rt::c_void, 0, self.bitmap_size as usize);
        }
    }

    /// Builds the derived bitmap from the counters (counters layout only). Call
    /// after every execution, before any evaluation.
    pub unsafe fn refresh(&self) {
        if !self.counters_mode {
            return;
        }
        let out = self.derived.data_mut();
        let counters = self.shm_counters_mut();
        // Hit bits: counter i maps to bit i, so byte k of the bitmap holds the
        // counters 8k to 8k+7. cov::max_edges() leaves room for the last word.
        // non_zero_bytes() makes the 8 bits of a byte at once.
        let words = self.real_edges / 8 + 1;
        for k in 0..words {
            let word: usize = counters.add(k as usize * 8).cast::<usize>().read_unaligned();
            *out.offset(k as isize).m() = if word == 0 { 0i32 } else { non_zero_bytes(word) as i32 } as u8;
        }
        memset(
            out.offset(words as isize).raw() as *mut rt::c_void,
            0,
            self.derived.size().wrapping_sub(words as usize),
        );
        // Index 0 is never an edge, and bits beyond the last edge are not edges.
        clear_bit(out, 0);
        for i in self.real_edges.wrapping_add(1)..words.wrapping_mul(8) {
            clear_bit(out, i);
        }
        // Bucket features of the watched edges. Most counters are zero, so each
        // run of consecutive watched edges is read 8 counters at a time.
        let base = self.bucket_base();
        for run in rt::each(self.watch_runs.begin_mut().__i, self.watch_runs.end_mut().__i) {
            let run_counters = counters.offset(run.edge as isize);
            let mut i: u32 = 0;
            while i < run.length {
                if i.wrapping_add(8) <= run.length {
                    let word: usize = run_counters.offset(i as isize).cast::<usize>().read_unaligned();
                    if word == 0 {
                        i = i.wrapping_add(8);
                        continue;
                    }
                }
                let count = *run_counters.offset(i as isize);
                if count != 0 {
                    set_bit(
                        out,
                        base.wrapping_add(run.index.wrapping_add(i).wrapping_mul(Self::BUCKETS))
                            .wrapping_add(Self::bucket(count)),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
    }

    /// The hit count of an edge in the last execution. In the bitmap layout, it
    /// is 1 or 0.
    pub unsafe fn hit_count(&self, edge: u32) -> u32 {
        if edge == 0 || edge > self.real_edges {
            return 0;
        }
        if self.counters_mode {
            return *self.shm_counters().offset(edge as isize) as u32;
        }
        (if get_bit(self.shm_edges(), edge) { 1i32 } else { 0i32 }) as u32
    }

    pub unsafe fn scan_new_edges(
        &self,
        virgin_bits: Ptr<u8>,
        size_bytes: u32,
        out: Ptr<vector<u32, allocator<u32>>>,
    ) -> u32 {
        let mut count: u32 = 0;
        let edges = self.bits();
        let mut offset: u32 = 0;
        while offset < size_bytes {
            'next: {
                let current: usize = edges.offset(offset as isize).cast::<usize>().read_unaligned();
                let virgin: usize = virgin_bits.offset(offset as isize).cast::<usize>().read_unaligned();
                let mut fresh = current & virgin;
                if fresh == 0 {
                    break 'next;
                }
                while fresh != 0 {
                    let bit = rt::ctzll(fresh as u64) as u32;
                    let index = offset.wrapping_mul(8).wrapping_add(bit);
                    clear_bit(virgin_bits, index);
                    if !out.is_null() {
                        out.push_back_copy(index);
                    }
                    if index <= self.counted_edges {
                        count = count.wrapping_add(1);
                    }
                    fresh &= fresh.wrapping_sub(1);
                }
            }
            offset = offset.wrapping_add(8);
        }
        count
    }

    /// Returns the features set in the bitmap that have never been seen before
    /// and marks them as seen. Indices are strictly increasing.
    pub unsafe fn evaluate_new_edges(&self, ret: Ptr<vector<u32, allocator<u32>>>) {
        *ret.m() = vector::new();
        let _new_edges = rt::guard(ret);
        if self.bitmap_size == 0 {
            core::mem::forget(_new_edges);
            return;
        }
        let v = self.scan_new_edges(self.virgin_bits.data_mut(), self.bitmap_size, ret);
        self.m().found_edges = self.found_edges.wrapping_add(v);
        core::mem::forget(_new_edges);
    }

    /// Like evaluate_new_edges but against a separate set of bits used for
    /// crashing executions, so that crash triage does not pollute the regular
    /// coverage state. Only edges count, not bucket features. Returns true if the
    /// crash reached unseen crash edges.
    pub unsafe fn evaluate_crash(&self) -> bool {
        if self.bitmap_size == 0 {
            return false;
        }
        rt::scoped!(vector<u32, allocator<u32>>, fresh = vector::<u32, allocator<u32>>::new());
        self.scan_new_edges(self.crash_bits.data_mut(), self.edge_bitmap_size, fresh.p());
        !fresh.empty()
    }

    /// Whether every feature in `edges` is set in the current bitmap.
    pub unsafe fn all_edges_set(&self, edges: Ptr<vector<u32, allocator<u32>>>) -> bool {
        for index in rt::values(edges.begin().__i, edges.end().__i) {
            if index == 0 || index > self.num_edges || !get_bit(self.bits(), index) {
                return false;
            }
        }
        true
    }

    /// The subset of `edges` that is not set in the current bitmap.
    pub unsafe fn missing_edges(&self, ret: Ptr<vector<u32, allocator<u32>>>, edges: Ptr<vector<u32, allocator<u32>>>) {
        *ret.m() = vector::new();
        let _missing = rt::guard(ret);
        for index in rt::values(edges.begin().__i, edges.end().__i) {
            if index == 0 || index > self.num_edges || !get_bit(self.bits(), index) {
                ret.push_back_copy(index);
            }
        }
        core::mem::forget(_missing);
    }

    /// All features currently set in the bitmap (index 0 excluded).
    pub unsafe fn current_edges(&self, ret: Ptr<vector<u32, allocator<u32>>>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let edges = self.bits();
        let mut offset: u32 = 0;
        while offset < self.bitmap_size {
            let mut current: usize = edges.offset(offset as isize).cast::<usize>().read_unaligned();
            while current != 0 {
                let bit = rt::ctzll(current as u64) as u32;
                let index = offset.wrapping_mul(8).wrapping_add(bit);
                if index != 0 && index <= self.num_edges {
                    ret.push_back_copy(index);
                }
                current &= current.wrapping_sub(1);
            }
            offset = offset.wrapping_add(8);
        }
        core::mem::forget(_result);
    }

    /// Number of counted edges currently set in the bitmap.
    pub unsafe fn count_current_edges(&self) -> u32 {
        let mut count: u32 = 0;
        let edges = self.bits();
        let full_bytes = self.counted_edges.wrapping_add(1) / 8;
        let mut offset: u32 = 0;
        while offset.wrapping_add(8) <= full_bytes {
            let current: usize = edges.offset(offset as isize).cast::<usize>().read_unaligned();
            count = count.wrapping_add(rt::popcountll(current as u64) as u32);
            offset = offset.wrapping_add(8);
        }
        let mut index = offset.wrapping_mul(8);
        while index <= self.counted_edges {
            if get_bit(edges, index) {
                count = count.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
        if count > 0 && get_bit(edges, 0) {
            count -= 1;
        }
        count
    }

    /// Marks `edges` as unseen again (used when edges found by a program turn
    /// out to be non-deterministic and the program is discarded).
    pub unsafe fn forget_edges(&self, edges: Ptr<vector<u32, allocator<u32>>>) {
        for index in rt::values(edges.begin().__i, edges.end().__i) {
            if index == 0 || index > self.num_edges {
                continue;
            }
            if !get_bit(self.virgin_bits.data_mut(), index) {
                set_bit(self.virgin_bits.data_mut(), index);
                if index <= self.counted_edges {
                    self.m().found_edges = self.found_edges.wrapping_sub(1);
                }
            }
        }
    }

    /// Imports a set of edges as already seen (e.g. when loading a state).
    pub unsafe fn mark_seen(&self, edges: Ptr<vector<u32, allocator<u32>>>) {
        for index in rt::values(edges.begin().__i, edges.end().__i) {
            if index == 0 || index > self.num_edges {
                continue;
            }
            if get_bit(self.virgin_bits.data_mut(), index) {
                clear_bit(self.virgin_bits.data_mut(), index);
                if index <= self.counted_edges {
                    self.m().found_edges = self.found_edges.wrapping_add(1);
                }
            }
        }
    }

    /// Resets all bookkeeping to the initial state.
    pub unsafe fn reset_state(&self) {
        if self.bitmap_size == 0 {
            return;
        }
        fill::<_, i32, _>(self.virgin_bits.begin_mut(), self.virgin_bits.end_mut(), Ptr::to(&mut 0xff));
        fill::<_, i32, _>(self.crash_bits.begin_mut(), self.crash_bits.end_mut(), Ptr::to(&mut 0xff));
        clear_bit(self.virgin_bits.data_mut(), 0);
        clear_bit(self.crash_bits.data_mut(), 0);
        let mut index = self.num_edges.wrapping_add(1);
        while index < self.bitmap_size.wrapping_mul(8) {
            clear_bit(self.virgin_bits.data_mut(), index);
            clear_bit(self.crash_bits.data_mut(), index);
            index += 1;
        }
        // Crash deduplication counts only the edges. In the counters layout, the
        // first bucket features are in the last 8 bytes of the edges.
        let mut index = self.real_edges.wrapping_add(1);
        while index < self.edge_bitmap_size.wrapping_mul(8) {
            clear_bit(self.crash_bits.data_mut(), index);
            index += 1;
        }
        self.m().found_edges = 0;
    }
}
