//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::string::string;
use crate::lib::tuple::{get_mut_tuple_ref_2, tuple_0, tuple_1};
use crate::lib::utility::{PairObject, __integer_sequence, __integer_sequence_0, pair, piecewise_construct_t};
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
use crate::src::codegen::tnode::TNode;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use rt::{Place as _, Ptr, Text as _};

impl pair<string, ProfileDataFromFileInternal> {
    #[inline]
    pub unsafe fn destroy_profile_data_from_file_internal(&self) {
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
        self.m().second = rt::zeroed!(ProfileDataFromFileInternal);
        self.second.construct();
    }
}

impl pair<Ptr<i8>, i32> {
    #[inline]
    pub unsafe fn with_u1_str_str(__u1: Ptr<i8>, __u2: usize) -> Self { Self { first: __u1, second: __u2 as i32 } }
}

impl pair<TNode<Object>, TNode<Boolean>> {
    #[inline]
    pub unsafe fn from_pair(__p: Ptr<PairObject>) -> Self {
        Self { first: __p.first, second: __p.second.to_t_node::<Boolean>() }
    }
}
