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
    MapCounter, __map_const_iterator, __map_iterator, eq, eq_tree_const_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeConstIteratorStringValueTypeCounter, TreeIteratorCounter, __tree_node};
use crate::lib::utility::PairStringBasicStringConstCounter;
use crate::opaque::ValueTypeCounter;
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

pub unsafe fn finish_user_counters(l: *mut MapCounter, iterations: isize, cpu_time: f64, num_threads: f64) {
    let mut begin = MapCounter::begin(l);
    let end = MapCounter::end(l);
    while ne::<basic_string<i8>, Counter, __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>>(begin, end)
    {
        let c = __map_iterator::<TreeIteratorCounter>::deref(&raw const begin);
        (*c).second.value = finish((*c).second, iterations, cpu_time, num_threads);
        __map_iterator::<TreeIteratorCounter>::inc(&raw mut begin);
    }
}

pub unsafe fn increment(l: *mut MapCounter, r: *const MapCounter) {
    // add counters present in both or just in *l
    let mut begin = MapCounter::begin(l);
    let end = MapCounter::end(l);
    while ne::<basic_string<i8>, Counter, __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>>(begin, end)
    {
        let c = __map_iterator::<TreeIteratorCounter>::deref(&raw const begin);
        let it = MapCounter::find_const(r, &raw const (*c).first);
        if ne_tree_const_iterator::<
            basic_string<i8>,
            Counter,
            __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
        >(it, MapCounter::end_const(r))
        {
            (*c).second.value = *Counter::to_f64_ref(&raw mut (*c).second)
                + *Counter::to_f64(
                    &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::arrow(&raw const it))
                        .second,
                );
        }
        __map_iterator::<TreeIteratorCounter>::inc(&raw mut begin);
    }
    // add counters present in r, but not in *l
    let mut begin_2 = MapCounter::begin_const(r);
    let end_2 = MapCounter::end_const(r);
    while ne_tree_const_iterator::<
        basic_string<i8>,
        Counter,
        __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
    >(begin_2, end_2)
    {
        let tc = __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::deref(&raw const begin_2);
        let it = MapCounter::find(l, &raw const (*tc).first);
        if eq::<basic_string<i8>, Counter, __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>>(
            it,
            MapCounter::end(l),
        ) {
            let to = MapCounter::index(l, &raw const (*tc).first);
            *to = (*tc).second;
        }
        __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::inc(&raw mut begin_2);
    }
}

pub unsafe fn same_names(l: *const MapCounter, r: *const MapCounter) -> bool {
    if l == r {
        return true;
    }
    if MapCounter::size(l) != MapCounter::size(r) {
        return false;
    }
    let mut begin = MapCounter::begin_const(l);
    let end = MapCounter::end_const(l);
    while ne_tree_const_iterator::<
        basic_string<i8>,
        Counter,
        __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
    >(begin, end)
    {
        let c = __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::deref(&raw const begin);
        if eq_tree_const_iterator::<
            basic_string<i8>,
            Counter,
            __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
        >(MapCounter::find_const(r, &raw const (*c).first), MapCounter::end_const(r))
        {
            return false;
        }
        __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::inc(&raw mut begin);
    }
    true
}
