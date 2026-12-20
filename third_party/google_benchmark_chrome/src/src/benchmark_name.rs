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
// From third_party/google_benchmark_chrome/src/src/benchmark_name.cc

use crate::lib::string::string;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkName;

/// Compute the total size of a pack of std::strings
pub unsafe fn size_impl() -> usize { 0 }

pub unsafe fn size_impl_with_head_with_7_tail(
    head: *const string,
    tail: *const string,
    tail_2: *const string,
    tail_3: *const string,
    tail_4: *const string,
    tail_5: *const string,
    tail_6: *const string,
    tail_7: *const string,
) -> usize {
    string::size(head)
        .wrapping_add(size_impl_with_head_with_6_tail(tail, tail_2, tail_3, tail_4, tail_5, tail_6, tail_7))
}

pub unsafe fn size_impl_with_head_with_6_tail(
    head: *const string,
    tail: *const string,
    tail_2: *const string,
    tail_3: *const string,
    tail_4: *const string,
    tail_5: *const string,
    tail_6: *const string,
) -> usize {
    string::size(head).wrapping_add(size_impl_with_head_with_5_tail(tail, tail_2, tail_3, tail_4, tail_5, tail_6))
}

pub unsafe fn size_impl_with_head_with_5_tail(
    head: *const string,
    tail: *const string,
    tail_2: *const string,
    tail_3: *const string,
    tail_4: *const string,
    tail_5: *const string,
) -> usize {
    string::size(head).wrapping_add(size_impl_with_head_with_4_tail(tail, tail_2, tail_3, tail_4, tail_5))
}

pub unsafe fn size_impl_with_head_with_4_tail(
    head: *const string,
    tail: *const string,
    tail_2: *const string,
    tail_3: *const string,
    tail_4: *const string,
) -> usize {
    string::size(head).wrapping_add(size_impl_with_head_with_3_tail(tail, tail_2, tail_3, tail_4))
}

pub unsafe fn size_impl_with_head_with_3_tail(
    head: *const string,
    tail: *const string,
    tail_2: *const string,
    tail_3: *const string,
) -> usize {
    string::size(head).wrapping_add(size_impl_with_head_with_2_tail(tail, tail_2, tail_3))
}

pub unsafe fn size_impl_with_head_with_2_tail(
    head: *const string,
    tail: *const string,
    tail_2: *const string,
) -> usize {
    string::size(head).wrapping_add(size_impl_with_head_with_tail(tail, tail_2))
}

pub unsafe fn size_impl_with_head_with_tail(head: *const string, tail: *const string) -> usize {
    string::size(head).wrapping_add(size_impl_with_head(tail))
}

pub unsafe fn size_impl_with_head(head: *const string) -> usize { string::size(head).wrapping_add(size_impl()) }

pub unsafe fn join_impl_with_7_tail(
    s: *mut string,
    delimiter: i8,
    head: *const string,
    tail: *const string,
    tail_2: *const string,
    tail_3: *const string,
    tail_4: *const string,
    tail_5: *const string,
    tail_6: *const string,
    tail_7: *const string,
) {
    if !string::empty(s) && !string::empty(head) {
        string::add_assign_i8(s, delimiter);
    }
    string::add_assign(s, head);
    join_impl_with_6_tail(s, delimiter, tail, tail_2, tail_3, tail_4, tail_5, tail_6, tail_7);
}

pub unsafe fn join_impl_with_6_tail(
    s: *mut string,
    delimiter: i8,
    head: *const string,
    tail: *const string,
    tail_2: *const string,
    tail_3: *const string,
    tail_4: *const string,
    tail_5: *const string,
    tail_6: *const string,
) {
    if !string::empty(s) && !string::empty(head) {
        string::add_assign_i8(s, delimiter);
    }
    string::add_assign(s, head);
    join_impl_with_5_tail(s, delimiter, tail, tail_2, tail_3, tail_4, tail_5, tail_6);
}

pub unsafe fn join_impl_with_5_tail(
    s: *mut string,
    delimiter: i8,
    head: *const string,
    tail: *const string,
    tail_2: *const string,
    tail_3: *const string,
    tail_4: *const string,
    tail_5: *const string,
) {
    if !string::empty(s) && !string::empty(head) {
        string::add_assign_i8(s, delimiter);
    }
    string::add_assign(s, head);
    join_impl_with_4_tail(s, delimiter, tail, tail_2, tail_3, tail_4, tail_5);
}

pub unsafe fn join_impl_with_4_tail(
    s: *mut string,
    delimiter: i8,
    head: *const string,
    tail: *const string,
    tail_2: *const string,
    tail_3: *const string,
    tail_4: *const string,
) {
    if !string::empty(s) && !string::empty(head) {
        string::add_assign_i8(s, delimiter);
    }
    string::add_assign(s, head);
    join_impl_with_3_tail(s, delimiter, tail, tail_2, tail_3, tail_4);
}

pub unsafe fn join_impl_with_3_tail(
    s: *mut string,
    delimiter: i8,
    head: *const string,
    tail: *const string,
    tail_2: *const string,
    tail_3: *const string,
) {
    if !string::empty(s) && !string::empty(head) {
        string::add_assign_i8(s, delimiter);
    }
    string::add_assign(s, head);
    join_impl_with_2_tail(s, delimiter, tail, tail_2, tail_3);
}

pub unsafe fn join_impl_with_2_tail(
    s: *mut string,
    delimiter: i8,
    head: *const string,
    tail: *const string,
    tail_2: *const string,
) {
    if !string::empty(s) && !string::empty(head) {
        string::add_assign_i8(s, delimiter);
    }
    string::add_assign(s, head);
    join_impl_with_tail(s, delimiter, tail, tail_2);
}

pub unsafe fn join_impl_with_tail(s: *mut string, delimiter: i8, head: *const string, tail: *const string) {
    if !string::empty(s) && !string::empty(head) {
        string::add_assign_i8(s, delimiter);
    }
    string::add_assign(s, head);
    join_impl(s, delimiter, tail);
}

pub unsafe fn join_impl(s: *mut string, delimiter: i8, head: *const string) {
    if !string::empty(s) && !string::empty(head) {
        string::add_assign_i8(s, delimiter);
    }
    string::add_assign(s, head);
}

pub unsafe fn join(
    ret: *mut string,
    delimiter: i8,
    ts: *const string,
    ts_2: *const string,
    ts_3: *const string,
    ts_4: *const string,
    ts_5: *const string,
    ts_6: *const string,
    ts_7: *const string,
    ts_8: *const string,
) {
    *ret = string::new();
    let _s = rt::guard(ret);
    string::reserve(
        ret,
        8usize.wrapping_add(size_impl_with_head_with_7_tail(ts, ts_2, ts_3, ts_4, ts_5, ts_6, ts_7, ts_8)),
    );
    join_impl_with_7_tail(ret, delimiter, ts, ts_2, ts_3, ts_4, ts_5, ts_6, ts_7, ts_8);
    core::mem::forget(_s);
}

impl BenchmarkName {
    pub unsafe fn str(ret: *mut string, this: *const Self) {
        join(
            ret,
            b'/' as i8,
            &raw const (*this).function_name,
            &raw const (*this).args,
            &raw const (*this).min_time,
            &raw const (*this).min_warmup_time,
            &raw const (*this).iterations,
            &raw const (*this).repetitions,
            &raw const (*this).time_type,
            &raw const (*this).threads,
        );
    }
}
