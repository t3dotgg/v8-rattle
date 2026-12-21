// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/compilation-statistics.cc, src/diagnostics/compilation-statistics.h

use crate::include::v8_maybe::NewWithZone;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::map::{MapConstIteratorOrderedStats, MapConstIteratorPhaseStats, MapOrderedStats, MapPhaseStats, eq, ne};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::utility::{make_pair_2, pair};
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsPrintableStatistics {
    pub compiler: Ptr<i8>,
    pub s: Ptr<CompilationStatistics>,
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
    pub unsafe fn destroy(&self) {
        self.access_mutex.destroy();
        self.phase_map.destroy();
        self.phase_kind_map.destroy();
        self.total_stats.destroy();
    }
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
    pub function_name: string,
}

impl rt::Destroy for BasicStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicStats) { BasicStats::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TotalStats {
    pub base: BasicStats,
    pub source_size: usize,
    pub count: usize,
}

rt::derives!(TotalStats, base: BasicStats);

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

rt::derives!(OrderedStats, base: BasicStats);

impl OrderedStats {
    #[inline]
    pub unsafe fn new(insert_order: usize) -> Self { Self { base: BasicStats::new(), insert_order } }
}

impl rt::Destroy for OrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrderedStats) { OrderedStats::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhaseStats {
    pub base: OrderedStats,
    pub phase_kind_name: string,
}

rt::derives!(PhaseStats, base: OrderedStats);

impl PhaseStats {
    #[inline]
    pub unsafe fn new(insert_order: usize, phase_kind_name: Ptr<i8>) -> Self {
        Self {
            base: OrderedStats::new(insert_order),
            phase_kind_name: string::with_value(phase_kind_name, rt::zeroed!(allocator<i8>)),
        }
    }
}

impl rt::Destroy for PhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut PhaseStats) { PhaseStats::destroy(&*this) }
}

impl CompilationStatistics {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().total_stats = TotalStats::new();
        self.phase_kind_map.construct();
        self.phase_map.construct();
        self.access_mutex.construct();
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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            delta: other.delta,
            total_allocated_bytes: other.total_allocated_bytes,
            max_allocated_bytes: other.max_allocated_bytes,
            absolute_max_allocated_bytes: other.absolute_max_allocated_bytes,
            input_graph_size: other.input_graph_size,
            output_graph_size: other.output_graph_size,
            function_name: string::new_copy(other.function_name.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            delta: other.delta,
            total_allocated_bytes: other.total_allocated_bytes,
            max_allocated_bytes: other.max_allocated_bytes,
            absolute_max_allocated_bytes: other.absolute_max_allocated_bytes,
            input_graph_size: other.input_graph_size,
            output_graph_size: other.output_graph_size,
            function_name: string::new_move(other.function_name.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.function_name.destroy(); }
}

impl TotalStats {
    #[inline]
    pub unsafe fn destroy(&self) { BasicStats::destroy(self); }
}

impl OrderedStats {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { base: BasicStats::new_move(other.cast()), insert_order: other.insert_order }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: BasicStats::new_copy(other.cast()), insert_order: other.insert_order }
    }

    #[inline]
    pub unsafe fn destroy(&self) { BasicStats::destroy(self); }
}

impl PhaseStats {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base: OrderedStats::new_move(other.cast()),
            phase_kind_name: string::new_move(other.phase_kind_name.p()),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base: OrderedStats::new_copy(other.cast()),
            phase_kind_name: string::new_copy(other.phase_kind_name.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.phase_kind_name.destroy();
        OrderedStats::destroy(self);
    }
}

rt::forward!(OrderedStats as NewWithZone<Ptr<OrderedStats>, false, (), (), (), false>: new(other: Ptr<OrderedStats>) -> Self = Self::new_move);
rt::forward!(PhaseStats as NewWithZone<Ptr<PhaseStats>, false, (), (), (), false>: new(other: Ptr<PhaseStats>) -> Self = Self::new_copy);

impl CompilationStatistics {
    pub unsafe fn record_phase_stats(&self, phase_kind_name: Ptr<i8>, phase_name: Ptr<i8>, stats: Ptr<BasicStats>) {
        let _guard = rt::scoped(MutexGuard::new(self.access_mutex.p()));
        rt::scoped!(string, phase_name_str = string::with_value(phase_name, rt::zeroed!(allocator<i8>)));
        let mut it = self.phase_map.find_mut(phase_name_str.p());
        if eq(it, self.phase_map.end_mut()) {
            rt::scoped!(PhaseStats, phase_stats = PhaseStats::new(self.phase_map.size(), phase_kind_name));
            rt::object!(pair<string, PhaseStats>, t = make_pair_2::<Ptr<string>, Ptr<PhaseStats>, string, PhaseStats, Ptr<string>>(phase_name_str.p(), phase_stats.p()));
            it = self.phase_map.insert_pair(t).first;
        }
        it.arrow().second.accumulate(stats);
    }

    pub unsafe fn record_phase_kind_stats(&self, phase_kind_name: Ptr<i8>, stats: Ptr<BasicStats>) {
        let _guard = rt::scoped(MutexGuard::new(self.access_mutex.p()));
        rt::scoped!(string, phase_kind_name_str = string::with_value(phase_kind_name, rt::zeroed!(allocator<i8>)));
        let mut it = self.phase_kind_map.find_mut(phase_kind_name_str.p());
        if eq(it, self.phase_kind_map.end_mut()) {
            rt::scoped!(OrderedStats, phase_kind_stats = OrderedStats::new(self.phase_kind_map.size()));
            rt::object!(pair<string, OrderedStats>, t = make_pair_2::<Ptr<string>, Ptr<OrderedStats>, string, OrderedStats, Ptr<string>>(phase_kind_name_str.p(), phase_kind_stats.p()));
            it = self.phase_kind_map.insert_pair(t).first;
        }
        it.arrow().second.accumulate(stats);
    }

    pub unsafe fn record_total_stats(&self, stats: Ptr<BasicStats>) {
        let _guard = rt::scoped(MutexGuard::new(self.access_mutex.p()));
        self.total_stats.accumulate(stats);
        self.m().total_stats.count = self.total_stats.count.wrapping_add(1);
    }
}

impl BasicStats {
    pub unsafe fn accumulate(&self, stats: Ptr<Self>) {
        self.delta.add_assign(stats.delta);
        self.m().total_allocated_bytes = self.total_allocated_bytes.wrapping_add(stats.total_allocated_bytes);
        if stats.absolute_max_allocated_bytes > self.absolute_max_allocated_bytes {
            self.m().absolute_max_allocated_bytes = stats.absolute_max_allocated_bytes;
            self.m().max_allocated_bytes = stats.max_allocated_bytes;
            self.function_name.assign_str_str_2(stats.function_name.p());
        }
        self.m().input_graph_size = self.input_graph_size.wrapping_add(stats.input_graph_size);
        self.m().output_graph_size = self.output_graph_size.wrapping_add(stats.output_graph_size);
    }

    pub unsafe fn as_json(&self, ret: Ptr<string>) {
        // clang-format off

        rt::dcheck!(self.function_name.find_str(c"\"".p(), 0) == usize::MAX);
        rt::object!(stream = stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    print_str(
                                                        print_str(
                                                            print_str(
                                                                print_string(
                                                                    print_str(
                                                                        print_str(
                                                                            print_str(
                                                                                print_str(
                                                                                    print_str(
                                                                                        print_str(
                                                                                            stream
                                                                                                .cast::<u8>()
                                                                                                .add(offset_of!(
                                                                                                    stringstream,
                                                                                                    vptr_16
                                                                                                ))
                                                                                                .cast(),
                                                                                            c"{".p(),
                                                                                        ),
                                                                                        c"\"".p(),
                                                                                    ),
                                                                                    c"function_name".p(),
                                                                                ),
                                                                                c"\"".p(),
                                                                            ),
                                                                            c":".p(),
                                                                        ),
                                                                        c"\"".p(),
                                                                    ),
                                                                    self.function_name.p(),
                                                                ),
                                                                c"\"".p(),
                                                            ),
                                                            c",\"".p(),
                                                        ),
                                                        c"total_allocated_bytes".p(),
                                                    ),
                                                    c"\"".p(),
                                                ),
                                                c":".p(),
                                            )
                                            .shl_usize(self.total_allocated_bytes),
                                            c",\"".p(),
                                        ),
                                        c"max_allocated_bytes".p(),
                                    ),
                                    c"\"".p(),
                                ),
                                c":".p(),
                            )
                            .shl_usize(self.max_allocated_bytes),
                            c",\"".p(),
                        ),
                        c"absolute_max_allocated_bytes".p(),
                    ),
                    c"\"".p(),
                ),
                c":".p(),
            )
            .shl_usize(self.absolute_max_allocated_bytes),
            c"}".p(),
        );
        stream.str(ret);
    }
}

pub unsafe fn write_line(
    os: Ptr<ostream>,
    machine_format: bool,
    name: Ptr<i8>,
    compiler: Ptr<i8>,
    stats: Ptr<BasicStats>,
    total_stats: Ptr<BasicStats>,
) {
    let buffer_size: usize = 128;
    rt::local!(buffer, [i8; 128]);
    let ms = stats.delta.in_milliseconds_f();
    let percent = stats.delta.percent_of(total_stats.delta);
    let size_percent = stats.total_allocated_bytes.wrapping_mul(100) as f64 / total_stats.total_allocated_bytes as f64;
    let growth = stats.output_graph_size as f64 / stats.input_graph_size as f64;
    let mops_per_s = stats.output_graph_size as f64 / 1000000.0 / (ms / 1000.0);
    if machine_format {
        OS::snprintf(
            buffer.cast(),
            buffer_size,
            c"\"%s_%s_time\"=%.3f\n\"%s_%s_space\"=%zu".p(),
            rt::va!(compiler, name, ms, compiler, name, stats.total_allocated_bytes),
        );
        print_str(os, buffer.cast());
    } else {
        if stats.output_graph_size != 0 {
            OS::snprintf(
                buffer.cast(),
                buffer_size,
                c"%34s %10.3f (%4.1f%%)  %10zu (%4.1f%%) %10zu %10zu   %5.3f %6.2f".p(),
                rt::va!(
                    name,
                    ms,
                    percent,
                    stats.total_allocated_bytes,
                    size_percent,
                    stats.max_allocated_bytes,
                    stats.absolute_max_allocated_bytes,
                    growth,
                    mops_per_s
                ),
            );
        } else {
            OS::snprintf(
                buffer.cast(),
                buffer_size,
                c"%34s %10.3f (%4.1f%%)  %10zu (%4.1f%%) %10zu %10zu               ".p(),
                rt::va!(
                    name,
                    ms,
                    percent,
                    stats.total_allocated_bytes,
                    size_percent,
                    stats.max_allocated_bytes,
                    stats.absolute_max_allocated_bytes
                ),
            );
        }
        print_str(os, buffer.cast());
        if !stats.function_name.empty() {
            print_str(print_str(os, c"  ".p()), stats.function_name.c_str());
        }
        print_i8(os, b'\n' as i8);
    }
}

pub unsafe fn write_full_line(os: Ptr<ostream>) {
    print_str(os, c"----------------------------------------------------------------------------------------------------------------------\n".p());
}

pub unsafe fn write_header(os: Ptr<ostream>, compiler: Ptr<i8>) {
    write_full_line(os);
    print_str(
        print_str(
            print_str(
                print_str(print_str(print___iom_t6(os, setw(24)), compiler), c" phase            Time (ms)   ".p()),
                c"                   Space (bytes)            Growth MOps/s Function\n".p(),
            ),
            c"                                                       ".p(),
        ),
        c"         Total         Max.     Abs. max.\n".p(),
    );
    write_full_line(os);
}

pub unsafe fn write_phase_kind_break(os: Ptr<ostream>) {
    print_str(os, c"                                   -----------------------------------------------------------------------------------\n".p());
}

pub unsafe fn print_as_printable_statistics(os: Ptr<ostream>, ps: Ptr<AsPrintableStatistics>) -> Ptr<ostream> {
    // phase_kind_map and phase_map don't get mutated, so store a bunch of
    // pointers into them.
    let s = ps.s;
    let _guard = rt::scoped(MutexGuard::new(s.access_mutex.p()));
    rt::scoped!(vector<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>, sorted_phase_kinds = vector::<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>::with_n(s.phase_kind_map.size()));
    let it = s.phase_kind_map.begin_mut();
    while ne(it, s.phase_kind_map.end_mut()) {
        *sorted_phase_kinds.index_mut(it.arrow().second.insert_order).m() =
            MapConstIteratorOrderedStats::from___value_type_tree_iterator(it);
        it.inc();
    }
    rt::scoped!(vector<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>, sorted_phases = vector::<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>::with_n(s.phase_map.size()));
    let it = s.phase_map.begin_mut();
    while ne(it, s.phase_map.end_mut()) {
        *sorted_phases.index_mut(it.arrow().second.insert_order).m() =
            MapConstIteratorPhaseStats::from___value_type_tree_iterator(it);
        it.inc();
    }
    if !ps.machine_output {
        write_header(os, ps.compiler);
    }
    for phase_kind_it in rt::each(sorted_phase_kinds.begin_mut().__i, sorted_phase_kinds.end_mut().__i) {
        let phase_kind_name = phase_kind_it.arrow().first.p();
        if !ps.machine_output {
            for phase_it in rt::each(sorted_phases.begin_mut().__i, sorted_phases.end_mut().__i) {
                let phase_stats = phase_it.arrow().second.p();
                if !crate::lib::string::eq(phase_stats.phase_kind_name.p(), phase_kind_name) {
                    continue;
                }
                let phase_name = phase_it.arrow().first.p();
                write_line(
                    os,
                    ps.machine_output,
                    phase_name.c_str(),
                    ps.compiler,
                    phase_stats.cast(),
                    s.total_stats.base.p(),
                );
            }
            write_phase_kind_break(os);
        }
        let phase_kind_stats = phase_kind_it.arrow().second.p();
        write_line(
            os,
            ps.machine_output,
            phase_kind_name.c_str(),
            ps.compiler,
            phase_kind_stats.cast(),
            s.total_stats.base.p(),
        );
        print_i8(os, b'\n' as i8);
    }
    if !ps.machine_output {
        write_full_line(os);
    }
    write_line(os, ps.machine_output, c"totals".p(), ps.compiler, s.total_stats.base.p(), s.total_stats.base.p());
    if ps.machine_output {
        print_i8(os, b'\n' as i8);
        print_str(print_str(print_str(os, c"\"".p()), ps.compiler), c"_totals_count\"=".p())
            .shl_usize(s.total_stats.count);
    }
    os
}
