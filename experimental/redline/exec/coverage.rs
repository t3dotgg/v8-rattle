// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/coverage.cc, experimental/redline/exec/coverage.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::unique_ptr_CoverageMap;
use crate::experimental::redline::copies::lib::__vector::vector::{vector_Region, vector_WatchRun};
use crate::experimental::redline::d8::cov::{
    BitsPerEdge, Header, MaxEdges, Region, RegionKind, kHeaderSize, kMagic, kMaxBuildIdSize, kMaxRegions, kShmSize,
    kVersion, mode, region_kind,
};
use crate::imports::{__errno_location, close, ftruncate, getpid, mmap, munmap, shm_open, shm_unlink, strerror};
use crate::lib::__algorithm::fill::fill___wrap_iter_u8_ptr_i32;
use crate::lib::__algorithm::sort::sort___wrap_iter_u32_ptr;
use crate::lib::__algorithm::unique::unique___wrap_iter_u32_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::string_fortified::{memcpy, memset};
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_u32_ptr;
use crate::src::copies::lib::__vector::vector::{vector_u32, vector_u8};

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

// Bit b of the result is set if byte b of `word` (little-endian) is not zero.
#[inline]
pub unsafe fn NonZeroBytes(word: usize) -> u8 {
    let kLow7: usize = 0x7f7f7f7f7f7f7f7f;
    // The high bit of each byte: set if the byte is not zero.
    let high: usize = ((word & kLow7).wrapping_add(kLow7) | word) & !kLow7;
    // Moves the 8 high bits into the top byte, in byte order.
    (((high >> 7) as u64).wrapping_mul(0x0102040810204080) >> 56) as u8
}

impl CoverageMap {
    // static
    pub unsafe fn Create(id: i32, error: *mut string) -> unique_ptr_CoverageMap {
        let mut name = rt::room!(string);
        StringPrintf(&raw mut name, c"/shm_id_%d_%d".as_ptr(), rt::va!(getpid(), id));
        let _name = rt::guard(&raw mut name);
        shm_unlink(string::c_str(&raw const name));
        let fd = shm_open(string::c_str(&raw const name), 2 | 0o100 | 0o200 | 0o2000000, (0o400i32 | 0o200) as u32);
        if fd < 0 {
            {
                rt::temp!(t_1, string);
                StringPrintf(
                    t_1.p(),
                    c"shm_open(%s) failed: %s".as_ptr(),
                    rt::va!(string::c_str(&raw const name), strerror(*__errno_location())),
                );
                string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
            };
            return unique_ptr_CoverageMap::new_default_delete_CoverageMap_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if ftruncate(fd, Self::kShmSize as isize) != 0 {
            {
                rt::temp!(t_2, string);
                StringPrintf(
                    t_2.p(),
                    c"ftruncate(%s) failed: %s".as_ptr(),
                    rt::va!(string::c_str(&raw const name), strerror(*__errno_location())),
                );
                string::__Cr_op_assign_string_ref_7549b(error, t_2.live())
            };
            close(fd);
            shm_unlink(string::c_str(&raw const name));
            return unique_ptr_CoverageMap::new_default_delete_CoverageMap_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let mapping = mmap(std::ptr::null_mut::<rt::c_void>(), Self::kShmSize, 1 | 2, 1, fd, 0);
        close(fd);
        if mapping == usize::MAX as *mut rt::c_void {
            {
                rt::temp!(t_3, string);
                StringPrintf(
                    t_3.p(),
                    c"mmap(%s) failed: %s".as_ptr(),
                    rt::va!(string::c_str(&raw const name), strerror(*__errno_location())),
                );
                string::__Cr_op_assign_string_ref_7549b(error, t_3.live())
            };
            shm_unlink(string::c_str(&raw const name));
            return unique_ptr_CoverageMap::new_default_delete_CoverageMap_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        memset(mapping, 0, Self::kShmSize);
        {
            rt::temp!(t_5, string);
            let p_4 = rt::operator_new(size_of::<Self>()) as *mut Self;
            string::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const name);
            Self::ctor(p_4, id, t_5.live(), mapping);
            unique_ptr_CoverageMap::new_default_delete_CoverageMap_0_CoverageMap_ptr(p_4)
        }
    }

    pub unsafe fn ctor(this: *mut Self, id: i32, shm_name: *mut string, mapping: *mut rt::c_void) {
        (*this).id_ = id;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).shm_name_, shm_name);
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
            build_id: [0; 32],
            regions: [Region { kind: 0, first: 0, count: 0 }; 8],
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
        (*this).watched_ = vector_u32::new();
        (*this).watch_runs_ = vector_WatchRun::new();
        (*this).derived_ = vector_u8::new();
        (*this).virgin_bits_ = vector_u8::new();
        (*this).crash_bits_ = vector_u8::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        munmap((*this).shmem_ as *mut rt::c_void, Self::kShmSize);
        shm_unlink(string::c_str(&raw const (*this).shm_name_));
        vector_u8::dtor(&raw mut (*this).crash_bits_);
        vector_u8::dtor(&raw mut (*this).virgin_bits_);
        vector_u8::dtor(&raw mut (*this).derived_);
        vector_WatchRun::dtor(&raw mut (*this).watch_runs_);
        vector_u32::dtor(&raw mut (*this).watched_);
        vector_Region::dtor(&raw mut (*this).regions_);
        CoverageMap_Watch::dtor(&raw mut (*this).watch_);
        string::dtor(&raw mut (*this).shm_name_);
    }

    // static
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

// Checks the header that the target wrote. Returns an empty string if it is
// valid, else the reason.
pub unsafe fn CheckHeader(ret: *mut string, header: *const Header) {
    if (*header).magic != kMagic {
        string::ctor_0(ret, c"The target did not write the coverage header of Redline; is it built with v8_redline=true and coverage instrumentation (sanitizer_coverage_flags)?".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    if (*header).version != kVersion {
        StringPrintf(ret, c"The target writes version %u of the coverage header, but Redline reads version %u; rebuild Redline or the target".as_ptr(), rt::va!((*header).version, kVersion));
        return;
    }
    let mode = (*header).mode;
    if mode != mode::kTracePcGuard && mode != mode::kInlineBoolFlag && mode != mode::kInline8bitCounters {
        string::ctor_0(
            ret,
            c"The target has no coverage instrumentation (sanitizer_coverage_flags)".as_ptr(),
            rt::zeroed!(allocator_i8),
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
        string::ctor_0(ret, c"The target wrote an invalid coverage header".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    // The regions follow each other, from edge 1 to the last edge.
    let mut next: u32 = 1;
    let mut i: u32 = 0;
    while i < (*header).num_regions {
        let region: *const Region = (&raw const (*header).regions as *const Region).offset(i as isize);
        if (*region).kind < region_kind::kCode
            || (*region).kind > region_kind::kOptimized
            || (*region).first != next
            || (*region).count > (*header).num_edges.wrapping_sub(next).wrapping_add(1)
        {
            string::ctor_0(ret, c"The target wrote an invalid coverage region".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        next = next.wrapping_add((*region).count);
        i = i.wrapping_add(1);
    }
    if next != (*header).num_edges.wrapping_add(1) {
        string::ctor_0(
            ret,
            c"The coverage regions of the target do not hold all edges".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        return;
    }
    string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
}

impl CoverageMap {
    pub unsafe fn FinishInitialization(this: *mut Self, error: *mut string) -> bool {
        rt::large!(header, Header);
        memcpy(header as *mut rt::c_void, (*this).shmem_ as *const rt::c_void, size_of::<Header>());
        let mut problem = rt::room!(string);
        CheckHeader(&raw mut problem, header);
        let _problem = rt::guard(&raw mut problem);
        if !string::empty(&raw const problem) {
            string::__Cr_op_assign_string_ref_d0e05(error, &raw const problem);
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
                    rt::temp!(t_1, string);
                    StringPrintf(
                        t_1.p(),
                        c"The target changed its coverage header (%u -> %u edges); mixing binaries?".as_ptr(),
                        rt::va!((*this).real_edges_, (*header).num_edges),
                    );
                    string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
                };
                return false;
            }
            return true;
        }
        (*this).header_ = *header;
        let real_edges = (*header).num_edges;
        let counters: bool = (*header).bits_per_edge == 8;
        vector_Region::clear(&raw mut (*this).regions_);
        let mut i: u32 = 0;
        while i < (*header).num_regions {
            vector_Region::push_back(
                &raw mut (*this).regions_,
                &mut CoverageMap_Region {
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
        vector_u32::clear(&raw mut (*this).watched_);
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
                        vector_u32::__Cr_push_back_u32_ref_6578c(
                            &raw mut (*this).watched_,
                            &mut (*region).first.wrapping_add(i),
                        );
                        i = i.wrapping_add(1);
                    }
                }
            }
            for edge in rt::values(
                vector_u32::begin(&raw mut (*this).watch_.edges).__i_,
                vector_u32::end(&raw mut (*this).watch_.edges).__i_,
            ) {
                if edge != 0 && edge <= real_edges {
                    vector_u32::__Cr_push_back_u32_ref_333f9(&raw mut (*this).watched_, &raw const edge);
                }
            }
            sort___wrap_iter_u32_ptr(
                vector_u32::begin(&raw mut (*this).watched_),
                vector_u32::end(&raw mut (*this).watched_),
            );
            vector_u32::erase(
                &raw mut (*this).watched_,
                __wrap_iter_const_u32_ptr::new_u32_ptr_0(unique___wrap_iter_u32_ptr(
                    vector_u32::begin(&raw mut (*this).watched_),
                    vector_u32::end(&raw mut (*this).watched_),
                )),
                __wrap_iter_const_u32_ptr::new_u32_ptr_0(vector_u32::end(&raw mut (*this).watched_)),
            );
            // Runs of consecutive watched edges, for Refresh().
            vector_WatchRun::clear(&raw mut (*this).watch_runs_);
            let mut j: u32 = 0;
            while (j as usize) < vector_u32::size(&raw const (*this).watched_) {
                if !vector_WatchRun::empty(&raw const (*this).watch_runs_)
                    && (*vector_WatchRun::back(&raw mut (*this).watch_runs_))
                        .edge
                        .wrapping_add((*vector_WatchRun::back(&raw mut (*this).watch_runs_)).length)
                        == *vector_u32::op_index(&raw mut (*this).watched_, j as usize)
                {
                    let p_2 = &raw mut (*vector_WatchRun::back(&raw mut (*this).watch_runs_)).length;
                    *p_2 = (*p_2).wrapping_add(1);
                } else {
                    vector_WatchRun::push_back(
                        &raw mut (*this).watch_runs_,
                        &mut CoverageMap_WatchRun {
                            edge: *vector_u32::op_index(&raw mut (*this).watched_, j as usize),
                            index: j,
                            length: 1,
                        },
                    );
                }
                j = j.wrapping_add(1);
            }
        } else if !vector_u32::empty(&raw const (*this).watch_.edges) {
            string::op_assign_i8_ptr(error, c"Watched edges need a d8 with coverage counters (sanitizer_coverage_flags=\"inline-8bit-counters,pc-table\")".as_ptr());
            return false;
        }
        let features: usize = (real_edges as usize)
            .wrapping_add((Self::kBuckets as usize).wrapping_mul(vector_u32::size(&raw const (*this).watched_)));
        if features >= 1 << 31 {
            string::op_assign_i8_ptr(error, c"Too many watched edges".as_ptr());
            return false;
        }
        (*this).num_edges_ = features as u32;
        let round_up = CoverageMap_FinishInitialization_Lambda { _empty: 0 };
        (*this).bitmap_size_ =
            CoverageMap_FinishInitialization_Lambda::call(&raw const round_up, (*this).num_edges_.wrapping_add(1));
        (*this).edge_bitmap_size_ =
            CoverageMap_FinishInitialization_Lambda::call(&raw const round_up, (*this).real_edges_.wrapping_add(1));
        vector_u8::assign(
            &raw mut (*this).derived_,
            if (*this).counters_mode_ { (*this).bitmap_size_ } else { 0u32 } as usize,
            &0,
        );
        vector_u8::assign(&raw mut (*this).virgin_bits_, (*this).bitmap_size_ as usize, &0xff);
        vector_u8::assign(&raw mut (*this).crash_bits_, (*this).bitmap_size_ as usize, &0xff);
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
        let bytes: u32 = bits_needed.wrapping_add(7) / 8;
        // A multiple of 8 bytes, so that the scans can use 64-bit words.
        bytes.wrapping_add(7).wrapping_sub(bytes.wrapping_sub(1) % 8)
    }
}

impl CoverageMap {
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

    pub unsafe fn build_id(ret: *mut string, this: *const Self) {
        string::ctor(ret);
        let _hex = rt::guard(ret);
        let mut i: u32 = 0;
        while i < (*this).header_.build_id_size {
            {
                rt::temp!(t_1, string);
                StringPrintf(
                    t_1.p(),
                    c"%02x".as_ptr(),
                    rt::va!(*(&raw const (*this).header_.build_id as *const u8).offset(i as isize) as i32),
                );
                string::op_add_assign_string_ref(ret, t_1.live())
            };
            i = i.wrapping_add(1);
        }
        _hex.forget();
    }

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

    pub unsafe fn EdgeOf(this: *const Self, feature: u32) -> u32 {
        if feature <= (*this).real_edges_ {
            return feature;
        }
        let j: u32 = feature.wrapping_sub(Self::bucket_base(this)) / Self::kBuckets;
        if (j as usize) < vector_u32::size(&raw const (*this).watched_) {
            *vector_u32::op_index_const(&raw const (*this).watched_, j as usize)
        } else {
            0
        }
    }

    pub unsafe fn ClearBitmap(this: *mut Self) {
        if (*this).bitmap_size_ == 0 {
            return;
        }
        if (*this).counters_mode_ {
            memset(Self::shm_counters(this) as *mut rt::c_void, 0, ((*this).real_edges_ as usize).wrapping_add(1));
            memset(
                vector_u8::data(&raw mut (*this).derived_) as *mut rt::c_void,
                0,
                vector_u8::size(&raw const (*this).derived_),
            );
        } else {
            memset(Self::shm_edges(this) as *mut rt::c_void, 0, (*this).bitmap_size_ as usize);
        }
    }

    pub unsafe fn Refresh(this: *mut Self) {
        if !(*this).counters_mode_ {
            return;
        }
        let out = vector_u8::data(&raw mut (*this).derived_);
        let counters = Self::shm_counters(this) as *const u8;
        // Hit bits: counter i maps to bit i, so byte k of the bitmap holds the
        // counters 8k to 8k+7. cov::MaxEdges() leaves room for the last word.
        // NonZeroBytes() makes the 8 bits of a byte at once.
        let words: u32 = ((*this).real_edges_ / 8).wrapping_add(1);
        for k in 0..words {
            let word: usize = (counters.add((k as usize).wrapping_mul(8)) as *const usize).read_unaligned();
            *out.offset(k as isize) = if word == 0 { 0i32 } else { NonZeroBytes(word) as i32 } as u8;
        }
        memset(
            out.offset(words as isize) as *mut rt::c_void,
            0,
            vector_u8::size(&raw const (*this).derived_).wrapping_sub(words as usize),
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
            let run_counters: *const u8 = counters.offset((*run).edge as isize);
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

    pub unsafe fn HitCount(this: *const Self, edge: u32) -> u32 {
        if edge == 0 || edge > (*this).real_edges_ {
            return 0;
        }
        if (*this).counters_mode_ {
            return *Self::shm_counters_const(this).offset(edge as isize) as u32;
        }
        (if GetBit(Self::shm_edges_const(this), edge) { 1i32 } else { 0i32 }) as u32
    }

    pub unsafe fn ScanNewEdges(this: *mut Self, virgin_bits: *mut u8, size_bytes: u32, out: *mut vector_u32) -> u32 {
        let mut count: u32 = 0;
        let edges = Self::bits(this);
        let mut offset: u32 = 0;
        while offset < size_bytes {
            'next: {
                let current: usize = (edges.offset(offset as isize) as *const usize).read_unaligned();
                let virgin: usize = (virgin_bits.offset(offset as isize) as *const usize).read_unaligned();
                let mut fresh: usize = current & virgin;
                if fresh == 0 {
                    break 'next;
                }
                while fresh != 0 {
                    let bit = rt::ctzll(fresh as u64) as u32;
                    let index: u32 = offset.wrapping_mul(8).wrapping_add(bit);
                    ClearBit(virgin_bits, index);
                    if !out.is_null() {
                        vector_u32::__Cr_push_back_u32_ref_333f9(out, &raw const index);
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

    pub unsafe fn EvaluateNewEdges(ret: *mut vector_u32, this: *mut Self) {
        *ret = vector_u32::new();
        let _new_edges = rt::guard(ret);
        if (*this).bitmap_size_ == 0 {
            _new_edges.forget();
            return;
        }
        let v_1 = Self::ScanNewEdges(this, vector_u8::data(&raw mut (*this).virgin_bits_), (*this).bitmap_size_, ret);
        (*this).found_edges_ = (*this).found_edges_.wrapping_add(v_1);
        _new_edges.forget();
    }

    pub unsafe fn EvaluateCrash(this: *mut Self) -> bool {
        if (*this).bitmap_size_ == 0 {
            return false;
        }
        let mut fresh = vector_u32::new();
        let _fresh = rt::guard(&raw mut fresh);
        Self::ScanNewEdges(
            this,
            vector_u8::data(&raw mut (*this).crash_bits_),
            (*this).edge_bitmap_size_,
            &raw mut fresh,
        );
        !vector_u32::empty(&raw const fresh)
    }

    pub unsafe fn AllEdgesSet(this: *const Self, edges: *const vector_u32) -> bool {
        for index in rt::values(vector_u32::begin_const(edges).__i_, vector_u32::end_const(edges).__i_) {
            if index == 0 || index > (*this).num_edges_ || !GetBit(Self::bits(this), index) {
                return false;
            }
        }
        true
    }

    pub unsafe fn MissingEdges(ret: *mut vector_u32, this: *const Self, edges: *const vector_u32) {
        *ret = vector_u32::new();
        let _missing = rt::guard(ret);
        for index in rt::values(vector_u32::begin_const(edges).__i_, vector_u32::end_const(edges).__i_) {
            if index == 0 || index > (*this).num_edges_ || !GetBit(Self::bits(this), index) {
                vector_u32::__Cr_push_back_u32_ref_333f9(ret, &raw const index);
            }
        }
        _missing.forget();
    }

    pub unsafe fn CurrentEdges(ret: *mut vector_u32, this: *const Self) {
        *ret = vector_u32::new();
        let _result = rt::guard(ret);
        let edges = Self::bits(this);
        let mut offset: u32 = 0;
        while offset < (*this).bitmap_size_ {
            let mut current: usize = (edges.offset(offset as isize) as *const usize).read_unaligned();
            while current != 0 {
                let bit = rt::ctzll(current as u64) as u32;
                let index: u32 = offset.wrapping_mul(8).wrapping_add(bit);
                if index != 0 && index <= (*this).num_edges_ {
                    vector_u32::__Cr_push_back_u32_ref_333f9(ret, &raw const index);
                }
                current &= current.wrapping_sub(1);
            }
            offset = offset.wrapping_add(8);
        }
        _result.forget();
    }

    pub unsafe fn CountCurrentEdges(this: *const Self) -> u32 {
        let mut count: u32 = 0;
        let edges = Self::bits(this);
        let full_bytes: u32 = (*this).counted_edges_.wrapping_add(1) / 8;
        let mut offset: u32 = 0;
        while offset.wrapping_add(8) <= full_bytes {
            let current: usize = (edges.offset(offset as isize) as *const usize).read_unaligned();
            count = count.wrapping_add(rt::popcountll(current as u64) as u32);
            offset = offset.wrapping_add(8);
        }
        let mut index: u32 = offset.wrapping_mul(8);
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

    pub unsafe fn ForgetEdges(this: *mut Self, edges: *const vector_u32) {
        for index in rt::values(vector_u32::begin_const(edges).__i_, vector_u32::end_const(edges).__i_) {
            if index == 0 || index > (*this).num_edges_ {
                continue;
            }
            if !GetBit(vector_u8::data(&raw mut (*this).virgin_bits_), index) {
                SetBit(vector_u8::data(&raw mut (*this).virgin_bits_), index);
                if index <= (*this).counted_edges_ {
                    (*this).found_edges_ = (*this).found_edges_.wrapping_sub(1);
                }
            }
        }
    }

    pub unsafe fn MarkSeen(this: *mut Self, edges: *const vector_u32) {
        for index in rt::values(vector_u32::begin_const(edges).__i_, vector_u32::end_const(edges).__i_) {
            if index == 0 || index > (*this).num_edges_ {
                continue;
            }
            if GetBit(vector_u8::data(&raw mut (*this).virgin_bits_), index) {
                ClearBit(vector_u8::data(&raw mut (*this).virgin_bits_), index);
                if index <= (*this).counted_edges_ {
                    (*this).found_edges_ = (*this).found_edges_.wrapping_add(1);
                }
            }
        }
    }

    pub unsafe fn ResetState(this: *mut Self) {
        if (*this).bitmap_size_ == 0 {
            return;
        }
        fill___wrap_iter_u8_ptr_i32(
            vector_u8::begin(&raw mut (*this).virgin_bits_),
            vector_u8::end(&raw mut (*this).virgin_bits_),
            &0xff,
        );
        fill___wrap_iter_u8_ptr_i32(
            vector_u8::begin(&raw mut (*this).crash_bits_),
            vector_u8::end(&raw mut (*this).crash_bits_),
            &0xff,
        );
        ClearBit(vector_u8::data(&raw mut (*this).virgin_bits_), 0);
        ClearBit(vector_u8::data(&raw mut (*this).crash_bits_), 0);
        let mut index: u32 = (*this).num_edges_.wrapping_add(1);
        while index < (*this).bitmap_size_.wrapping_mul(8) {
            ClearBit(vector_u8::data(&raw mut (*this).virgin_bits_), index);
            ClearBit(vector_u8::data(&raw mut (*this).crash_bits_), index);
            index = index.wrapping_add(1);
        }
        // Crash deduplication counts only the edges. In the counters layout, the
        // first bucket features are in the last 8 bytes of the edges.
        let mut index: u32 = (*this).real_edges_.wrapping_add(1);
        while index < (*this).edge_bitmap_size_.wrapping_mul(8) {
            ClearBit(vector_u8::data(&raw mut (*this).crash_bits_), index);
            index = index.wrapping_add(1);
        }
        (*this).found_edges_ = 0;
    }
}

// The edge coverage shared with one target process, plus the bookkeeping of
// which features have been seen so far ("virgin bits").
//
// The layout is that of experimental/redline/d8/cov.h: a POSIX shared memory
// object named "shm_id_<pid>_<id>". The target writes a header at startup:
// the mode, the number of edges, the regions and the build ID. The regions
// are the code edges, the builtins blocks and the optimized code features.
// One bit per edge follows (trace-pc-guard and inline-bool-flag), or one
// byte per edge (inline-8bit-counters, the counters layout). A byte holds the
// number of times the edge ran.
//
// Edge indices start at 1. Index 0 is never reported. The parent must clear
// the shared memory before each execution and read it afterwards.
//
// In the counters layout, this class builds a derived bitmap after each
// execution (Refresh()). It has one bit per edge (the edge ran) plus eight
// bucket bits for each watched edge (AFL's hit count buckets, see Bucket()).
// A bucket bit is a "feature" like an edge: it can be new, and the corpus
// can weigh it. All evaluation methods work on features, so the rest of
// Redline sees one bitmap in both layouts.
//
// Not thread-safe. One instance per ReprlChild.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMap {
    pub id_: i32,
    pub shm_name_: string,
    pub shmem_: *mut u8,
    pub header_: Header,
    pub watch_: CoverageMap_Watch,
    pub counters_mode_: bool,
    pub real_edges_: u32,
    pub counted_edges_: u32,
    pub num_edges_: u32,
    pub bitmap_size_: u32,
    pub edge_bitmap_size_: u32,
    pub found_edges_: u32,
    pub regions_: vector_Region,
    pub watched_: vector_u32,
    pub watch_runs_: vector_WatchRun,
    pub derived_: vector_u8,
    pub virgin_bits_: vector_u8,
    pub crash_bits_: vector_u8,
}

impl CoverageMap {
    // The size of the shared memory. The target maps the size that it gets.
    pub const kShmSize: usize = kShmSize as usize;

    // Buckets per watched edge.
    pub const kBuckets: u32 = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMap_Region {
    pub kind: RegionKind,
    pub first: u32,
    pub count: u32,
}

// What a feature index stands for.
pub type CoverageMap_FeatureKind = i32;
pub mod coverage_map_feature_kind {
    pub const kNone: i32 = 0;
    pub const kCode: i32 = 1;
    pub const kBuiltins: i32 = 2;
    pub const kOptimized: i32 = 3;
    pub const kBucket: i32 = 4;
}

// The edges to watch with hit count buckets (counters layout only).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMap_Watch {
    pub edges: vector_u32,
    pub optimized: bool,
}

impl rt::Destroy for CoverageMap_Watch {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageMap_Watch) { CoverageMap_Watch::dtor(this) }
}

impl CoverageMap_Watch {
    #[inline]
    pub unsafe fn new() -> Self { Self { edges: vector_u32::new(), optimized: true } }

    #[inline]
    pub unsafe fn new_Watch_ref(p1: *mut Self) -> Self {
        Self { edges: vector_u32::new_vector_u32_ref(&raw mut (*p1).edges), optimized: (*p1).optimized }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_u32::ctor_vector_u32_ref(&raw mut (*this).edges, &raw const (*p1).edges);
        (*this).optimized = (*p1).optimized;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_u32::__Cr_op_assign_vector_u32_ref_1d971(&raw mut (*this).edges, &raw mut (*p1).edges);
        (*this).optimized = (*p1).optimized;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_u32::dtor(&raw mut (*this).edges); }
}

impl CoverageMap {
    // Value for the SHM_ID environment variable of the target.
    #[inline]
    pub unsafe fn shm_name(this: *const Self) -> *const string { &raw const (*this).shm_name_ }

    // Sets the edges to watch. Call before FinishInitialization().
    #[inline]
    pub unsafe fn SetWatch(this: *mut Self, watch: *mut CoverageMap_Watch) {
        CoverageMap_Watch::op_assign(&raw mut (*this).watch_, watch);
    }

    // Size of the feature index space: the edges, plus the bucket features in
    // the counters layout. Valid feature indices are 1..num_edges().
    #[inline]
    pub unsafe fn num_edges(this: *const Self) -> u32 { (*this).num_edges_ }

    // Number of instrumented edges reported by the target.
    #[inline]
    pub unsafe fn real_edges(this: *const Self) -> u32 { (*this).real_edges_ }

    // The header that the target wrote (valid after FinishInitialization()).
    #[inline]
    pub unsafe fn header(this: *const Self) -> *const Header { &raw const (*this).header_ }

    // The edges that count for coverage_fraction(): all edges except the
    // optimized code region (indices 1..counted_edges()).
    #[inline]
    pub unsafe fn counted_edges(this: *const Self) -> u32 { (*this).counted_edges_ }

    // Number of distinct counted edges discovered so far (through
    // EvaluateNewEdges).
    #[inline]
    pub unsafe fn found_edges(this: *const Self) -> u32 { (*this).found_edges_ }

    #[inline]
    pub unsafe fn counters_mode(this: *const Self) -> bool { (*this).counters_mode_ }

    #[inline]
    pub unsafe fn regions(this: *const Self) -> *const vector_Region { &raw const (*this).regions_ }

    // The watched edges, sorted. Watched edge j has the bucket features
    // bucket_base() + kBuckets * j + b, for b in [0, kBuckets).
    #[inline]
    pub unsafe fn watched(this: *const Self) -> *const vector_u32 { &raw const (*this).watched_ }

    #[inline]
    pub unsafe fn bucket_base(this: *const Self) -> u32 { (*this).real_edges_.wrapping_add(1) }

    // Raw access to the feature bitmap (bitmap_size() bytes, a multiple of 8),
    // for coverage bookkeeping shared between several targets (see
    // engine/shared_coverage.h).
    #[inline]
    pub unsafe fn bitmap(this: *const Self) -> *const u8 { Self::bits(this) }

    #[inline]
    pub unsafe fn bitmap_size(this: *const Self) -> u32 { (*this).bitmap_size_ }

    // The data (bits or counters) starts after the header.
    #[inline]
    pub unsafe fn shm_edges(this: *mut Self) -> *mut u8 { (*this).shmem_.offset(kHeaderSize as isize) }

    #[inline]
    pub unsafe fn shm_edges_const(this: *const Self) -> *const u8 { (*this).shmem_.offset(kHeaderSize as isize) }

    #[inline]
    pub unsafe fn shm_counters_const(this: *const Self) -> *const u8 { (*this).shmem_.offset(kHeaderSize as isize) }

    #[inline]
    pub unsafe fn shm_counters(this: *mut Self) -> *mut u8 { (*this).shmem_.offset(kHeaderSize as isize) }

    // The bitmap that the evaluation methods read.
    #[inline]
    pub unsafe fn bits(this: *const Self) -> *const u8 {
        if (*this).counters_mode_ {
            vector_u8::data_const(&raw const (*this).derived_)
        } else {
            Self::shm_edges_const(this)
        }
    }
}

// Runs of consecutive watched edges: the first edge, the index of this edge
// in watched_, and the length.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageMap_WatchRun {
    pub edge: u32,
    pub index: u32,
    pub length: u32,
}
