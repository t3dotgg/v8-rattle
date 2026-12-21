// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/component.cc, experimental/redline/core/component.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::log::string_printf;
use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

/// Counters every pluggable component (mutator, generator, reducer,
/// scheduler) keeps by default. They are the data behind the periodic stats
/// table and the `--stats` output of the CLI commands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentStats {
    /// times the component was asked
    pub invocations: atomic<usize, __atomic_base<usize>>,
    /// ... and produced a result
    pub produced: atomic<usize, __atomic_base<usize>>,
    /// result rejected by the V8 parser
    pub invalid: atomic<usize, __atomic_base<usize>>,
    /// results executed in the target
    pub executed: atomic<usize, __atomic_base<usize>>,
    pub succeeded: atomic<usize, __atomic_base<usize>>,
    pub failed: atomic<usize, __atomic_base<usize>>,
    pub timed_out: atomic<usize, __atomic_base<usize>>,
    pub crashed: atomic<usize, __atomic_base<usize>>,
    /// results with new deterministic edges
    pub interesting: atomic<usize, __atomic_base<usize>>,
    /// time spent inside the component
    pub time_us: atomic<usize, __atomic_base<usize>>,
    /// New deterministic edges of the corpus programs credited to the component.
    pub new_edges: atomic<usize, __atomic_base<usize>>,
    /// Change-based fuzzing: the target features among those new edges.
    pub new_targets: atomic<usize, __atomic_base<usize>>,
    /// All target executions the component caused: its results, the instrumented
    /// runs of a runtime-assisted mutator, and the determinism re-runs and
    /// minimizer probes of its candidates (the engine decides what it credits).
    pub spent: atomic<usize, __atomic_base<usize>>,
}

impl ComponentStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            invocations: atomic::from_value(0),
            produced: atomic::from_value(0),
            invalid: atomic::from_value(0),
            executed: atomic::from_value(0),
            succeeded: atomic::from_value(0),
            failed: atomic::from_value(0),
            timed_out: atomic::from_value(0),
            crashed: atomic::from_value(0),
            interesting: atomic::from_value(0),
            time_us: atomic::from_value(0),
            new_edges: atomic::from_value(0),
            new_targets: atomic::from_value(0),
            spent: atomic::from_value(0),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentStatsSnapshot {
    pub invocations: usize,
    pub produced: usize,
    pub invalid: usize,
    pub executed: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub timed_out: usize,
    pub crashed: usize,
    pub interesting: usize,
    pub time_us: usize,
    pub new_edges: usize,
    pub spent: usize,
}

impl ComponentStatsSnapshot {
    #[inline]
    pub unsafe fn success_rate(&self) -> f64 {
        if self.executed != 0 { 100.0 * self.succeeded as f64 / self.executed as f64 } else { 0.0 }
    }
}

impl ComponentStats {
    #[inline]
    pub unsafe fn snapshot(&self) -> ComponentStatsSnapshot {
        ComponentStatsSnapshot {
            invocations: self.invocations.load(MEMORY_ORDER_SEQ_CST),
            produced: self.produced.load(MEMORY_ORDER_SEQ_CST),
            invalid: self.invalid.load(MEMORY_ORDER_SEQ_CST),
            executed: self.executed.load(MEMORY_ORDER_SEQ_CST),
            succeeded: self.succeeded.load(MEMORY_ORDER_SEQ_CST),
            failed: self.failed.load(MEMORY_ORDER_SEQ_CST),
            timed_out: self.timed_out.load(MEMORY_ORDER_SEQ_CST),
            crashed: self.crashed.load(MEMORY_ORDER_SEQ_CST),
            interesting: self.interesting.load(MEMORY_ORDER_SEQ_CST),
            time_us: self.time_us.load(MEMORY_ORDER_SEQ_CST),
            new_edges: self.new_edges.load(MEMORY_ORDER_SEQ_CST),
            spent: self.spent.load(MEMORY_ORDER_SEQ_CST),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Component {
    pub vptr: Ptr<rt::Table>,
    pub name: string,
    pub stats: ComponentStats,
}

impl Component {
    #[inline]
    pub unsafe fn construct(&self, name: Ptr<string>) {
        self.m().vptr = Ptr::new(rt::table!(COMPONENT_VTABLE));
        self.m().name = string::new_move(name);
        self.m().stats = ComponentStats::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(COMPONENT_VTABLE));
        self.name.destroy();
    }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<string> { self.name.p() }

    #[inline]
    pub unsafe fn stats_mut(&self) -> Ptr<ComponentStats> { self.stats.p() }

    #[inline]
    pub unsafe fn stats(&self) -> Ptr<ComponentStats> { self.stats.p() }

    /// One line of help for `redline help` / the shell.
    #[inline]
    pub unsafe fn description(&self) -> string_view {
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentVtable {
    pub destroy: unsafe fn(*mut Component),
    pub delete: unsafe fn(*mut Component),
    pub description: unsafe fn(*const Component) -> string_view,
}

pub static COMPONENT_VTABLE: rt::Const<(rt::VTable<ComponentVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ComponentVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { (*p0).description() },
    },
},));

/// Renders a stats table (one row per component) for logging.
pub unsafe fn format_stats_table(
    ret: Ptr<string>,
    title: string_view,
    components: Ptr<vector<Ptr<Component>, allocator<Ptr<Component>>>>,
) {
    string_printf(
        ret,
        c"%.*s\n  %-26s %9s %9s %7s %9s %6s %6s %6s %6s %6s %7s %9s %8s\n".p(),
        rt::va!(
            title.size() as i32,
            title.data(),
            c"component".p(),
            c"invoked".p(),
            c"produced".p(),
            c"invalid".p(),
            c"executed".p(),
            c"ok%".p(),
            c"fail".p(),
            c"tmo".p(),
            c"crash".p(),
            c"new".p(),
            c"edges".p(),
            c"spent".p(),
            c"ms".p()
        ),
    );
    let _out = rt::guard(ret);
    for component in rt::values(components.begin().__i, components.end().__i) {
        let s = component.stats().snapshot();
        if s.invocations == 0 {
            continue;
        }
        rt::object!(
            string,
            t = string_printf(
                c"  %-26s %9llu %9llu %7llu %9llu %5.1f%% %6llu %6llu %6llu %6llu %7llu %9llu %8llu\n".p(),
                rt::va!(
                    component.name().c_str(),
                    s.invocations as u64,
                    s.produced as u64,
                    s.invalid as u64,
                    s.executed as u64,
                    s.success_rate(),
                    s.failed as u64,
                    s.timed_out as u64,
                    s.crashed as u64,
                    s.interesting as u64,
                    s.new_edges as u64,
                    s.spent as u64,
                    (s.time_us / 1000) as u64
                )
            )
        );
        ret.add_assign(t);
    }
    core::mem::forget(_out);
}
