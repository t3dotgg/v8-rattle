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

use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::__tree::{
    __tree_0d79, __tree_32b9, __tree_3565, __tree_7745, __tree_7fba, __tree_8493, __tree_9d5c, __tree_9e4a,
    __tree_const_iterator_1207, __tree_const_iterator_15a6, __tree_const_iterator_adaf, __tree_iterator_1379,
    __tree_iterator_3d2c, __tree_iterator_70c9, __tree_iterator_8063, __tree_iterator_b0dc, __tree_iterator_c4b4,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_vector_u16_vector_u16,
};
use crate::lib::__utility::pair::{pair_const_vector_u16_Global_Module, pair_de10};
use crate::lib::__utility::piecewise_construct::{piecewise_construct, piecewise_construct_};
use crate::lib::__vector::vector::{vector_Global_Context, vector_u16};
use crate::lib::map::{
    __lazy_synth_three_way_comparator_b287, __map_iterator, map_WasmOpcode_map_i32_u32,
    map_const_void_ptr_MockObjectState, map_i32_51f1, map_i32_u32, map_i32_vector_Global_Context, map_string_1d64,
    map_u32_u32, map_vector_u16_Global_Module,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;

impl __lazy_synth_three_way_comparator_b287 {
    #[inline]
    pub unsafe fn call_vector_u16_ref(
        this: *const Self,
        __lhs: *const vector_u16,
        __rhs: *const pair_const_vector_u16_Global_Module,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_vector_u16_vector_u16::call_vector_u16_ref(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn ctor_map_u32_u32_ref(this: *mut Self, __m: *const Self) {
        __tree_32b9::__Cr_ctor_T_d1a23(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }
}

impl map_const_void_ptr_MockObjectState {
    #[inline]
    pub unsafe fn __Cr_dtor_cbf07(this: *mut Self) { __tree_0d79::__Cr_dtor_0187f(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn erase___map_iterator_5143(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_1379>,
    ) -> __map_iterator<__tree_iterator_1379> {
        __map_iterator::<__tree_iterator_1379>::new_T(__tree_0d79::erase___tree_const_iterator_1207(
            &raw mut (*this).__tree_,
            __tree_const_iterator_1207::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn count_void_ptr_ref(this: *const Self, __k: *const *const rt::c_void) -> usize {
        __tree_0d79::__count_unique_const_void_ptr(&raw const (*this).__tree_, __k)
    }

    pub unsafe fn op_index_void_ptr_ref(this: *mut Self, __k: *const *const rt::c_void) -> *mut MockObjectState {
        &raw mut (*__tree_iterator_1379::__Cr_op_arrow_const_e5f95(
            &__tree_0d79::__emplace_unique_d44a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const rt::c_void>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_51f1 {
    #[inline]
    pub unsafe fn __Cr_dtor_15f78(this: *mut Self) { __tree_8493::__Cr_dtor_b160a(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn erase___map_iterator_b925(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_70c9>,
    ) -> __map_iterator<__tree_iterator_70c9> {
        __map_iterator::<__tree_iterator_70c9>::new_T(__tree_8493::erase___tree_const_iterator_15a6(
            &raw mut (*this).__tree_,
            __tree_const_iterator_15a6::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_1b9be(this: *mut Self) { __tree_8493::__Cr_clear_ac409(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_i32_ref_016b8(
        this: *mut Self,
        __k: *mut i32,
    ) -> *mut BasicPersistent<DevToolsSession, StrongPersistentPolicy> {
        &raw mut (*__tree_iterator_70c9::__Cr_op_arrow_const_e5f95(
            &__tree_8493::__emplace_unique_8bc3(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_vector_Global_Context {
    #[inline]
    pub unsafe fn __Cr_dtor_df620(this: *mut Self) { __tree_7fba::__Cr_dtor_668e3(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn erase___map_iterator_b4e1(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_b0dc>,
    ) -> __map_iterator<__tree_iterator_b0dc> {
        __map_iterator::<__tree_iterator_b0dc>::new_T(__tree_7fba::erase___tree_const_iterator_adaf(
            &raw mut (*this).__tree_,
            __tree_const_iterator_adaf::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    pub unsafe fn __Cr_op_index_i32_ref_decc3(this: *mut Self, __k: *const i32) -> *mut vector_Global_Context {
        &raw mut (*__tree_iterator_b0dc::__Cr_op_arrow_const_e5f95(
            &__tree_7fba::__emplace_unique_eb7f(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_1d64 {
    #[inline]
    pub unsafe fn __Cr_dtor_4754d(this: *mut Self) { __tree_9e4a::__Cr_dtor_b1153(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_string_1702(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) -> pair_de10 {
        pair_de10::__Cr_new_T_185_7f1c3(__tree_9e4a::__emplace_unique_string_1af0(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_vector_u16_Global_Module {
    #[inline]
    pub unsafe fn __Cr_dtor_ae7b7(this: *mut Self) { __tree_3565::__Cr_dtor_fc3ae(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn erase_vector_u16_ref(this: *mut Self, __k: *const vector_u16) -> usize {
        __tree_3565::__erase_unique_vector_u16(&raw mut (*this).__tree_, __k)
    }

    pub unsafe fn __Cr_op_index_vector_u16_ref_7e0b7(this: *mut Self, __k: *const vector_u16) -> *mut Global<Module> {
        &raw mut (*__tree_iterator_3d2c::__Cr_op_arrow_const_e5f95(
            &__tree_3565::__emplace_unique_1513(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const vector_u16>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn __Cr_op_index_vector_u16_ref_88555(this: *mut Self, __k: *mut vector_u16) -> *mut Global<Module> {
        &raw mut (*__tree_iterator_3d2c::__Cr_op_arrow_const_e5f95(
            &__tree_3565::__emplace_unique_5f6a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut vector_u16>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_WasmOpcode_map_i32_u32 {
    #[inline]
    pub unsafe fn __Cr_dtor_47fff(this: *mut Self) { __tree_9d5c::__Cr_dtor_e4162(&raw mut (*this).__tree_); }

    pub unsafe fn op_index_WasmOpcode_ref(this: *mut Self, __k: *const WasmOpcode) -> *mut map_i32_u32 {
        &raw mut (*__tree_iterator_c4b4::__Cr_op_arrow_const_e5f95(
            &__tree_9d5c::__emplace_unique_24f8(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const WasmOpcode>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_u32 {
    pub unsafe fn __Cr_op_index_i32_ref_36e8c(this: *mut Self, __k: *const i32) -> *mut u32 {
        &raw mut (*__tree_iterator_8063::__Cr_op_arrow_const_c6c03(
            &__tree_7745::__emplace_unique_b071(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
