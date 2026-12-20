// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/coverage.cc, experimental/redline/exec/coverage.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::d8::cov::{
    BitsPerEdge, Header, MaxEdges, Region, RegionKind, kHeaderSize, kMagic, kMaxBuildIdSize, kMaxRegions, kShmSize,
    kVersion, mode, region_kind,
};
use crate::imports::{__errno_location, close, ftruncate, getpid, mmap, munmap, shm_open, shm_unlink, strerror};
use crate::lib::__algorithm::fill::fill___wrap_iter_u8_ptr_i32;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__algorithm::unique::unique___wrap_iter_u32_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_CoverageMap;
use crate::lib::__vector::vector::{vector_BigO, vector_JsType, vector_Region, vector_WatchRun};
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::string_fortified::{memcpy, memset};

#[inline]
pub unsafe fn GetBit(bits: *const u8, index: u32) -> bool {
    ((*bits.offset((index / 8) as isize) as i32).wrapping_shr(index % 8) & 1) != 0
}

#[inline]
pub unsafe fn SetBit(bits: *mut u8, index: u32) {
    *bits.offset((index / 8) as isize) |= 1u32.wrapping_shl(index % 8) as u8;
}

#[inline]
pub unsafe fn ClearBit(bits: *mut u8, index: u32) {
    *bits.offset((index / 8) as isize) &= !1u32.wrapping_shl(index % 8) as u8;
}

/// Bit b of the result is set if byte b of `word` (little-endian) is not zero.
#[inline]
pub unsafe fn NonZeroBytes(word: usize) -> u8 {
    let kLow7: usize = 0x7f7f7f7f7f7f7f7f;
    // The high bit of each byte: set if the byte is not zero.
    let high = ((word & kLow7).wrapping_add(kLow7) | word) & !kLow7;
    // Moves the 8 high bits into the top byte, in byte order.
    (((high >> 7) as u64).wrapping_mul(0x0102040810204080) >> 56) as u8
}

impl CoverageMap {
    /// Creates the shared memory object; `id` must be unique within this
    /// process (one per target child).
    pub unsafe fn Create(id: i32, error: *mut basic_string<i8>) -> unique_ptr_CoverageMap {
        rt::local!(name, basic_string<i8>);
        StringPrintf(name, c"/shm_id_%d_%d".as_ptr(), rt::va!(getpid(), id));
        let _name = rt::guard(name);
        shm_unlink(<basic_string<i8>>::__Cr_c_str_const_e0295(name));
        let fd =
            shm_open(<basic_string<i8>>::__Cr_c_str_const_e0295(name), 2 | 0o100 | 0o200 | 0o2000000, 0o400 | 0o200);
        if fd < 0 {
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c"shm_open(%s) failed: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name), strerror(*__errno_location())),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return unique_ptr_CoverageMap::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if ftruncate(fd, Self::kShmSize as isize) != 0 {
            {
                rt::temp!(t_2, basic_string<i8>);
                StringPrintf(
                    t_2.p(),
                    c"ftruncate(%s) failed: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name), strerror(*__errno_location())),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
            }
            close(fd);
            shm_unlink(<basic_string<i8>>::__Cr_c_str_const_e0295(name));
            return unique_ptr_CoverageMap::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mapping = mmap(std::ptr::null_mut::<rt::c_void>(), Self::kShmSize, 1 | 2, 1, fd, 0);
        close(fd);
        if mapping == usize::MAX as *mut rt::c_void {
            {
                rt::temp!(t_3, basic_string<i8>);
                StringPrintf(
                    t_3.p(),
                    c"mmap(%s) failed: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(name), strerror(*__errno_location())),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
            }
            shm_unlink(<basic_string<i8>>::__Cr_c_str_const_e0295(name));
            return unique_ptr_CoverageMap::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        memset(mapping, 0, Self::kShmSize);
        {
            rt::temp!(t_5, basic_string<i8>);
            let p_4 = rt::operator_new(size_of::<Self>()) as *mut Self;
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_5.p(), name);
            Self::ctor(p_4, id, t_5.live(), mapping);
            unique_ptr_CoverageMap::new_165(p_4)
        }
    }

    pub unsafe fn ctor(this: *mut Self, id: i32, shm_name: *mut basic_string<i8>, mapping: *mut rt::c_void) {
        (*this).id_ = id;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).shm_name_, shm_name);
        (*this).shmem_ = mapping as *mut u8;
        (*this).header_ = Header {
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
            build_id: [0; kMaxBuildIdSize as usize],
            regions: [Region { kind: 0, first: 0, count: 0 }; kMaxRegions as usize],
        };
        (*this).watch_ = CoverageMap_Watch::new();
        (*this).counters_mode_ = false;
        (*this).real_edges_ = 0;
        (*this).counted_edges_ = 0;
        (*this).num_edges_ = 0;
        (*this).bitmap_size_ = 0;
        (*this).edge_bitmap_size_ = 0;
        (*this).found_edges_ = 0;
        (*this).regions_ = vector_Region::new();
        (*this).watched_ = vector_BigO::new();
        (*this).watch_runs_ = vector_WatchRun::new();
        (*this).derived_ = vector_JsType::new();
        (*this).virgin_bits_ = vector_JsType::new();
        (*this).crash_bits_ = vector_JsType::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        munmap((*this).shmem_ as *mut rt::c_void, Self::kShmSize);
        shm_unlink(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).shm_name_));
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).crash_bits_);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).virgin_bits_);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).derived_);
        vector_WatchRun::__Cr_dtor_6810b(&raw mut (*this).watch_runs_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).watched_);
        vector_Region::__Cr_dtor_6810b(&raw mut (*this).regions_);
        CoverageMap_Watch::dtor(&raw mut (*this).watch_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).shm_name_);
    }

    /// AFL's bucket of a non-zero hit count: 1, 2, 3, 4-7, 8-15, 16-31, 32-127,
    /// 128 or more.
    pub unsafe fn Bucket(count: u8) -> u32 {
        if count <= 3 {
            return if count == 0 { 0 } else { (count as u32).wrapping_sub(1) };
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
pub unsafe fn CheckHeader(ret: *mut basic_string<i8>, header: *const Header) {
    if (*header).magic != kMagic {
        <basic_string<i8>>::ctor_0(ret, c"The target did not write the coverage header of Redline; is it built with v8_redline=true and coverage instrumentation (sanitizer_coverage_flags)?".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if (*header).version != kVersion {
        StringPrintf(ret, c"The target writes version %u of the coverage header, but Redline reads version %u; rebuild Redline or the target".as_ptr(), rt::va!((*header).version, kVersion));
        return;
    }
    let mode = (*header).mode;
    if mode != mode::kTracePcGuard && mode != mode::kInlineBoolFlag && mode != mode::kInline8bitCounters {
        <basic_string<i8>>::ctor_0(
            ret,
            c"The target has no coverage instrumentation (sanitizer_coverage_flags)".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    if (*header).header_size != kHeaderSize
        || (*header).shm_size as usize != CoverageMap::kShmSize
        || (*header).bits_per_edge != BitsPerEdge(mode)
        || (*header).max_edges != MaxEdges((*header).shm_size as usize, (*header).bits_per_edge)
        || (*header).num_edges == 0
        || (*header).num_edges > (*header).max_edges
        || (*header).num_regions > kMaxRegions
        || (*header).build_id_size > kMaxBuildIdSize
    {
        <basic_string<i8>>::ctor_0(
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
        if (*region).kind < region_kind::kCode
            || (*region).kind > region_kind::kOptimized
            || (*region).first != next
            || (*region).count > (*header).num_edges.wrapping_sub(next).wrapping_add(1)
        {
            <basic_string<i8>>::ctor_0(
                ret,
                c"The target wrote an invalid coverage region".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        next = next.wrapping_add((*region).count);
        i = i.wrapping_add(1);
    }
    if next != (*header).num_edges.wrapping_add(1) {
        <basic_string<i8>>::ctor_0(
            ret,
            c"The coverage regions of the target do not hold all edges".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}

impl CoverageMap {
    /// Reads the header written by the target. Must be called after the target
    /// has started (i.e. after the REPRL handshake) and before any evaluation.
    /// Returns false if the header is missing or invalid, for example because
    /// the target is not instrumented.
    pub unsafe fn FinishInitialization(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        rt::local!(header, Header);
        memcpy(header as *mut rt::c_void, (*this).shmem_ as *const rt::c_void, size_of::<Header>());
        rt::local!(problem, basic_string<i8>);
        CheckHeader(problem, header);
        let _problem = rt::guard(problem);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(problem) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(error, problem);
            return false;
        }
        if (*this).real_edges_ != 0 {
            // A new process of the same target must write the same header.
            if rt::memcmp(
                header as *const rt::c_void,
                &raw mut (*this).header_ as *const rt::c_void,
                size_of::<Header>(),
            ) != 0
            {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringPrintf(
                        t_1.p(),
                        c"The target changed its coverage header (%u -> %u edges); mixing binaries?".as_ptr(),
                        rt::va!((*this).real_edges_, (*header).num_edges),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
                }
                return false;
            }
            return true;
        }
        (*this).header_ = *header;
        let real_edges = (*header).num_edges;
        let counters = (*header).bits_per_edge == 8;
        vector_Region::__Cr_clear_b473f(&raw mut (*this).regions_);
        let mut i: u32 = 0;
        while i < (*header).num_regions {
            vector_Region::__Cr_push_back_T_780bf(
                &raw mut (*this).regions_,
                CoverageMap_Region {
                    kind: (*(&raw mut (*header).regions as *mut Region).offset(i as isize)).kind,
                    first: (*(&raw mut (*header).regions as *mut Region).offset(i as isize)).first,
                    count: (*(&raw mut (*header).regions as *mut Region).offset(i as isize)).count,
                },
            );
            i = i.wrapping_add(1);
        }
        (*this).counters_mode_ = counters;
        (*this).real_edges_ = real_edges;
        (*this).counted_edges_ = real_edges;
        // The optimized code features do not count for coverage_fraction(), in
        // both layouts. d8 puts them after all other edges.
        for region in rt::each(
            vector_Region::begin(&raw mut (*this).regions_).__i_,
            vector_Region::end(&raw mut (*this).regions_).__i_,
        ) {
            if (*region).kind == region_kind::kOptimized
                && (*region).first.wrapping_add((*region).count).wrapping_sub(1) == real_edges
            {
                (*this).counted_edges_ = (*region).first.wrapping_sub(1);
            }
        }
        vector_BigO::__Cr_clear_b473f(&raw mut (*this).watched_);
        if (*this).counters_mode_ {
            for region in rt::each(
                vector_Region::begin(&raw mut (*this).regions_).__i_,
                vector_Region::end(&raw mut (*this).regions_).__i_,
            ) {
                if (*region).kind != region_kind::kOptimized {
                    continue;
                }
                if (*this).watch_.optimized {
                    let mut i: u32 = 0;
                    while i < (*region).count {
                        vector_BigO::__Cr_push_back_T_780bf(&raw mut (*this).watched_, (*region).first.wrapping_add(i));
                        i = i.wrapping_add(1);
                    }
                }
            }
            for edge in rt::values(
                vector_BigO::begin(&raw mut (*this).watch_.edges).__i_,
                vector_BigO::end(&raw mut (*this).watch_.edges).__i_,
            ) {
                if edge != 0 && edge <= real_edges {
                    vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).watched_, edge);
                }
            }
            sort___wrap_iter_u32_ptr(
                vector_BigO::begin(&raw mut (*this).watched_),
                vector_BigO::end(&raw mut (*this).watched_),
            );
            vector_BigO::__Cr_erase_T_T_dadc1(
                &raw mut (*this).watched_,
                __wrap_iter::<*const u32>::new_T_56(unique___wrap_iter_u32_ptr(
                    vector_BigO::begin(&raw mut (*this).watched_),
                    vector_BigO::end(&raw mut (*this).watched_),
                )),
                __wrap_iter::<*const u32>::new_T_56(vector_BigO::end(&raw mut (*this).watched_)),
            );
            // Runs of consecutive watched edges, for Refresh().
            vector_WatchRun::__Cr_clear_b473f(&raw mut (*this).watch_runs_);
            let mut j: u32 = 0;
            while (j as usize) < vector_BigO::size(&raw const (*this).watched_) {
                if !vector_WatchRun::empty(&raw const (*this).watch_runs_)
                    && (*vector_WatchRun::back(&raw mut (*this).watch_runs_))
                        .edge
                        .wrapping_add((*vector_WatchRun::back(&raw mut (*this).watch_runs_)).length)
                        == *vector_BigO::op_index(&raw mut (*this).watched_, j as usize)
                {
                    let p_2 = &raw mut (*vector_WatchRun::back(&raw mut (*this).watch_runs_)).length;
                    *p_2 = (*p_2).wrapping_add(1);
                } else {
                    vector_WatchRun::__Cr_push_back_T_780bf(
                        &raw mut (*this).watch_runs_,
                        CoverageMap_WatchRun {
                            edge: *vector_BigO::op_index(&raw mut (*this).watched_, j as usize),
                            index: j,
                            length: 1,
                        },
                    );
                }
                j = j.wrapping_add(1);
            }
        } else if !vector_BigO::empty(&raw const (*this).watch_.edges) {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"Watched edges need a d8 with coverage counters (sanitizer_coverage_flags=\"inline-8bit-counters,pc-table\")".as_ptr());
            return false;
        }
        let features = (real_edges as usize)
            .wrapping_add((Self::kBuckets as usize).wrapping_mul(vector_BigO::size(&raw const (*this).watched_)));
        if features >= 1 << 31 {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"Too many watched edges".as_ptr());
            return false;
        }
        (*this).num_edges_ = features as u32;
        let round_up = CoverageMap_FinishInitialization_Lambda { _empty: 0 };
        (*this).bitmap_size_ =
            CoverageMap_FinishInitialization_Lambda::call(&raw const round_up, (*this).num_edges_.wrapping_add(1));
        (*this).edge_bitmap_size_ =
            CoverageMap_FinishInitialization_Lambda::call(&raw const round_up, (*this).real_edges_.wrapping_add(1));
        vector_JsType::assign_usize_T(
            &raw mut (*this).derived_,
            if (*this).counters_mode_ { (*this).bitmap_size_ } else { 0u32 } as usize,
            &0,
        );
        vector_JsType::assign_usize_T(&raw mut (*this).virgin_bits_, (*this).bitmap_size_ as usize, &0xff);
        vector_JsType::assign_usize_T(&raw mut (*this).crash_bits_, (*this).bitmap_size_ as usize, &0xff);
        Self::ResetState(this);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMap_FinishInitialization_Lambda {
    pub _empty: u8,
}

impl CoverageMap_FinishInitialization_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, bits_needed: u32) -> u32 {
        let bytes = bits_needed.wrapping_add(7) / 8;
        // A multiple of 8 bytes, so that the scans can use 64-bit words.
        bytes.wrapping_add(7).wrapping_sub(bytes.wrapping_sub(1) % 8)
    }
}

impl CoverageMap {
    /// The mode of the coverage instrumentation of the target, for example
    /// "inline-bool-flag".
    pub unsafe fn mode_name(this: *const Self) -> *const i8 {
        match (*this).header_.mode {
            mode::kTracePcGuard => return c"trace-pc-guard".as_ptr(),
            mode::kInlineBoolFlag => return c"inline-bool-flag".as_ptr(),
            mode::kInline8bitCounters => return c"inline-8bit-counters".as_ptr(),
            mode::kNone => {}
            _ => {}
        }
        c"none".as_ptr()
    }

    /// The GNU build ID of the target in hex, or an empty string.
    pub unsafe fn build_id(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::ctor(ret);
        let _hex = rt::guard(ret);
        let mut i: u32 = 0;
        while i < (*this).header_.build_id_size {
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c"%02x".as_ptr(),
                    rt::va!(*(&raw const (*this).header_.build_id as *const u8).offset(i as isize) as i32),
                );
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
            }
            i = i.wrapping_add(1);
        }
        core::mem::forget(_hex);
    }

    /// found_edges() / (counted_edges() + 1): the same ratio Fuzzilli reports.
    pub unsafe fn coverage_fraction(this: *const Self) -> f64 {
        if (*this).counted_edges_ == 0 {
            return 0.0;
        }
        (*this).found_edges_ as f64 / (*this).counted_edges_.wrapping_add(1) as f64
    }

    pub unsafe fn KindOf(this: *const Self, feature: u32) -> CoverageMap_FeatureKind {
        if feature == 0 || feature > (*this).num_edges_ {
            return coverage_map_feature_kind::kNone;
        }
        if feature > (*this).real_edges_ {
            return coverage_map_feature_kind::kBucket;
        }
        for region in rt::each(
            vector_Region::begin_const(&raw const (*this).regions_).__i_,
            vector_Region::end_const(&raw const (*this).regions_).__i_,
        ) {
            if feature >= (*region).first && feature.wrapping_sub((*region).first) < (*region).count {
                match (*region).kind {
                    region_kind::kCode => return coverage_map_feature_kind::kCode,
                    region_kind::kBuiltins => return coverage_map_feature_kind::kBuiltins,
                    region_kind::kOptimized => return coverage_map_feature_kind::kOptimized,
                    _ => {}
                }
            }
        }
        coverage_map_feature_kind::kCode
    }

    /// The edge of a bucket feature, or the feature itself for an edge.
    pub unsafe fn EdgeOf(this: *const Self, feature: u32) -> u32 {
        if feature <= (*this).real_edges_ {
            return feature;
        }
        let j = feature.wrapping_sub(Self::bucket_base(this)) / Self::kBuckets;
        if (j as usize) < vector_BigO::size(&raw const (*this).watched_) {
            *vector_BigO::op_index_const(&raw const (*this).watched_, j as usize)
        } else {
            0
        }
    }

    /// Zeroes the shared memory. Call before every execution.
    pub unsafe fn ClearBitmap(this: *mut Self) {
        if (*this).bitmap_size_ == 0 {
            return;
        }
        if (*this).counters_mode_ {
            memset(Self::shm_counters(this) as *mut rt::c_void, 0, ((*this).real_edges_ as usize).wrapping_add(1));
            memset(
                vector_JsType::data(&raw mut (*this).derived_) as *mut rt::c_void,
                0,
                vector_JsType::size(&raw const (*this).derived_),
            );
        } else {
            memset(Self::shm_edges(this) as *mut rt::c_void, 0, (*this).bitmap_size_ as usize);
        }
    }

    /// Builds the derived bitmap from the counters (counters layout only). Call
    /// after every execution, before any evaluation.
    pub unsafe fn Refresh(this: *mut Self) {
        if !(*this).counters_mode_ {
            return;
        }
        let out = vector_JsType::data(&raw mut (*this).derived_);
        let counters = Self::shm_counters(this) as *const u8;
        // Hit bits: counter i maps to bit i, so byte k of the bitmap holds the
        // counters 8k to 8k+7. cov::MaxEdges() leaves room for the last word.
        // NonZeroBytes() makes the 8 bits of a byte at once.
        let words = ((*this).real_edges_ / 8).wrapping_add(1);
        for k in 0..words {
            let word: usize = (counters.add((k as usize).wrapping_mul(8)) as *const usize).read_unaligned();
            *out.offset(k as isize) = if word == 0 { 0i32 } else { NonZeroBytes(word) as i32 } as u8;
        }
        memset(
            out.offset(words as isize) as *mut rt::c_void,
            0,
            vector_JsType::size(&raw const (*this).derived_).wrapping_sub(words as usize),
        );
        // Index 0 is never an edge, and bits beyond the last edge are not edges.
        ClearBit(out, 0);
        for i in (*this).real_edges_.wrapping_add(1)..words.wrapping_mul(8) {
            ClearBit(out, i);
        }
        // Bucket features of the watched edges. Most counters are zero, so each
        // run of consecutive watched edges is read 8 counters at a time.
        let base = Self::bucket_base(this);
        for run in rt::each(
            vector_WatchRun::begin(&raw mut (*this).watch_runs_).__i_,
            vector_WatchRun::end(&raw mut (*this).watch_runs_).__i_,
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
                    SetBit(
                        out,
                        base.wrapping_add((*run).index.wrapping_add(i).wrapping_mul(Self::kBuckets))
                            .wrapping_add(Self::Bucket(count)),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
    }

    /// The hit count of an edge in the last execution. In the bitmap layout, it
    /// is 1 or 0.
    pub unsafe fn HitCount(this: *const Self, edge: u32) -> u32 {
        if edge == 0 || edge > (*this).real_edges_ {
            return 0;
        }
        if (*this).counters_mode_ {
            return *Self::shm_counters_const(this).offset(edge as isize) as u32;
        }
        (if GetBit(Self::shm_edges_const(this), edge) { 1i32 } else { 0i32 }) as u32
    }

    pub unsafe fn ScanNewEdges(this: *mut Self, virgin_bits: *mut u8, size_bytes: u32, out: *mut vector_BigO) -> u32 {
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
                    ClearBit(virgin_bits, index);
                    if !out.is_null() {
                        vector_BigO::__Cr_push_back_T_7444b(out, index);
                    }
                    if index <= (*this).counted_edges_ {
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
    pub unsafe fn EvaluateNewEdges(ret: *mut vector_BigO, this: *mut Self) {
        *ret = vector_BigO::new();
        let _new_edges = rt::guard(ret);
        if (*this).bitmap_size_ == 0 {
            core::mem::forget(_new_edges);
            return;
        }
        let v_1 =
            Self::ScanNewEdges(this, vector_JsType::data(&raw mut (*this).virgin_bits_), (*this).bitmap_size_, ret);
        (*this).found_edges_ = (*this).found_edges_.wrapping_add(v_1);
        core::mem::forget(_new_edges);
    }

    /// Like EvaluateNewEdges but against a separate set of bits used for
    /// crashing executions, so that crash triage does not pollute the regular
    /// coverage state. Only edges count, not bucket features. Returns true if the
    /// crash reached unseen crash edges.
    pub unsafe fn EvaluateCrash(this: *mut Self) -> bool {
        if (*this).bitmap_size_ == 0 {
            return false;
        }
        let mut fresh = vector_BigO::new();
        let _fresh = rt::guard(&raw mut fresh);
        Self::ScanNewEdges(
            this,
            vector_JsType::data(&raw mut (*this).crash_bits_),
            (*this).edge_bitmap_size_,
            &raw mut fresh,
        );
        !vector_BigO::empty(&raw const fresh)
    }

    /// Whether every feature in `edges` is set in the current bitmap.
    pub unsafe fn AllEdgesSet(this: *const Self, edges: *const vector_BigO) -> bool {
        for index in rt::values(vector_BigO::begin_const(edges).__i_, vector_BigO::end_const(edges).__i_) {
            if index == 0 || index > (*this).num_edges_ || !GetBit(Self::bits(this), index) {
                return false;
            }
        }
        true
    }

    /// The subset of `edges` that is not set in the current bitmap.
    pub unsafe fn MissingEdges(ret: *mut vector_BigO, this: *const Self, edges: *const vector_BigO) {
        *ret = vector_BigO::new();
        let _missing = rt::guard(ret);
        for index in rt::values(vector_BigO::begin_const(edges).__i_, vector_BigO::end_const(edges).__i_) {
            if index == 0 || index > (*this).num_edges_ || !GetBit(Self::bits(this), index) {
                vector_BigO::__Cr_push_back_T_7444b(ret, index);
            }
        }
        core::mem::forget(_missing);
    }

    /// All features currently set in the bitmap (index 0 excluded).
    pub unsafe fn CurrentEdges(ret: *mut vector_BigO, this: *const Self) {
        *ret = vector_BigO::new();
        let _result = rt::guard(ret);
        let edges = Self::bits(this);
        let mut offset: u32 = 0;
        while offset < (*this).bitmap_size_ {
            let mut current: usize = (edges.offset(offset as isize) as *const usize).read_unaligned();
            while current != 0 {
                let bit = rt::ctzll(current as u64) as u32;
                let index = offset.wrapping_mul(8).wrapping_add(bit);
                if index != 0 && index <= (*this).num_edges_ {
                    vector_BigO::__Cr_push_back_T_7444b(ret, index);
                }
                current &= current.wrapping_sub(1);
            }
            offset = offset.wrapping_add(8);
        }
        core::mem::forget(_result);
    }

    /// Number of counted edges currently set in the bitmap.
    pub unsafe fn CountCurrentEdges(this: *const Self) -> u32 {
        let mut count: u32 = 0;
        let edges = Self::bits(this);
        let full_bytes = (*this).counted_edges_.wrapping_add(1) / 8;
        let mut offset: u32 = 0;
        while offset.wrapping_add(8) <= full_bytes {
            let current: usize = (edges.offset(offset as isize) as *const usize).read_unaligned();
            count = count.wrapping_add(rt::popcountll(current as u64) as u32);
            offset = offset.wrapping_add(8);
        }
        let mut index = offset.wrapping_mul(8);
        while index <= (*this).counted_edges_ {
            if GetBit(edges, index) {
                count = count.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
        if count > 0 && GetBit(edges, 0) {
            count = count.wrapping_sub(1);
        }
        count
    }

    /// Marks `edges` as unseen again (used when edges found by a program turn
    /// out to be non-deterministic and the program is discarded).
    pub unsafe fn ForgetEdges(this: *mut Self, edges: *const vector_BigO) {
        for index in rt::values(vector_BigO::begin_const(edges).__i_, vector_BigO::end_const(edges).__i_) {
            if index == 0 || index > (*this).num_edges_ {
                continue;
            }
            if !GetBit(vector_JsType::data(&raw mut (*this).virgin_bits_), index) {
                SetBit(vector_JsType::data(&raw mut (*this).virgin_bits_), index);
                if index <= (*this).counted_edges_ {
                    (*this).found_edges_ = (*this).found_edges_.wrapping_sub(1);
                }
            }
        }
    }

    /// Imports a set of edges as already seen (e.g. when loading a state).
    pub unsafe fn MarkSeen(this: *mut Self, edges: *const vector_BigO) {
        for index in rt::values(vector_BigO::begin_const(edges).__i_, vector_BigO::end_const(edges).__i_) {
            if index == 0 || index > (*this).num_edges_ {
                continue;
            }
            if GetBit(vector_JsType::data(&raw mut (*this).virgin_bits_), index) {
                ClearBit(vector_JsType::data(&raw mut (*this).virgin_bits_), index);
                if index <= (*this).counted_edges_ {
                    (*this).found_edges_ = (*this).found_edges_.wrapping_add(1);
                }
            }
        }
    }

    /// Resets all bookkeeping to the initial state.
    pub unsafe fn ResetState(this: *mut Self) {
        if (*this).bitmap_size_ == 0 {
            return;
        }
        fill___wrap_iter_u8_ptr_i32(
            vector_JsType::begin(&raw mut (*this).virgin_bits_),
            vector_JsType::end(&raw mut (*this).virgin_bits_),
            &0xff,
        );
        fill___wrap_iter_u8_ptr_i32(
            vector_JsType::begin(&raw mut (*this).crash_bits_),
            vector_JsType::end(&raw mut (*this).crash_bits_),
            &0xff,
        );
        ClearBit(vector_JsType::data(&raw mut (*this).virgin_bits_), 0);
        ClearBit(vector_JsType::data(&raw mut (*this).crash_bits_), 0);
        let mut index = (*this).num_edges_.wrapping_add(1);
        while index < (*this).bitmap_size_.wrapping_mul(8) {
            ClearBit(vector_JsType::data(&raw mut (*this).virgin_bits_), index);
            ClearBit(vector_JsType::data(&raw mut (*this).crash_bits_), index);
            index = index.wrapping_add(1);
        }
        // Crash deduplication counts only the edges. In the counters layout, the
        // first bucket features are in the last 8 bytes of the edges.
        let mut index = (*this).real_edges_.wrapping_add(1);
        while index < (*this).edge_bitmap_size_.wrapping_mul(8) {
            ClearBit(vector_JsType::data(&raw mut (*this).crash_bits_), index);
            index = index.wrapping_add(1);
        }
        (*this).found_edges_ = 0;
    }
}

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
/// execution (Refresh()). It has one bit per edge (the edge ran) plus eight
/// bucket bits for each watched edge (AFL's hit count buckets, see Bucket()).
/// A bucket bit is a "feature" like an edge: it can be new, and the corpus
/// can weigh it. All evaluation methods work on features, so the rest of
/// Redline sees one bitmap in both layouts.
///
/// Not thread-safe. One instance per ReprlChild.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMap {
    pub id_: i32,
    pub shm_name_: basic_string<i8>,
    pub shmem_: *mut u8,
    pub header_: Header,
    pub watch_: CoverageMap_Watch,
    pub counters_mode_: bool,
    pub real_edges_: u32,
    pub counted_edges_: u32,
    pub num_edges_: u32,
    /// bytes, multiple of 8
    pub bitmap_size_: u32,
    /// bytes, multiple of 8
    pub edge_bitmap_size_: u32,
    pub found_edges_: u32,
    pub regions_: vector_Region,
    pub watched_: vector_BigO,
    pub watch_runs_: vector_WatchRun,
    pub derived_: vector_JsType,
    pub virgin_bits_: vector_JsType,
    pub crash_bits_: vector_JsType,
}

impl CoverageMap {
    /// The size of the shared memory. The target maps the size that it gets.
    pub const kShmSize: usize = kShmSize as usize;

    /// Buckets per watched edge.
    pub const kBuckets: u32 = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMap_Region {
    pub kind: RegionKind,
    /// index of the first edge
    pub first: u32,
    pub count: u32,
}

/// What a feature index stands for.
pub type CoverageMap_FeatureKind = i32;
pub mod coverage_map_feature_kind {
    pub const kNone: i32 = 0;
    pub const kCode: i32 = 1;
    pub const kBuiltins: i32 = 2;
    pub const kOptimized: i32 = 3;
    pub const kBucket: i32 = 4;
}

/// The edges to watch with hit count buckets (counters layout only).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMap_Watch {
    /// edge indices, any order
    pub edges: vector_BigO,
    /// all edges of the optimized code region
    pub optimized: bool,
}

impl rt::Destroy for CoverageMap_Watch {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageMap_Watch) { CoverageMap_Watch::dtor(this) }
}

impl CoverageMap_Watch {
    #[inline]
    pub unsafe fn new() -> Self { Self { edges: vector_BigO::new(), optimized: true } }

    #[inline]
    pub unsafe fn new_Watch_ref(p1: *mut Self) -> Self {
        Self { edges: vector_BigO::__Cr_new_T_8c437(&raw mut (*p1).edges), optimized: (*p1).optimized }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_BigO::__Cr_ctor_T_b7b0f(&raw mut (*this).edges, &raw const (*p1).edges);
        (*this).optimized = (*p1).optimized;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_BigO::__Cr_op_assign_T_3184f(&raw mut (*this).edges, &raw mut (*p1).edges);
        (*this).optimized = (*p1).optimized;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_BigO::__Cr_dtor_6810b(&raw mut (*this).edges); }
}

impl CoverageMap {
    /// Value for the SHM_ID environment variable of the target.
    #[inline]
    pub unsafe fn shm_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).shm_name_ }

    /// Sets the edges to watch. Call before FinishInitialization().
    #[inline]
    pub unsafe fn SetWatch(this: *mut Self, watch: *mut CoverageMap_Watch) {
        CoverageMap_Watch::op_assign(&raw mut (*this).watch_, watch);
    }

    /// Size of the feature index space: the edges, plus the bucket features in
    /// the counters layout. Valid feature indices are 1..num_edges().
    #[inline]
    pub unsafe fn num_edges(this: *const Self) -> u32 { (*this).num_edges_ }

    /// Number of instrumented edges reported by the target.
    #[inline]
    pub unsafe fn real_edges(this: *const Self) -> u32 { (*this).real_edges_ }

    /// The header that the target wrote (valid after FinishInitialization()).
    #[inline]
    pub unsafe fn header(this: *const Self) -> *const Header { &raw const (*this).header_ }

    /// The edges that count for coverage_fraction(): all edges except the
    /// optimized code region (indices 1..counted_edges()).
    #[inline]
    pub unsafe fn counted_edges(this: *const Self) -> u32 { (*this).counted_edges_ }

    /// Number of distinct counted edges discovered so far (through
    /// EvaluateNewEdges).
    #[inline]
    pub unsafe fn found_edges(this: *const Self) -> u32 { (*this).found_edges_ }

    #[inline]
    pub unsafe fn counters_mode(this: *const Self) -> bool { (*this).counters_mode_ }

    #[inline]
    pub unsafe fn regions(this: *const Self) -> *const vector_Region { &raw const (*this).regions_ }

    /// The watched edges, sorted. Watched edge j has the bucket features
    /// bucket_base() + kBuckets * j + b, for b in [0, kBuckets).
    #[inline]
    pub unsafe fn watched(this: *const Self) -> *const vector_BigO { &raw const (*this).watched_ }

    #[inline]
    pub unsafe fn bucket_base(this: *const Self) -> u32 { (*this).real_edges_.wrapping_add(1) }

    /// Raw access to the feature bitmap (bitmap_size() bytes, a multiple of 8),
    /// for coverage bookkeeping shared between several targets (see
    /// engine/shared_coverage.h).
    #[inline]
    pub unsafe fn bitmap(this: *const Self) -> *const u8 { Self::bits(this) }

    #[inline]
    pub unsafe fn bitmap_size(this: *const Self) -> u32 { (*this).bitmap_size_ }

    /// The data (bits or counters) starts after the header.
    #[inline]
    pub unsafe fn shm_edges(this: *mut Self) -> *mut u8 { (*this).shmem_.offset(kHeaderSize as isize) }

    #[inline]
    pub unsafe fn shm_edges_const(this: *const Self) -> *const u8 { (*this).shmem_.offset(kHeaderSize as isize) }

    #[inline]
    pub unsafe fn shm_counters_const(this: *const Self) -> *const u8 { (*this).shmem_.offset(kHeaderSize as isize) }

    #[inline]
    pub unsafe fn shm_counters(this: *mut Self) -> *mut u8 { (*this).shmem_.offset(kHeaderSize as isize) }

    /// The bitmap that the evaluation methods read.
    #[inline]
    pub unsafe fn bits(this: *const Self) -> *const u8 {
        if (*this).counters_mode_ {
            vector_JsType::data_const(&raw const (*this).derived_)
        } else {
            Self::shm_edges_const(this)
        }
    }
}

/// Runs of consecutive watched edges: the first edge, the index of this edge
/// in watched_, and the length.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMap_WatchRun {
    pub edge: u32,
    pub index: u32,
    pub length: u32,
}
