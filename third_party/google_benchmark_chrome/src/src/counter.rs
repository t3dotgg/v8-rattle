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

use crate::lib::map::{
    MapConstIteratorCounter, MapIteratorCounter, UserCounters, eq, eq_tree_const_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::string::string;
use crate::lib::tree::TreeNodeCounter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};

pub unsafe fn finish(c: Counter, iterations: isize, cpu_time: f64, num_threads: f64) -> f64 {
    let mut v = c.value;
    if (c.flags as i32 & CounterFlags::IsRate as i32) != 0 {
        v /= cpu_time;
    }
    if (c.flags as i32 & CounterFlags::AvgThreads as i32) != 0 {
        v /= num_threads;
    }
    if (c.flags as i32 & CounterFlags::IsIterationInvariant as i32) != 0 {
        v *= iterations as f64;
    }
    if (c.flags as i32 & CounterFlags::AvgIterations as i32) != 0 {
        v /= iterations as f64;
    }
    if (c.flags as i32 & CounterFlags::Invert as i32) != 0 {
        // Invert is *always* last.
        v = 1.0 / v;
    }
    v
}

pub unsafe fn finish_user_counters(l: *mut UserCounters, iterations: isize, cpu_time: f64, num_threads: f64) {
    let mut begin = UserCounters::begin_mut(l);
    let end = UserCounters::end_mut(l);
    while ne::<string, Counter, TreeNodeCounter>(begin, end) {
        let c = MapIteratorCounter::deref(&raw const begin);
        (*c).second.value = finish((*c).second, iterations, cpu_time, num_threads);
        MapIteratorCounter::inc(&raw mut begin);
    }
}

pub unsafe fn increment(l: *mut UserCounters, r: *const UserCounters) {
    // add counters present in both or just in *l
    let mut begin = UserCounters::begin_mut(l);
    let end = UserCounters::end_mut(l);
    while ne::<string, Counter, TreeNodeCounter>(begin, end) {
        let c = MapIteratorCounter::deref(&raw const begin);
        let it = UserCounters::find(r, &raw const (*c).first);
        if ne_tree_const_iterator::<string, Counter, TreeNodeCounter>(it, UserCounters::end(r)) {
            (*c).second.value = *Counter::to_f64_ref(&raw mut (*c).second)
                + *Counter::to_f64(&raw const (*MapConstIteratorCounter::arrow(&raw const it)).second);
        }
        MapIteratorCounter::inc(&raw mut begin);
    }
    // add counters present in r, but not in *l
    let mut begin_2 = UserCounters::begin(r);
    let end_2 = UserCounters::end(r);
    while ne_tree_const_iterator::<string, Counter, TreeNodeCounter>(begin_2, end_2) {
        let tc = MapConstIteratorCounter::deref(&raw const begin_2);
        let it = UserCounters::find_mut_string(l, &raw const (*tc).first);
        if eq::<string, Counter, TreeNodeCounter>(it, UserCounters::end_mut(l)) {
            let to = UserCounters::index_copy_counter(l, &raw const (*tc).first);
            *to = (*tc).second;
        }
        MapConstIteratorCounter::inc(&raw mut begin_2);
    }
}

pub unsafe fn same_names(l: *const UserCounters, r: *const UserCounters) -> bool {
    if l == r {
        return true;
    }
    if UserCounters::size(l) != UserCounters::size(r) {
        return false;
    }
    let mut begin = UserCounters::begin(l);
    let end = UserCounters::end(l);
    while ne_tree_const_iterator::<string, Counter, TreeNodeCounter>(begin, end) {
        let c = MapConstIteratorCounter::deref(&raw const begin);
        if eq_tree_const_iterator::<string, Counter, TreeNodeCounter>(
            UserCounters::find(r, &raw const (*c).first),
            UserCounters::end(r),
        ) {
            return false;
        }
        MapConstIteratorCounter::inc(&raw mut begin);
    }
    true
}
