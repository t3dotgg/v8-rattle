// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/coverage.cc, experimental/redline/exec/coverage.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::d8::cov::{
    HEADER_SIZE, Header, MAGIC, MAX_BUILD_ID_SIZE, MAX_REGIONS, Mode, Region, RegionKind, SHM_SIZE, VERSION,
    bits_per_edge, max_edges, region_kind,
};
use crate::imports::{__errno_location, close, ftruncate, getpid, mmap, munmap, shm_open, shm_unlink, strerror};
use crate::lib::algorithm::{sort_ptr___wrap_iter, unique};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrCoverageMap, allocator};
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorCoverageMapRegion, VectorU32Allocator, VectorWasmType, VectorWatchRun};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::{memcpy, memset};
use crate::src::copies::lib::algorithm::fill_u8_ptr___wrap_iter;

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
    pub shm_name: basic_string<i8>,
    pub shmem: *mut u8,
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
    pub regions: VectorCoverageMapRegion,
    pub watched: VectorU32Allocator,
    pub watch_runs: VectorWatchRun,
    pub derived: VectorWasmType,
    pub virgin_bits: VectorWasmType,
    pub crash_bits: VectorWasmType,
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
    pub edges: VectorU32Allocator,
    /// all edges of the optimized code region
    pub optimized: bool,
}

impl rt::Destroy for CoverageMapWatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageMapWatch) { CoverageMapWatch::destroy(this) }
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
    pub unsafe fn new() -> Self { Self { edges: VectorU32Allocator::new(), optimized: true } }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { edges: VectorU32Allocator::new_move(&raw mut (*p1).edges), optimized: (*p1).optimized }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorU32Allocator::construct_copy(&raw mut (*this).edges, &raw const (*p1).edges);
        (*this).optimized = (*p1).optimized;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorU32Allocator::assign_move(&raw mut (*this).edges, &raw mut (*p1).edges);
        (*this).optimized = (*p1).optimized;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorU32Allocator::destroy(&raw mut (*this).edges); }
}

impl CoverageMap {
    /// Value for the SHM_ID environment variable of the target.
    #[inline]
    pub unsafe fn shm_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).shm_name }

    /// Sets the edges to watch. Call before finish_initialization().
    #[inline]
    pub unsafe fn set_watch(this: *mut Self, watch: *mut CoverageMapWatch) {
        CoverageMapWatch::assign_move(&raw mut (*this).watch, watch);
    }

    /// Size of the feature index space: the edges, plus the bucket features in
    /// the counters layout. Valid feature indices are 1..num_edges().
    #[inline]
    pub unsafe fn num_edges(this: *const Self) -> u32 { (*this).num_edges }

    /// Number of instrumented edges reported by the target.
    #[inline]
    pub unsafe fn real_edges(this: *const Self) -> u32 { (*this).real_edges }

    /// The header that the target wrote (valid after finish_initialization()).
    #[inline]
    pub unsafe fn header(this: *const Self) -> *const Header { &raw const (*this).header }

    /// The edges that count for coverage_fraction(): all edges except the
    /// optimized code region (indices 1..counted_edges()).
    #[inline]
    pub unsafe fn counted_edges(this: *const Self) -> u32 { (*this).counted_edges }

    /// Number of distinct counted edges discovered so far (through
    /// evaluate_new_edges).
    #[inline]
    pub unsafe fn found_edges(this: *const Self) -> u32 { (*this).found_edges }

    #[inline]
    pub unsafe fn counters_mode(this: *const Self) -> bool { (*this).counters_mode }

    #[inline]
    pub unsafe fn regions(this: *const Self) -> *const VectorCoverageMapRegion { &raw const (*this).regions }

    /// The watched edges, sorted. Watched edge j has the bucket features
    /// bucket_base() + BUCKETS * j + b, for b in [0, BUCKETS).
    #[inline]
    pub unsafe fn watched(this: *const Self) -> *const VectorU32Allocator { &raw const (*this).watched }

    #[inline]
    pub unsafe fn bucket_base(this: *const Self) -> u32 { (*this).real_edges.wrapping_add(1) }

    /// Raw access to the feature bitmap (bitmap_size() bytes, a multiple of 8),
    /// for coverage bookkeeping shared between several targets (see
    /// engine/shared_coverage.h).
    #[inline]
    pub unsafe fn bitmap(this: *const Self) -> *const u8 { Self::bits(this) }

    #[inline]
    pub unsafe fn bitmap_size(this: *const Self) -> u32 { (*this).bitmap_size }

    /// The data (bits or counters) starts after the header.
    #[inline]
    pub unsafe fn shm_edges(this: *mut Self) -> *mut u8 { (*this).shmem.offset(HEADER_SIZE as isize) }

    #[inline]
    pub unsafe fn shm_edges_const(this: *const Self) -> *const u8 { (*this).shmem.offset(HEADER_SIZE as isize) }

    #[inline]
    pub unsafe fn shm_counters(this: *const Self) -> *const u8 { (*this).shmem.offset(HEADER_SIZE as isize) }

    #[inline]
    pub unsafe fn shm_counters_mut(this: *mut Self) -> *mut u8 { (*this).shmem.offset(HEADER_SIZE as isize) }

    /// The bitmap that the evaluation methods read.
    #[inline]
    pub unsafe fn bits(this: *const Self) -> *const u8 {
        if (*this).counters_mode {
            VectorWasmType::data_const(&raw const (*this).derived)
        } else {
            Self::shm_edges_const(this)
        }
    }
}

#[inline]
pub unsafe fn get_bit(bits: *const u8, index: u32) -> bool {
    ((*bits.offset((index / 8) as isize) as i32 >> (index % 8)) & 1) != 0
}

#[inline]
pub unsafe fn set_bit(bits: *mut u8, index: u32) { *bits.offset((index / 8) as isize) |= (1u32 << (index % 8)) as u8; }

#[inline]
pub unsafe fn clear_bit(bits: *mut u8, index: u32) {
    *bits.offset((index / 8) as isize) &= !(1u32 << (index % 8)) as u8;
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
    pub unsafe fn create(id: i32, error: *mut basic_string<i8>) -> UniquePtrCoverageMap {
        rt::object!(basic_string<i8>, name = string_printf(c"/shm_id_%d_%d".as_ptr(), rt::va!(getpid(), id)));
        shm_unlink(<basic_string<i8>>::c_str(name));
        let fd = shm_open(<basic_string<i8>>::c_str(name), 2 | 0o100 | 0o200 | 0o2000000, 0o400 | 0o200);
        if fd < 0 {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"shm_open(%s) failed: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(name), strerror(*__errno_location())),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return UniquePtrCoverageMap::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if ftruncate(fd, Self::SHM_SIZE as isize) != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"ftruncate(%s) failed: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(name), strerror(*__errno_location())),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            close(fd);
            shm_unlink(<basic_string<i8>>::c_str(name));
            return UniquePtrCoverageMap::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mapping = mmap(std::ptr::null_mut::<rt::c_void>(), Self::SHM_SIZE, 1 | 2, 1, fd, 0);
        close(fd);
        if mapping == usize::MAX as *mut rt::c_void {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"mmap(%s) failed: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(name), strerror(*__errno_location())),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            shm_unlink(<basic_string<i8>>::c_str(name));
            return UniquePtrCoverageMap::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        memset(mapping, 0, Self::SHM_SIZE);
        {
            rt::temp!(t, basic_string<i8>);
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            <basic_string<i8>>::construct_copy(t.p(), name);
            Self::construct(p, id, t.live(), mapping);
            UniquePtrCoverageMap::with_p(p)
        }
    }

    pub unsafe fn construct(this: *mut Self, id: i32, shm_name: *mut basic_string<i8>, mapping: *mut rt::c_void) {
        (*this).id = id;
        <basic_string<i8>>::construct_move(&raw mut (*this).shm_name, shm_name);
        (*this).shmem = mapping as *mut u8;
        (*this).header = Header {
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
        (*this).watch = CoverageMapWatch::new();
        (*this).counters_mode = false;
        (*this).real_edges = 0;
        (*this).counted_edges = 0;
        (*this).num_edges = 0;
        (*this).bitmap_size = 0;
        (*this).edge_bitmap_size = 0;
        (*this).found_edges = 0;
        (*this).regions = VectorCoverageMapRegion::new();
        (*this).watched = VectorU32Allocator::new();
        (*this).watch_runs = VectorWatchRun::new();
        (*this).derived = VectorWasmType::new();
        (*this).virgin_bits = VectorWasmType::new();
        (*this).crash_bits = VectorWasmType::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        munmap((*this).shmem as *mut rt::c_void, Self::SHM_SIZE);
        shm_unlink(<basic_string<i8>>::c_str(&raw const (*this).shm_name));
        VectorWasmType::destroy(&raw mut (*this).crash_bits);
        VectorWasmType::destroy(&raw mut (*this).virgin_bits);
        VectorWasmType::destroy(&raw mut (*this).derived);
        VectorWatchRun::destroy(&raw mut (*this).watch_runs);
        VectorU32Allocator::destroy(&raw mut (*this).watched);
        VectorCoverageMapRegion::destroy(&raw mut (*this).regions);
        CoverageMapWatch::destroy(&raw mut (*this).watch);
        <basic_string<i8>>::destroy(&raw mut (*this).shm_name);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for CoverageMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CoverageMap::destroy(this) }
}

impl CoverageMap {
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
pub unsafe fn check_header(ret: *mut basic_string<i8>, header: *const Header) {
    if (*header).magic != MAGIC {
        <basic_string<i8>>::construct_with_s(ret, c"The target did not write the coverage header of Redline; is it built with v8_redline=true and coverage instrumentation (sanitizer_coverage_flags)?".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if (*header).version != VERSION {
        string_printf(ret, c"The target writes version %u of the coverage header, but Redline reads version %u; rebuild Redline or the target".as_ptr(), rt::va!((*header).version, VERSION));
        return;
    }
    let mode = Mode::mode((*header).mode);
    if !matches!(mode, Mode::TracePcGuard | Mode::InlineBoolFlag | Mode::Inline8bitCounters) {
        <basic_string<i8>>::construct_with_s(
            ret,
            c"The target has no coverage instrumentation (sanitizer_coverage_flags)".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    if (*header).header_size != HEADER_SIZE
        || (*header).shm_size as usize != CoverageMap::SHM_SIZE
        || (*header).bits_per_edge != bits_per_edge(mode)
        || (*header).max_edges != max_edges((*header).shm_size as usize, (*header).bits_per_edge)
        || (*header).num_edges == 0
        || (*header).num_edges > (*header).max_edges
        || (*header).num_regions > MAX_REGIONS
        || (*header).build_id_size > MAX_BUILD_ID_SIZE
    {
        <basic_string<i8>>::construct_with_s(
            ret,
            c"The target wrote an invalid coverage header".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    // The regions follow each other, from edge 1 to the last edge.
    let mut next: u32 = 1;
    let mut i: u32 = 0;
    while i < (*header).num_regions {
        let region = (&raw const (*header).regions as *const Region).offset(i as isize);
        if (*region).kind < region_kind::CODE
            || (*region).kind > region_kind::OPTIMIZED
            || (*region).first != next
            || (*region).count > (*header).num_edges.wrapping_sub(next).wrapping_add(1)
        {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"The target wrote an invalid coverage region".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        next = next.wrapping_add((*region).count);
        i += 1;
    }
    if next != (*header).num_edges.wrapping_add(1) {
        <basic_string<i8>>::construct_with_s(
            ret,
            c"The coverage regions of the target do not hold all edges".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}

impl CoverageMap {
    /// Reads the header written by the target. Must be called after the target
    /// has started (i.e. after the REPRL handshake) and before any evaluation.
    /// Returns false if the header is missing or invalid, for example because
    /// the target is not instrumented.
    pub unsafe fn finish_initialization(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        rt::local!(header, Header);
        memcpy(header as *mut rt::c_void, (*this).shmem as *const rt::c_void, size_of::<Header>());
        rt::object!(basic_string<i8>, problem = check_header(header));
        if !<basic_string<i8>>::empty(problem) {
            <basic_string<i8>>::assign_str_str_2(error, problem);
            return false;
        }
        if (*this).real_edges != 0 {
            // A new process of the same target must write the same header.
            if rt::memcmp(
                header as *const rt::c_void,
                &raw mut (*this).header as *const rt::c_void,
                size_of::<Header>(),
            ) != 0
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(
                        t.p(),
                        c"The target changed its coverage header (%u -> %u edges); mixing binaries?".as_ptr(),
                        rt::va!((*this).real_edges, (*header).num_edges),
                    );
                    <basic_string<i8>>::assign_move(error, t.live());
                }
                return false;
            }
            return true;
        }
        (*this).header = *header;
        let real_edges = (*header).num_edges;
        let counters = (*header).bits_per_edge == 8;
        VectorCoverageMapRegion::clear(&raw mut (*this).regions);
        let mut i: u32 = 0;
        while i < (*header).num_regions {
            VectorCoverageMapRegion::push_back_move_move(
                &raw mut (*this).regions,
                CoverageMapRegion {
                    kind: (*(&raw mut (*header).regions as *mut Region).offset(i as isize)).kind,
                    first: (*(&raw mut (*header).regions as *mut Region).offset(i as isize)).first,
                    count: (*(&raw mut (*header).regions as *mut Region).offset(i as isize)).count,
                },
            );
            i += 1;
        }
        (*this).counters_mode = counters;
        (*this).real_edges = real_edges;
        (*this).counted_edges = real_edges;
        // The optimized code features do not count for coverage_fraction(), in
        // both layouts. d8 puts them after all other edges.
        for region in rt::each(
            VectorCoverageMapRegion::begin(&raw mut (*this).regions).__i,
            VectorCoverageMapRegion::end(&raw mut (*this).regions).__i,
        ) {
            if (*region).kind == region_kind::OPTIMIZED
                && (*region).first.wrapping_add((*region).count).wrapping_sub(1) == real_edges
            {
                (*this).counted_edges = (*region).first.wrapping_sub(1);
            }
        }
        VectorU32Allocator::clear(&raw mut (*this).watched);
        if (*this).counters_mode {
            for region in rt::each(
                VectorCoverageMapRegion::begin(&raw mut (*this).regions).__i,
                VectorCoverageMapRegion::end(&raw mut (*this).regions).__i,
            ) {
                if (*region).kind != region_kind::OPTIMIZED {
                    continue;
                }
                if (*this).watch.optimized {
                    let mut i: u32 = 0;
                    while i < (*region).count {
                        VectorU32Allocator::push_back_move_move(
                            &raw mut (*this).watched,
                            (*region).first.wrapping_add(i),
                        );
                        i += 1;
                    }
                }
            }
            for edge in rt::values(
                VectorU32Allocator::begin(&raw mut (*this).watch.edges).__i,
                VectorU32Allocator::end(&raw mut (*this).watch.edges).__i,
            ) {
                if edge != 0 && edge <= real_edges {
                    VectorU32Allocator::push_back(&raw mut (*this).watched, edge);
                }
            }
            sort_ptr___wrap_iter::<u32>(
                VectorU32Allocator::begin(&raw mut (*this).watched),
                VectorU32Allocator::end(&raw mut (*this).watched),
            );
            VectorU32Allocator::erase_wrap_iter(
                &raw mut (*this).watched,
                __wrap_iter::<*const u32>::from_ptr(unique::<__wrap_iter<*mut u32>>(
                    VectorU32Allocator::begin(&raw mut (*this).watched),
                    VectorU32Allocator::end(&raw mut (*this).watched),
                )),
                __wrap_iter::<*const u32>::from_ptr(VectorU32Allocator::end(&raw mut (*this).watched)),
            );
            // Runs of consecutive watched edges, for refresh().
            VectorWatchRun::clear(&raw mut (*this).watch_runs);
            let mut j: u32 = 0;
            while (j as usize) < VectorU32Allocator::size(&raw const (*this).watched) {
                if !VectorWatchRun::empty(&raw const (*this).watch_runs)
                    && (*VectorWatchRun::back(&raw mut (*this).watch_runs))
                        .edge
                        .wrapping_add((*VectorWatchRun::back(&raw mut (*this).watch_runs)).length)
                        == *VectorU32Allocator::index(&raw mut (*this).watched, j as usize)
                {
                    let p = &raw mut (*VectorWatchRun::back(&raw mut (*this).watch_runs)).length;
                    *p = (*p).wrapping_add(1);
                } else {
                    VectorWatchRun::push_back_move_move(
                        &raw mut (*this).watch_runs,
                        WatchRun {
                            edge: *VectorU32Allocator::index(&raw mut (*this).watched, j as usize),
                            index: j,
                            length: 1,
                        },
                    );
                }
                j = j.wrapping_add(1);
            }
        } else if !VectorU32Allocator::empty(&raw const (*this).watch.edges) {
            <basic_string<i8>>::assign_str_2(error, c"Watched edges need a d8 with coverage counters (sanitizer_coverage_flags=\"inline-8bit-counters,pc-table\")".as_ptr());
            return false;
        }
        let features = (real_edges as usize)
            .wrapping_add((Self::BUCKETS as usize).wrapping_mul(VectorU32Allocator::size(&raw const (*this).watched)));
        if features >= 1 << 31 {
            <basic_string<i8>>::assign_str_2(error, c"Too many watched edges".as_ptr());
            return false;
        }
        (*this).num_edges = features as u32;
        let round_up = FinishInitializationClosure { _empty: 0 };
        (*this).bitmap_size = FinishInitializationClosure::call(&raw const round_up, (*this).num_edges.wrapping_add(1));
        (*this).edge_bitmap_size =
            FinishInitializationClosure::call(&raw const round_up, (*this).real_edges.wrapping_add(1));
        VectorWasmType::assign_usize_usize(
            &raw mut (*this).derived,
            if (*this).counters_mode { (*this).bitmap_size } else { 0u32 } as usize,
            &0,
        );
        VectorWasmType::assign_usize_usize(&raw mut (*this).virgin_bits, (*this).bitmap_size as usize, &0xff);
        VectorWasmType::assign_usize_usize(&raw mut (*this).crash_bits, (*this).bitmap_size as usize, &0xff);
        Self::reset_state(this);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinishInitializationClosure {
    pub _empty: u8,
}

impl FinishInitializationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, bits_needed: u32) -> u32 {
        let bytes = bits_needed.wrapping_add(7) / 8;
        // A multiple of 8 bytes, so that the scans can use 64-bit words.
        bytes + 7 - bytes.wrapping_sub(1) % 8
    }
}

impl CoverageMap {
    /// The mode of the coverage instrumentation of the target, for example
    /// "inline-bool-flag".
    pub unsafe fn mode_name(this: *const Self) -> *const i8 {
        match Mode::mode((*this).header.mode) {
            Mode::TracePcGuard => return c"trace-pc-guard".as_ptr(),
            Mode::InlineBoolFlag => return c"inline-bool-flag".as_ptr(),
            Mode::Inline8bitCounters => return c"inline-8bit-counters".as_ptr(),
            Mode::None => {}
        }
        c"none".as_ptr()
    }

    /// The GNU build ID of the target in hex, or an empty string.
    pub unsafe fn build_id(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _hex = rt::guard(ret);
        let mut i: u32 = 0;
        while i < (*this).header.build_id_size {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"%02x".as_ptr(),
                    rt::va!(*(&raw const (*this).header.build_id as *const u8).offset(i as isize) as i32),
                );
                <basic_string<i8>>::add_assign(ret, t.live());
            }
            i += 1;
        }
        core::mem::forget(_hex);
    }

    /// found_edges() / (counted_edges() + 1): the same ratio Fuzzilli reports.
    pub unsafe fn coverage_fraction(this: *const Self) -> f64 {
        if (*this).counted_edges == 0 {
            return 0.0;
        }
        (*this).found_edges as f64 / (*this).counted_edges.wrapping_add(1) as f64
    }

    pub unsafe fn kind_of(this: *const Self, feature: u32) -> FeatureKind {
        if feature == 0 || feature > (*this).num_edges {
            return FeatureKind::None;
        }
        if feature > (*this).real_edges {
            return FeatureKind::Bucket;
        }
        for region in rt::each(
            VectorCoverageMapRegion::begin_const(&raw const (*this).regions).__i,
            VectorCoverageMapRegion::end_const(&raw const (*this).regions).__i,
        ) {
            if feature >= (*region).first && feature.wrapping_sub((*region).first) < (*region).count {
                match (*region).kind {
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
    pub unsafe fn edge_of(this: *const Self, feature: u32) -> u32 {
        if feature <= (*this).real_edges {
            return feature;
        }
        let j = feature.wrapping_sub(Self::bucket_base(this)) / Self::BUCKETS;
        if (j as usize) < VectorU32Allocator::size(&raw const (*this).watched) {
            *VectorU32Allocator::index_const(&raw const (*this).watched, j as usize)
        } else {
            0
        }
    }

    /// Zeroes the shared memory. Call before every execution.
    pub unsafe fn clear_bitmap(this: *mut Self) {
        if (*this).bitmap_size == 0 {
            return;
        }
        if (*this).counters_mode {
            memset(Self::shm_counters_mut(this) as *mut rt::c_void, 0, (*this).real_edges as usize + 1);
            memset(
                VectorWasmType::data(&raw mut (*this).derived) as *mut rt::c_void,
                0,
                VectorWasmType::size(&raw const (*this).derived),
            );
        } else {
            memset(Self::shm_edges(this) as *mut rt::c_void, 0, (*this).bitmap_size as usize);
        }
    }

    /// Builds the derived bitmap from the counters (counters layout only). Call
    /// after every execution, before any evaluation.
    pub unsafe fn refresh(this: *mut Self) {
        if !(*this).counters_mode {
            return;
        }
        let out = VectorWasmType::data(&raw mut (*this).derived);
        let counters = Self::shm_counters_mut(this) as *const u8;
        // Hit bits: counter i maps to bit i, so byte k of the bitmap holds the
        // counters 8k to 8k+7. cov::max_edges() leaves room for the last word.
        // non_zero_bytes() makes the 8 bits of a byte at once.
        let words = (*this).real_edges / 8 + 1;
        for k in 0..words {
            let word: usize = (counters.add(k as usize * 8) as *const usize).read_unaligned();
            *out.offset(k as isize) = if word == 0 { 0i32 } else { non_zero_bytes(word) as i32 } as u8;
        }
        memset(
            out.offset(words as isize) as *mut rt::c_void,
            0,
            VectorWasmType::size(&raw const (*this).derived).wrapping_sub(words as usize),
        );
        // Index 0 is never an edge, and bits beyond the last edge are not edges.
        clear_bit(out, 0);
        for i in (*this).real_edges.wrapping_add(1)..words.wrapping_mul(8) {
            clear_bit(out, i);
        }
        // Bucket features of the watched edges. Most counters are zero, so each
        // run of consecutive watched edges is read 8 counters at a time.
        let base = Self::bucket_base(this);
        for run in rt::each(
            VectorWatchRun::begin(&raw mut (*this).watch_runs).__i,
            VectorWatchRun::end(&raw mut (*this).watch_runs).__i,
        ) {
            let run_counters = counters.offset((*run).edge as isize);
            let mut i: u32 = 0;
            while i < (*run).length {
                if i.wrapping_add(8) <= (*run).length {
                    let word: usize = (run_counters.offset(i as isize) as *const usize).read_unaligned();
                    if word == 0 {
                        i = i.wrapping_add(8);
                        continue;
                    }
                }
                let count = *run_counters.offset(i as isize);
                if count != 0 {
                    set_bit(
                        out,
                        base.wrapping_add((*run).index.wrapping_add(i).wrapping_mul(Self::BUCKETS))
                            .wrapping_add(Self::bucket(count)),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
    }

    /// The hit count of an edge in the last execution. In the bitmap layout, it
    /// is 1 or 0.
    pub unsafe fn hit_count(this: *const Self, edge: u32) -> u32 {
        if edge == 0 || edge > (*this).real_edges {
            return 0;
        }
        if (*this).counters_mode {
            return *Self::shm_counters(this).offset(edge as isize) as u32;
        }
        (if get_bit(Self::shm_edges_const(this), edge) { 1i32 } else { 0i32 }) as u32
    }

    pub unsafe fn scan_new_edges(
        this: *mut Self,
        virgin_bits: *mut u8,
        size_bytes: u32,
        out: *mut VectorU32Allocator,
    ) -> u32 {
        let mut count: u32 = 0;
        let edges = Self::bits(this);
        let mut offset: u32 = 0;
        while offset < size_bytes {
            'next: {
                let current: usize = (edges.offset(offset as isize) as *const usize).read_unaligned();
                let virgin: usize = (virgin_bits.offset(offset as isize) as *const usize).read_unaligned();
                let mut fresh = current & virgin;
                if fresh == 0 {
                    break 'next;
                }
                while fresh != 0 {
                    let bit = rt::ctzll(fresh as u64) as u32;
                    let index = offset.wrapping_mul(8).wrapping_add(bit);
                    clear_bit(virgin_bits, index);
                    if !out.is_null() {
                        VectorU32Allocator::push_back(out, index);
                    }
                    if index <= (*this).counted_edges {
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
    pub unsafe fn evaluate_new_edges(ret: *mut VectorU32Allocator, this: *mut Self) {
        *ret = VectorU32Allocator::new();
        let _new_edges = rt::guard(ret);
        if (*this).bitmap_size == 0 {
            core::mem::forget(_new_edges);
            return;
        }
        let v =
            Self::scan_new_edges(this, VectorWasmType::data(&raw mut (*this).virgin_bits), (*this).bitmap_size, ret);
        (*this).found_edges = (*this).found_edges.wrapping_add(v);
        core::mem::forget(_new_edges);
    }

    /// Like evaluate_new_edges but against a separate set of bits used for
    /// crashing executions, so that crash triage does not pollute the regular
    /// coverage state. Only edges count, not bucket features. Returns true if the
    /// crash reached unseen crash edges.
    pub unsafe fn evaluate_crash(this: *mut Self) -> bool {
        if (*this).bitmap_size == 0 {
            return false;
        }
        rt::scoped!(VectorU32Allocator, fresh = VectorU32Allocator::new());
        Self::scan_new_edges(
            this,
            VectorWasmType::data(&raw mut (*this).crash_bits),
            (*this).edge_bitmap_size,
            &raw mut fresh,
        );
        !VectorU32Allocator::empty(&raw const fresh)
    }

    /// Whether every feature in `edges` is set in the current bitmap.
    pub unsafe fn all_edges_set(this: *const Self, edges: *const VectorU32Allocator) -> bool {
        for index in rt::values(VectorU32Allocator::begin_const(edges).__i, VectorU32Allocator::end_const(edges).__i) {
            if index == 0 || index > (*this).num_edges || !get_bit(Self::bits(this), index) {
                return false;
            }
        }
        true
    }

    /// The subset of `edges` that is not set in the current bitmap.
    pub unsafe fn missing_edges(ret: *mut VectorU32Allocator, this: *const Self, edges: *const VectorU32Allocator) {
        *ret = VectorU32Allocator::new();
        let _missing = rt::guard(ret);
        for index in rt::values(VectorU32Allocator::begin_const(edges).__i, VectorU32Allocator::end_const(edges).__i) {
            if index == 0 || index > (*this).num_edges || !get_bit(Self::bits(this), index) {
                VectorU32Allocator::push_back(ret, index);
            }
        }
        core::mem::forget(_missing);
    }

    /// All features currently set in the bitmap (index 0 excluded).
    pub unsafe fn current_edges(ret: *mut VectorU32Allocator, this: *const Self) {
        *ret = VectorU32Allocator::new();
        let _result = rt::guard(ret);
        let edges = Self::bits(this);
        let mut offset: u32 = 0;
        while offset < (*this).bitmap_size {
            let mut current: usize = (edges.offset(offset as isize) as *const usize).read_unaligned();
            while current != 0 {
                let bit = rt::ctzll(current as u64) as u32;
                let index = offset.wrapping_mul(8).wrapping_add(bit);
                if index != 0 && index <= (*this).num_edges {
                    VectorU32Allocator::push_back(ret, index);
                }
                current &= current.wrapping_sub(1);
            }
            offset = offset.wrapping_add(8);
        }
        core::mem::forget(_result);
    }

    /// Number of counted edges currently set in the bitmap.
    pub unsafe fn count_current_edges(this: *const Self) -> u32 {
        let mut count: u32 = 0;
        let edges = Self::bits(this);
        let full_bytes = (*this).counted_edges.wrapping_add(1) / 8;
        let mut offset: u32 = 0;
        while offset.wrapping_add(8) <= full_bytes {
            let current: usize = (edges.offset(offset as isize) as *const usize).read_unaligned();
            count = count.wrapping_add(rt::popcountll(current as u64) as u32);
            offset = offset.wrapping_add(8);
        }
        let mut index = offset.wrapping_mul(8);
        while index <= (*this).counted_edges {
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
    pub unsafe fn forget_edges(this: *mut Self, edges: *const VectorU32Allocator) {
        for index in rt::values(VectorU32Allocator::begin_const(edges).__i, VectorU32Allocator::end_const(edges).__i) {
            if index == 0 || index > (*this).num_edges {
                continue;
            }
            if !get_bit(VectorWasmType::data(&raw mut (*this).virgin_bits), index) {
                set_bit(VectorWasmType::data(&raw mut (*this).virgin_bits), index);
                if index <= (*this).counted_edges {
                    (*this).found_edges = (*this).found_edges.wrapping_sub(1);
                }
            }
        }
    }

    /// Imports a set of edges as already seen (e.g. when loading a state).
    pub unsafe fn mark_seen(this: *mut Self, edges: *const VectorU32Allocator) {
        for index in rt::values(VectorU32Allocator::begin_const(edges).__i, VectorU32Allocator::end_const(edges).__i) {
            if index == 0 || index > (*this).num_edges {
                continue;
            }
            if get_bit(VectorWasmType::data(&raw mut (*this).virgin_bits), index) {
                clear_bit(VectorWasmType::data(&raw mut (*this).virgin_bits), index);
                if index <= (*this).counted_edges {
                    (*this).found_edges = (*this).found_edges.wrapping_add(1);
                }
            }
        }
    }

    /// Resets all bookkeeping to the initial state.
    pub unsafe fn reset_state(this: *mut Self) {
        if (*this).bitmap_size == 0 {
            return;
        }
        fill_u8_ptr___wrap_iter(
            VectorWasmType::begin(&raw mut (*this).virgin_bits),
            VectorWasmType::end(&raw mut (*this).virgin_bits),
            &0xff,
        );
        fill_u8_ptr___wrap_iter(
            VectorWasmType::begin(&raw mut (*this).crash_bits),
            VectorWasmType::end(&raw mut (*this).crash_bits),
            &0xff,
        );
        clear_bit(VectorWasmType::data(&raw mut (*this).virgin_bits), 0);
        clear_bit(VectorWasmType::data(&raw mut (*this).crash_bits), 0);
        let mut index = (*this).num_edges.wrapping_add(1);
        while index < (*this).bitmap_size.wrapping_mul(8) {
            clear_bit(VectorWasmType::data(&raw mut (*this).virgin_bits), index);
            clear_bit(VectorWasmType::data(&raw mut (*this).crash_bits), index);
            index += 1;
        }
        // Crash deduplication counts only the edges. In the counters layout, the
        // first bucket features are in the last 8 bytes of the edges.
        let mut index = (*this).real_edges.wrapping_add(1);
        while index < (*this).edge_bitmap_size.wrapping_mul(8) {
            clear_bit(VectorWasmType::data(&raw mut (*this).crash_bits), index);
            index += 1;
        }
        (*this).found_edges = 0;
    }
}
