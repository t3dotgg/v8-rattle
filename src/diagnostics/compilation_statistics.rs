// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/compilation-statistics.cc, src/diagnostics/compilation-statistics.h

use crate::include::v8_maybe;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::map::{
    MapConstIteratorOrderedStats, MapConstIteratorPhaseStats, MapIteratorOrderedStats, MapIteratorPhaseStats,
    MapOrderedStats, MapPhaseStats, eq, ne,
};
use crate::lib::memory::{Destroy, allocator};
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeOrderedStats, TreeNodePhaseStats};
use crate::lib::utility::{make_pair_string_ref_ref, pair};
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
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
        MapPhaseStats::destroy_5(&raw mut (*this).phase_map);
        MapOrderedStats::destroy_5(&raw mut (*this).phase_kind_map);
        TotalStats::destroy(&raw mut (*this).total_stats);
    }
}

rt::forward!(CompilationStatistics as Destroy: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicStats {
    pub delta: TimeDelta,
    pub total_allocated_bytes: usize,
    pub max_allocated_bytes: usize,
    pub absolute_max_allocated_bytes: usize,
    pub input_graph_size: usize,
    pub output_graph_size: usize,
    pub function_name: string,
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
    pub unsafe fn new() -> Self { Self { base: BasicStats::new(), source_size: 0, count: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedStats {
    pub base: BasicStats,
    pub insert_order: usize,
}

impl OrderedStats {
    #[inline]
    pub unsafe fn new(insert_order: usize) -> Self { Self { base: BasicStats::new(), insert_order } }
}

impl rt::Destroy for OrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrderedStats) { OrderedStats::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhaseStats {
    pub base: OrderedStats,
    pub phase_kind_name: string,
}

impl PhaseStats {
    #[inline]
    pub unsafe fn new(insert_order: usize, phase_kind_name: *const i8) -> Self {
        Self {
            base: OrderedStats::new(insert_order),
            phase_kind_name: string::with_s(phase_kind_name, rt::zeroed!(allocator<i8>)),
        }
    }
}

impl rt::Destroy for PhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut PhaseStats) { PhaseStats::destroy(this) }
}

impl CompilationStatistics {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).total_stats = TotalStats::new();
        MapOrderedStats::construct(&raw mut (*this).phase_kind_map);
        MapPhaseStats::construct(&raw mut (*this).phase_map);
        Mutex::construct(&raw mut (*this).access_mutex);
    }
}

impl BasicStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            delta: TimeDelta::new(),
            total_allocated_bytes: 0,
            max_allocated_bytes: 0,
            absolute_max_allocated_bytes: 0,
            input_graph_size: 0,
            output_graph_size: 0,
            function_name: string::new(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            delta: (*other).delta,
            total_allocated_bytes: (*other).total_allocated_bytes,
            max_allocated_bytes: (*other).max_allocated_bytes,
            absolute_max_allocated_bytes: (*other).absolute_max_allocated_bytes,
            input_graph_size: (*other).input_graph_size,
            output_graph_size: (*other).output_graph_size,
            function_name: string::new_copy(&raw const (*other).function_name),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            delta: (*other).delta,
            total_allocated_bytes: (*other).total_allocated_bytes,
            max_allocated_bytes: (*other).max_allocated_bytes,
            absolute_max_allocated_bytes: (*other).absolute_max_allocated_bytes,
            input_graph_size: (*other).input_graph_size,
            output_graph_size: (*other).output_graph_size,
            function_name: string::new_move(&raw mut (*other).function_name),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).function_name); }
}

impl TotalStats {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BasicStats::destroy(this as *mut BasicStats); }
}

impl OrderedStats {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { base: BasicStats::new_copy(other as *const BasicStats), insert_order: (*other).insert_order }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { base: BasicStats::new_move(other as *mut BasicStats), insert_order: (*other).insert_order }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BasicStats::destroy(this as *mut BasicStats); }
}

impl PhaseStats {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: OrderedStats::new_copy(other as *const OrderedStats),
            phase_kind_name: string::new_copy(&raw const (*other).phase_kind_name),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base: OrderedStats::new_move(other as *mut OrderedStats),
            phase_kind_name: string::new_move(&raw mut (*other).phase_kind_name),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).phase_kind_name);
        OrderedStats::destroy(this as *mut OrderedStats);
    }
}

rt::forward!(OrderedStats as NewWithZone<*const OrderedStats, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(OrderedStats as NewWithZone<*mut OrderedStats, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(OrderedStats as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(PhaseStats as NewWithZone<*const PhaseStats, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(PhaseStats as NewWithZone<*mut PhaseStats, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(PhaseStats as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CompilationStatistics {
    pub unsafe fn record_phase_stats(
        this: *mut Self,
        phase_kind_name: *const i8,
        phase_name: *const i8,
        stats: *const BasicStats,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).access_mutex));
        rt::scoped!(string, phase_name_str = string::with_s(phase_name, rt::zeroed!(allocator<i8>)));
        let mut it = MapPhaseStats::find_mut_string(&raw mut (*this).phase_map, &raw const phase_name_str);
        if eq::<string, PhaseStats, TreeNodePhaseStats>(it, MapPhaseStats::end_mut(&raw mut (*this).phase_map)) {
            rt::scoped!(
                PhaseStats,
                phase_stats = PhaseStats::new(MapPhaseStats::size(&raw const (*this).phase_map), phase_kind_name)
            );
            {
                rt::temp!(t, pair<string, PhaseStats>);
                make_pair_string_ref_ref::<PhaseStats>(t.p(), &raw mut phase_name_str, &raw mut phase_stats);
                it = MapPhaseStats::insert_pair(&raw mut (*this).phase_map, t.live()).first;
            }
        }
        BasicStats::accumulate(
            &raw mut (*MapIteratorPhaseStats::arrow(&raw const it)).second as *mut BasicStats,
            stats,
        );
    }

    pub unsafe fn record_phase_kind_stats(this: *mut Self, phase_kind_name: *const i8, stats: *const BasicStats) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).access_mutex));
        rt::scoped!(string, phase_kind_name_str = string::with_s(phase_kind_name, rt::zeroed!(allocator<i8>)));
        let mut it = MapOrderedStats::find_mut_string(&raw mut (*this).phase_kind_map, &raw const phase_kind_name_str);
        if eq::<string, OrderedStats, TreeNodeOrderedStats>(
            it,
            MapOrderedStats::end_mut(&raw mut (*this).phase_kind_map),
        ) {
            rt::scoped!(
                OrderedStats,
                phase_kind_stats = OrderedStats::new(MapOrderedStats::size(&raw const (*this).phase_kind_map))
            );
            {
                rt::temp!(t, pair<string, OrderedStats>);
                make_pair_string_ref_ref::<OrderedStats>(
                    t.p(),
                    &raw mut phase_kind_name_str,
                    &raw mut phase_kind_stats,
                );
                it = MapOrderedStats::insert_pair(&raw mut (*this).phase_kind_map, t.live()).first;
            }
        }
        BasicStats::accumulate(
            &raw mut (*MapIteratorOrderedStats::arrow(&raw const it)).second as *mut BasicStats,
            stats,
        );
    }

    pub unsafe fn record_total_stats(this: *mut Self, stats: *const BasicStats) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).access_mutex));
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
            string::assign_str_str_2(&raw mut (*this).function_name, &raw const (*stats).function_name);
        }
        (*this).input_graph_size = (*this).input_graph_size.wrapping_add((*stats).input_graph_size);
        (*this).output_graph_size = (*this).output_graph_size.wrapping_add((*stats).output_graph_size);
    }

    pub unsafe fn as_json(ret: *mut string, this: *mut Self) {
        // clang-format off

        rt::object!(stream = stringstream::construct());
        print_str(ostream::shl_usize(print_str(print_str(print_str(print_str(ostream::shl_usize(print_str(print_str(print_str(print_str(ostream::shl_usize(print_str(print_str(print_str(print_str(print_str(print_string(print_str(print_str(print_str(print_str(print_str(print_str((stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"{".as_ptr()), c"\"".as_ptr()), c"function_name".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), c"\"".as_ptr()), &raw const (*this).function_name), c"\"".as_ptr()), c",\"".as_ptr()), c"total_allocated_bytes".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), (*this).total_allocated_bytes), c",\"".as_ptr()), c"max_allocated_bytes".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), (*this).max_allocated_bytes), c",\"".as_ptr()), c"absolute_max_allocated_bytes".as_ptr()), c"\"".as_ptr()), c":".as_ptr()), (*this).absolute_max_allocated_bytes), c"}".as_ptr());
        stringstream::str(ret, stream);
    }
}

pub unsafe fn write_line(
    os: *mut ostream,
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
        if !string::empty(&raw const (*stats).function_name) {
            print_str(print_str(os, c"  ".as_ptr()), string::c_str(&raw const (*stats).function_name));
        }
        print_i8(os, b'\n' as i8);
    }
}

pub unsafe fn write_full_line(os: *mut ostream) {
    print_str(os, c"----------------------------------------------------------------------------------------------------------------------\n".as_ptr());
}

pub unsafe fn write_header(os: *mut ostream, compiler: *const i8) {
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

pub unsafe fn write_phase_kind_break(os: *mut ostream) {
    print_str(os, c"                                   -----------------------------------------------------------------------------------\n".as_ptr());
}

pub unsafe fn print_as_printable_statistics(os: *mut ostream, ps: *const AsPrintableStatistics) -> *mut ostream {
    // phase_kind_map and phase_map don't get mutated, so store a bunch of
    // pointers into them.
    let s = (*ps).s;
    let _guard = rt::scoped(MutexGuard::new(&raw mut (*s).access_mutex));
    rt::scoped!(vector<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>, sorted_phase_kinds = vector::<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>::with_n(MapOrderedStats::size(&raw const (*s).phase_kind_map)));
    let mut it = MapOrderedStats::begin_mut(&raw mut (*s).phase_kind_map);
    while ne::<string, OrderedStats, TreeNodeOrderedStats>(it, MapOrderedStats::end_mut(&raw mut (*s).phase_kind_map)) {
        *vector::<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>::index_mut(
            &raw mut sorted_phase_kinds,
            (*MapIteratorOrderedStats::arrow(&raw const it)).second.insert_order,
        ) = MapConstIteratorOrderedStats::from___value_type_tree_iterator(it);
        MapIteratorOrderedStats::inc(&raw mut it);
    }
    rt::scoped!(vector<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>, sorted_phases = vector::<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>::with_n(MapPhaseStats::size(&raw const (*s).phase_map)));
    let mut it = MapPhaseStats::begin_mut(&raw mut (*s).phase_map);
    while ne::<string, PhaseStats, TreeNodePhaseStats>(it, MapPhaseStats::end_mut(&raw mut (*s).phase_map)) {
        *vector::<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>::index_mut(
            &raw mut sorted_phases,
            (*(&raw mut (*MapIteratorPhaseStats::arrow(&raw const it)).second as *mut OrderedStats)).insert_order,
        ) = MapConstIteratorPhaseStats::from___value_type_tree_iterator(it);
        MapIteratorPhaseStats::inc(&raw mut it);
    }
    if !(*ps).machine_output {
        write_header(os, (*ps).compiler);
    }
    for phase_kind_it in rt::each(
        vector::<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>::begin_mut(
            &raw mut sorted_phase_kinds,
        )
        .__i,
        vector::<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>::end_mut(
            &raw mut sorted_phase_kinds,
        )
        .__i,
    ) {
        let phase_kind_name = &raw const (*MapConstIteratorOrderedStats::arrow(phase_kind_it)).first;
        if !(*ps).machine_output {
            for phase_it in rt::each(
                vector::<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>::begin_mut(
                    &raw mut sorted_phases,
                )
                .__i,
                vector::<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>::end_mut(
                    &raw mut sorted_phases,
                )
                .__i,
            ) {
                let phase_stats = &raw const (*MapConstIteratorPhaseStats::arrow(phase_it)).second;
                if !crate::lib::string::eq(&raw const (*phase_stats).phase_kind_name, phase_kind_name) {
                    continue;
                }
                let phase_name = &raw const (*MapConstIteratorPhaseStats::arrow(phase_it)).first;
                write_line(
                    os,
                    (*ps).machine_output,
                    string::c_str(phase_name),
                    (*ps).compiler,
                    phase_stats as *const BasicStats,
                    &raw const (*s).total_stats.base,
                );
            }
            write_phase_kind_break(os);
        }
        let phase_kind_stats = &raw const (*MapConstIteratorOrderedStats::arrow(phase_kind_it)).second;
        write_line(
            os,
            (*ps).machine_output,
            string::c_str(phase_kind_name),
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
        ostream::shl_usize(
            print_str(print_str(print_str(os, c"\"".as_ptr()), (*ps).compiler), c"_totals_count\"=".as_ptr()),
            (*s).total_stats.count,
        );
    }
    os
}
