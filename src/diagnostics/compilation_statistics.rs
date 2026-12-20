// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/compilation-statistics.cc, src/diagnostics/compilation-statistics.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::sstream::stringstream;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::__utility::pair::{
    make_pair_string_ref_OrderedStats_ref, make_pair_string_ref_PhaseStats_ref, pair_string_OrderedStats,
    pair_string_PhaseStats,
};
use crate::src::copies::lib::__vector::vector::{vector_87f0, vector_e9c6};
use crate::src::copies::lib::map::{
    __map_const_iterator_2e1c, __map_const_iterator_c9b9, __map_iterator_c606, __map_iterator_ef54,
    map_string_OrderedStats, map_string_PhaseStats, op_eq___map_iterator_c606_ref, op_eq___map_iterator_ef54_ref,
    op_ne___map_iterator_c606_ref, op_ne___map_iterator_ef54_ref,
};

impl CompilationStatistics {
    pub unsafe fn RecordPhaseStats(
        this: *mut Self,
        phase_kind_name: *const i8,
        phase_name: *const i8,
        stats: *const CompilationStatistics_BasicStats,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).access_mutex_));
        let mut phase_name_str = rt::room!(string);
        string::ctor_0(&raw mut phase_name_str, phase_name, rt::zeroed!(allocator_i8));
        let _phase_name_str = rt::guard(&raw mut phase_name_str);
        let mut it = map_string_PhaseStats::find(&raw mut (*this).phase_map_, &raw const phase_name_str);
        if op_eq___map_iterator_c606_ref(it, map_string_PhaseStats::end(&raw mut (*this).phase_map_)) {
            let mut phase_stats = rt::room!(CompilationStatistics_PhaseStats);
            CompilationStatistics_PhaseStats::ctor_usize(
                &raw mut phase_stats,
                map_string_PhaseStats::size(&raw const (*this).phase_map_),
                phase_kind_name,
            );
            let _phase_stats = rt::guard(&raw mut phase_stats);
            {
                rt::temp!(t_1, pair_string_PhaseStats);
                make_pair_string_ref_PhaseStats_ref(t_1.p(), &raw mut phase_name_str, &raw mut phase_stats);
                it = map_string_PhaseStats::insert_pair_string_PhaseStats_0(&raw mut (*this).phase_map_, t_1.live())
                    .first;
            }
        }
        CompilationStatistics_BasicStats::Accumulate(
            &raw mut (*__map_iterator_c606::op_arrow(&raw const it)).second.base.base,
            stats,
        );
    }

    pub unsafe fn RecordPhaseKindStats(
        this: *mut Self,
        phase_kind_name: *const i8,
        stats: *const CompilationStatistics_BasicStats,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).access_mutex_));
        let mut phase_kind_name_str = rt::room!(string);
        string::ctor_0(&raw mut phase_kind_name_str, phase_kind_name, rt::zeroed!(allocator_i8));
        let _phase_kind_name_str = rt::guard(&raw mut phase_kind_name_str);
        let mut it = map_string_OrderedStats::find(&raw mut (*this).phase_kind_map_, &raw const phase_kind_name_str);
        if op_eq___map_iterator_ef54_ref(it, map_string_OrderedStats::end(&raw mut (*this).phase_kind_map_)) {
            let mut phase_kind_stats = rt::room!(CompilationStatistics_OrderedStats);
            CompilationStatistics_OrderedStats::ctor(
                &raw mut phase_kind_stats,
                map_string_OrderedStats::size(&raw const (*this).phase_kind_map_),
            );
            let _phase_kind_stats = rt::guard(&raw mut phase_kind_stats);
            {
                rt::temp!(t_1, pair_string_OrderedStats);
                make_pair_string_ref_OrderedStats_ref(t_1.p(), &raw mut phase_kind_name_str, &raw mut phase_kind_stats);
                it = map_string_OrderedStats::insert_pair_string_OrderedStats_0(
                    &raw mut (*this).phase_kind_map_,
                    t_1.live(),
                )
                .first;
            }
        }
        CompilationStatistics_BasicStats::Accumulate(
            &raw mut (*__map_iterator_ef54::op_arrow(&raw const it)).second.base,
            stats,
        );
    }

    pub unsafe fn RecordTotalStats(this: *mut Self, stats: *const CompilationStatistics_BasicStats) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).access_mutex_));
        CompilationStatistics_BasicStats::Accumulate(&raw mut (*this).total_stats_.base, stats);
        (*this).total_stats_.count_ = (*this).total_stats_.count_.wrapping_add(1);
    }
}

impl CompilationStatistics_BasicStats {
    pub unsafe fn Accumulate(this: *mut Self, stats: *const Self) {
        TimeDelta::op_add_assign(&raw mut (*this).delta_, (*stats).delta_);
        (*this).total_allocated_bytes_ = (*this).total_allocated_bytes_.wrapping_add((*stats).total_allocated_bytes_);
        if (*stats).absolute_max_allocated_bytes_ > (*this).absolute_max_allocated_bytes_ {
            (*this).absolute_max_allocated_bytes_ = (*stats).absolute_max_allocated_bytes_;
            (*this).max_allocated_bytes_ = (*stats).max_allocated_bytes_;
            string::__Cr_op_assign_string_ref_d0e05(
                &raw mut (*this).function_name_,
                &raw const (*stats).function_name_,
            );
        }
        (*this).input_graph_size_ = (*this).input_graph_size_.wrapping_add((*stats).input_graph_size_);
        (*this).output_graph_size_ = (*this).output_graph_size_.wrapping_add((*stats).output_graph_size_);
    }

    pub unsafe fn AsJSON(ret: *mut string, this: *mut Self) {
        rt::large!(stream, stringstream);
        stringstream::ctor(stream);
        let _stream = rt::guard(stream);
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c"{".as_ptr()), c"\"".as_ptr()), c"function_name".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), c"\"".as_ptr()), &raw const (*this).function_name_), c"\"".as_ptr()), c",\"".as_ptr()), c"total_allocated_bytes".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), (*this).total_allocated_bytes_), c",\"".as_ptr()), c"max_allocated_bytes".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), (*this).max_allocated_bytes_), c",\"".as_ptr()), c"absolute_max_allocated_bytes".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), (*this).absolute_max_allocated_bytes_), c"}".as_ptr());
        stringstream::str__const(ret, stream);
    }
}

pub unsafe fn WriteLine(
    os: *mut ostream,
    machine_format: bool,
    name: *const i8,
    compiler: *const i8,
    stats: *const CompilationStatistics_BasicStats,
    total_stats: *const CompilationStatistics_BasicStats,
) {
    let kBufferSize: usize = 128;
    rt::large!(buffer, [i8; 128]);
    let ms = TimeDelta::InMillisecondsF(&raw const (*stats).delta_);
    let percent: f64 = (*stats).delta_.PercentOf((*total_stats).delta_);
    let size_percent: f64 =
        (*stats).total_allocated_bytes_.wrapping_mul(100) as f64 / (*total_stats).total_allocated_bytes_ as f64;
    let growth: f64 = (*stats).output_graph_size_ as f64 / (*stats).input_graph_size_ as f64;
    let mops_per_s: f64 = (*stats).output_graph_size_ as f64 / 1000000.0 / (ms / 1000.0);
    if machine_format {
        OS::SNPrintF(
            buffer as *mut i8,
            kBufferSize,
            c"\"%s_%s_time\"=%.3f\n\"%s_%s_space\"=%zu".as_ptr(),
            rt::va!(compiler, name, ms, compiler, name, (*stats).total_allocated_bytes_),
        );
        op_shl_char_traits_i8_i8_ptr(os, buffer as *const i8);
    } else {
        if (*stats).output_graph_size_ != 0 {
            OS::SNPrintF(
                buffer as *mut i8,
                kBufferSize,
                c"%34s %10.3f (%4.1f%%)  %10zu (%4.1f%%) %10zu %10zu   %5.3f %6.2f".as_ptr(),
                rt::va!(
                    name,
                    ms,
                    percent,
                    (*stats).total_allocated_bytes_,
                    size_percent,
                    (*stats).max_allocated_bytes_,
                    (*stats).absolute_max_allocated_bytes_,
                    growth,
                    mops_per_s
                ),
            );
        } else {
            OS::SNPrintF(
                buffer as *mut i8,
                kBufferSize,
                c"%34s %10.3f (%4.1f%%)  %10zu (%4.1f%%) %10zu %10zu               ".as_ptr(),
                rt::va!(
                    name,
                    ms,
                    percent,
                    (*stats).total_allocated_bytes_,
                    size_percent,
                    (*stats).max_allocated_bytes_,
                    (*stats).absolute_max_allocated_bytes_
                ),
            );
        }
        op_shl_char_traits_i8_i8_ptr(os, buffer as *const i8);
        if !string::empty(&raw const (*stats).function_name_) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"  ".as_ptr()),
                string::c_str(&raw const (*stats).function_name_),
            );
        }
        op_shl_char_traits_i8(os, b'\n' as i8);
    }
}

pub unsafe fn WriteFullLine(os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"----------------------------------------------------------------------------------------------------------------------\n".as_ptr());
}

pub unsafe fn WriteHeader(os: *mut ostream, compiler: *const i8) {
    WriteFullLine(os);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(os, setw(24)), compiler),
                    c" phase            Time (ms)   ".as_ptr(),
                ),
                c"                   Space (bytes)            Growth MOps/s Function\n".as_ptr(),
            ),
            c"                                                       ".as_ptr(),
        ),
        c"         Total         Max.     Abs. max.\n".as_ptr(),
    );
    WriteFullLine(os);
}

pub unsafe fn WritePhaseKindBreak(os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"                                   -----------------------------------------------------------------------------------\n".as_ptr());
}

pub unsafe fn op_shl(os: *mut ostream, ps: *const AsPrintableStatistics) -> *mut ostream {
    // phase_kind_map_ and phase_map_ don't get mutated, so store a bunch of
    // pointers into them.
    let s: *mut CompilationStatistics = (*ps).s;
    let _guard = rt::scoped(MutexGuard::new(&raw mut (*s).access_mutex_));
    let mut sorted_phase_kinds = rt::room!(vector_e9c6);
    vector_e9c6::ctor(&raw mut sorted_phase_kinds, map_string_OrderedStats::size(&raw const (*s).phase_kind_map_));
    let _sorted_phase_kinds = rt::guard(&raw mut sorted_phase_kinds);
    let mut it = map_string_OrderedStats::begin(&raw mut (*s).phase_kind_map_);
    while op_ne___map_iterator_ef54_ref(it, map_string_OrderedStats::end(&raw mut (*s).phase_kind_map_)) {
        *vector_e9c6::op_index(
            &raw mut sorted_phase_kinds,
            (*__map_iterator_ef54::op_arrow(&raw const it)).second.insert_order_,
        ) = __map_const_iterator_c9b9::new___map_iterator_ef54(it);
        __map_iterator_ef54::op_inc(&raw mut it);
    }
    let mut sorted_phases = rt::room!(vector_87f0);
    vector_87f0::ctor(&raw mut sorted_phases, map_string_PhaseStats::size(&raw const (*s).phase_map_));
    let _sorted_phases = rt::guard(&raw mut sorted_phases);
    let mut it = map_string_PhaseStats::begin(&raw mut (*s).phase_map_);
    while op_ne___map_iterator_c606_ref(it, map_string_PhaseStats::end(&raw mut (*s).phase_map_)) {
        *vector_87f0::op_index(
            &raw mut sorted_phases,
            (*__map_iterator_c606::op_arrow(&raw const it)).second.base.insert_order_,
        ) = __map_const_iterator_2e1c::new___map_iterator_c606(it);
        __map_iterator_c606::op_inc(&raw mut it);
    }
    if !(*ps).machine_output {
        WriteHeader(os, (*ps).compiler);
    }
    for phase_kind_it in rt::each(
        vector_e9c6::begin(&raw mut sorted_phase_kinds).__i_,
        vector_e9c6::end(&raw mut sorted_phase_kinds).__i_,
    ) {
        let phase_kind_name: *const string = &raw const (*__map_const_iterator_c9b9::op_arrow(phase_kind_it)).first;
        if !(*ps).machine_output {
            for phase_it in
                rt::each(vector_87f0::begin(&raw mut sorted_phases).__i_, vector_87f0::end(&raw mut sorted_phases).__i_)
            {
                let phase_stats: *const CompilationStatistics_PhaseStats =
                    &raw const (*__map_const_iterator_2e1c::op_arrow(phase_it)).second;
                if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    &raw const (*phase_stats).phase_kind_name_,
                    phase_kind_name,
                ) {
                    continue;
                }
                let phase_name: *const string = &raw const (*__map_const_iterator_2e1c::op_arrow(phase_it)).first;
                WriteLine(
                    os,
                    (*ps).machine_output,
                    string::c_str(phase_name),
                    (*ps).compiler,
                    phase_stats as *const CompilationStatistics_BasicStats,
                    &raw const (*s).total_stats_.base,
                );
            }
            WritePhaseKindBreak(os);
        }
        let phase_kind_stats: *const CompilationStatistics_OrderedStats =
            &raw const (*__map_const_iterator_c9b9::op_arrow(phase_kind_it)).second;
        WriteLine(
            os,
            (*ps).machine_output,
            string::c_str(phase_kind_name),
            (*ps).compiler,
            phase_kind_stats as *const CompilationStatistics_BasicStats,
            &raw const (*s).total_stats_.base,
        );
        op_shl_char_traits_i8(os, b'\n' as i8);
    }
    if !(*ps).machine_output {
        WriteFullLine(os);
    }
    WriteLine(
        os,
        (*ps).machine_output,
        c"totals".as_ptr(),
        (*ps).compiler,
        &raw const (*s).total_stats_.base,
        &raw const (*s).total_stats_.base,
    );
    if (*ps).machine_output {
        op_shl_char_traits_i8(os, b'\n' as i8);
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr()), (*ps).compiler),
                c"_totals_count\"=".as_ptr(),
            ),
            (*s).total_stats_.count_,
        );
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsPrintableStatistics {
    pub compiler: *const i8,
    pub s: *mut CompilationStatistics,
    pub machine_output: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStatistics {
    pub total_stats_: CompilationStatistics_TotalStats,
    pub phase_kind_map_: map_string_OrderedStats,
    pub phase_map_: map_string_PhaseStats,
    pub access_mutex_: Mutex,
}

impl CompilationStatistics {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).access_mutex_);
        map_string_PhaseStats::dtor(&raw mut (*this).phase_map_);
        map_string_OrderedStats::dtor(&raw mut (*this).phase_kind_map_);
        CompilationStatistics_TotalStats::dtor(&raw mut (*this).total_stats_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompilationStatistics_TotalStats::ctor(&raw mut (*this).total_stats_);
        map_string_OrderedStats::ctor(&raw mut (*this).phase_kind_map_);
        map_string_PhaseStats::ctor(&raw mut (*this).phase_map_);
        Mutex::ctor(&raw mut (*this).access_mutex_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStatistics_BasicStats {
    pub delta_: TimeDelta,
    pub total_allocated_bytes_: usize,
    pub max_allocated_bytes_: usize,
    pub absolute_max_allocated_bytes_: usize,
    pub input_graph_size_: usize,
    pub output_graph_size_: usize,
    pub function_name_: string,
}

impl rt::Destroy for CompilationStatistics_BasicStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationStatistics_BasicStats) { CompilationStatistics_BasicStats::dtor(this) }
}

impl CompilationStatistics_BasicStats {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).delta_ = TimeDelta::new();
        (*this).total_allocated_bytes_ = 0;
        (*this).max_allocated_bytes_ = 0;
        (*this).absolute_max_allocated_bytes_ = 0;
        (*this).input_graph_size_ = 0;
        (*this).output_graph_size_ = 0;
        string::ctor(&raw mut (*this).function_name_);
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicStats_ref_c4265(this: *mut Self, p1: *const Self) {
        (*this).delta_ = (*p1).delta_;
        (*this).total_allocated_bytes_ = (*p1).total_allocated_bytes_;
        (*this).max_allocated_bytes_ = (*p1).max_allocated_bytes_;
        (*this).absolute_max_allocated_bytes_ = (*p1).absolute_max_allocated_bytes_;
        (*this).input_graph_size_ = (*p1).input_graph_size_;
        (*this).output_graph_size_ = (*p1).output_graph_size_;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).function_name_, &raw const (*p1).function_name_);
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicStats_ref_8029c(this: *mut Self, p1: *mut Self) {
        (*this).delta_ = (*p1).delta_;
        (*this).total_allocated_bytes_ = (*p1).total_allocated_bytes_;
        (*this).max_allocated_bytes_ = (*p1).max_allocated_bytes_;
        (*this).absolute_max_allocated_bytes_ = (*p1).absolute_max_allocated_bytes_;
        (*this).input_graph_size_ = (*p1).input_graph_size_;
        (*this).output_graph_size_ = (*p1).output_graph_size_;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).function_name_, &raw mut (*p1).function_name_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).function_name_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStatistics_TotalStats {
    pub base: CompilationStatistics_BasicStats,
    pub source_size_: usize,
    pub count_: usize,
}

impl CompilationStatistics_TotalStats {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CompilationStatistics_BasicStats::dtor(this as *mut CompilationStatistics_BasicStats);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompilationStatistics_BasicStats::ctor(this as *mut CompilationStatistics_BasicStats);
        (*this).source_size_ = 0;
        (*this).count_ = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStatistics_OrderedStats {
    pub base: CompilationStatistics_BasicStats,
    pub insert_order_: usize,
}

impl rt::Destroy for CompilationStatistics_OrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationStatistics_OrderedStats) { CompilationStatistics_OrderedStats::dtor(this) }
}

impl CompilationStatistics_OrderedStats {
    #[inline]
    pub unsafe fn internal_ctor_OrderedStats_ref_9fcf8(this: *mut Self, p1: *const Self) {
        CompilationStatistics_BasicStats::internal_ctor_BasicStats_ref_c4265(
            this as *mut CompilationStatistics_BasicStats,
            p1 as *const CompilationStatistics_BasicStats,
        );
        (*this).insert_order_ = (*p1).insert_order_;
    }

    #[inline]
    pub unsafe fn internal_ctor_OrderedStats_ref_79c26(this: *mut Self, p1: *mut Self) {
        CompilationStatistics_BasicStats::internal_ctor_BasicStats_ref_8029c(
            this as *mut CompilationStatistics_BasicStats,
            p1 as *mut CompilationStatistics_BasicStats,
        );
        (*this).insert_order_ = (*p1).insert_order_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CompilationStatistics_BasicStats::dtor(this as *mut CompilationStatistics_BasicStats);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, insert_order: usize) {
        CompilationStatistics_BasicStats::ctor(this as *mut CompilationStatistics_BasicStats);
        (*this).insert_order_ = insert_order;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStatistics_PhaseStats {
    pub base: CompilationStatistics_OrderedStats,
    pub phase_kind_name_: string,
}

impl rt::Destroy for CompilationStatistics_PhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationStatistics_PhaseStats) { CompilationStatistics_PhaseStats::dtor(this) }
}

impl CompilationStatistics_PhaseStats {
    #[inline]
    pub unsafe fn internal_ctor_PhaseStats_ref_06bdd(this: *mut Self, p1: *const Self) {
        CompilationStatistics_OrderedStats::internal_ctor_OrderedStats_ref_9fcf8(
            this as *mut CompilationStatistics_OrderedStats,
            p1 as *const CompilationStatistics_OrderedStats,
        );
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).phase_kind_name_, &raw const (*p1).phase_kind_name_);
    }

    #[inline]
    pub unsafe fn internal_ctor_PhaseStats_ref_f46a5(this: *mut Self, p1: *mut Self) {
        CompilationStatistics_OrderedStats::internal_ctor_OrderedStats_ref_79c26(
            this as *mut CompilationStatistics_OrderedStats,
            p1 as *mut CompilationStatistics_OrderedStats,
        );
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).phase_kind_name_, &raw mut (*p1).phase_kind_name_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).phase_kind_name_);
        CompilationStatistics_OrderedStats::dtor(this as *mut CompilationStatistics_OrderedStats);
    }

    #[inline]
    pub unsafe fn ctor_usize(this: *mut Self, insert_order: usize, phase_kind_name: *const i8) {
        CompilationStatistics_OrderedStats::ctor(this as *mut CompilationStatistics_OrderedStats, insert_order);
        string::ctor_0(&raw mut (*this).phase_kind_name_, phase_kind_name, rt::zeroed!(allocator_i8));
    }
}
