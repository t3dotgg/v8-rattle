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
use crate::lib::tuple::{TupleImplMessage, TuplePromise, __forward_args, __tuple_leaf, get_mut_0, get_mut_1, get_mut_2_2};
use crate::lib::type_traits::TypeListPromise;
use crate::src::copies::lib::tuple::__swallow;
use crate::src::copies::lib::utility::__integer_sequence_3;

impl TupleImplMessage {
    #[inline]
    pub unsafe fn construct_with_forward_args_promise(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut Global<Promise>,
        __args_2: *mut Global<Message>,
        __args_3: *mut Global<Value>,
    ) {
        __tuple_leaf::<0, Global<Promise>>::construct_with_t(this as *mut __tuple_leaf<0, Global<Promise>>, __args);
        __tuple_leaf::<1, Global<Message>>::construct_with_t(&raw mut (*this).base___tuple_leaf_, __args_2);
        __tuple_leaf::<2, Global<Value>>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
    }

    #[inline]
    pub unsafe fn construct_move_promise(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, Global<Promise>>::construct_move(
            this as *mut __tuple_leaf<0, Global<Promise>>,
            other as *mut __tuple_leaf<0, Global<Promise>>,
        );
        __tuple_leaf::<1, Global<Message>>::construct_move(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*other).base___tuple_leaf_,
        );
        __tuple_leaf::<2, Global<Value>>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
    }
}

#[inline]
pub unsafe fn __memberwise_forward_assign(
    __dest: *mut TuplePromise,
    __source: *mut TuplePromise,
    p3: TypeListPromise,
    p4: __integer_sequence_3,
) {
    Global::<Promise>::assign(
        get_mut_0::<Global<Promise>, Global<Message>, Global<Value>>(__dest),
        get_mut_0::<Global<Promise>, Global<Message>, Global<Value>>(__source),
    );
    __swallow(
        &mut 0,
        &mut {
            Global::<Message>::assign(
                get_mut_1::<Global<Promise>, Global<Message>, Global<Value>>(__dest),
                get_mut_1::<Global<Promise>, Global<Message>, Global<Value>>(__source),
            );
            0
        },
        &mut {
            Global::<Value>::assign(
                get_mut_2_2::<Global<Promise>, Global<Message>, Global<Value>>(__dest),
                get_mut_2_2::<Global<Promise>, Global<Message>, Global<Value>>(__source),
            );
            0
        },
    );
}

impl TuplePromise {
    #[inline]
    pub unsafe fn construct_with_3_u_promise(
        this: *mut Self,
        __u: *mut Global<Promise>,
        __u_2: *mut Global<Message>,
        __u_3: *mut Global<Value>,
    ) {
        TupleImplMessage::construct_with_forward_args_promise(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    #[inline]
    pub unsafe fn construct_move_promise(this: *mut Self, other: *mut Self) {
        TupleImplMessage::construct_move_promise(&raw mut (*this).__base, &raw mut (*other).__base);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __tuple: *mut Self) -> *mut Self {
        __memberwise_forward_assign(this, __tuple, rt::zeroed!(TypeListPromise), rt::zeroed!(__integer_sequence_3));
        this
    }
}
