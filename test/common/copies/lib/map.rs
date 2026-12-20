// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::include::v8_persistent_handle::Global_Module;
use crate::lib::__functional::operations::{less, less_i32, less_string};
use crate::lib::__memory::pointer_traits::pointer_traits_pair_const_string_usize_ptr;
use crate::lib::__tree::{__tree_6eee, __tree_iterator_846b};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_string_string,
};
use crate::lib::__utility::pair::pair_const_string_usize;
use crate::lib::__utility::piecewise_construct::{piecewise_construct, piecewise_construct_};
use crate::lib::map::map_string_usize;
use crate::lib::string::string;
use crate::lib::tuple::forward_as_tuple;
use crate::src::copies::lib::__tree::{__tree_32b9, __tree_iterator_ce59};
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::__lazy_synth_three_way_comparator_less_i32_i32;
use crate::src::copies::lib::__utility::pair::pair_const_u32_u32;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::copies::lib::map::{__map_iterator_4b37, __map_iterator_51cf, map_u32_u32};
use crate::src::copies::lib::tuple::{__Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e, forward_as_tuple_i32};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::include::cppgc::persistent::BasicPersistent_DevToolsSession_1dd3;
use crate::test_::common::copies::lib::__functional::operations::{less_WasmOpcode, less_const_void_ptr, less_vector_u16};
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    pointer_traits_9184, pointer_traits_a603, pointer_traits_ad81, pointer_traits_b754, pointer_traits_c1df,
};
use crate::test_::common::copies::lib::__tree::{
    __tree_0d79, __tree_3565, __tree_7745, __tree_7fba, __tree_8493, __tree_9d5c, __tree_9e4a,
    __tree_const_iterator_1207, __tree_const_iterator_15a6, __tree_const_iterator_adaf, __tree_const_iterator_c4c2,
    __tree_iterator_1379, __tree_iterator_3d2c, __tree_iterator_70c9, __tree_iterator_8063, __tree_iterator_b0dc,
    __tree_iterator_c4b4, __tree_iterator_eaa4, op_eq___tree_iterator_70c9_ref, op_eq___tree_iterator_b0dc_ref,
    op_ne___tree_const_iterator_1207_ref, op_ne___tree_const_iterator_c4c2_ref, op_ne___tree_iterator_70c9_ref,
    op_ne___tree_iterator_c4b4_ref, op_ne___tree_iterator_ce59_ref, op_ne___tree_iterator_eaa4_ref,
};
use crate::test_::common::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_compare_result_9e62, __lazy_compare_result_less_WasmOpcode_WasmOpcode, __lazy_compare_result_less_f322,
    __lazy_synth_three_way_comparator_ce5a, __lazy_synth_three_way_comparator_less_WasmOpcode_WasmOpcode,
    __lazy_synth_three_way_comparator_less_fafd, __lazy_synth_three_way_comparator_less_vector_u16_vector_u16,
};
use crate::test_::common::copies::lib::__utility::pair::{
    pair_const_WasmOpcode_map_i32_u32, pair_const_i32_deb7, pair_const_i32_u32, pair_const_i32_vector_Global_Context,
    pair_const_string_fc4f, pair_const_vector_u16_Global_Module, pair_const_void_ptr_MockObjectState, pair_de10,
};
use crate::test_::common::copies::lib::__vector::vector::vector_Global_Context;
use crate::test_::common::copies::lib::tuple::{
    forward_as_tuple_WasmOpcode_ref, forward_as_tuple_vector_u16, forward_as_tuple_vector_u16_ref,
    forward_as_tuple_void_ptr_ref,
};
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_const_void_ptr_553e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_const_void_ptr_8750 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_1221 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_16a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_aee4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_5f8b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_pair_const_i32_u32_less_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_pair_const_i32_u32_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_f468 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_acc3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_vector_u16_9a0b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_vector_u16_d080 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_WasmOpcode_aa1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_WasmOpcode_a474 {
    pub _empty: u8,
}

impl __map_value_compare_const_void_ptr_8750 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_16a8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_5f8b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_pair_const_i32_u32_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_acc3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_vector_u16_d080 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_WasmOpcode_a474 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_const_void_ptr_553e {
    #[inline]
    pub unsafe fn new(__c: less_const_void_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_1221 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_aee4 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_pair_const_i32_u32_less_i32 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_f468 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_vector_u16_9a0b {
    #[inline]
    pub unsafe fn new(__c: less_vector_u16) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_WasmOpcode_aa1d {
    #[inline]
    pub unsafe fn new(__c: less_WasmOpcode) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_const_void_ptr_553e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_const_void_ptr { this as *const less_const_void_ptr }
}

impl __map_value_compare_const_void_ptr_8750 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_16a8 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_5f8b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_pair_const_i32_u32_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_acc3 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_vector_u16_d080 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_WasmOpcode_a474 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6226 {
    pub __comp_: __lazy_synth_three_way_comparator_ce5a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7303 {
    pub __comp_: __lazy_synth_three_way_comparator_less_fafd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_b5c0 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_bf2b {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_cedc {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f1a0 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_b287 {
    pub __comp_: __lazy_synth_three_way_comparator_less_vector_u16_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6e73 {
    pub __comp_: __lazy_synth_three_way_comparator_less_WasmOpcode_WasmOpcode,
}

impl __lazy_synth_three_way_comparator_6226 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_void_ptr_553e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_ce5a::new(__map_value_compare_const_void_ptr_553e::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_7303 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_void_ptr_8750) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_fafd::new(
                __map_value_compare_const_void_ptr_8750::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_b5c0 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_16a8) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_16a8::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_bf2b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_5f8b) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_5f8b::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_cedc {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_pair_const_i32_u32_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(
                *__map_value_compare_i32_pair_const_i32_u32_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_f1a0 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_acc3) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_acc3::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_b287 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_vector_u16_d080) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_vector_u16_vector_u16::new(
                *__map_value_compare_vector_u16_d080::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6e73 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_WasmOpcode_a474) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_WasmOpcode_WasmOpcode::new(
                __map_value_compare_WasmOpcode_a474::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6226 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const rt::c_void,
        __rhs: *const pair_const_void_ptr_MockObjectState,
    ) -> __lazy_compare_result_9e62 {
        __lazy_synth_three_way_comparator_ce5a::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_7303 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const rt::c_void,
        __rhs: *const pair_const_void_ptr_MockObjectState,
    ) -> __lazy_compare_result_less_f322 {
        __lazy_synth_three_way_comparator_less_fafd::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_b5c0 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: *const pair_const_i32_deb7) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_bf2b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: i32,
        __rhs: *const pair_const_i32_vector_Global_Context,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_cedc {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_u32) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_f1a0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_fc4f,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_b287 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const __Cr_vector_u16_afb8d,
        __rhs: *const pair_const_vector_u16_Global_Module,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_vector_u16_vector_u16::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_6e73 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const WasmOpcode,
        __rhs: *const pair_const_WasmOpcode_map_i32_u32,
    ) -> __lazy_compare_result_less_WasmOpcode_WasmOpcode {
        __lazy_synth_three_way_comparator_less_WasmOpcode_WasmOpcode::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_5143 {
    pub __i_: __tree_iterator_1379,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_b925 {
    pub __i_: __tree_iterator_70c9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_b4e1 {
    pub __i_: __tree_iterator_b0dc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_87bd {
    pub __i_: __tree_iterator_eaa4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_99e1 {
    pub __i_: __tree_iterator_c4b4,
}

impl __map_iterator_5143 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_1379) -> Self { Self { __i_: __i } }
}

impl __map_iterator_b925 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_70c9) -> Self { Self { __i_: __i } }
}

impl __map_iterator_b4e1 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_b0dc) -> Self { Self { __i_: __i } }
}

impl __map_iterator_87bd {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_eaa4) -> Self { Self { __i_: __i } }
}

impl __map_iterator_99e1 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_c4b4) -> Self { Self { __i_: __i } }
}

impl __map_iterator_b925 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_deb7 {
        __tree_iterator_70c9::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_87bd {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_fc4f {
        __tree_iterator_eaa4::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_51cf {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_u32_u32 {
        __tree_iterator_ce59::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_99e1 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_WasmOpcode_map_i32_u32 {
        __tree_iterator_c4b4::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_5143 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_void_ptr_MockObjectState {
        pointer_traits_9184::pointer_to(__tree_iterator_1379::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_b925 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_deb7 {
        pointer_traits_ad81::pointer_to(__tree_iterator_70c9::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_b4e1 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_vector_Global_Context {
        pointer_traits_a603::pointer_to(__tree_iterator_b0dc::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_87bd {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_fc4f {
        pointer_traits_b754::pointer_to(__tree_iterator_eaa4::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_4b37 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_usize {
        pointer_traits_pair_const_string_usize_ptr::__Cr_pointer_to_pair_const_string_usize_ref_80e27(
            __tree_iterator_846b::op_deref(&raw const (*this).__i_),
        )
    }
}

impl __map_iterator_5143 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_1379::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_b925 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_70c9::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_87bd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_eaa4::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_51cf {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_ce59::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_99e1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_c4b4::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __map_iterator_b4e1, __y: __map_iterator_b4e1) -> bool {
    op_eq___tree_iterator_b0dc_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_b925_ref(__x: __map_iterator_b925, __y: __map_iterator_b925) -> bool {
    op_eq___tree_iterator_70c9_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_87bd_ref(__x: __map_iterator_87bd, __y: __map_iterator_87bd) -> bool {
    op_ne___tree_iterator_eaa4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_b925_ref(__x: __map_iterator_b925, __y: __map_iterator_b925) -> bool {
    op_ne___tree_iterator_70c9_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_99e1_ref(__x: __map_iterator_99e1, __y: __map_iterator_99e1) -> bool {
    op_ne___tree_iterator_c4b4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne(__x: __map_iterator_5143, __y: __map_iterator_5143) -> bool {
    crate::test_::common::copies::lib::__tree::op_ne(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_51cf_ref(__x: __map_iterator_51cf, __y: __map_iterator_51cf) -> bool {
    op_ne___tree_iterator_ce59_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_c36e {
    pub __i_: __tree_const_iterator_1207,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_5f6e {
    pub __i_: __tree_const_iterator_c4c2,
}

impl __map_const_iterator_5f6e {
    #[inline]
    pub unsafe fn new___tree_const_iterator_c4c2(__i: __tree_const_iterator_c4c2) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_c36e {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_5143) -> Self { Self { __i_: __tree_const_iterator_1207::new(__i.__i_) } }
}

impl __map_const_iterator_5f6e {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_i32_u32 {
        __tree_const_iterator_c4c2::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_c36e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_void_ptr_MockObjectState {
        pointer_traits_c1df::pointer_to(__tree_const_iterator_1207::op_deref(&raw const (*this).__i_))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_1207::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_5f6e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_c4c2::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_c36e_ref(
    __x: __map_const_iterator_c36e,
    __y: __map_const_iterator_c36e,
) -> bool {
    op_ne___tree_const_iterator_1207_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_5f6e_ref(
    __x: __map_const_iterator_5f6e,
    __y: __map_const_iterator_5f6e,
) -> bool {
    op_ne___tree_const_iterator_c4c2_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_const_void_ptr_MockObjectState {
    pub __tree_: __tree_0d79,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_51f1 {
    pub __tree_: __tree_8493,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_vector_Global_Context {
    pub __tree_: __tree_7fba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_u32 {
    pub __tree_: __tree_7745,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_1d64 {
    pub __tree_: __tree_9e4a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_vector_u16_Global_Module {
    pub __tree_: __tree_3565,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_WasmOpcode_map_i32_u32 {
    pub __tree_: __tree_9d5c,
}

impl map_const_void_ptr_MockObjectState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_0d79::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_const_void_ptr_553e::new(rt::zeroed!(less_const_void_ptr)),
        );
    }
}

impl map_i32_51f1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_8493::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_1221::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_vector_Global_Context {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_7fba::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_aee4::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_7745::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_i32_pair_const_i32_u32_less_i32::new(rt::zeroed!(less_i32)),
        );
    }
}

impl map_string_1d64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_9e4a::ctor(&raw mut (*this).__tree_, __map_value_compare_string_f468::new(rt::zeroed!(less_string)));
    }
}

impl map_vector_u16_Global_Module {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_3565::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_vector_u16_9a0b::new(rt::zeroed!(less_vector_u16)),
        );
    }
}

impl map_WasmOpcode_map_i32_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_9d5c::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_WasmOpcode_aa1d::new(rt::zeroed!(less_WasmOpcode)),
        );
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn ctor_map_u32_u32_ref(this: *mut Self, __m: *const Self) {
        __tree_32b9::ctor(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }
}

impl map_const_void_ptr_MockObjectState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_0d79::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_51f1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_8493::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_vector_Global_Context {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_7fba::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_7745::dtor(&raw mut (*this).__tree_); }
}

impl map_string_1d64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_9e4a::dtor(&raw mut (*this).__tree_); }
}

impl map_vector_u16_Global_Module {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_3565::dtor(&raw mut (*this).__tree_); }
}

impl map_WasmOpcode_map_i32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_9d5c::dtor(&raw mut (*this).__tree_); }
}

impl map_const_void_ptr_MockObjectState {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_5143 {
        __map_iterator_5143::new(__tree_0d79::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_51f1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_b925 {
        __map_iterator_b925::new(__tree_8493::begin(&raw mut (*this).__tree_))
    }
}

impl map_string_1d64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_87bd {
        __map_iterator_87bd::new(__tree_9e4a::begin(&raw mut (*this).__tree_))
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_51cf {
        __map_iterator_51cf::new(__tree_32b9::begin(&raw mut (*this).__tree_))
    }
}

impl map_WasmOpcode_map_i32_u32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_99e1 {
        __map_iterator_99e1::new(__tree_9d5c::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_u32 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_5f6e {
        __map_const_iterator_5f6e::new___tree_const_iterator_c4c2(__tree_7745::begin(&raw const (*this).__tree_))
    }
}

impl map_const_void_ptr_MockObjectState {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_5143 {
        __map_iterator_5143::new(__tree_0d79::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_51f1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_b925 {
        __map_iterator_b925::new(__tree_8493::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_vector_Global_Context {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_b4e1 {
        __map_iterator_b4e1::new(__tree_7fba::end(&raw mut (*this).__tree_))
    }
}

impl map_string_1d64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_87bd {
        __map_iterator_87bd::new(__tree_9e4a::end(&raw mut (*this).__tree_))
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_51cf {
        __map_iterator_51cf::new(__tree_32b9::end(&raw mut (*this).__tree_))
    }
}

impl map_WasmOpcode_map_i32_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_99e1 {
        __map_iterator_99e1::new(__tree_9d5c::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_u32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_5f6e {
        __map_const_iterator_5f6e::new___tree_const_iterator_c4c2(__tree_7745::end(&raw const (*this).__tree_))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_7745::size(&raw const (*this).__tree_) }
}

impl map_string_1d64 {
    #[inline]
    pub unsafe fn emplace_string_1702(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) -> pair_de10 {
        pair_de10::new_5466(__tree_9e4a::__emplace_unique_string_1af0(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_const_void_ptr_MockObjectState {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_5143) -> __map_iterator_5143 {
        __map_iterator_5143::new(__tree_0d79::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_1207::new(__p.__i_),
        ))
    }
}

impl map_i32_51f1 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_b925) -> __map_iterator_b925 {
        __map_iterator_b925::new(__tree_8493::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_15a6::new(__p.__i_),
        ))
    }
}

impl map_i32_vector_Global_Context {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_b4e1) -> __map_iterator_b4e1 {
        __map_iterator_b4e1::new(__tree_7fba::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_adaf::new(__p.__i_),
        ))
    }
}

impl map_vector_u16_Global_Module {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const __Cr_vector_u16_afb8d) -> usize {
        __tree_3565::__erase_unique_vector_u16(&raw mut (*this).__tree_, __k)
    }
}

impl map_i32_51f1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_8493::clear(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_b925 {
        __map_iterator_b925::new(__tree_8493::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_vector_Global_Context {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_b4e1 {
        __map_iterator_b4e1::new(__tree_7fba::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_1d64 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_87bd {
        __map_iterator_87bd::new(__tree_9e4a::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_4b37 {
        __map_iterator_4b37::new(__tree_6eee::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_const_void_ptr_MockObjectState {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *const rt::c_void) -> usize {
        __tree_0d79::__count_unique_const_void_ptr(&raw const (*this).__tree_, __k)
    }

    pub unsafe fn op_index(this: *mut Self, __k: *const *const rt::c_void) -> *mut MockObjectState {
        &raw mut (*__tree_iterator_1379::op_arrow(
            &__tree_0d79::__emplace_unique_d44a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_void_ptr_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_vector_Global_Context {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut vector_Global_Context {
        &raw mut (*__tree_iterator_b0dc::op_arrow(
            &__tree_7fba::__emplace_unique_eb7f(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_u32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut u32 {
        &raw mut (*__tree_iterator_8063::op_arrow(
            &__tree_7745::__emplace_unique_b071(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_vector_u16_Global_Module {
    pub unsafe fn __Cr_op_index_vector_u16_ref_7e0b7(
        this: *mut Self,
        __k: *const __Cr_vector_u16_afb8d,
    ) -> *mut Global_Module {
        &raw mut (*__tree_iterator_3d2c::op_arrow(
            &__tree_3565::__emplace_unique_1513(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_vector_u16_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_WasmOpcode_map_i32_u32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const WasmOpcode) -> *mut map_i32_u32 {
        &raw mut (*__tree_iterator_c4b4::op_arrow(
            &__tree_9d5c::__emplace_unique_24f8(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_WasmOpcode_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_51f1 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut i32) -> *mut BasicPersistent_DevToolsSession_1dd3 {
        &raw mut (*__tree_iterator_70c9::op_arrow(
            &__tree_8493::__emplace_unique_8bc3(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_i32(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_vector_u16_Global_Module {
    pub unsafe fn __Cr_op_index_vector_u16_ref_88555(
        this: *mut Self,
        __k: *mut __Cr_vector_u16_afb8d,
    ) -> *mut Global_Module {
        &raw mut (*__tree_iterator_3d2c::op_arrow(
            &__tree_3565::__emplace_unique_5f6a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_vector_u16(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
