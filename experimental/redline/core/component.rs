// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/component.cc, experimental/redline/core/component.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_const_Component_ptr;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

/// Renders a stats table (one row per component) for logging.
pub unsafe fn FormatStatsTable(
    ret: *mut basic_string<i8>,
    title: basic_string_view<i8, char_traits_i8>,
    components: *const vector_const_Component_ptr,
) {
    StringPrintf(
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
    for component in rt::values(
        vector_const_Component_ptr::begin_const(components).__i_,
        vector_const_Component_ptr::end_const(components).__i_,
    ) {
        let s = ComponentStats::snapshot(Component::stats_const(component));
        if s.invocations == 0 {
            continue;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(
                t_1.p(),
                c"  %-26s %9llu %9llu %7llu %9llu %5.1f%% %6llu %6llu %6llu %6llu %7llu %9llu %8llu\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(Component::name(component)),
                    s.invocations as u64,
                    s.produced as u64,
                    s.invalid as u64,
                    s.executed as u64,
                    ComponentStats_Snapshot::success_rate(&raw const s),
                    s.failed as u64,
                    s.timed_out as u64,
                    s.crashed as u64,
                    s.interesting as u64,
                    s.new_edges as u64,
                    s.spent as u64,
                    (s.time_us / 1000) as u64
                ),
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
        }
    }
    core::mem::forget(_out);
}

/// Counters every pluggable component (mutator, generator, reducer,
/// scheduler) keeps by default. They are the data behind the periodic stats
/// table and the `--stats` output of the CLI commands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentStats {
    /// times the component was asked
    pub invocations: atomic_usize,
    /// ... and produced a result
    pub produced: atomic_usize,
    /// result rejected by the V8 parser
    pub invalid: atomic_usize,
    /// results executed in the target
    pub executed: atomic_usize,
    pub succeeded: atomic_usize,
    pub failed: atomic_usize,
    pub timed_out: atomic_usize,
    pub crashed: atomic_usize,
    /// results with new deterministic edges
    pub interesting: atomic_usize,
    /// time spent inside the component
    pub time_us: atomic_usize,
    /// New deterministic edges of the corpus programs credited to the component.
    pub new_edges: atomic_usize,
    /// Change-based fuzzing: the target features among those new edges.
    pub new_targets: atomic_usize,
    /// All target executions the component caused: its results, the instrumented
    /// runs of a runtime-assisted mutator, and the determinism re-runs and
    /// minimizer probes of its candidates (the engine decides what it credits).
    pub spent: atomic_usize,
}

impl ComponentStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            invocations: atomic_usize::__Cr_new_T_c444d(0),
            produced: atomic_usize::__Cr_new_T_c444d(0),
            invalid: atomic_usize::__Cr_new_T_c444d(0),
            executed: atomic_usize::__Cr_new_T_c444d(0),
            succeeded: atomic_usize::__Cr_new_T_c444d(0),
            failed: atomic_usize::__Cr_new_T_c444d(0),
            timed_out: atomic_usize::__Cr_new_T_c444d(0),
            crashed: atomic_usize::__Cr_new_T_c444d(0),
            interesting: atomic_usize::__Cr_new_T_c444d(0),
            time_us: atomic_usize::__Cr_new_T_c444d(0),
            new_edges: atomic_usize::__Cr_new_T_c444d(0),
            new_targets: atomic_usize::__Cr_new_T_c444d(0),
            spent: atomic_usize::__Cr_new_T_c444d(0),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComponentStats_Snapshot {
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

impl ComponentStats_Snapshot {
    #[inline]
    pub unsafe fn success_rate(this: *const Self) -> f64 {
        if (*this).executed != 0 { 100.0 * (*this).succeeded as f64 / (*this).executed as f64 } else { 0.0 }
    }
}

impl ComponentStats {
    #[inline]
    pub unsafe fn snapshot(this: *const Self) -> ComponentStats_Snapshot {
        ComponentStats_Snapshot {
            invocations: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).invocations.base.base,
                memory_order_seq_cst,
            ),
            produced: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).produced.base.base,
                memory_order_seq_cst,
            ),
            invalid: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).invalid.base.base,
                memory_order_seq_cst,
            ),
            executed: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).executed.base.base,
                memory_order_seq_cst,
            ),
            succeeded: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).succeeded.base.base,
                memory_order_seq_cst,
            ),
            failed: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).failed.base.base,
                memory_order_seq_cst,
            ),
            timed_out: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).timed_out.base.base,
                memory_order_seq_cst,
            ),
            crashed: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).crashed.base.base,
                memory_order_seq_cst,
            ),
            interesting: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).interesting.base.base,
                memory_order_seq_cst,
            ),
            time_us: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).time_us.base.base,
                memory_order_seq_cst,
            ),
            new_edges: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).new_edges.base.base,
                memory_order_seq_cst,
            ),
            spent: <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).spent.base.base,
                memory_order_seq_cst,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Component_vtable {
    pub destroy: unsafe fn(*mut Component),
    pub delete: unsafe fn(*mut Component),
    pub description: unsafe fn(*const Component) -> basic_string_view<i8, char_traits_i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Component {
    pub vptr: *const rt::Table,
    pub name_: basic_string<i8>,
    pub stats_: ComponentStats,
}

pub static Component_VTABLE: rt::Const<(rt::VTable<Component_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Component_vtable {
        destroy: Component::dtor,
        delete: |p0| unsafe {
            Component::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: Component::description,
    },
},));

impl Component {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *mut basic_string<i8>) {
        (*this).vptr = &raw const Component_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);
        (*this).stats_ = ComponentStats::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Component_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).name_ }

    #[inline]
    pub unsafe fn stats(this: *mut Self) -> *mut ComponentStats { &raw mut (*this).stats_ }

    #[inline]
    pub unsafe fn stats_const(this: *const Self) -> *const ComponentStats { &raw const (*this).stats_ }

    /// One line of help for `redline help` / the shell.
    #[inline]
    pub unsafe fn description(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        }
    }
}
