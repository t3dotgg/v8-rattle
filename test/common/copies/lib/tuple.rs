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

use crate::lib::__mutex::mutex::mutex;
use crate::lib::tuple::__forward_args;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr___thread_struct;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::copies::lib::tuple::{__tuple_leaf_0_unique_ptr___thread_struct_0, __tuple_leaf_5_i32_0};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    EqMatcher_string, MatcherBase_string, MatcherBase_string_ref, MatcherBase_string_view, MatcherBase_string_view_ref,
};
use crate::third_party::wasm_api::wasm::{Engine, Shared_Module};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_0_vector_u16_ref_0_e8680 {
    pub __value_: *const __Cr_vector_u16_afb8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_7eaf {
    pub __value_: *const MatcherBase_string_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_d8d8 {
    pub __value_: *const MatcherBase_string_view_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_const_MatcherBase_string_ptr_0 {
    pub __value_: *const MatcherBase_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_de3f {
    pub __value_: *const MatcherBase_string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_WasmOpcode_ref_0 {
    pub __value_: *const WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_void_ptr_ref_0 {
    pub __value_: *const *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_0_vector_u16_ref_0_846f2 {
    pub __value_: *mut __Cr_vector_u16_afb8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_const_EqMatcher_string_ptr_0 {
    pub __value_: *const EqMatcher_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_fn_0 {
    pub __value_: Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_2_Engine_ptr_0 {
    pub __value_: *mut Engine,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_3_Shared_Module_ptr_0 {
    pub __value_: *mut Shared_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_4_mutex_ptr_0 {
    pub __value_: *mut mutex,
}

impl __Cr___tuple_leaf_0_vector_u16_ref_0_e8680 {
    #[inline]
    pub unsafe fn new_vector_u16_ref_0(__t: *const __Cr_vector_u16_afb8d) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_7eaf {
    #[inline]
    pub unsafe fn new_a7a8(__t: *const MatcherBase_string_ref) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_d8d8 {
    #[inline]
    pub unsafe fn new_e616(__t: *const MatcherBase_string_view_ref) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_const_MatcherBase_string_ptr_0 {
    #[inline]
    pub unsafe fn new_const_MatcherBase_string_ptr_0(__t: *const MatcherBase_string) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_de3f {
    #[inline]
    pub unsafe fn new_3423(__t: *const MatcherBase_string_view) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_WasmOpcode_ref_0 {
    #[inline]
    pub unsafe fn new_WasmOpcode_ref_0(__t: *const WasmOpcode) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_void_ptr_ref_0 {
    #[inline]
    pub unsafe fn new_void_ptr_ref_0(__t: *const *const rt::c_void) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_0_vector_u16_ref_0_846f2 {
    #[inline]
    pub unsafe fn new_vector_u16_0(__t: *mut __Cr_vector_u16_afb8d) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_const_EqMatcher_string_ptr_0 {
    #[inline]
    pub unsafe fn new_const_EqMatcher_string_ptr_0(__t: *const EqMatcher_string) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_fn_0 {
    #[inline]
    pub unsafe fn new_fn_ref_0(__t: Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)>) -> Self {
        Self { __value_: __t }
    }
}

impl __tuple_leaf_2_Engine_ptr_0 {
    #[inline]
    pub unsafe fn new_Engine_ptr_0(__t: *mut Engine) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_3_Shared_Module_ptr_0 {
    #[inline]
    pub unsafe fn new_Shared_Module_ptr_0(__t: *mut Shared_Module) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_4_mutex_ptr_0 {
    #[inline]
    pub unsafe fn new_mutex_ptr_0(__t: *mut mutex) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_0_vector_u16_ref_0_e8680 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const __Cr_vector_u16_afb8d { (*this).__value_ }
}

impl __tuple_leaf_0_7eaf {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *const MatcherBase_string_ref { &raw mut (*this).__value_ }
}

impl __tuple_leaf_0_d8d8 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *const MatcherBase_string_view_ref { &raw mut (*this).__value_ }
}

impl __tuple_leaf_0_const_MatcherBase_string_ptr_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *const MatcherBase_string { &raw mut (*this).__value_ }
}

impl __tuple_leaf_0_de3f {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *const MatcherBase_string_view { &raw mut (*this).__value_ }
}

impl __tuple_leaf_0_WasmOpcode_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const WasmOpcode { (*this).__value_ }
}

impl __tuple_leaf_0_void_ptr_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const *const rt::c_void { (*this).__value_ }
}

impl __Cr___tuple_leaf_0_vector_u16_ref_0_846f2 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut __Cr_vector_u16_afb8d { (*this).__value_ }
}

impl __tuple_leaf_1_fn_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)> {
        &raw mut (*this).__value_
    }
}

impl __tuple_leaf_2_Engine_ptr_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut Engine { &raw mut (*this).__value_ }
}

impl __tuple_leaf_3_Shared_Module_ptr_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut Shared_Module { &raw mut (*this).__value_ }
}

impl __tuple_leaf_4_mutex_ptr_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut mutex { &raw mut (*this).__value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_b25c {
    pub base___tuple_leaf_0_unique_ptr___thread_struct_0: __tuple_leaf_0_unique_ptr___thread_struct_0,
    pub base___tuple_leaf_1_fn_0: __tuple_leaf_1_fn_0,
    pub base___tuple_leaf_2_Engine_ptr_0: __tuple_leaf_2_Engine_ptr_0,
    pub base___tuple_leaf_3_Shared_Module_ptr_0: __tuple_leaf_3_Shared_Module_ptr_0,
    pub base___tuple_leaf_4_mutex_ptr_0: __tuple_leaf_4_mutex_ptr_0,
    pub base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0,
}

impl __tuple_impl_b25c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __tuple_leaf_0_unique_ptr___thread_struct_0::dtor(this as *mut __tuple_leaf_0_unique_ptr___thread_struct_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_1510 {
    pub base___tuple_leaf_0_7eaf: __tuple_leaf_0_7eaf,
    pub base___tuple_leaf_1_const_EqMatcher_string_ptr_0: __tuple_leaf_1_const_EqMatcher_string_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_4509 {
    pub base___tuple_leaf_0_d8d8: __tuple_leaf_0_d8d8,
    pub base___tuple_leaf_1_const_EqMatcher_string_ptr_0: __tuple_leaf_1_const_EqMatcher_string_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_5a94 {
    pub base___tuple_leaf_0_const_MatcherBase_string_ptr_0: __tuple_leaf_0_const_MatcherBase_string_ptr_0,
    pub base___tuple_leaf_1_const_EqMatcher_string_ptr_0: __tuple_leaf_1_const_EqMatcher_string_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_05a4 {
    pub base___tuple_leaf_0_de3f: __tuple_leaf_0_de3f,
    pub base___tuple_leaf_1_const_EqMatcher_string_ptr_0: __tuple_leaf_1_const_EqMatcher_string_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_4a32 {
    pub base: __Cr___tuple_leaf_0_vector_u16_ref_0_e8680,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_d93c {
    pub base: __tuple_leaf_0_WasmOpcode_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_f6e9 {
    pub base: __tuple_leaf_0_void_ptr_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_d306 {
    pub base: __Cr___tuple_leaf_0_vector_u16_ref_0_846f2,
}

impl __tuple_impl_b25c {
    #[inline]
    pub unsafe fn new_16df(
        p1: __forward_args,
        __args: *mut unique_ptr___thread_struct,
        __args_3: Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)>,
        __args_4: *mut *mut Engine,
        __args_5: *mut *mut Shared_Module,
        __args_6: *mut *mut mutex,
        __args_7: *mut i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_unique_ptr___thread_struct_0:
                __tuple_leaf_0_unique_ptr___thread_struct_0::new_unique_ptr___thread_struct_0(__args),
            base___tuple_leaf_1_fn_0: __tuple_leaf_1_fn_0::new_fn_ref_0(__args_3),
            base___tuple_leaf_2_Engine_ptr_0: __tuple_leaf_2_Engine_ptr_0::new_Engine_ptr_0(*__args_4),
            base___tuple_leaf_3_Shared_Module_ptr_0: __tuple_leaf_3_Shared_Module_ptr_0::new_Shared_Module_ptr_0(
                *__args_5,
            ),
            base___tuple_leaf_4_mutex_ptr_0: __tuple_leaf_4_mutex_ptr_0::new_mutex_ptr_0(*__args_6),
            base___tuple_leaf_5_i32_0: __tuple_leaf_5_i32_0::__Cr_new_i32_ref_0_i32_ref_373_9d38e(*__args_7),
        }
    }
}

impl __tuple_impl_1510 {
    #[inline]
    pub unsafe fn new_ed4d(
        p1: __forward_args,
        __args: *const MatcherBase_string_ref,
        __args_3: *const EqMatcher_string,
    ) -> Self {
        Self {
            base___tuple_leaf_0_7eaf: __tuple_leaf_0_7eaf::new_a7a8(__args),
            base___tuple_leaf_1_const_EqMatcher_string_ptr_0:
                __tuple_leaf_1_const_EqMatcher_string_ptr_0::new_const_EqMatcher_string_ptr_0(__args_3),
        }
    }
}

impl __tuple_impl_4509 {
    #[inline]
    pub unsafe fn new_2903(
        p1: __forward_args,
        __args: *const MatcherBase_string_view_ref,
        __args_3: *const EqMatcher_string,
    ) -> Self {
        Self {
            base___tuple_leaf_0_d8d8: __tuple_leaf_0_d8d8::new_e616(__args),
            base___tuple_leaf_1_const_EqMatcher_string_ptr_0:
                __tuple_leaf_1_const_EqMatcher_string_ptr_0::new_const_EqMatcher_string_ptr_0(__args_3),
        }
    }
}

impl __tuple_impl_5a94 {
    #[inline]
    pub unsafe fn new_dc3f(
        p1: __forward_args,
        __args: *const MatcherBase_string,
        __args_3: *const EqMatcher_string,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_MatcherBase_string_ptr_0:
                __tuple_leaf_0_const_MatcherBase_string_ptr_0::new_const_MatcherBase_string_ptr_0(__args),
            base___tuple_leaf_1_const_EqMatcher_string_ptr_0:
                __tuple_leaf_1_const_EqMatcher_string_ptr_0::new_const_EqMatcher_string_ptr_0(__args_3),
        }
    }
}

impl __tuple_impl_05a4 {
    #[inline]
    pub unsafe fn new_a5e2(
        p1: __forward_args,
        __args: *const MatcherBase_string_view,
        __args_3: *const EqMatcher_string,
    ) -> Self {
        Self {
            base___tuple_leaf_0_de3f: __tuple_leaf_0_de3f::new_3423(__args),
            base___tuple_leaf_1_const_EqMatcher_string_ptr_0:
                __tuple_leaf_1_const_EqMatcher_string_ptr_0::new_const_EqMatcher_string_ptr_0(__args_3),
        }
    }
}

impl __tuple_impl_4a32 {
    #[inline]
    pub unsafe fn new_vector_u16_ref(p1: __forward_args, __args: *const __Cr_vector_u16_afb8d) -> Self {
        Self { base: __Cr___tuple_leaf_0_vector_u16_ref_0_e8680::new_vector_u16_ref_0(__args) }
    }
}

impl __tuple_impl_d93c {
    #[inline]
    pub unsafe fn new_WasmOpcode_ref(p1: __forward_args, __args: *const WasmOpcode) -> Self {
        Self { base: __tuple_leaf_0_WasmOpcode_ref_0::new_WasmOpcode_ref_0(__args) }
    }
}

impl __tuple_impl_f6e9 {
    #[inline]
    pub unsafe fn new_void_ptr_ref(p1: __forward_args, __args: *const *const rt::c_void) -> Self {
        Self { base: __tuple_leaf_0_void_ptr_ref_0::new_void_ptr_ref_0(__args) }
    }
}

impl __tuple_impl_d306 {
    #[inline]
    pub unsafe fn new_vector_u16(p1: __forward_args, __args: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { base: __Cr___tuple_leaf_0_vector_u16_ref_0_846f2::new_vector_u16_0(__args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_vector_u16_ref_1bb5f {
    pub __base_: __tuple_impl_4a32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_c185 {
    pub __base_: __tuple_impl_1510,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_91ea {
    pub __base_: __tuple_impl_4509,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_cdeb {
    pub __base_: __tuple_impl_5a94,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_df19 {
    pub __base_: __tuple_impl_05a4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_WasmOpcode_ref {
    pub __base_: __tuple_impl_d93c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_void_ptr_ref {
    pub __base_: __tuple_impl_f6e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_b790 {
    pub __base_: __tuple_impl_b25c,
}

impl tuple_b790 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tuple_impl_b25c::dtor(&raw mut (*this).__base_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_vector_u16_ref_0ae57 {
    pub __base_: __tuple_impl_d306,
}

impl __Cr_tuple_vector_u16_ref_1bb5f {
    // tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new__And_0(__t: *const __Cr_vector_u16_afb8d) -> Self {
        Self { __base_: __tuple_impl_4a32::new_vector_u16_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_WasmOpcode_ref {
    #[inline]
    pub unsafe fn new__And_0(__t: *const WasmOpcode) -> Self {
        Self { __base_: __tuple_impl_d93c::new_WasmOpcode_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_void_ptr_ref {
    #[inline]
    pub unsafe fn new__And_0(__t: *const *const rt::c_void) -> Self {
        Self { __base_: __tuple_impl_f6e9::new_void_ptr_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_c185 {
    #[inline]
    pub unsafe fn new_9678(__u: *const MatcherBase_string_ref, __u_2: *const EqMatcher_string) -> Self {
        Self { __base_: __tuple_impl_1510::new_ed4d(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl tuple_91ea {
    #[inline]
    pub unsafe fn new_f464(__u: *const MatcherBase_string_view_ref, __u_2: *const EqMatcher_string) -> Self {
        Self { __base_: __tuple_impl_4509::new_2903(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl tuple_cdeb {
    #[inline]
    pub unsafe fn new_55f4(__u: *const MatcherBase_string, __u_2: *const EqMatcher_string) -> Self {
        Self { __base_: __tuple_impl_5a94::new_dc3f(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl tuple_df19 {
    #[inline]
    pub unsafe fn new_2b59(__u: *const MatcherBase_string_view, __u_2: *const EqMatcher_string) -> Self {
        Self { __base_: __tuple_impl_05a4::new_a5e2(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl tuple_b790 {
    #[inline]
    pub unsafe fn new_1777(
        __u: *mut unique_ptr___thread_struct,
        __u_2: Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)>,
        __u_3: *mut *mut Engine,
        __u_4: *mut *mut Shared_Module,
        __u_5: *mut *mut mutex,
        __u_6: *mut i32,
    ) -> Self {
        Self {
            __base_: __tuple_impl_b25c::new_16df(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4, __u_5, __u_6),
        }
    }
}

impl __Cr_tuple_vector_u16_ref_0ae57 {
    #[inline]
    pub unsafe fn new_vector_u16_0(__u: *mut __Cr_vector_u16_afb8d) -> Self {
        Self { __base_: __tuple_impl_d306::new_vector_u16(__forward_args { _empty: 0 }, __u) }
    }
}

#[inline]
pub unsafe fn __Cr_get_0_vector_u16_ref_tuple_vector_u16_ref_ref_1086_0c9bc(
    __t: *mut __Cr_tuple_vector_u16_ref_1bb5f,
) -> *const __Cr_vector_u16_afb8d {
    __Cr___tuple_leaf_0_vector_u16_ref_0_e8680::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_WasmOpcode_ref(__t: *mut tuple_WasmOpcode_ref) -> *const WasmOpcode {
    __tuple_leaf_0_WasmOpcode_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_void_ptr_ref(__t: *mut tuple_void_ptr_ref) -> *const *const rt::c_void {
    __tuple_leaf_0_void_ptr_ref_0::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_5477(__t: *mut tuple_b790) -> *mut unique_ptr___thread_struct {
    __tuple_leaf_0_unique_ptr___thread_struct_0::get(
        &raw mut (*__t).__base_.base___tuple_leaf_0_unique_ptr___thread_struct_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_0_vector_u16_ref_tuple_vector_u16_ref_ref_1086_c8c01(
    __t: *mut __Cr_tuple_vector_u16_ref_0ae57,
) -> *mut __Cr_vector_u16_afb8d {
    __Cr___tuple_leaf_0_vector_u16_ref_0_846f2::get(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_1_92bd(
    __t: *mut tuple_b790,
) -> *mut Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)> {
    __tuple_leaf_1_fn_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_fn_0)
}

#[inline]
pub unsafe fn get_2_fa24(__t: *mut tuple_b790) -> *mut *mut Engine {
    __tuple_leaf_2_Engine_ptr_0::get(&raw mut (*__t).__base_.base___tuple_leaf_2_Engine_ptr_0)
}

#[inline]
pub unsafe fn get_3_f455(__t: *mut tuple_b790) -> *mut *mut Shared_Module {
    __tuple_leaf_3_Shared_Module_ptr_0::get(&raw mut (*__t).__base_.base___tuple_leaf_3_Shared_Module_ptr_0)
}

#[inline]
pub unsafe fn get_4_6b62(__t: *mut tuple_b790) -> *mut *mut mutex {
    __tuple_leaf_4_mutex_ptr_0::get(&raw mut (*__t).__base_.base___tuple_leaf_4_mutex_ptr_0)
}

#[inline]
pub unsafe fn get_5_509e(__t: *mut tuple_b790) -> *mut i32 {
    __tuple_leaf_5_i32_0::get(&raw mut (*__t).__base_.base___tuple_leaf_5_i32_0)
}

#[inline]
pub unsafe fn get_0_7900(__t: *mut tuple_c185) -> *mut *const MatcherBase_string_ref {
    __tuple_leaf_0_7eaf::get(&raw mut (*__t).__base_.base___tuple_leaf_0_7eaf)
}

#[inline]
pub unsafe fn get_0_f89d(__t: *mut tuple_91ea) -> *mut *const MatcherBase_string_view_ref {
    __tuple_leaf_0_d8d8::get(&raw mut (*__t).__base_.base___tuple_leaf_0_d8d8)
}

#[inline]
pub unsafe fn get_0_5466(__t: *mut tuple_cdeb) -> *mut *const MatcherBase_string {
    __tuple_leaf_0_const_MatcherBase_string_ptr_0::get(
        &raw mut (*__t).__base_.base___tuple_leaf_0_const_MatcherBase_string_ptr_0,
    )
}

#[inline]
pub unsafe fn get_0_5d6f(__t: *mut tuple_df19) -> *mut *const MatcherBase_string_view {
    __tuple_leaf_0_de3f::get(&raw mut (*__t).__base_.base___tuple_leaf_0_de3f)
}

#[inline]
pub unsafe fn make_tuple_4bc2(__t: *const MatcherBase_string_ref, __t_2: *const EqMatcher_string) -> tuple_c185 {
    tuple_c185::new_9678(__t, __t_2)
}

#[inline]
pub unsafe fn make_tuple_fecf(__t: *const MatcherBase_string_view_ref, __t_2: *const EqMatcher_string) -> tuple_91ea {
    tuple_91ea::new_f464(__t, __t_2)
}

#[inline]
pub unsafe fn make_tuple_c96f(__t: *const MatcherBase_string, __t_2: *const EqMatcher_string) -> tuple_cdeb {
    tuple_cdeb::new_55f4(__t, __t_2)
}

#[inline]
pub unsafe fn make_tuple_36b8(__t: *const MatcherBase_string_view, __t_2: *const EqMatcher_string) -> tuple_df19 {
    tuple_df19::new_2b59(__t, __t_2)
}

#[inline]
pub unsafe fn forward_as_tuple_vector_u16_ref(__t: *const __Cr_vector_u16_afb8d) -> __Cr_tuple_vector_u16_ref_1bb5f {
    __Cr_tuple_vector_u16_ref_1bb5f::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_WasmOpcode_ref(__t: *const WasmOpcode) -> tuple_WasmOpcode_ref {
    tuple_WasmOpcode_ref::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_void_ptr_ref(__t: *const *const rt::c_void) -> tuple_void_ptr_ref {
    tuple_void_ptr_ref::new__And_0(__t)
}

#[inline]
pub unsafe fn forward_as_tuple_vector_u16(__t: *mut __Cr_vector_u16_afb8d) -> __Cr_tuple_vector_u16_ref_0ae57 {
    __Cr_tuple_vector_u16_ref_0ae57::new_vector_u16_0(__t)
}
