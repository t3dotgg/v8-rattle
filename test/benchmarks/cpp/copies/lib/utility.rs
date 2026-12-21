//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_template::ObjectTemplate;
use crate::lib::string::string;
use crate::lib::tuple::{get_mut_tuple_ref_2, tuple_0, tuple_1};
use crate::lib::utility::{__integer_sequence, __integer_sequence_0, pair, piecewise_construct_t};
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::PerFamilyRunReports;
use crate::third_party::google_benchmark_chrome::src::src::statistics::CounterStat;
use rt::{Place as _, Ptr, Text as _};

impl pair<i32, PerFamilyRunReports> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }
}

impl pair<string, CounterStat> {
    #[inline]
    pub unsafe fn destroy_counter_stat(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>> {
    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<WrapperTypeInfo>, __u2: Ptr<Global<ObjectTemplate>>) {
        self.m().first = __u1;
        self.second.construct_move(__u2);
    }
}

impl pair<string, Counter> {
    #[inline]
    pub unsafe fn with_pc_counter(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<string>>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_counter(
            __pc,
            __first_args.p(),
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_counter(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: string::new_copy(get_mut_tuple_ref_2(__first_args)),
            second: Counter::new(0.0, CounterFlags::Defaults, Counter::IS1000),
        }
    }
}

impl rt::Destroy for pair<string, f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, f64>) { pair::<string, f64>::destroy(&*this) }
}

impl rt::Destroy for pair<string, isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, isize>) { pair::<string, isize>::destroy(&*this) }
}
