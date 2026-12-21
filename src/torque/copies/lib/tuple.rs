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
    __forward_args, __ignore_type, __swallow, __tuple_impl, __tuple_leaf, get_mut_0_2, get_mut_1_2, tuple_2,
};
use crate::lib::type_traits::__type_list;
use crate::lib::utility::__integer_sequence_2;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for __tuple_leaf<1, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tuple_leaf<1, string>) { __tuple_leaf::<1, string>::destroy(&*this) }
}

impl __tuple_impl<usize, string> {
    #[inline]
    pub unsafe fn with___forward_args_usize(p1: __forward_args, __args: usize, __args_2: Ptr<string>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_5(__args_2),
        }
    }
}

impl rt::Destroy for __tuple_impl<usize, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tuple_impl<usize, string>) { __tuple_impl::<usize, string>::destroy_4(&*this) }
}

#[inline]
pub unsafe fn __memberwise_copy_assign(
    __dest: Ptr<tuple_2<Ptr<usize>, Ptr<__ignore_type>>>,
    __source: Ptr<TupleUsizeString>,
    p3: __integer_sequence_2,
) {
    __swallow(
        Ptr::to(&mut {
            *get_mut_0_2(__dest).m() = *get_copy(__source);
            0
        }),
        Ptr::to(&mut 0),
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign(
    __dest: Ptr<tuple_2<Ptr<usize>, Ptr<__ignore_type>>>,
    __source: Ptr<TupleUsizeString>,
    p3: __type_list<usize, string>,
    p4: __integer_sequence_2,
) {
    __swallow(
        Ptr::to(&mut {
            *get_mut_0_2(__dest).m() = *get_mut_0(__source);
            0
        }),
        Ptr::to(&mut 0),
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_2(
    __dest: Ptr<tuple_2<Ptr<usize>, Ptr<string>>>,
    __source: Ptr<TupleUsizeString>,
    p3: __type_list<usize, string>,
    p4: __integer_sequence_2,
) {
    __swallow(
        Ptr::to(&mut {
            *get_mut_0_2(__dest).m() = *get_mut_0(__source);
            0
        }),
        Ptr::to(&mut {
            get_mut_1_2(__dest).assign_move(get_mut_1(__source));
            0
        }),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleUsizeString {
    pub __base: __tuple_impl<usize, string>,
}

impl TupleUsizeString {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_4(); }

    #[inline]
    pub unsafe fn new(__u: usize, __u_2: Ptr<string>) -> Self {
        Self {
            __base: __tuple_impl::<usize, string>::with___forward_args_usize(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }

    /// Copy and move constructors (including the allocator_arg_t variants)
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_copy_2(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_move_3(other.__base.p()) } }
}

impl tuple_2<Ptr<usize>, Ptr<__ignore_type>> {
    #[inline]
    pub unsafe fn assign(&self, __tuple: Ptr<TupleUsizeString>) -> Ptr<Self> {
        __memberwise_copy_assign(self.p(), __tuple, rt::zeroed!(__integer_sequence_2));
        self.p()
    }
}

impl rt::Destroy for TupleUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleUsizeString) { TupleUsizeString::destroy(&*this) }
}

// get

#[inline]
pub unsafe fn get_mut_0(__t: Ptr<TupleUsizeString>) -> Ptr<usize> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_1(__t: Ptr<TupleUsizeString>) -> Ptr<string> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_copy(__t: Ptr<TupleUsizeString>) -> Ptr<usize> { __t.__base.get() }

#[inline]
pub unsafe fn get(__t: Ptr<TupleUsizeString>) -> Ptr<usize> { __t.__base.get_mut() }
