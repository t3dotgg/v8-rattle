// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/component.cc, experimental/redline/core/component.h

use crate::experimental::redline::base::log::string_printf;
use crate::lib::atomic::{AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_SEQ_CST};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorComponent;

/// Counters every pluggable component (mutator, generator, reducer,
/// scheduler) keeps by default. They are the data behind the periodic stats
/// table and the `--stats` output of the CLI commands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentStats {
    /// times the component was asked
    pub invocations: AtomicUsize,
    /// ... and produced a result
    pub produced: AtomicUsize,
    /// result rejected by the V8 parser
    pub invalid: AtomicUsize,
    /// results executed in the target
    pub executed: AtomicUsize,
    pub succeeded: AtomicUsize,
    pub failed: AtomicUsize,
    pub timed_out: AtomicUsize,
    pub crashed: AtomicUsize,
    /// results with new deterministic edges
    pub interesting: AtomicUsize,
    /// time spent inside the component
    pub time_us: AtomicUsize,
    /// New deterministic edges of the corpus programs credited to the component.
    pub new_edges: AtomicUsize,
    /// Change-based fuzzing: the target features among those new edges.
    pub new_targets: AtomicUsize,
    /// All target executions the component caused: its results, the instrumented
    /// runs of a runtime-assisted mutator, and the determinism re-runs and
    /// minimizer probes of its candidates (the engine decides what it credits).
    pub spent: AtomicUsize,
}

impl ComponentStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            invocations: AtomicUsize::from_d(0),
            produced: AtomicUsize::from_d(0),
            invalid: AtomicUsize::from_d(0),
            executed: AtomicUsize::from_d(0),
            succeeded: AtomicUsize::from_d(0),
            failed: AtomicUsize::from_d(0),
            timed_out: AtomicUsize::from_d(0),
            crashed: AtomicUsize::from_d(0),
            interesting: AtomicUsize::from_d(0),
            time_us: AtomicUsize::from_d(0),
            new_edges: AtomicUsize::from_d(0),
            new_targets: AtomicUsize::from_d(0),
            spent: AtomicUsize::from_d(0),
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
    pub unsafe fn success_rate(this: *const Self) -> f64 {
        if (*this).executed != 0 { 100.0 * (*this).succeeded as f64 / (*this).executed as f64 } else { 0.0 }
    }
}

impl ComponentStats {
    #[inline]
    pub unsafe fn snapshot(this: *const Self) -> ComponentStatsSnapshot {
        ComponentStatsSnapshot {
            invocations: AtomicBaseUsize::load(&raw const (*this).invocations.base.base, MEMORY_ORDER_SEQ_CST),
            produced: AtomicBaseUsize::load(&raw const (*this).produced.base.base, MEMORY_ORDER_SEQ_CST),
            invalid: AtomicBaseUsize::load(&raw const (*this).invalid.base.base, MEMORY_ORDER_SEQ_CST),
            executed: AtomicBaseUsize::load(&raw const (*this).executed.base.base, MEMORY_ORDER_SEQ_CST),
            succeeded: AtomicBaseUsize::load(&raw const (*this).succeeded.base.base, MEMORY_ORDER_SEQ_CST),
            failed: AtomicBaseUsize::load(&raw const (*this).failed.base.base, MEMORY_ORDER_SEQ_CST),
            timed_out: AtomicBaseUsize::load(&raw const (*this).timed_out.base.base, MEMORY_ORDER_SEQ_CST),
            crashed: AtomicBaseUsize::load(&raw const (*this).crashed.base.base, MEMORY_ORDER_SEQ_CST),
            interesting: AtomicBaseUsize::load(&raw const (*this).interesting.base.base, MEMORY_ORDER_SEQ_CST),
            time_us: AtomicBaseUsize::load(&raw const (*this).time_us.base.base, MEMORY_ORDER_SEQ_CST),
            new_edges: AtomicBaseUsize::load(&raw const (*this).new_edges.base.base, MEMORY_ORDER_SEQ_CST),
            spent: AtomicBaseUsize::load(&raw const (*this).spent.base.base, MEMORY_ORDER_SEQ_CST),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Component {
    pub vptr: *const rt::Table,
    pub name: basic_string<i8>,
    pub stats: ComponentStats,
}

impl Component {
    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *mut basic_string<i8>) {
        (*this).vptr = &raw const COMPONENT_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);
        (*this).stats = ComponentStats::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const COMPONENT_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).name }

    #[inline]
    pub unsafe fn stats(this: *mut Self) -> *mut ComponentStats { &raw mut (*this).stats }

    #[inline]
    pub unsafe fn stats_const(this: *const Self) -> *const ComponentStats { &raw const (*this).stats }

    /// One line of help for `redline help` / the shell.
    #[inline]
    pub unsafe fn description(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentVtable {
    pub destroy: unsafe fn(*mut Component),
    pub delete: unsafe fn(*mut Component),
    pub description: unsafe fn(*const Component) -> basic_string_view<i8, CharTraitsI8>,
}

pub static COMPONENT_VTABLE: rt::Const<(rt::VTable<ComponentVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ComponentVtable {
        destroy: Component::destroy,
        delete: |p0| unsafe {
            Component::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: Component::description,
    },
},));

/// Renders a stats table (one row per component) for logging.
pub unsafe fn format_stats_table(
    ret: *mut basic_string<i8>,
    title: basic_string_view<i8, CharTraitsI8>,
    components: *const VectorComponent,
) {
    string_printf(
        ret,
        c"%.*s\n  %-26s %9s %9s %7s %9s %6s %6s %6s %6s %6s %7s %9s %8s\n".as_ptr(),
        rt::va!(
            title.size() as i32,
            title.data(),
            c"component".as_ptr(),
            c"invoked".as_ptr(),
            c"produced".as_ptr(),
            c"invalid".as_ptr(),
            c"executed".as_ptr(),
            c"ok%".as_ptr(),
            c"fail".as_ptr(),
            c"tmo".as_ptr(),
            c"crash".as_ptr(),
            c"new".as_ptr(),
            c"edges".as_ptr(),
            c"spent".as_ptr(),
            c"ms".as_ptr()
        ),
    );
    let _out = rt::guard(ret);
    for component in
        rt::values(VectorComponent::begin_const(components).__i, VectorComponent::end_const(components).__i)
    {
        let s = ComponentStats::snapshot(Component::stats_const(component));
        if s.invocations == 0 {
            continue;
        }
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"  %-26s %9llu %9llu %7llu %9llu %5.1f%% %6llu %6llu %6llu %6llu %7llu %9llu %8llu\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(Component::name(component)),
                    s.invocations as u64,
                    s.produced as u64,
                    s.invalid as u64,
                    s.executed as u64,
                    ComponentStatsSnapshot::success_rate(&raw const s),
                    s.failed as u64,
                    s.timed_out as u64,
                    s.crashed as u64,
                    s.interesting as u64,
                    s.new_edges as u64,
                    s.spent as u64,
                    (s.time_us / 1000) as u64
                ),
            );
            <basic_string<i8>>::add_assign(ret, t.live());
        }
    }
    core::mem::forget(_out);
}
