// Copyright 2015 Google Inc. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/google_benchmark_chrome/src/src/counter.cc

use crate::lib::__tree::{__tree_const_iterator_f38d, __tree_iterator_d769, __tree_node_8d61};
use crate::lib::map::{
    UserCounters, __Cr_op_eq_T_T_414b9, __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603,
    __map_const_iterator, __map_iterator,
};
use crate::lib::string::string;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;

pub unsafe fn Finish(c: Counter, iterations: isize, cpu_time: f64, num_threads: f64) -> f64 {
    let mut v = c.value;
    if (c.flags & Counter::kIsRate) != 0 {
        v /= cpu_time;
    }
    if (c.flags & Counter::kAvgThreads) != 0 {
        v /= num_threads;
    }
    if (c.flags & Counter::kIsIterationInvariant) != 0 {
        v *= iterations as f64;
    }
    if (c.flags & Counter::kAvgIterations) != 0 {
        v /= iterations as f64;
    }
    if (c.flags & Counter::kInvert) != 0 {
        // Invert is *always* last.
        v = 1.0 / v;
    }
    v
}

pub unsafe fn Finish_UserCounters_ptr(l: *mut UserCounters, iterations: isize, cpu_time: f64, num_threads: f64) {
    let mut begin_1 = UserCounters::begin::<__tree_node_8d61>(l);
    let end_1 = UserCounters::end::<__tree_node_8d61>(l);
    while __Cr_op_ne_T_T_c0603::<string, Counter, __tree_node_8d61>(begin_1, end_1) {
        let c = __map_iterator::<__tree_iterator_d769>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
        (*c).second.value = Finish((*c).second, iterations, cpu_time, num_threads);
        __map_iterator::<__tree_iterator_d769>::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn Increment(l: *mut UserCounters, r: *const UserCounters) {
    // add counters present in both or just in *l
    let mut begin_1 = UserCounters::begin::<__tree_node_8d61>(l);
    let end_1 = UserCounters::end::<__tree_node_8d61>(l);
    while __Cr_op_ne_T_T_c0603::<string, Counter, __tree_node_8d61>(begin_1, end_1) {
        let c = __map_iterator::<__tree_iterator_d769>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
        let it = UserCounters::__Cr_find_string_ref_const_053df(r, &raw const (*c).first);
        if __Cr_op_ne_T_T_02a41::<string, Counter, __tree_node_8d61>(it, UserCounters::end_const::<__tree_node_8d61>(r))
        {
            (*c).second.value = *Counter::to_f64_ref(&raw mut (*c).second)
                + *Counter::to_f64_ref_const(
                    &raw const (*__map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_arrow_const_d574b(
                        &raw const it,
                    ))
                    .second,
                );
        }
        __map_iterator::<__tree_iterator_d769>::op_inc(&raw mut begin_1);
    }
    // add counters present in r, but not in *l
    let mut begin_2 = UserCounters::begin_const::<__tree_node_8d61>(r);
    let end_2 = UserCounters::end_const::<__tree_node_8d61>(r);
    while __Cr_op_ne_T_T_02a41::<string, Counter, __tree_node_8d61>(begin_2, end_2) {
        let tc = __map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_deref_const_ff0ab(&raw const begin_2);
        let it = UserCounters::__Cr_find_string_ref_ad113(l, &raw const (*tc).first);
        if __Cr_op_eq_T_T_414b9::<string, Counter, __tree_node_8d61>(it, UserCounters::end::<__tree_node_8d61>(l)) {
            let to_1 = UserCounters::__Cr_op_index_string_ref_d70c5(l, &raw const (*tc).first);
            *to_1 = (*tc).second;
        }
        __map_const_iterator::<__tree_const_iterator_f38d>::op_inc(&raw mut begin_2);
    }
}

pub unsafe fn SameNames(l: *const UserCounters, r: *const UserCounters) -> bool {
    if l == r {
        return true;
    }
    if UserCounters::size(l) != UserCounters::size(r) {
        return false;
    }
    let mut begin_1 = UserCounters::begin_const::<__tree_node_8d61>(l);
    let end_1 = UserCounters::end_const::<__tree_node_8d61>(l);
    while __Cr_op_ne_T_T_02a41::<string, Counter, __tree_node_8d61>(begin_1, end_1) {
        let c = __map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
        if __Cr_op_eq_T_T_70eaf::<string, Counter, __tree_node_8d61>(
            UserCounters::__Cr_find_string_ref_const_053df(r, &raw const (*c).first),
            UserCounters::end_const::<__tree_node_8d61>(r),
        ) {
            return false;
        }
        __map_const_iterator::<__tree_const_iterator_f38d>::op_inc(&raw mut begin_1);
    }
    true
}
