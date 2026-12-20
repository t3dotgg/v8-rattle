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
use crate::lib::__utility::integer_sequence::__integer_sequence_usize_0_1;
use crate::lib::string::string;
use crate::lib::tuple::{
    __Cr___tuple_leaf_0_string_ref_0_a892f, __Cr___tuple_leaf_0_string_ref_0_f8c4e,
    __Cr___tuple_leaf_0_usize_ref_0_0486f, __Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, __forward_args,
    __tuple_impl_2414, __tuple_impl_56d6, __tuple_impl_cf74, __tuple_leaf_0_usize_0,
    __tuple_leaf_1___ignore_type_ref_0, tuple, tuple_usize_ref___ignore_type_ref,
};
use crate::src::torque::ast::Expression;
use crate::src::torque::copies::lib::__type_traits::type_list::__type_list_usize_string;
use crate::src::torque::copies::lib::__utility::pair::pair_usize_Symbol_ptr;
use crate::src::torque::copies::lib::__vector::vector::vector_const_Type_ptr;
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::ClassType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_fn_ref_0 {
    pub __value_: *const Option<unsafe fn(*mut *const i8) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_vector_const_Type_ptr_ref_0 {
    pub __value_: *const vector_const_Type_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_ClassType_ptr_ref_0 {
    pub __value_: *const *const ClassType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_0_Expression_ptr_ref_0_be06c {
    pub __value_: *mut *const Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_0_Expression_ptr_ref_0_ef3da {
    pub __value_: *const *const Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_ExternMacro_ptr_ref_0 {
    pub __value_: *const *const ExternMacro,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_SourceId_ref_0 {
    pub __value_: *const SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_pair_usize_Symbol_ptr_ref_0 {
    pub __value_: *mut pair_usize_Symbol_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_string_ref_0 {
    pub __value_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_string_0 {
    pub __value_: string,
}

impl rt::Destroy for __tuple_leaf_1_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tuple_leaf_1_string_0) { __tuple_leaf_1_string_0::dtor(this) }
}

impl __tuple_leaf_1_string_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).__value_); }
}

impl __tuple_leaf_0_fn_ref_0 {
    #[inline]
    pub unsafe fn new_fn_ref_0(__t: *const Option<unsafe fn(*mut *const i8) -> bool>) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_0_string_ref_0_a892f {
    #[inline]
    pub unsafe fn __Cr_new_string_ref_0_string_ref_373_341a5(__t: *const string) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_vector_const_Type_ptr_ref_0 {
    #[inline]
    pub unsafe fn new_vector_const_Type_ptr_ref_0(__t: *const vector_const_Type_ptr) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_ClassType_ptr_ref_0 {
    #[inline]
    pub unsafe fn new_ClassType_ptr_ref_0(__t: *const *const ClassType) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_0_Expression_ptr_ref_0_be06c {
    #[inline]
    pub unsafe fn new_const_Expression_ptr_0(__t: *mut *const Expression) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_0_Expression_ptr_ref_0_ef3da {
    #[inline]
    pub unsafe fn new_Expression_ptr_ref_0(__t: *const *const Expression) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_ExternMacro_ptr_ref_0 {
    #[inline]
    pub unsafe fn new_ExternMacro_ptr_ref_0(__t: *const *const ExternMacro) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_SourceId_ref_0 {
    #[inline]
    pub unsafe fn new_SourceId_ref_0(__t: *const SourceId) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_pair_usize_Symbol_ptr_ref_0 {
    #[inline]
    pub unsafe fn new_pair_usize_Symbol_ptr_0(__t: *mut pair_usize_Symbol_ptr) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_0_string_ref_0_f8c4e {
    #[inline]
    pub unsafe fn __Cr_new_string_0_string_ref_373_1aebc(__t: *mut string) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_usize_0 {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_0_usize_ref_373_cedaf(__t: usize) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1___ignore_type_ref_0 {
    #[inline]
    pub unsafe fn __Cr_new___ignore_type_ref_0___ignore_type_ref_373_740d8(__t: *const __ignore_type) -> Self {
        Self { __value_: __t }
    }
}

impl __tuple_leaf_1_string_ref_0 {
    #[inline]
    pub unsafe fn __Cr_new_string_ref_0_string_ref_373_809af(__t: *mut string) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_string_0 {
    #[inline]
    pub unsafe fn ctor_string_ref_0(this: *mut Self, __t: *mut string) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___tuple_leaf_1_string_0_ref_7a79c(this: *mut Self, __t: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___tuple_leaf_1_string_0_ref_78d80(this: *mut Self, __t: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

impl __tuple_leaf_0_fn_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const Option<unsafe fn(*mut *const i8) -> bool> { (*this).__value_ }
}

impl __Cr___tuple_leaf_0_string_ref_0_a892f {
    #[inline]
    pub unsafe fn __Cr_get_4e4e6(this: *mut Self) -> *const string { (*this).__value_ }
}

impl __tuple_leaf_0_vector_const_Type_ptr_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const vector_const_Type_ptr { (*this).__value_ }
}

impl __tuple_leaf_0_ClassType_ptr_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const *const ClassType { (*this).__value_ }
}

impl __Cr___tuple_leaf_0_Expression_ptr_ref_0_be06c {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *const Expression { (*this).__value_ }
}

impl __Cr___tuple_leaf_0_Expression_ptr_ref_0_ef3da {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const *const Expression { (*this).__value_ }
}

impl __tuple_leaf_0_ExternMacro_ptr_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const *const ExternMacro { (*this).__value_ }
}

impl __tuple_leaf_0_SourceId_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const SourceId { (*this).__value_ }
}

impl __tuple_leaf_0_pair_usize_Symbol_ptr_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut pair_usize_Symbol_ptr { (*this).__value_ }
}

impl __Cr___tuple_leaf_0_string_ref_0_f8c4e {
    #[inline]
    pub unsafe fn __Cr_get_ffb00(this: *mut Self) -> *mut string { (*this).__value_ }
}

impl __tuple_leaf_0_usize_0 {
    #[inline]
    pub unsafe fn __Cr_get_096b4(this: *mut Self) -> *mut usize { &raw mut (*this).__value_ }
}

impl __tuple_leaf_1_string_ref_0 {
    #[inline]
    pub unsafe fn __Cr_get_b86d4(this: *mut Self) -> *mut string { (*this).__value_ }
}

impl __tuple_leaf_1_string_0 {
    #[inline]
    pub unsafe fn __Cr_get_e2ad1(this: *mut Self) -> *mut string { &raw mut (*this).__value_ }
}

impl __tuple_leaf_0_usize_0 {
    #[inline]
    pub unsafe fn __Cr_get_const_8157c(this: *const Self) -> *const usize { &raw const (*this).__value_ }
}

#[inline]
pub unsafe fn __swallow_i32_i32(p1: *mut i32, p2: *mut i32) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_32e9 {
    pub base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_0_usize_ref_0_0486f,
    pub base___tuple_leaf_1_string_ref_0: __tuple_leaf_1_string_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_8d0e {
    pub base___tuple_leaf_0_usize_0: __tuple_leaf_0_usize_0,
    pub base___tuple_leaf_1_string_0: __tuple_leaf_1_string_0,
}

impl rt::Destroy for __tuple_impl_8d0e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __tuple_impl_8d0e) { __tuple_impl_8d0e::dtor(this) }
}

impl __tuple_impl_8d0e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __tuple_leaf_1_string_0::dtor(&raw mut (*this).base___tuple_leaf_1_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_da7a {
    pub base: __tuple_leaf_0_fn_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_b800 {
    pub base: __tuple_leaf_0_vector_const_Type_ptr_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_7578 {
    pub base: __tuple_leaf_0_ClassType_ptr_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_05ad {
    pub base: __Cr___tuple_leaf_0_Expression_ptr_ref_0_be06c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_ccbf {
    pub base: __Cr___tuple_leaf_0_Expression_ptr_ref_0_ef3da,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_b080 {
    pub base: __tuple_leaf_0_ExternMacro_ptr_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_3789 {
    pub base: __tuple_leaf_0_SourceId_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_17c9 {
    pub base: __tuple_leaf_0_pair_usize_Symbol_ptr_ref_0,
}

impl __tuple_impl_56d6 {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref___ignore_type_ref___forward_args_usize_ref___ignore_type_ref_496_090dc(
        p1: __forward_args,
        __args: *mut usize,
        __args_3: *const __ignore_type,
    ) -> Self {
        Self {
            base___tuple_leaf_0_usize_ref_0:
                __Cr___tuple_leaf_0_usize_ref_0_0486f::__Cr_new_usize_ref_0_usize_ref_373_57eee(__args),
            base___tuple_leaf_1___ignore_type_ref_0:
                __tuple_leaf_1___ignore_type_ref_0::__Cr_new___ignore_type_ref_0___ignore_type_ref_373_740d8(__args_3),
        }
    }
}

impl __tuple_impl_32e9 {
    #[inline]
    pub unsafe fn new_usize_ref_string_ref(p1: __forward_args, __args: *mut usize, __args_3: *mut string) -> Self {
        Self {
            base___tuple_leaf_0_usize_ref_0:
                __Cr___tuple_leaf_0_usize_ref_0_0486f::__Cr_new_usize_ref_0_usize_ref_373_57eee(__args),
            base___tuple_leaf_1_string_ref_0: __tuple_leaf_1_string_ref_0::__Cr_new_string_ref_0_string_ref_373_809af(
                __args_3,
            ),
        }
    }
}

impl __tuple_impl_8d0e {
    #[inline]
    pub unsafe fn ctor_usize_ref_string_ref(this: *mut Self, p1: __forward_args, __args: usize, __args_3: *mut string) {
        *(this as *mut __tuple_leaf_0_usize_0) =
            __tuple_leaf_0_usize_0::__Cr_new_usize_ref_0_usize_ref_373_cedaf(__args);
        __tuple_leaf_1_string_0::ctor_string_ref_0(&raw mut (*this).base___tuple_leaf_1_string_0, __args_3);
    }
}

impl __tuple_impl_da7a {
    #[inline]
    pub unsafe fn new_fn_ref(p1: __forward_args, __args: *const Option<unsafe fn(*mut *const i8) -> bool>) -> Self {
        Self { base: __tuple_leaf_0_fn_ref_0::new_fn_ref_0(__args) }
    }
}

impl __tuple_impl_cf74 {
    #[inline]
    pub unsafe fn __Cr_new_string_ref___forward_args_string_ref_496_5867c(
        p1: __forward_args,
        __args: *const string,
    ) -> Self {
        Self { base: __Cr___tuple_leaf_0_string_ref_0_a892f::__Cr_new_string_ref_0_string_ref_373_341a5(__args) }
    }
}

impl __tuple_impl_b800 {
    #[inline]
    pub unsafe fn new_vector_const_Type_ptr_ref(p1: __forward_args, __args: *const vector_const_Type_ptr) -> Self {
        Self { base: __tuple_leaf_0_vector_const_Type_ptr_ref_0::new_vector_const_Type_ptr_ref_0(__args) }
    }
}

impl __tuple_impl_7578 {
    #[inline]
    pub unsafe fn new_ClassType_ptr_ref(p1: __forward_args, __args: *const *const ClassType) -> Self {
        Self { base: __tuple_leaf_0_ClassType_ptr_ref_0::new_ClassType_ptr_ref_0(__args) }
    }
}

impl __tuple_impl_05ad {
    #[inline]
    pub unsafe fn new_const_Expression_ptr(p1: __forward_args, __args: *mut *const Expression) -> Self {
        Self { base: __Cr___tuple_leaf_0_Expression_ptr_ref_0_be06c::new_const_Expression_ptr_0(__args) }
    }
}

impl __tuple_impl_ccbf {
    #[inline]
    pub unsafe fn new_Expression_ptr_ref(p1: __forward_args, __args: *const *const Expression) -> Self {
        Self { base: __Cr___tuple_leaf_0_Expression_ptr_ref_0_ef3da::new_Expression_ptr_ref_0(__args) }
    }
}

impl __tuple_impl_b080 {
    #[inline]
    pub unsafe fn new_ExternMacro_ptr_ref(p1: __forward_args, __args: *const *const ExternMacro) -> Self {
        Self { base: __tuple_leaf_0_ExternMacro_ptr_ref_0::new_ExternMacro_ptr_ref_0(__args) }
    }
}

impl __tuple_impl_3789 {
    #[inline]
    pub unsafe fn new_SourceId_ref(p1: __forward_args, __args: *const SourceId) -> Self {
        Self { base: __tuple_leaf_0_SourceId_ref_0::new_SourceId_ref_0(__args) }
    }
}

impl __tuple_impl_17c9 {
    #[inline]
    pub unsafe fn new_pair_usize_Symbol_ptr(p1: __forward_args, __args: *mut pair_usize_Symbol_ptr) -> Self {
        Self { base: __tuple_leaf_0_pair_usize_Symbol_ptr_ref_0::new_pair_usize_Symbol_ptr_0(__args) }
    }
}

impl __tuple_impl_2414 {
    #[inline]
    pub unsafe fn __Cr_new_string___forward_args_string_ref_496_7e5a6(p1: __forward_args, __args: *mut string) -> Self {
        Self { base: __Cr___tuple_leaf_0_string_ref_0_f8c4e::__Cr_new_string_0_string_ref_373_1aebc(__args) }
    }
}

impl __tuple_impl_8d0e {
    #[inline]
    pub unsafe fn __Cr_ctor___tuple_impl_8d0e_ref_e4f64(this: *mut Self, p1: *const Self) {
        *(this as *mut __tuple_leaf_0_usize_0) = (*p1).base___tuple_leaf_0_usize_0;
        __tuple_leaf_1_string_0::__Cr_ctor___tuple_leaf_1_string_0_ref_7a79c(
            &raw mut (*this).base___tuple_leaf_1_string_0,
            &raw const (*p1).base___tuple_leaf_1_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___tuple_impl_8d0e_ref_6987a(this: *mut Self, p1: *mut Self) {
        *(this as *mut __tuple_leaf_0_usize_0) = (*p1).base___tuple_leaf_0_usize_0;
        __tuple_leaf_1_string_0::__Cr_ctor___tuple_leaf_1_string_0_ref_78d80(
            &raw mut (*this).base___tuple_leaf_1_string_0,
            &raw mut (*p1).base___tuple_leaf_1_string_0,
        );
    }
}

#[inline]
pub unsafe fn __memberwise_copy_assign_4db8(
    __dest: *mut tuple_usize_ref___ignore_type_ref,
    __source: *const tuple_usize_string,
    p3: __integer_sequence_usize_0_1,
) {
    __swallow_i32_i32(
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
    __swallow_i32_i32(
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
    __swallow_i32_i32(
        &mut {
            *get_0_usize_ref_string_ref(__dest) = *get_0_usize_string(__source);
            0
        },
        &mut {
            string::__Cr_op_assign_string_ref_7549b(get_1_usize_ref_string_ref(__dest), get_1_usize_string(__source));
            0
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_fn_ref {
    pub __base_: __tuple_impl_da7a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_vector_const_Type_ptr_ref {
    pub __base_: __tuple_impl_b800,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_ClassType_ptr_ref {
    pub __base_: __tuple_impl_7578,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_Expression_ptr_ref_1ab56 {
    pub __base_: __tuple_impl_05ad,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_Expression_ptr_ref_be346 {
    pub __base_: __tuple_impl_ccbf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_ExternMacro_ptr_ref {
    pub __base_: __tuple_impl_b080,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_SourceId_ref {
    pub __base_: __tuple_impl_3789,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_pair_usize_Symbol_ptr_ref {
    pub __base_: __tuple_impl_17c9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_usize_ref_string_ref {
    pub __base_: __tuple_impl_32e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_usize_string {
    pub __base_: __tuple_impl_8d0e,
}

impl rt::Destroy for tuple_usize_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_usize_string) { tuple_usize_string::dtor(this) }
}

impl tuple_usize_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tuple_impl_8d0e::dtor(&raw mut (*this).__base_); }
}

impl tuple_fn_ref {
    // tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new__And_0(__t: *const Option<unsafe fn(*mut *const i8) -> bool>) -> Self {
        Self { __base_: __tuple_impl_da7a::new_fn_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl __Cr_tuple_string_ref_3e9f0 {
    #[inline]
    pub unsafe fn __Cr_new__And_0_string_ref_596_3a64c(__t: *const string) -> Self {
        Self {
            __base_: __tuple_impl_cf74::__Cr_new_string_ref___forward_args_string_ref_496_5867c(
                __forward_args { _empty: 0 },
                __t,
            ),
        }
    }
}

impl tuple_vector_const_Type_ptr_ref {
    #[inline]
    pub unsafe fn new__And_0(__t: *const vector_const_Type_ptr) -> Self {
        Self { __base_: __tuple_impl_b800::new_vector_const_Type_ptr_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_ClassType_ptr_ref {
    #[inline]
    pub unsafe fn new__And_0(__t: *const *const ClassType) -> Self {
        Self { __base_: __tuple_impl_7578::new_ClassType_ptr_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl __Cr_tuple_Expression_ptr_ref_be346 {
    #[inline]
    pub unsafe fn new__And_0(__t: *const *const Expression) -> Self {
        Self { __base_: __tuple_impl_ccbf::new_Expression_ptr_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_ExternMacro_ptr_ref {
    #[inline]
    pub unsafe fn new__And_0(__t: *const *const ExternMacro) -> Self {
        Self { __base_: __tuple_impl_b080::new_ExternMacro_ptr_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_SourceId_ref {
    #[inline]
    pub unsafe fn new__And_0(__t: *const SourceId) -> Self {
        Self { __base_: __tuple_impl_3789::new_SourceId_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_usize_ref___ignore_type_ref {
    #[inline]
    pub unsafe fn __Cr_new__And_0_usize_ref___ignore_type_ref_596_0fa92(
        __t: *mut usize,
        __t_2: *const __ignore_type,
    ) -> Self {
        Self { __base_: __tuple_impl_56d6::__Cr_new_usize_ref___ignore_type_ref___forward_args_usize_ref___ignore_type_ref_496_090dc(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_usize_ref_string_ref {
    #[inline]
    pub unsafe fn new__And_0(__t: *mut usize, __t_2: *mut string) -> Self {
        Self { __base_: __tuple_impl_32e9::new_usize_ref_string_ref(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl __Cr_tuple_Expression_ptr_ref_1ab56 {
    #[inline]
    pub unsafe fn new_const_Expression_ptr_0(__u: *mut *const Expression) -> Self {
        Self { __base_: __tuple_impl_05ad::new_const_Expression_ptr(__forward_args { _empty: 0 }, __u) }
    }
}

impl tuple_pair_usize_Symbol_ptr_ref {
    #[inline]
    pub unsafe fn new_pair_usize_Symbol_ptr_0(__u: *mut pair_usize_Symbol_ptr) -> Self {
        Self { __base_: __tuple_impl_17c9::new_pair_usize_Symbol_ptr(__forward_args { _empty: 0 }, __u) }
    }
}

impl __Cr_tuple_string_ref_7c4f5 {
    #[inline]
    pub unsafe fn __Cr_new_string_0_string_ref_617_b44bf(__u: *mut string) -> Self {
        Self {
            __base_: __tuple_impl_2414::__Cr_new_string___forward_args_string_ref_496_7e5a6(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl tuple_usize_string {
    #[inline]
    pub unsafe fn ctor_usize_ref_string_ref_0(this: *mut Self, __u: usize, __u_2: *mut string) {
        __tuple_impl_8d0e::ctor_usize_ref_string_ref(
            &raw mut (*this).__base_,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    // Copy and move constructors (including the allocator_arg_t variants)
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
    #[inline]
    pub unsafe fn op_assign_usize_string_0(this: *mut Self, __tuple: *const tuple_usize_string) -> *mut Self {
        __memberwise_copy_assign_4db8(this, __tuple, rt::zeroed!(__integer_sequence_usize_0_1));
        this
    }

    #[inline]
    pub unsafe fn op_assign_usize_string_0_853(this: *mut Self, __tuple: *mut tuple_usize_string) -> *mut Self {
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
    pub unsafe fn op_assign_usize_string_0(this: *mut Self, __tuple: *mut tuple_usize_string) -> *mut Self {
        __memberwise_forward_assign_012c(
            this,
            __tuple,
            rt::zeroed!(__type_list_usize_string),
            rt::zeroed!(__integer_sequence_usize_0_1),
        );
        this
    }
}

#[inline]
pub unsafe fn get_0_fn_ref(__t: *mut tuple_fn_ref) -> *const Option<unsafe fn(*mut *const i8) -> bool> {
    __tuple_leaf_0_fn_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(
    __t: *mut __Cr_tuple_string_ref_3e9f0,
) -> *const string {
    __Cr___tuple_leaf_0_string_ref_0_a892f::__Cr_get_4e4e6(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_vector_const_Type_ptr_ref(
    __t: *mut tuple_vector_const_Type_ptr_ref,
) -> *const vector_const_Type_ptr {
    __tuple_leaf_0_vector_const_Type_ptr_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_ClassType_ptr_ref(__t: *mut tuple_ClassType_ptr_ref) -> *const *const ClassType {
    __tuple_leaf_0_ClassType_ptr_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn __Cr_get_0_Expression_ptr_ref_tuple_Expression_ptr_ref_ref_1086_0c7ed(
    __t: *mut __Cr_tuple_Expression_ptr_ref_1ab56,
) -> *mut *const Expression {
    __Cr___tuple_leaf_0_Expression_ptr_ref_0_be06c::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn __Cr_get_0_Expression_ptr_ref_tuple_Expression_ptr_ref_ref_1086_b3884(
    __t: *mut __Cr_tuple_Expression_ptr_ref_be346,
) -> *const *const Expression {
    __Cr___tuple_leaf_0_Expression_ptr_ref_0_ef3da::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_ExternMacro_ptr_ref(__t: *mut tuple_ExternMacro_ptr_ref) -> *const *const ExternMacro {
    __tuple_leaf_0_ExternMacro_ptr_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_SourceId_ref(__t: *mut tuple_SourceId_ref) -> *const SourceId {
    __tuple_leaf_0_SourceId_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_pair_usize_Symbol_ptr_ref(__t: *mut tuple_pair_usize_Symbol_ptr_ref) -> *mut pair_usize_Symbol_ptr {
    __tuple_leaf_0_pair_usize_Symbol_ptr_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn __Cr_get_0_string_ref_tuple_string_ref_ref_1086_29ead(
    __t: *mut __Cr_tuple_string_ref_7c4f5,
) -> *mut string {
    __Cr___tuple_leaf_0_string_ref_0_f8c4e::__Cr_get_ffb00(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_usize_ref___ignore_type_ref(__t: *mut tuple_usize_ref___ignore_type_ref) -> *mut usize {
    __Cr___tuple_leaf_0_usize_ref_0_0486f::__Cr_get_81deb(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_ref_0)
}

#[inline]
pub unsafe fn get_0_usize_ref_string_ref(__t: *mut tuple_usize_ref_string_ref) -> *mut usize {
    __Cr___tuple_leaf_0_usize_ref_0_0486f::__Cr_get_81deb(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_ref_0)
}

#[inline]
pub unsafe fn get_0_usize_string(__t: *mut tuple_usize_string) -> *mut usize {
    __tuple_leaf_0_usize_0::__Cr_get_096b4(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_0)
}

#[inline]
pub unsafe fn get_1_usize_ref_string_ref(__t: *mut tuple_usize_ref_string_ref) -> *mut string {
    __tuple_leaf_1_string_ref_0::__Cr_get_b86d4(&raw mut (*__t).__base_.base___tuple_leaf_1_string_ref_0)
}

#[inline]
pub unsafe fn get_1_usize_string(__t: *mut tuple_usize_string) -> *mut string {
    __tuple_leaf_1_string_0::__Cr_get_e2ad1(&raw mut (*__t).__base_.base___tuple_leaf_1_string_0)
}

#[inline]
pub unsafe fn get_0_usize_string_1094(__t: *const tuple_usize_string) -> *const usize {
    __tuple_leaf_0_usize_0::__Cr_get_const_8157c(&raw const (*__t).__base_.base___tuple_leaf_0_usize_0)
}

#[inline]
pub unsafe fn get_0_usize_string_1102(__t: *mut tuple_usize_string) -> *mut usize {
    __tuple_leaf_0_usize_0::__Cr_get_096b4(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_0)
}

#[inline]
pub unsafe fn tie_usize_const___ignore_type(
    __t: *mut usize,
    __t_2: *const __ignore_type,
) -> tuple_usize_ref___ignore_type_ref {
    tuple_usize_ref___ignore_type_ref::__Cr_new__And_0_usize_ref___ignore_type_ref_596_0fa92(__t, __t_2)
}

#[inline]
pub unsafe fn tie_usize_string(__t: *mut usize, __t_2: *mut string) -> tuple_usize_ref_string_ref {
    tuple_usize_ref_string_ref::new__And_0(__t, __t_2)
}

#[inline]
pub unsafe fn make_tuple_usize_ref_string_ref(ret: *mut tuple_usize_string, __t: usize, __t_2: *mut string) {
    tuple_usize_string::ctor_usize_ref_string_ref_0(ret, __t, __t_2);
}

#[inline]
pub unsafe fn forward_as_tuple() -> tuple { rt::zeroed!(tuple) }

#[inline]
pub unsafe fn forward_as_tuple_fn_ref(__t: *const Option<unsafe fn(*mut *const i8) -> bool>) -> tuple_fn_ref {
    tuple_fn_ref::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_string_ref(__t: *const string) -> __Cr_tuple_string_ref_3e9f0 {
    __Cr_tuple_string_ref_3e9f0::__Cr_new__And_0_string_ref_596_3a64c(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_vector_const_Type_ptr_ref(
    __t: *const vector_const_Type_ptr,
) -> tuple_vector_const_Type_ptr_ref {
    tuple_vector_const_Type_ptr_ref::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_ClassType_ptr_ref(__t: *const *const ClassType) -> tuple_ClassType_ptr_ref {
    tuple_ClassType_ptr_ref::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_const_Expression_ptr(
    __t: *mut *const Expression,
) -> __Cr_tuple_Expression_ptr_ref_1ab56 {
    __Cr_tuple_Expression_ptr_ref_1ab56::new_const_Expression_ptr_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_Expression_ptr_ref(
    __t: *const *const Expression,
) -> __Cr_tuple_Expression_ptr_ref_be346 {
    __Cr_tuple_Expression_ptr_ref_be346::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_ExternMacro_ptr_ref(__t: *const *const ExternMacro) -> tuple_ExternMacro_ptr_ref {
    tuple_ExternMacro_ptr_ref::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_SourceId_ref(__t: *const SourceId) -> tuple_SourceId_ref {
    tuple_SourceId_ref::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_pair_usize_Symbol_ptr(
    __t: *mut pair_usize_Symbol_ptr,
) -> tuple_pair_usize_Symbol_ptr_ref {
    tuple_pair_usize_Symbol_ptr_ref::new_pair_usize_Symbol_ptr_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_string(__t: *mut string) -> __Cr_tuple_string_ref_7c4f5 {
    __Cr_tuple_string_ref_7c4f5::__Cr_new_string_0_string_ref_617_b44bf(__t)
}
