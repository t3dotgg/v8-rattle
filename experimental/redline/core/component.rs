// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/component.cc, experimental/redline/core/component.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_const_Component_ptr;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;

/// Renders a stats table (one row per component) for logging.
pub unsafe fn FormatStatsTable(
    ret: *mut string,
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
            rt::temp!(t_1, string);
            StringPrintf(
                t_1.p(),
                c"  %-26s %9llu %9llu %7llu %9llu %5.1f%% %6llu %6llu %6llu %6llu %7llu %9llu %8llu\n".as_ptr(),
                rt::va!(
                    string::__Cr_c_str_const_e0295(Component::name(component)),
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
            string::op_add_assign_string_ref(ret, t_1.live());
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
    pub invocations: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// ... and produced a result
    pub produced: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// result rejected by the V8 parser
    pub invalid: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// results executed in the target
    pub executed: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub succeeded: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub failed: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub timed_out: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub crashed: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// results with new deterministic edges
    pub interesting: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// time spent inside the component
    pub time_us: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// New deterministic edges of the corpus programs credited to the component.
    pub new_edges: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Change-based fuzzing: the target features among those new edges.
    pub new_targets: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// All target executions the component caused: its results, the instrumented
    /// runs of a runtime-assisted mutator, and the determinism re-runs and
    /// minimizer probes of its candidates (the engine decides what it credits).
    pub spent: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

impl ComponentStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            invocations: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            produced: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            invalid: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            executed: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            succeeded: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            failed: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            timed_out: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            crashed: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            interesting: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            time_us: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            new_edges: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            new_targets: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            spent: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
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
            invocations: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).invocations.base.base,
                memory_order_seq_cst,
            ),
            produced: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).produced.base.base,
                memory_order_seq_cst,
            ),
            invalid: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).invalid.base.base,
                memory_order_seq_cst,
            ),
            executed: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).executed.base.base,
                memory_order_seq_cst,
            ),
            succeeded: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).succeeded.base.base,
                memory_order_seq_cst,
            ),
            failed: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).failed.base.base,
                memory_order_seq_cst,
            ),
            timed_out: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).timed_out.base.base,
                memory_order_seq_cst,
            ),
            crashed: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).crashed.base.base,
                memory_order_seq_cst,
            ),
            interesting: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).interesting.base.base,
                memory_order_seq_cst,
            ),
            time_us: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).time_us.base.base,
                memory_order_seq_cst,
            ),
            new_edges: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).new_edges.base.base,
                memory_order_seq_cst,
            ),
            spent: __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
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
    pub name_: string,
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
    pub unsafe fn ctor(this: *mut Self, name: *mut string) {
        (*this).vptr = &raw const Component_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, name);
        (*this).stats_ = ComponentStats::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Component_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_dtor_8796b(&raw mut (*this).name_);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const string { &raw const (*this).name_ }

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
