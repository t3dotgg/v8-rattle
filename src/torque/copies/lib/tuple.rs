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

use crate::lib::string::basic_string;
use crate::lib::tuple::{
    TupleImplStringBasicStringUsize, TupleLeafStringBasicString1, TupleStringBasicStringUsize, TupleStringRefUsize,
    __forward_args, __ignore_type, __swallow, __tuple_leaf, get_0_tuple_ref, get_0_tuple_ref_2, get_1_tuple_ref,
    get_1_tuple_ref_2, get_t_0_tuple_2, tuple_2,
};
use crate::lib::type_traits::TypeListString;
use crate::lib::utility::IntegerSequence0_1;

impl rt::Destroy for TupleLeafStringBasicString1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleLeafStringBasicString1) { TupleLeafStringBasicString1::destroy(this) }
}

impl TupleImplStringBasicStringUsize {
    #[inline]
    pub unsafe fn construct_with___forward_args_string(
        this: *mut Self,
        p1: __forward_args,
        __args: usize,
        __args_3: *mut basic_string<i8>,
    ) {
        *(this as *mut __tuple_leaf<0, usize>) = __tuple_leaf::<0, usize>::with_t(__args);
        TupleLeafStringBasicString1::construct_with_t_2(&raw mut (*this).base___tuple_leaf_, __args_3);
    }

    #[inline]
    pub unsafe fn construct_move_usize(this: *mut Self, p1: *mut Self) {
        *(this as *mut __tuple_leaf<0, usize>) = (*p1).base___tuple_leaf;
        TupleLeafStringBasicString1::construct_move(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*p1).base___tuple_leaf_,
        );
    }
}

impl rt::Destroy for TupleImplStringBasicStringUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleImplStringBasicStringUsize) { TupleImplStringBasicStringUsize::destroy(this) }
}

#[inline]
pub unsafe fn __memberwise_copy_assign(
    __dest: *mut tuple_2<*mut usize, *const __ignore_type>,
    __source: *const TupleStringBasicStringUsize,
    p3: IntegerSequence0_1,
) {
    __swallow(
        &mut {
            *get_0_tuple_ref_2::<*mut usize, *const __ignore_type>(__dest) =
                *get_t_0_tuple_2::<usize, basic_string<i8>>(__source);
            0
        },
        &mut 0,
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign(
    __dest: *mut tuple_2<*mut usize, *const __ignore_type>,
    __source: *mut TupleStringBasicStringUsize,
    p3: TypeListString,
    p4: IntegerSequence0_1,
) {
    __swallow(
        &mut {
            *get_0_tuple_ref_2::<*mut usize, *const __ignore_type>(__dest) =
                *get_0_tuple_ref::<usize, basic_string<i8>>(__source);
            0
        },
        &mut 0,
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_2(
    __dest: *mut TupleStringRefUsize,
    __source: *mut TupleStringBasicStringUsize,
    p3: TypeListString,
    p4: IntegerSequence0_1,
) {
    __swallow(
        &mut {
            *get_0_tuple_ref_2::<*mut usize, *mut basic_string<i8>>(__dest) =
                *get_0_tuple_ref::<usize, basic_string<i8>>(__source);
            0
        },
        &mut {
            <basic_string<i8>>::assign_move(
                get_1_tuple_ref_2::<*mut usize, *mut basic_string<i8>>(__dest),
                get_1_tuple_ref::<usize, basic_string<i8>>(__source),
            );
            0
        },
    );
}

impl TupleStringBasicStringUsize {
    #[inline]
    pub unsafe fn construct_with_u_string(this: *mut Self, __u: usize, __u_2: *mut basic_string<i8>) {
        TupleImplStringBasicStringUsize::construct_with___forward_args_string(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_move_usize(this: *mut Self, p1: *mut Self) {
        TupleImplStringBasicStringUsize::construct_move_usize(&raw mut (*this).__base, &raw mut (*p1).__base);
    }
}

impl tuple_2<*mut usize, *const __ignore_type> {
    #[inline]
    pub unsafe fn assign_usize(this: *mut Self, __tuple: *const TupleStringBasicStringUsize) -> *mut Self {
        __memberwise_copy_assign(this, __tuple, rt::zeroed!(IntegerSequence0_1));
        this
    }
}

impl rt::Destroy for TupleStringBasicStringUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleStringBasicStringUsize) { TupleStringBasicStringUsize::destroy_2(this) }
}
