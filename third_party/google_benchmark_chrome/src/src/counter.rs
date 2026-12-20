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

use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::pair_const_string_Counter;
use crate::test_::benchmarks::cpp::copies::lib::map::{
    UserCounters, __map_const_iterator_8fea, __map_iterator_0535, op_eq, op_eq___map_const_iterator_8fea_ref, op_ne,
    op_ne___map_const_iterator_8fea_ref,
};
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
        v = 1.0 / v;
    }
    v
}

pub unsafe fn Finish_UserCounters_ptr(l: *mut UserCounters, iterations: isize, cpu_time: f64, num_threads: f64) {
    let range_1: *mut UserCounters = l;
    let mut begin_1 = UserCounters::begin(range_1);
    let end_1 = UserCounters::end(range_1);
    while op_ne(begin_1, end_1) {
        let c: *mut pair_const_string_Counter = __map_iterator_0535::op_deref(&raw const begin_1);
        (*c).second.value = Finish((*c).second, iterations, cpu_time, num_threads);
        __map_iterator_0535::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn Increment(l: *mut UserCounters, r: *const UserCounters) {
    // add counters present in both or just in *l
    let range_1: *mut UserCounters = l;
    let mut begin_1 = UserCounters::begin(range_1);
    let end_1 = UserCounters::end(range_1);
    while op_ne(begin_1, end_1) {
        let c: *mut pair_const_string_Counter = __map_iterator_0535::op_deref(&raw const begin_1);
        let it = UserCounters::find_const(r, &raw const (*c).first);
        if op_ne___map_const_iterator_8fea_ref(it, UserCounters::end_const(r)) {
            (*c).second.value = *Counter::to_f64_ref(&raw mut (*c).second)
                + *Counter::to_f64_ref_const(&raw const (*__map_const_iterator_8fea::op_arrow(&raw const it)).second);
        }
        __map_iterator_0535::op_inc(&raw mut begin_1);
    }
    // add counters present in r, but not in *l
    let mut begin_2 = UserCounters::begin_const(r);
    let end_2 = UserCounters::end_const(r);
    while op_ne___map_const_iterator_8fea_ref(begin_2, end_2) {
        let tc: *const pair_const_string_Counter = __map_const_iterator_8fea::op_deref(&raw const begin_2);
        let it = UserCounters::find(l, &raw const (*tc).first);
        if op_eq(it, UserCounters::end(l)) {
            let to_1 = UserCounters::__Cr_op_index_string_ref_d70c5(l, &raw const (*tc).first);
            *to_1 = (*tc).second;
        }
        __map_const_iterator_8fea::op_inc(&raw mut begin_2);
    }
}

pub unsafe fn SameNames(l: *const UserCounters, r: *const UserCounters) -> bool {
    if l == r {
        return true;
    }
    if UserCounters::size(l) != UserCounters::size(r) {
        return false;
    }
    let mut begin_1 = UserCounters::begin_const(l);
    let end_1 = UserCounters::end_const(l);
    while op_ne___map_const_iterator_8fea_ref(begin_1, end_1) {
        let c: *const pair_const_string_Counter = __map_const_iterator_8fea::op_deref(&raw const begin_1);
        if op_eq___map_const_iterator_8fea_ref(
            UserCounters::find_const(r, &raw const (*c).first),
            UserCounters::end_const(r),
        ) {
            return false;
        }
        __map_const_iterator_8fea::op_inc(&raw mut begin_1);
    }
    true
}
