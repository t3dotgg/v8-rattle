//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/swap.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::core_::builder::{BindingInfo, Variable};
use crate::experimental::redline::engine::fuzzer::SignatureInfo;
use crate::experimental::redline::mutators::explore::Action;
use crate::lib::map::MapUsizeString;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{get_mut_tuple_ref_2, tuple_0, tuple_1};
use crate::lib::utility::{__integer_sequence, __integer_sequence_0, pair, piecewise_construct_t};
use rt::{Place as _, Ptr, Text as _};

impl pair<string, Action> {
    #[inline]
    pub unsafe fn destroy_action(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        self.m().first = string::new_copy(get_mut_tuple_ref_2(__first_args));
        self.second.construct();
    }
}

impl pair<string, MapUsizeString> {
    #[inline]
    pub unsafe fn destroy_string(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        self.m().first = string::new_copy(get_mut_tuple_ref_2(__first_args));
        self.second.construct();
    }
}

impl pair<string_view, BindingInfo> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_string_view(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string_view>>>,
        __second_args: Ptr<tuple_1<Ptr<BindingInfo>>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_2(__first_args),
            second: BindingInfo::new_move(get_mut_tuple_ref_2(__second_args)),
        }
    }
}

impl pair<usize, SignatureInfo> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }
}

impl pair<string, JsonValue> {
    #[inline]
    pub unsafe fn destroy_json_value(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn new_copy_string_basic_string(other: Ptr<Self>) -> Self {
        Self { first: string::new_copy(other.first.p()), second: JsonValue::new_copy(other.second.p()) }
    }

    #[inline]
    pub unsafe fn new_move_string_basic_string(other: Ptr<Self>) -> Self {
        Self { first: string::new_move(other.first.p()), second: JsonValue::new_move(other.second.p()) }
    }

    #[inline]
    pub unsafe fn with_u1_string_basic_string_json_value(__u1: Ptr<string>, __u2: Ptr<JsonValue>) -> Self {
        Self { first: string::new_move(__u1), second: JsonValue::new_move(__u2) }
    }

    #[inline]
    pub unsafe fn assign_json_value(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.first.assign_str_str_2(__p.first.p());
        self.second.assign(__p.second.p());
        self.p()
    }
}

impl pair<string, string> {
    #[inline]
    pub unsafe fn with_u1_string_basic_string_string(__u1: Ptr<string>, __u2: Ptr<string>) -> Self {
        Self { first: string::new_copy(__u1), second: string::new_copy(__u2) }
    }

    #[inline]
    pub unsafe fn assign_string(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.first.assign_str_str_2(__p.first.p());
        self.second.assign_str_str_2(__p.second.p());
        self.p()
    }
}

impl pair<u32, u8> {
    #[inline]
    pub unsafe fn with_u1_u32(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as u32, second: __u2 as u8 } }
}

#[inline]
pub unsafe fn swap(__x: Ptr<Variable>, __y: Ptr<Variable>) {
    let mut t = *__x;
    __x.assign_move(__y);
    __y.assign_move(t.p());
}
