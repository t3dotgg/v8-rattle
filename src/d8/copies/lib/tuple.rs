// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_promise::Promise;
use crate::include::v8_value::Value;
use crate::lib::tuple::{TupleMessage, get_0_3, get_1_2, get_2_2};
use crate::lib::type_traits::TypeListMessage;
use crate::src::copies::lib::tuple::__swallow_i32;
use crate::src::copies::lib::utility::IntegerSequence0_1_2;

#[inline]
pub unsafe fn __memberwise_forward_assign(
    __dest: *mut TupleMessage,
    __source: *mut TupleMessage,
    p3: TypeListMessage,
    p4: IntegerSequence0_1_2,
) {
    Global::<Promise>::assign(
        get_0_3::<Global<Promise>, Global<Message>, Global<Value>>(__dest),
        get_0_3::<Global<Promise>, Global<Message>, Global<Value>>(__source),
    );
    __swallow_i32(
        &mut 0,
        &mut {
            Global::<Message>::assign(
                get_1_2::<Global<Promise>, Global<Message>, Global<Value>>(__dest),
                get_1_2::<Global<Promise>, Global<Message>, Global<Value>>(__source),
            );
            0
        },
        &mut {
            Global::<Value>::assign(
                get_2_2::<Global<Promise>, Global<Message>, Global<Value>>(__dest),
                get_2_2::<Global<Promise>, Global<Message>, Global<Value>>(__source),
            );
            0
        },
    );
}

impl TupleMessage {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __tuple: *mut Self) -> *mut Self {
        __memberwise_forward_assign(this, __tuple, rt::zeroed!(TypeListMessage), rt::zeroed!(IntegerSequence0_1_2));
        this
    }
}
