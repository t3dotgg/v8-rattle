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

use crate::lib::string::basic_string;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkName;

/// Compute the total size of a pack of std::strings
pub unsafe fn size_impl() -> usize { 0 }

pub unsafe fn size_impl_string_string_f2ce(
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_3: *const basic_string<i8>,
    tail_4: *const basic_string<i8>,
    tail_5: *const basic_string<i8>,
    tail_6: *const basic_string<i8>,
    tail_7: *const basic_string<i8>,
    tail_8: *const basic_string<i8>,
) -> usize {
    <basic_string<i8>>::__Cr_size_const_a6eef(head)
        .wrapping_add(size_impl_string_string_f10a(tail, tail_3, tail_4, tail_5, tail_6, tail_7, tail_8))
}

pub unsafe fn size_impl_string_string_f10a(
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_3: *const basic_string<i8>,
    tail_4: *const basic_string<i8>,
    tail_5: *const basic_string<i8>,
    tail_6: *const basic_string<i8>,
    tail_7: *const basic_string<i8>,
) -> usize {
    <basic_string<i8>>::__Cr_size_const_a6eef(head)
        .wrapping_add(size_impl_string_string_7327(tail, tail_3, tail_4, tail_5, tail_6, tail_7))
}

pub unsafe fn size_impl_string_string_7327(
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_3: *const basic_string<i8>,
    tail_4: *const basic_string<i8>,
    tail_5: *const basic_string<i8>,
    tail_6: *const basic_string<i8>,
) -> usize {
    <basic_string<i8>>::__Cr_size_const_a6eef(head)
        .wrapping_add(size_impl_string_string_2a7e(tail, tail_3, tail_4, tail_5, tail_6))
}

pub unsafe fn size_impl_string_string_2a7e(
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_3: *const basic_string<i8>,
    tail_4: *const basic_string<i8>,
    tail_5: *const basic_string<i8>,
) -> usize {
    <basic_string<i8>>::__Cr_size_const_a6eef(head)
        .wrapping_add(size_impl_string_string_string_string(tail, tail_3, tail_4, tail_5))
}

pub unsafe fn size_impl_string_string_string_string(
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_3: *const basic_string<i8>,
    tail_4: *const basic_string<i8>,
) -> usize {
    <basic_string<i8>>::__Cr_size_const_a6eef(head).wrapping_add(size_impl_string_string_string(tail, tail_3, tail_4))
}

pub unsafe fn size_impl_string_string_string(
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_3: *const basic_string<i8>,
) -> usize {
    <basic_string<i8>>::__Cr_size_const_a6eef(head).wrapping_add(size_impl_string_string(tail, tail_3))
}

pub unsafe fn size_impl_string_string(head: *const basic_string<i8>, tail: *const basic_string<i8>) -> usize {
    <basic_string<i8>>::__Cr_size_const_a6eef(head).wrapping_add(size_impl_string(tail))
}

pub unsafe fn size_impl_string(head: *const basic_string<i8>) -> usize {
    <basic_string<i8>>::__Cr_size_const_a6eef(head).wrapping_add(size_impl())
}

pub unsafe fn join_impl_string_string_7a2d(
    s: *mut basic_string<i8>,
    delimiter: i8,
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_5: *const basic_string<i8>,
    tail_6: *const basic_string<i8>,
    tail_7: *const basic_string<i8>,
    tail_8: *const basic_string<i8>,
    tail_9: *const basic_string<i8>,
    tail_10: *const basic_string<i8>,
) {
    if !<basic_string<i8>>::__Cr_empty_const_672c8(s) && !<basic_string<i8>>::__Cr_empty_const_672c8(head) {
        <basic_string<i8>>::op_add_assign(s, delimiter);
    }
    <basic_string<i8>>::op_add_assign_string_ref(s, head);
    join_impl_string_string_3ef0(s, delimiter, tail, tail_5, tail_6, tail_7, tail_8, tail_9, tail_10);
}

pub unsafe fn join_impl_string_string_3ef0(
    s: *mut basic_string<i8>,
    delimiter: i8,
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_5: *const basic_string<i8>,
    tail_6: *const basic_string<i8>,
    tail_7: *const basic_string<i8>,
    tail_8: *const basic_string<i8>,
    tail_9: *const basic_string<i8>,
) {
    if !<basic_string<i8>>::__Cr_empty_const_672c8(s) && !<basic_string<i8>>::__Cr_empty_const_672c8(head) {
        <basic_string<i8>>::op_add_assign(s, delimiter);
    }
    <basic_string<i8>>::op_add_assign_string_ref(s, head);
    join_impl_string_string_c365(s, delimiter, tail, tail_5, tail_6, tail_7, tail_8, tail_9);
}

pub unsafe fn join_impl_string_string_c365(
    s: *mut basic_string<i8>,
    delimiter: i8,
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_5: *const basic_string<i8>,
    tail_6: *const basic_string<i8>,
    tail_7: *const basic_string<i8>,
    tail_8: *const basic_string<i8>,
) {
    if !<basic_string<i8>>::__Cr_empty_const_672c8(s) && !<basic_string<i8>>::__Cr_empty_const_672c8(head) {
        <basic_string<i8>>::op_add_assign(s, delimiter);
    }
    <basic_string<i8>>::op_add_assign_string_ref(s, head);
    join_impl_string_string_ac10(s, delimiter, tail, tail_5, tail_6, tail_7, tail_8);
}

pub unsafe fn join_impl_string_string_ac10(
    s: *mut basic_string<i8>,
    delimiter: i8,
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_5: *const basic_string<i8>,
    tail_6: *const basic_string<i8>,
    tail_7: *const basic_string<i8>,
) {
    if !<basic_string<i8>>::__Cr_empty_const_672c8(s) && !<basic_string<i8>>::__Cr_empty_const_672c8(head) {
        <basic_string<i8>>::op_add_assign(s, delimiter);
    }
    <basic_string<i8>>::op_add_assign_string_ref(s, head);
    join_impl_string_string_string_string(s, delimiter, tail, tail_5, tail_6, tail_7);
}

pub unsafe fn join_impl_string_string_string_string(
    s: *mut basic_string<i8>,
    delimiter: i8,
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_5: *const basic_string<i8>,
    tail_6: *const basic_string<i8>,
) {
    if !<basic_string<i8>>::__Cr_empty_const_672c8(s) && !<basic_string<i8>>::__Cr_empty_const_672c8(head) {
        <basic_string<i8>>::op_add_assign(s, delimiter);
    }
    <basic_string<i8>>::op_add_assign_string_ref(s, head);
    join_impl_string_string_string(s, delimiter, tail, tail_5, tail_6);
}

pub unsafe fn join_impl_string_string_string(
    s: *mut basic_string<i8>,
    delimiter: i8,
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
    tail_5: *const basic_string<i8>,
) {
    if !<basic_string<i8>>::__Cr_empty_const_672c8(s) && !<basic_string<i8>>::__Cr_empty_const_672c8(head) {
        <basic_string<i8>>::op_add_assign(s, delimiter);
    }
    <basic_string<i8>>::op_add_assign_string_ref(s, head);
    join_impl_string_string(s, delimiter, tail, tail_5);
}

pub unsafe fn join_impl_string_string(
    s: *mut basic_string<i8>,
    delimiter: i8,
    head: *const basic_string<i8>,
    tail: *const basic_string<i8>,
) {
    if !<basic_string<i8>>::__Cr_empty_const_672c8(s) && !<basic_string<i8>>::__Cr_empty_const_672c8(head) {
        <basic_string<i8>>::op_add_assign(s, delimiter);
    }
    <basic_string<i8>>::op_add_assign_string_ref(s, head);
    join_impl_string(s, delimiter, tail);
}

pub unsafe fn join_impl_string(s: *mut basic_string<i8>, delimiter: i8, head: *const basic_string<i8>) {
    if !<basic_string<i8>>::__Cr_empty_const_672c8(s) && !<basic_string<i8>>::__Cr_empty_const_672c8(head) {
        <basic_string<i8>>::op_add_assign(s, delimiter);
    }
    <basic_string<i8>>::op_add_assign_string_ref(s, head);
}

pub unsafe fn join_string_string_ac04(
    ret: *mut basic_string<i8>,
    delimiter: i8,
    ts: *const basic_string<i8>,
    ts_3: *const basic_string<i8>,
    ts_4: *const basic_string<i8>,
    ts_5: *const basic_string<i8>,
    ts_6: *const basic_string<i8>,
    ts_7: *const basic_string<i8>,
    ts_8: *const basic_string<i8>,
    ts_9: *const basic_string<i8>,
) {
    <basic_string<i8>>::ctor(ret);
    let _s = rt::guard(ret);
    <basic_string<i8>>::__Cr_reserve_usize_7eeac(
        ret,
        8usize.wrapping_add(size_impl_string_string_f2ce(ts, ts_3, ts_4, ts_5, ts_6, ts_7, ts_8, ts_9)),
    );
    join_impl_string_string_7a2d(ret, delimiter, ts, ts_3, ts_4, ts_5, ts_6, ts_7, ts_8, ts_9);
    core::mem::forget(_s);
}

impl BenchmarkName {
    pub unsafe fn str_(ret: *mut basic_string<i8>, this: *const Self) {
        join_string_string_ac04(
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
