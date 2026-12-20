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

use crate::lib::string::string;
use crate::lib::tuple::{
    __forward_args, __ignore_type, __swallow, __tuple_impl, __tuple_leaf, get_mut_0_5, get_mut_1_5, tuple_2, tuple_2_4,
};
use crate::lib::type_traits::__type_list;
use crate::lib::utility::__integer_sequence_2;

impl rt::Destroy for __tuple_leaf<1, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tuple_leaf<1, string>) { __tuple_leaf::<1, string>::destroy(this) }
}

impl __tuple_impl<usize, string> {
    #[inline]
    pub unsafe fn with___forward_args_usize(p1: __forward_args, __args: usize, __args_2: *mut string) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, string>::with_t_5::<()>(__args_2),
        }
    }
}

impl rt::Destroy for __tuple_impl<usize, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tuple_impl<usize, string>) { __tuple_impl::<usize, string>::destroy_5(this) }
}

#[inline]
pub unsafe fn __memberwise_copy_assign(
    __dest: *mut tuple_2_4<*mut usize, *const __ignore_type>,
    __source: *const TupleUsizeString,
    p3: __integer_sequence_2,
) {
    __swallow(
        &mut {
            *get_0_ref(__dest) = *get_usize_copy(__source);
            0
        },
        &mut 0,
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign(
    __dest: *mut tuple_2_4<*mut usize, *const __ignore_type>,
    __source: *mut TupleUsizeString,
    p3: __type_list<usize, string>,
    p4: __integer_sequence_2,
) {
    __swallow(
        &mut {
            *get_0_ref(__dest) = *get_0(__source);
            0
        },
        &mut 0,
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_2(
    __dest: *mut tuple_2<*mut usize, *mut string>,
    __source: *mut TupleUsizeString,
    p3: __type_list<usize, string>,
    p4: __integer_sequence_2,
) {
    __swallow(
        &mut {
            *get_mut_0_5::<usize, string>(__dest) = *get_0(__source);
            0
        },
        &mut {
            string::assign_move(get_mut_1_5::<usize, string>(__dest), get_1(__source));
            0
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleUsizeString {
    pub __base: __tuple_impl<usize, string>,
}

impl TupleUsizeString {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __tuple_impl::<usize, string>::destroy_5(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__u: usize, __u_2: *mut string) -> Self {
        Self {
            __base: __tuple_impl::<usize, string>::with___forward_args_usize(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }

    /// Copy and move constructors (including the allocator_arg_t variants)
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: __tuple_impl::<usize, string>::new_copy_2(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: __tuple_impl::<usize, string>::new_move_3(&raw mut (*other).__base) }
    }
}

impl tuple_2_4<*mut usize, *const __ignore_type> {
    /// tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new(__t: *mut usize, __t_2: *const __ignore_type) -> Self {
        Self {
            __base: __tuple_impl::<*mut usize, *const __ignore_type>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn assign_copy(this: *mut Self, __tuple: *const TupleUsizeString) -> *mut Self {
        __memberwise_copy_assign(this, __tuple, rt::zeroed!(__integer_sequence_2));
        this
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __tuple: *mut TupleUsizeString) -> *mut Self {
        __memberwise_forward_assign(
            this,
            __tuple,
            rt::zeroed!(__type_list<usize, string>),
            rt::zeroed!(__integer_sequence_2),
        );
        this
    }
}

impl rt::Destroy for TupleUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleUsizeString) { TupleUsizeString::destroy(this) }
}

// get

#[inline]
pub unsafe fn get_0_ref(__t: *mut tuple_2_4<*mut usize, *const __ignore_type>) -> *mut usize {
    __tuple_leaf::<0, *mut usize>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_0(__t: *mut TupleUsizeString) -> *mut usize {
    __tuple_leaf::<0, usize>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_1(__t: *mut TupleUsizeString) -> *mut string {
    __tuple_leaf::<1, string>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_usize_copy(__t: *const TupleUsizeString) -> *const usize {
    __tuple_leaf::<0, usize>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_usize(__t: *mut TupleUsizeString) -> *mut usize {
    __tuple_leaf::<0, usize>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}
