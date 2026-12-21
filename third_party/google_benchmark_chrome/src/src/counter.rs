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

use crate::lib::map::{UserCounters, eq, eq_tree_const_iterator, ne, ne_tree_const_iterator};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
use rt::{Place as _, Ptr, Text as _};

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

pub unsafe fn finish_user_counters(l: Ptr<UserCounters>, iterations: isize, cpu_time: f64, num_threads: f64) {
    let begin = l.begin_mut();
    let end = l.end_mut();
    while ne(begin, end) {
        let c = begin.deref();
        c.m().second.value = finish(c.second, iterations, cpu_time, num_threads);
        begin.inc();
    }
}

pub unsafe fn increment(l: Ptr<UserCounters>, r: Ptr<UserCounters>) {
    // add counters present in both or just in *l
    let begin = l.begin_mut();
    let end = l.end_mut();
    while ne(begin, end) {
        let c = begin.deref();
        let it = r.find(c.first.p());
        if ne_tree_const_iterator(it, r.end()) {
            c.m().second.value = *c.second.to_f64_ref() + *it.arrow().second.to_f64();
        }
        begin.inc();
    }
    // add counters present in r, but not in *l
    let begin_2 = r.begin();
    let end_2 = r.end();
    while ne_tree_const_iterator(begin_2, end_2) {
        let tc = begin_2.deref();
        let it = l.find_mut(tc.first.p());
        if eq(it, l.end_mut()) {
            let to = l.index_copy(tc.first.p());
            *to.m() = tc.second;
        }
        begin_2.inc();
    }
}

pub unsafe fn same_names(l: Ptr<UserCounters>, r: Ptr<UserCounters>) -> bool {
    if l == r {
        return true;
    }
    if l.size() != r.size() {
        return false;
    }
    let begin = l.begin();
    let end = l.end();
    while ne_tree_const_iterator(begin, end) {
        let c = begin.deref();
        if eq_tree_const_iterator(r.find(c.first.p()), r.end()) {
            return false;
        }
        begin.inc();
    }
    true
}
