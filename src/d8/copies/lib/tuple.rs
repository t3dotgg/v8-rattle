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
use crate::lib::__type_traits::type_list::__type_list_Global_Promise_2cd9;
use crate::lib::tuple::{
    __forward_args, __tuple_leaf_0_Global_Promise_0, __tuple_leaf_1_Global_Message_0, __tuple_leaf_2_Global_Value_0,
    tuple_Global_Promise_67ea,
};
use crate::src::copies::lib::__utility::integer_sequence::__integer_sequence_usize_0_1_2;
use crate::src::copies::lib::tuple::__swallow_i32_i32_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_5697 {
    pub base___tuple_leaf_0_Global_Promise_0: __tuple_leaf_0_Global_Promise_0,
    pub base___tuple_leaf_1_Global_Message_0: __tuple_leaf_1_Global_Message_0,
    pub base___tuple_leaf_2_Global_Value_0: __tuple_leaf_2_Global_Value_0,
}

impl __tuple_impl_5697 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __tuple_leaf_2_Global_Value_0::__Cr_dtor_b363d(&raw mut (*this).base___tuple_leaf_2_Global_Value_0);
        __tuple_leaf_1_Global_Message_0::__Cr_dtor_b363d(&raw mut (*this).base___tuple_leaf_1_Global_Message_0);
        __tuple_leaf_0_Global_Promise_0::__Cr_dtor_b363d(this as *mut __tuple_leaf_0_Global_Promise_0);
    }

    #[inline]
    pub unsafe fn ctor_Global_Promise_c11e(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut Global<Promise>,
        __args_3: *mut Global<Message>,
        __args_4: *mut Global<Value>,
    ) {
        __tuple_leaf_0_Global_Promise_0::__Cr_ctor_T_373_1368d(this as *mut __tuple_leaf_0_Global_Promise_0, __args);
        __tuple_leaf_1_Global_Message_0::__Cr_ctor_T_373_1368d(
            &raw mut (*this).base___tuple_leaf_1_Global_Message_0,
            __args_3,
        );
        __tuple_leaf_2_Global_Value_0::__Cr_ctor_T_373_1368d(
            &raw mut (*this).base___tuple_leaf_2_Global_Value_0,
            __args_4,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __tuple_leaf_0_Global_Promise_0::__Cr_ctor_T_77abd(
            this as *mut __tuple_leaf_0_Global_Promise_0,
            p1 as *mut __tuple_leaf_0_Global_Promise_0,
        );
        __tuple_leaf_1_Global_Message_0::__Cr_ctor_T_77abd(
            &raw mut (*this).base___tuple_leaf_1_Global_Message_0,
            &raw mut (*p1).base___tuple_leaf_1_Global_Message_0,
        );
        __tuple_leaf_2_Global_Value_0::__Cr_ctor_T_77abd(
            &raw mut (*this).base___tuple_leaf_2_Global_Value_0,
            &raw mut (*p1).base___tuple_leaf_2_Global_Value_0,
        );
    }
}

#[inline]
pub unsafe fn __memberwise_forward_assign_7d26(
    __dest: *mut tuple_Global_Promise_67ea,
    __source: *mut tuple_Global_Promise_67ea,
    p3: __type_list_Global_Promise_2cd9,
    p4: __integer_sequence_usize_0_1_2,
) {
    Global::<Promise>::op_assign(get_0_Global_Promise_0ea1(__dest), get_0_Global_Promise_0ea1(__source));
    __swallow_i32_i32_i32(
        &mut 0,
        &mut {
            Global::<Message>::op_assign(get_1_Global_Promise_7b01(__dest), get_1_Global_Promise_7b01(__source));
            0
        },
        &mut {
            Global::<Value>::op_assign(get_2_Global_Promise_ed30(__dest), get_2_Global_Promise_ed30(__source));
            0
        },
    );
}

impl tuple_Global_Promise_67ea {
    #[inline]
    pub unsafe fn __Cr_dtor_8d8b2(this: *mut Self) { __tuple_impl_5697::dtor(&raw mut (*this).__base_); }

    #[inline]
    pub unsafe fn ctor_Global_Promise_852a(
        this: *mut Self,
        __u: *mut Global<Promise>,
        __u_2: *mut Global<Message>,
        __u_3: *mut Global<Value>,
    ) {
        __tuple_impl_5697::ctor_Global_Promise_c11e(
            &raw mut (*this).__base_,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_Global_Promise_67ea_ref(this: *mut Self, p1: *mut Self) {
        __tuple_impl_5697::ctor(&raw mut (*this).__base_, &raw mut (*p1).__base_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __tuple: *mut Self) -> *mut Self {
        __memberwise_forward_assign_7d26(
            this,
            __tuple,
            rt::zeroed!(__type_list_Global_Promise_2cd9),
            rt::zeroed!(__integer_sequence_usize_0_1_2),
        );
        this
    }
}

// get

#[inline]
pub unsafe fn get_0_Global_Promise_0ea1(__t: *mut tuple_Global_Promise_67ea) -> *mut Global<Promise> {
    __tuple_leaf_0_Global_Promise_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_Global_Promise_0)
}

#[inline]
pub unsafe fn get_1_Global_Promise_7b01(__t: *mut tuple_Global_Promise_67ea) -> *mut Global<Message> {
    __tuple_leaf_1_Global_Message_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_Global_Message_0)
}

#[inline]
pub unsafe fn get_2_Global_Promise_ed30(__t: *mut tuple_Global_Promise_67ea) -> *mut Global<Value> {
    __tuple_leaf_2_Global_Value_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_Global_Value_0)
}

#[inline]
pub unsafe fn get_1_Global_Promise_6b76(__t: *const tuple_Global_Promise_67ea) -> *const Global<Message> {
    __tuple_leaf_1_Global_Message_0::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_1_Global_Message_0,
    )
}

#[inline]
pub unsafe fn get_2_Global_Promise_8105(__t: *const tuple_Global_Promise_67ea) -> *const Global<Value> {
    __tuple_leaf_2_Global_Value_0::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_2_Global_Value_0)
}
