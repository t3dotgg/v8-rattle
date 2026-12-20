// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/compilation-statistics.cc, src/diagnostics/compilation-statistics.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::string;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::map::{MapOrderedStats, MapPhaseStats, __map_const_iterator, __map_iterator, eq, ne};
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeConstIteratorStringValueTypeOrderedStats, TreeConstIteratorStringValueTypePhaseStats, TreeIteratorOrderedStats,
    TreeIteratorPhaseStats, __tree_node,
};
use crate::lib::utility::{
    PairStringBasicStringConstOrderedStats, PairStringBasicStringConstPhaseStats, make_pair_string_ref,
};
use crate::lib::vector::{
    VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats,
    VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats,
};
use crate::opaque::{ValueTypeOrderedStats, ValueTypePhaseStats};
use crate::src::api::api::Destroy;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use rt::offset_of;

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
    pub total_stats: TotalStats,
    pub phase_kind_map: MapOrderedStats,
    pub phase_map: MapPhaseStats,
    pub access_mutex: Mutex,
}

impl CompilationStatistics {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).access_mutex);
        MapPhaseStats::destroy_3(&raw mut (*this).phase_map);
        MapOrderedStats::destroy_3(&raw mut (*this).phase_kind_map);
        TotalStats::destroy(&raw mut (*this).total_stats);
    }
}

impl Destroy for CompilationStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CompilationStatistics::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicStats {
    pub delta: TimeDelta,
    pub total_allocated_bytes: usize,
    pub max_allocated_bytes: usize,
    pub absolute_max_allocated_bytes: usize,
    pub input_graph_size: usize,
    pub output_graph_size: usize,
    pub function_name: basic_string<i8>,
}

impl rt::Destroy for BasicStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicStats) { BasicStats::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TotalStats {
    pub base: BasicStats,
    pub source_size: usize,
    pub count: usize,
}

impl TotalStats {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BasicStats::construct(this as *mut BasicStats);
        (*this).source_size = 0;
        (*this).count = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedStats {
    pub base: BasicStats,
    pub insert_order: usize,
}

impl OrderedStats {
    #[inline]
    pub unsafe fn construct(this: *mut Self, insert_order: usize) {
        BasicStats::construct(this as *mut BasicStats);
        (*this).insert_order = insert_order;
    }
}

impl rt::Destroy for OrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrderedStats) { OrderedStats::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhaseStats {
    pub base: OrderedStats,
    pub phase_kind_name: basic_string<i8>,
}

impl PhaseStats {
    #[inline]
    pub unsafe fn construct(this: *mut Self, insert_order: usize, phase_kind_name: *const i8) {
        OrderedStats::construct(this as *mut OrderedStats, insert_order);
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).phase_kind_name,
            phase_kind_name,
            rt::zeroed!(allocator<i8>),
        );
    }
}

impl rt::Destroy for PhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut PhaseStats) { PhaseStats::destroy(this) }
}

impl CompilationStatistics {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TotalStats::construct(&raw mut (*this).total_stats);
        MapOrderedStats::construct(&raw mut (*this).phase_kind_map);
        MapPhaseStats::construct(&raw mut (*this).phase_map);
        Mutex::construct(&raw mut (*this).access_mutex);
    }
}

impl BasicStats {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).delta = TimeDelta::new();
        (*this).total_allocated_bytes = 0;
        (*this).max_allocated_bytes = 0;
        (*this).absolute_max_allocated_bytes = 0;
        (*this).input_graph_size = 0;
        (*this).output_graph_size = 0;
        <basic_string<i8>>::construct(&raw mut (*this).function_name);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).delta = (*p1).delta;
        (*this).total_allocated_bytes = (*p1).total_allocated_bytes;
        (*this).max_allocated_bytes = (*p1).max_allocated_bytes;
        (*this).absolute_max_allocated_bytes = (*p1).absolute_max_allocated_bytes;
        (*this).input_graph_size = (*p1).input_graph_size;
        (*this).output_graph_size = (*p1).output_graph_size;
        <basic_string<i8>>::construct_copy(&raw mut (*this).function_name, &raw const (*p1).function_name);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).delta = (*p1).delta;
        (*this).total_allocated_bytes = (*p1).total_allocated_bytes;
        (*this).max_allocated_bytes = (*p1).max_allocated_bytes;
        (*this).absolute_max_allocated_bytes = (*p1).absolute_max_allocated_bytes;
        (*this).input_graph_size = (*p1).input_graph_size;
        (*this).output_graph_size = (*p1).output_graph_size;
        <basic_string<i8>>::construct_move(&raw mut (*this).function_name, &raw mut (*p1).function_name);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).function_name); }
}

impl TotalStats {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BasicStats::destroy(this as *mut BasicStats); }
}

impl OrderedStats {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        BasicStats::construct_copy(this as *mut BasicStats, p1 as *const BasicStats);
        (*this).insert_order = (*p1).insert_order;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        BasicStats::construct_move(this as *mut BasicStats, p1 as *mut BasicStats);
        (*this).insert_order = (*p1).insert_order;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BasicStats::destroy(this as *mut BasicStats); }
}

impl PhaseStats {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        OrderedStats::construct_copy(this as *mut OrderedStats, p1 as *const OrderedStats);
        <basic_string<i8>>::construct_copy(&raw mut (*this).phase_kind_name, &raw const (*p1).phase_kind_name);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        OrderedStats::construct_move(this as *mut OrderedStats, p1 as *mut OrderedStats);
        <basic_string<i8>>::construct_move(&raw mut (*this).phase_kind_name, &raw mut (*p1).phase_kind_name);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).phase_kind_name);
        OrderedStats::destroy(this as *mut OrderedStats);
    }
}

impl ConstructCopy<*const OrderedStats, 0, (), (), (), (), (), (), (), (), (), (), 0> for OrderedStats {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { OrderedStats::construct_copy(this, p1) }
}

impl ConstructCopy<*mut OrderedStats, 0, (), (), (), (), (), (), (), (), (), (), 0> for OrderedStats {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { OrderedStats::construct_move(this, p1) }
}

impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for OrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OrderedStats::destroy(this) }
}

impl ConstructCopy<*const PhaseStats, 0, (), (), (), (), (), (), (), (), (), (), 0> for PhaseStats {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { PhaseStats::construct_copy(this, p1) }
}

impl ConstructCopy<*mut PhaseStats, 0, (), (), (), (), (), (), (), (), (), (), 0> for PhaseStats {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PhaseStats::construct_move(this, p1) }
}

impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for PhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PhaseStats::destroy(this) }
}

impl CompilationStatistics {
    pub unsafe fn record_phase_stats(
        this: *mut Self,
        phase_kind_name: *const i8,
        phase_name: *const i8,
        stats: *const BasicStats,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).access_mutex));
        rt::object!(
            basic_string<i8>,
            phase_name_str = <basic_string<i8>>::construct_with_s(phase_name, rt::zeroed!(allocator<i8>))
        );
        let mut it = MapPhaseStats::find(&raw mut (*this).phase_map, phase_name_str);
        if eq::<basic_string<i8>, PhaseStats, __tree_node<ValueTypePhaseStats, PairStringBasicStringConstPhaseStats>>(
            it,
            MapPhaseStats::end(&raw mut (*this).phase_map),
        ) {
            rt::object!(
                phase_stats = PhaseStats::construct(MapPhaseStats::size(&raw const (*this).phase_map), phase_kind_name)
            );
            {
                rt::temp!(t, PairStringBasicStringConstPhaseStats);
                make_pair_string_ref::<PhaseStats>(t.p(), phase_name_str, phase_stats);
                it = MapPhaseStats::insert(&raw mut (*this).phase_map, t.live()).first;
            }
        }
        BasicStats::accumulate(
            &raw mut (*__map_iterator::<TreeIteratorPhaseStats>::arrow(&raw const it)).second as *mut BasicStats,
            stats,
        );
    }

    pub unsafe fn record_phase_kind_stats(this: *mut Self, phase_kind_name: *const i8, stats: *const BasicStats) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).access_mutex));
        rt::object!(
            basic_string<i8>,
            phase_kind_name_str = <basic_string<i8>>::construct_with_s(phase_kind_name, rt::zeroed!(allocator<i8>))
        );
        let mut it = MapOrderedStats::find(&raw mut (*this).phase_kind_map, phase_kind_name_str);
        if eq::<
            basic_string<i8>,
            OrderedStats,
            __tree_node<ValueTypeOrderedStats, PairStringBasicStringConstOrderedStats>,
        >(it, MapOrderedStats::end(&raw mut (*this).phase_kind_map))
        {
            rt::object!(
                phase_kind_stats = OrderedStats::construct(MapOrderedStats::size(&raw const (*this).phase_kind_map))
            );
            {
                rt::temp!(t, PairStringBasicStringConstOrderedStats);
                make_pair_string_ref::<OrderedStats>(t.p(), phase_kind_name_str, phase_kind_stats);
                it = MapOrderedStats::insert(&raw mut (*this).phase_kind_map, t.live()).first;
            }
        }
        BasicStats::accumulate(
            &raw mut (*__map_iterator::<TreeIteratorOrderedStats>::arrow(&raw const it)).second as *mut BasicStats,
            stats,
        );
    }

    pub unsafe fn record_total_stats(this: *mut Self, stats: *const BasicStats) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).access_mutex));
        BasicStats::accumulate(&raw mut (*this).total_stats.base, stats);
        (*this).total_stats.count = (*this).total_stats.count.wrapping_add(1);
    }
}

impl BasicStats {
    pub unsafe fn accumulate(this: *mut Self, stats: *const Self) {
        TimeDelta::add_assign(&raw mut (*this).delta, (*stats).delta);
        (*this).total_allocated_bytes = (*this).total_allocated_bytes.wrapping_add((*stats).total_allocated_bytes);
        if (*stats).absolute_max_allocated_bytes > (*this).absolute_max_allocated_bytes {
            (*this).absolute_max_allocated_bytes = (*stats).absolute_max_allocated_bytes;
            (*this).max_allocated_bytes = (*stats).max_allocated_bytes;
            <basic_string<i8>>::assign_str_str_2(&raw mut (*this).function_name, &raw const (*stats).function_name);
        }
        (*this).input_graph_size = (*this).input_graph_size.wrapping_add((*stats).input_graph_size);
        (*this).output_graph_size = (*this).output_graph_size.wrapping_add((*stats).output_graph_size);
    }

    pub unsafe fn as_json(ret: *mut basic_string<i8>, this: *mut Self) {
        // clang-format off

        rt::object!(stream = basic_stringstream::construct());
        print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str(print_str(print_str(print_string(print_str(print_str(print_str(print_str(print_str(print_str((stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"{".as_ptr()), c"\"".as_ptr()), c"function_name".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), c"\"".as_ptr()), &raw const (*this).function_name), c"\"".as_ptr()), c",\"".as_ptr()), c"total_allocated_bytes".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), (*this).total_allocated_bytes), c",\"".as_ptr()), c"max_allocated_bytes".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), (*this).max_allocated_bytes), c",\"".as_ptr()), c"absolute_max_allocated_bytes".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), (*this).absolute_max_allocated_bytes), c"}".as_ptr());
        basic_stringstream::str(ret, stream);
    }
}

pub unsafe fn write_line(
    os: *mut basic_ostream,
    machine_format: bool,
    name: *const i8,
    compiler: *const i8,
    stats: *const BasicStats,
    total_stats: *const BasicStats,
) {
    let buffer_size: usize = 128;
    rt::local!(buffer, [i8; 128]);
    let ms = TimeDelta::in_milliseconds_f(&raw const (*stats).delta);
    let percent = (*stats).delta.percent_of((*total_stats).delta);
    let size_percent =
        (*stats).total_allocated_bytes.wrapping_mul(100) as f64 / (*total_stats).total_allocated_bytes as f64;
    let growth = (*stats).output_graph_size as f64 / (*stats).input_graph_size as f64;
    let mops_per_s = (*stats).output_graph_size as f64 / 1000000.0 / (ms / 1000.0);
    if machine_format {
        OS::sn_print_f(
            buffer as *mut i8,
            buffer_size,
            c"\"%s_%s_time\"=%.3f\n\"%s_%s_space\"=%zu".as_ptr(),
            rt::va!(compiler, name, ms, compiler, name, (*stats).total_allocated_bytes),
        );
        print_str(os, buffer as *const i8);
    } else {
        if (*stats).output_graph_size != 0 {
            OS::sn_print_f(
                buffer as *mut i8,
                buffer_size,
                c"%34s %10.3f (%4.1f%%)  %10zu (%4.1f%%) %10zu %10zu   %5.3f %6.2f".as_ptr(),
                rt::va!(
                    name,
                    ms,
                    percent,
                    (*stats).total_allocated_bytes,
                    size_percent,
                    (*stats).max_allocated_bytes,
                    (*stats).absolute_max_allocated_bytes,
                    growth,
                    mops_per_s
                ),
            );
        } else {
            OS::sn_print_f(
                buffer as *mut i8,
                buffer_size,
                c"%34s %10.3f (%4.1f%%)  %10zu (%4.1f%%) %10zu %10zu               ".as_ptr(),
                rt::va!(
                    name,
                    ms,
                    percent,
                    (*stats).total_allocated_bytes,
                    size_percent,
                    (*stats).max_allocated_bytes,
                    (*stats).absolute_max_allocated_bytes
                ),
            );
        }
        print_str(os, buffer as *const i8);
        if !<basic_string<i8>>::empty(&raw const (*stats).function_name) {
            print_str(print_str(os, c"  ".as_ptr()), <basic_string<i8>>::c_str(&raw const (*stats).function_name));
        }
        print_i8(os, b'\n' as i8);
    }
}

pub unsafe fn write_full_line(os: *mut basic_ostream) {
    print_str(os, c"----------------------------------------------------------------------------------------------------------------------\n".as_ptr());
}

pub unsafe fn write_header(os: *mut basic_ostream, compiler: *const i8) {
    write_full_line(os);
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(print___iom_t6(os, setw(24)), compiler),
                    c" phase            Time (ms)   ".as_ptr(),
                ),
                c"                   Space (bytes)            Growth MOps/s Function\n".as_ptr(),
            ),
            c"                                                       ".as_ptr(),
        ),
        c"         Total         Max.     Abs. max.\n".as_ptr(),
    );
    write_full_line(os);
}

pub unsafe fn write_phase_kind_break(os: *mut basic_ostream) {
    print_str(os, c"                                   -----------------------------------------------------------------------------------\n".as_ptr());
}

pub unsafe fn print_as_printable_statistics(
    os: *mut basic_ostream,
    ps: *const AsPrintableStatistics,
) -> *mut basic_ostream {
    // phase_kind_map and phase_map don't get mutated, so store a bunch of
    // pointers into them.
    let s = (*ps).s;
    let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*s).access_mutex));
    rt::object!(
        sorted_phase_kinds = VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats::construct(
            MapOrderedStats::size(&raw const (*s).phase_kind_map)
        )
    );
    let mut it = MapOrderedStats::begin(&raw mut (*s).phase_kind_map);
    while ne::<basic_string<i8>, OrderedStats, __tree_node<ValueTypeOrderedStats, PairStringBasicStringConstOrderedStats>>(
        it,
        MapOrderedStats::end(&raw mut (*s).phase_kind_map),
    ) {
        *VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats::index(
            sorted_phase_kinds,
            (*__map_iterator::<TreeIteratorOrderedStats>::arrow(&raw const it)).second.insert_order,
        ) = __map_const_iterator::<TreeConstIteratorStringValueTypeOrderedStats>::from___value_type_tree_iterator(it);
        __map_iterator::<TreeIteratorOrderedStats>::inc(&raw mut it);
    }
    rt::object!(
        sorted_phases = VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats::construct(
            MapPhaseStats::size(&raw const (*s).phase_map)
        )
    );
    let mut it = MapPhaseStats::begin(&raw mut (*s).phase_map);
    while ne::<basic_string<i8>, PhaseStats, __tree_node<ValueTypePhaseStats, PairStringBasicStringConstPhaseStats>>(
        it,
        MapPhaseStats::end(&raw mut (*s).phase_map),
    ) {
        *VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats::index(
            sorted_phases,
            (*(&raw mut (*__map_iterator::<TreeIteratorPhaseStats>::arrow(&raw const it)).second as *mut OrderedStats))
                .insert_order,
        ) = __map_const_iterator::<TreeConstIteratorStringValueTypePhaseStats>::from___value_type_tree_iterator(it);
        __map_iterator::<TreeIteratorPhaseStats>::inc(&raw mut it);
    }
    if !(*ps).machine_output {
        write_header(os, (*ps).compiler);
    }
    for phase_kind_it in rt::each(
        VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats::begin(sorted_phase_kinds).__i,
        VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorOrderedStats::end(sorted_phase_kinds).__i,
    ) {
        let phase_kind_name =
            &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeOrderedStats>::arrow(phase_kind_it))
                .first;
        if !(*ps).machine_output {
            for phase_it in rt::each(
                VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats::begin(sorted_phases).__i,
                VectorStringValueTypeTreeConstIteratorMapConstIteratorAllocatorPhaseStats::end(sorted_phases).__i,
            ) {
                let phase_stats =
                    &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypePhaseStats>::arrow(phase_it))
                        .second;
                if !string::eq(&raw const (*phase_stats).phase_kind_name, phase_kind_name) {
                    continue;
                }
                let phase_name =
                    &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypePhaseStats>::arrow(phase_it))
                        .first;
                write_line(
                    os,
                    (*ps).machine_output,
                    <basic_string<i8>>::c_str(phase_name),
                    (*ps).compiler,
                    phase_stats as *const BasicStats,
                    &raw const (*s).total_stats.base,
                );
            }
            write_phase_kind_break(os);
        }
        let phase_kind_stats =
            &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeOrderedStats>::arrow(phase_kind_it))
                .second;
        write_line(
            os,
            (*ps).machine_output,
            <basic_string<i8>>::c_str(phase_kind_name),
            (*ps).compiler,
            phase_kind_stats as *const BasicStats,
            &raw const (*s).total_stats.base,
        );
        print_i8(os, b'\n' as i8);
    }
    if !(*ps).machine_output {
        write_full_line(os);
    }
    write_line(
        os,
        (*ps).machine_output,
        c"totals".as_ptr(),
        (*ps).compiler,
        &raw const (*s).total_stats.base,
        &raw const (*s).total_stats.base,
    );
    if (*ps).machine_output {
        print_i8(os, b'\n' as i8);
        basic_ostream::shl_usize(
            print_str(print_str(print_str(os, c"\"".as_ptr()), (*ps).compiler), c"_totals_count\"=".as_ptr()),
            (*s).total_stats.count,
        );
    }
    os
}
