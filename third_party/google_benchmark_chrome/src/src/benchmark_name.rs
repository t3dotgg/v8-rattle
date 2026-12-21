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
use rt::{Place as _, Ptr, Text as _};

/// Compute the total size of a pack of std::strings
pub unsafe fn size_impl() -> usize { 0 }

pub unsafe fn size_impl_with_head_with_7_tail(
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
    tail_3: Ptr<string>,
    tail_4: Ptr<string>,
    tail_5: Ptr<string>,
    tail_6: Ptr<string>,
    tail_7: Ptr<string>,
) -> usize {
    head.size().wrapping_add(size_impl_with_head_with_6_tail(tail, tail_2, tail_3, tail_4, tail_5, tail_6, tail_7))
}

pub unsafe fn size_impl_with_head_with_6_tail(
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
    tail_3: Ptr<string>,
    tail_4: Ptr<string>,
    tail_5: Ptr<string>,
    tail_6: Ptr<string>,
) -> usize {
    head.size().wrapping_add(size_impl_with_head_with_5_tail(tail, tail_2, tail_3, tail_4, tail_5, tail_6))
}

pub unsafe fn size_impl_with_head_with_5_tail(
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
    tail_3: Ptr<string>,
    tail_4: Ptr<string>,
    tail_5: Ptr<string>,
) -> usize {
    head.size().wrapping_add(size_impl_with_head_with_4_tail(tail, tail_2, tail_3, tail_4, tail_5))
}

pub unsafe fn size_impl_with_head_with_4_tail(
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
    tail_3: Ptr<string>,
    tail_4: Ptr<string>,
) -> usize {
    head.size().wrapping_add(size_impl_with_head_with_3_tail(tail, tail_2, tail_3, tail_4))
}

pub unsafe fn size_impl_with_head_with_3_tail(
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
    tail_3: Ptr<string>,
) -> usize {
    head.size().wrapping_add(size_impl_with_head_with_2_tail(tail, tail_2, tail_3))
}

pub unsafe fn size_impl_with_head_with_2_tail(head: Ptr<string>, tail: Ptr<string>, tail_2: Ptr<string>) -> usize {
    head.size().wrapping_add(size_impl_with_head_with_tail(tail, tail_2))
}

pub unsafe fn size_impl_with_head_with_tail(head: Ptr<string>, tail: Ptr<string>) -> usize {
    head.size().wrapping_add(size_impl_with_head(tail))
}

pub unsafe fn size_impl_with_head(head: Ptr<string>) -> usize { head.size().wrapping_add(size_impl()) }

pub unsafe fn join_impl_with_7_tail(
    s: Ptr<string>,
    delimiter: i8,
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
    tail_3: Ptr<string>,
    tail_4: Ptr<string>,
    tail_5: Ptr<string>,
    tail_6: Ptr<string>,
    tail_7: Ptr<string>,
) {
    if !s.empty() && !head.empty() {
        s.add_assign_i8(delimiter);
    }
    s.add_assign(head);
    join_impl_with_6_tail(s, delimiter, tail, tail_2, tail_3, tail_4, tail_5, tail_6, tail_7);
}

pub unsafe fn join_impl_with_6_tail(
    s: Ptr<string>,
    delimiter: i8,
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
    tail_3: Ptr<string>,
    tail_4: Ptr<string>,
    tail_5: Ptr<string>,
    tail_6: Ptr<string>,
) {
    if !s.empty() && !head.empty() {
        s.add_assign_i8(delimiter);
    }
    s.add_assign(head);
    join_impl_with_5_tail(s, delimiter, tail, tail_2, tail_3, tail_4, tail_5, tail_6);
}

pub unsafe fn join_impl_with_5_tail(
    s: Ptr<string>,
    delimiter: i8,
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
    tail_3: Ptr<string>,
    tail_4: Ptr<string>,
    tail_5: Ptr<string>,
) {
    if !s.empty() && !head.empty() {
        s.add_assign_i8(delimiter);
    }
    s.add_assign(head);
    join_impl_with_4_tail(s, delimiter, tail, tail_2, tail_3, tail_4, tail_5);
}

pub unsafe fn join_impl_with_4_tail(
    s: Ptr<string>,
    delimiter: i8,
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
    tail_3: Ptr<string>,
    tail_4: Ptr<string>,
) {
    if !s.empty() && !head.empty() {
        s.add_assign_i8(delimiter);
    }
    s.add_assign(head);
    join_impl_with_3_tail(s, delimiter, tail, tail_2, tail_3, tail_4);
}

pub unsafe fn join_impl_with_3_tail(
    s: Ptr<string>,
    delimiter: i8,
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
    tail_3: Ptr<string>,
) {
    if !s.empty() && !head.empty() {
        s.add_assign_i8(delimiter);
    }
    s.add_assign(head);
    join_impl_with_2_tail(s, delimiter, tail, tail_2, tail_3);
}

pub unsafe fn join_impl_with_2_tail(
    s: Ptr<string>,
    delimiter: i8,
    head: Ptr<string>,
    tail: Ptr<string>,
    tail_2: Ptr<string>,
) {
    if !s.empty() && !head.empty() {
        s.add_assign_i8(delimiter);
    }
    s.add_assign(head);
    join_impl_with_tail(s, delimiter, tail, tail_2);
}

pub unsafe fn join_impl_with_tail(s: Ptr<string>, delimiter: i8, head: Ptr<string>, tail: Ptr<string>) {
    if !s.empty() && !head.empty() {
        s.add_assign_i8(delimiter);
    }
    s.add_assign(head);
    join_impl(s, delimiter, tail);
}

pub unsafe fn join_impl(s: Ptr<string>, delimiter: i8, head: Ptr<string>) {
    if !s.empty() && !head.empty() {
        s.add_assign_i8(delimiter);
    }
    s.add_assign(head);
}

pub unsafe fn join(
    ret: Ptr<string>,
    delimiter: i8,
    ts: Ptr<string>,
    ts_2: Ptr<string>,
    ts_3: Ptr<string>,
    ts_4: Ptr<string>,
    ts_5: Ptr<string>,
    ts_6: Ptr<string>,
    ts_7: Ptr<string>,
    ts_8: Ptr<string>,
) {
    *ret.m() = string::new();
    let _s = rt::guard(ret);
    ret.reserve(8usize.wrapping_add(size_impl_with_head_with_7_tail(ts, ts_2, ts_3, ts_4, ts_5, ts_6, ts_7, ts_8)));
    join_impl_with_7_tail(ret, delimiter, ts, ts_2, ts_3, ts_4, ts_5, ts_6, ts_7, ts_8);
    core::mem::forget(_s);
}

impl BenchmarkName {
    pub unsafe fn str(&self, ret: Ptr<string>) {
        join(
            ret,
            b'/' as i8,
            self.function_name.p(),
            self.args.p(),
            self.min_time.p(),
            self.min_warmup_time.p(),
            self.iterations.p(),
            self.repetitions.p(),
            self.time_type.p(),
            self.threads.p(),
        );
    }
}
