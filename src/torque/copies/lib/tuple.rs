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

use crate::lib::__tuple::ignore::__ignore_type;
use crate::lib::__type_traits::type_list::__type_list_usize_string;
use crate::lib::__utility::integer_sequence::__integer_sequence_usize_0_1;
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    __Cr___tuple_leaf_1_string_ref_0_ff3f8, __Cr___tuple_leaf_ee905, __forward_args, __swallow,
    __tuple_leaf_1_string_0, tuple_usize_ref___ignore_type_ref, tuple_usize_ref_string_ref, tuple_usize_string,
};

impl rt::Destroy for __tuple_leaf_1_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tuple_leaf_1_string_0) { __tuple_leaf_1_string_0::__Cr_dtor_def0b(this) }
}

impl __tuple_leaf_1_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_string_ref_373_7b27b(this: *mut Self, __t: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).__value_, __t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_56d6 {
    pub base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_ee905<0, *mut usize>,
    pub base___tuple_leaf_1___ignore_type_ref_0: __Cr___tuple_leaf_ee905<1, *const __ignore_type>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_32e9 {
    pub base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_ee905<0, *mut usize>,
    pub base___tuple_leaf_1_string_ref_0: __Cr___tuple_leaf_1_string_ref_0_ff3f8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_8d0e {
    pub base___tuple_leaf_0_usize_0: __Cr___tuple_leaf_ee905<0, usize>,
    pub base___tuple_leaf_1_string_0: __tuple_leaf_1_string_0,
}

impl rt::Destroy for __tuple_impl_8d0e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tuple_impl_8d0e) { __tuple_impl_8d0e::dtor(this) }
}

impl __tuple_impl_8d0e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __tuple_leaf_1_string_0::__Cr_dtor_def0b(&raw mut (*this).base___tuple_leaf_1_string_0);
    }

    #[inline]
    pub unsafe fn ctor_usize_ref_string_ref(
        this: *mut Self,
        p1: __forward_args,
        __args: usize,
        __args_3: *mut basic_string<i8>,
    ) {
        *(this as *mut __Cr___tuple_leaf_ee905<0, usize>) =
            __Cr___tuple_leaf_ee905::<0, usize>::__Cr_new_T_373_ff57d(__args);
        __tuple_leaf_1_string_0::__Cr_ctor_string_ref_0_string_ref_373_7b27b(
            &raw mut (*this).base___tuple_leaf_1_string_0,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___tuple_impl_8d0e_ref_e4f64(this: *mut Self, p1: *const Self) {
        *(this as *mut __Cr___tuple_leaf_ee905<0, usize>) = (*p1).base___tuple_leaf_0_usize_0;
        __tuple_leaf_1_string_0::__Cr_ctor_T_45b8f(
            &raw mut (*this).base___tuple_leaf_1_string_0,
            &raw const (*p1).base___tuple_leaf_1_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___tuple_impl_8d0e_ref_6987a(this: *mut Self, p1: *mut Self) {
        *(this as *mut __Cr___tuple_leaf_ee905<0, usize>) = (*p1).base___tuple_leaf_0_usize_0;
        __tuple_leaf_1_string_0::__Cr_ctor_T_98abb(
            &raw mut (*this).base___tuple_leaf_1_string_0,
            &raw mut (*p1).base___tuple_leaf_1_string_0,
        );
    }
}

impl __tuple_impl_56d6 {
    #[inline]
    pub unsafe fn new_usize_ref___ignore_type_ref(
        p1: __forward_args,
        __args: *mut usize,
        __args_3: *const __ignore_type,
    ) -> Self {
        Self {
            base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_ee905::<0, *mut usize>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1___ignore_type_ref_0:
                __Cr___tuple_leaf_ee905::<1, *const __ignore_type>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_32e9 {
    #[inline]
    pub unsafe fn new_usize_ref_string_ref(
        p1: __forward_args,
        __args: *mut usize,
        __args_3: *mut basic_string<i8>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_ee905::<0, *mut usize>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_string_ref_0: __Cr___tuple_leaf_1_string_ref_0_ff3f8::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[inline]
pub unsafe fn __memberwise_copy_assign_4db8(
    __dest: *mut tuple_usize_ref___ignore_type_ref,
    __source: *const tuple_usize_string,
    p3: __integer_sequence_usize_0_1,
) {
    __swallow(
        &mut {
            *get_0_usize_ref___ignore_type_ref(__dest) = *get_0_usize_string_1094(__source);
            0
        },
        &mut 0,
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_45e2(
    __dest: *mut tuple_usize_ref___ignore_type_ref,
    __source: *mut tuple_usize_string,
    p3: __type_list_usize_string,
    p4: __integer_sequence_usize_0_1,
) {
    __swallow(
        &mut {
            *get_0_usize_ref___ignore_type_ref(__dest) = *get_0_usize_string(__source);
            0
        },
        &mut 0,
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_012c(
    __dest: *mut tuple_usize_ref_string_ref,
    __source: *mut tuple_usize_string,
    p3: __type_list_usize_string,
    p4: __integer_sequence_usize_0_1,
) {
    __swallow(
        &mut {
            *get_0_usize_ref_string_ref(__dest) = *get_0_usize_string(__source);
            0
        },
        &mut {
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                get_1_usize_ref_string_ref(__dest),
                get_1_usize_string(__source),
            );
            0
        },
    );
}

impl rt::Destroy for tuple_usize_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_usize_string) { tuple_usize_string::__Cr_dtor_d3199(this) }
}

impl tuple_usize_string {
    #[inline]
    pub unsafe fn __Cr_dtor_d3199(this: *mut Self) { __tuple_impl_8d0e::dtor(&raw mut (*this).__base_); }

    #[inline]
    pub unsafe fn ctor_usize_ref_string_ref_0(this: *mut Self, __u: usize, __u_2: *mut basic_string<i8>) {
        __tuple_impl_8d0e::ctor_usize_ref_string_ref(
            &raw mut (*this).__base_,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    /// Copy and move constructors (including the allocator_arg_t variants)
    #[inline]
    pub unsafe fn __Cr_ctor_tuple_usize_string_ref_9d393(this: *mut Self, p1: *const Self) {
        __tuple_impl_8d0e::__Cr_ctor___tuple_impl_8d0e_ref_e4f64(&raw mut (*this).__base_, &raw const (*p1).__base_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_usize_string_ref_612ae(this: *mut Self, p1: *mut Self) {
        __tuple_impl_8d0e::__Cr_ctor___tuple_impl_8d0e_ref_6987a(&raw mut (*this).__base_, &raw mut (*p1).__base_);
    }
}

impl tuple_usize_ref___ignore_type_ref {
    /// tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new__And_0_usize_ref___ignore_type_ref_596(__t: *mut usize, __t_2: *const __ignore_type) -> Self {
        Self {
            __base_: __tuple_impl_56d6::new_usize_ref___ignore_type_ref(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_assign_usize_string_0(this: *mut Self, __tuple: *const tuple_usize_string) -> *mut Self {
        __memberwise_copy_assign_4db8(this, __tuple, rt::zeroed!(__integer_sequence_usize_0_1));
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_usize_string_0_tuple_usize_string_ref_853_27145(
        this: *mut Self,
        __tuple: *mut tuple_usize_string,
    ) -> *mut Self {
        __memberwise_forward_assign_45e2(
            this,
            __tuple,
            rt::zeroed!(__type_list_usize_string),
            rt::zeroed!(__integer_sequence_usize_0_1),
        );
        this
    }
}

impl tuple_usize_ref_string_ref {
    #[inline]
    pub unsafe fn new__And_0_usize_ref_string_ref_596(__t: *mut usize, __t_2: *mut basic_string<i8>) -> Self {
        Self {
            __base_: __tuple_impl_32e9::new_usize_ref_string_ref(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_usize_string_0_tuple_usize_string_ref_853_e725e(
        this: *mut Self,
        __tuple: *mut tuple_usize_string,
    ) -> *mut Self {
        __memberwise_forward_assign_012c(
            this,
            __tuple,
            rt::zeroed!(__type_list_usize_string),
            rt::zeroed!(__integer_sequence_usize_0_1),
        );
        this
    }
}

// get

#[inline]
pub unsafe fn get_0_usize_ref___ignore_type_ref(__t: *mut tuple_usize_ref___ignore_type_ref) -> *mut usize {
    __Cr___tuple_leaf_ee905::<0, *mut usize>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_ref_0)
}

#[inline]
pub unsafe fn get_0_usize_ref_string_ref(__t: *mut tuple_usize_ref_string_ref) -> *mut usize {
    __Cr___tuple_leaf_ee905::<0, *mut usize>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_ref_0)
}

#[inline]
pub unsafe fn get_0_usize_string(__t: *mut tuple_usize_string) -> *mut usize {
    __Cr___tuple_leaf_ee905::<0, usize>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_0)
}

#[inline]
pub unsafe fn get_1_usize_ref_string_ref(__t: *mut tuple_usize_ref_string_ref) -> *mut basic_string<i8> {
    __Cr___tuple_leaf_1_string_ref_0_ff3f8::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_string_ref_0)
}

#[inline]
pub unsafe fn get_1_usize_string(__t: *mut tuple_usize_string) -> *mut basic_string<i8> {
    __tuple_leaf_1_string_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_string_0)
}

#[inline]
pub unsafe fn get_0_usize_string_1094(__t: *const tuple_usize_string) -> *const usize {
    __Cr___tuple_leaf_ee905::<0, usize>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_0_usize_0)
}

#[inline]
pub unsafe fn get_0_usize_string_1102(__t: *mut tuple_usize_string) -> *mut usize {
    __Cr___tuple_leaf_ee905::<0, usize>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_0)
}

// tie

#[inline]
pub unsafe fn tie_usize_const___ignore_type(
    __t: *mut usize,
    __t_2: *const __ignore_type,
) -> tuple_usize_ref___ignore_type_ref {
    tuple_usize_ref___ignore_type_ref::new__And_0_usize_ref___ignore_type_ref_596(__t, __t_2)
}

#[inline]
pub unsafe fn tie_usize_string(__t: *mut usize, __t_2: *mut basic_string<i8>) -> tuple_usize_ref_string_ref {
    tuple_usize_ref_string_ref::new__And_0_usize_ref_string_ref_596(__t, __t_2)
}

#[inline]
pub unsafe fn make_tuple_usize_ref_string_ref(ret: *mut tuple_usize_string, __t: usize, __t_2: *mut basic_string<i8>) {
    tuple_usize_string::ctor_usize_ref_string_ref_0(ret, __t, __t_2);
}
