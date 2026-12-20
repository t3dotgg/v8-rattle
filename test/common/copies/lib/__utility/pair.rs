//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{pair, pair_const_i32_deb7, pair_const_string_fc4f, pair_const_vector_u16_Global_Module};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_Global_Context, vector_u16};
use crate::lib::map::map_i32_u32;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::source_location::__Cr_source_location___impl_value_1c18b;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

impl pair_const_i32_deb7 {
    #[inline]
    pub unsafe fn __Cr_dtor_b7da7(this: *mut Self) {
        BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::internal_dtor_5e6fd(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_7a09c(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_0854f(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_0854f(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut i32>(__first_args),
            second: BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::new(SourceLocation::Current(
                source_location { __ptr_: __Cr_source_location___impl_value_1c18b.p() },
            )),
        }
    }
}

impl pair<i32, vector_Global_Context> {
    #[inline]
    pub unsafe fn __Cr_dtor_bce84(this: *mut Self) { vector_Global_Context::__Cr_dtor_797b5(&raw mut (*this).second); }
}

impl pair_const_string_fc4f {
    #[inline]
    pub unsafe fn __Cr_dtor_b2f4d(this: *mut Self) {
        TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_pair_const_string_fc4f_ref(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo::internal_ctor_TypeParameterizedTestSuiteInfo_ref_2f68d(&raw mut (*this).second, &raw const (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_string_d851(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo::internal_ctor_TypeParameterizedTestSuiteInfo_ref_4cca3(&raw mut (*this).second, __u2);
    }
}

impl pair_const_vector_u16_Global_Module {
    #[inline]
    pub unsafe fn __Cr_dtor_a75d0(this: *mut Self) {
        Global::<Module>::dtor(&raw mut (*this).second);
        vector_u16::__Cr_dtor_6810b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_vector_u16_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const vector_u16>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::ctor_vector_u16_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn new_vector_u16_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut vector_u16>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_vector_u16_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn ctor_vector_u16_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const vector_u16>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        vector_u16::__Cr_ctor_T_b7b0f(&raw mut (*this).first, __Cr_get_T_1086_dd313::<*const vector_u16>(__first_args));
        (*this).second = Global::<Module>::new();
    }

    #[inline]
    pub unsafe fn new_vector_u16_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut vector_u16>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: vector_u16::__Cr_new_T_8c437(__Cr_get_T_1086_dd313::<*mut vector_u16>(__first_args)),
            second: Global::<Module>::new(),
        }
    }
}

impl pair<WasmOpcode, map_i32_u32> {
    #[inline]
    pub unsafe fn __Cr_dtor_1b013(this: *mut Self) { map_i32_u32::__Cr_dtor_d26fd(&raw mut (*this).second); }
}

impl pair<*const rt::c_void, MockObjectState> {
    #[inline]
    pub unsafe fn __Cr_dtor_122d3(this: *mut Self) { MockObjectState::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn ctor_void_ptr_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *const rt::c_void>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::ctor_void_ptr_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_void_ptr_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *const rt::c_void>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const *const rt::c_void>(__first_args);
        MockObjectState::ctor(&raw mut (*this).second);
    }
}

impl pair<WasmValue, WasmValue> {
    #[inline]
    pub unsafe fn new_1304(__t1: *const WasmValue, __t2: *const WasmValue) -> Self {
        Self { first: *__t1, second: *__t2 }
    }
}

impl pair<i32, i32> {
    #[inline]
    pub unsafe fn new_i32_u32_0(__p: pair<i32, u32>) -> Self { Self { first: __p.first, second: __p.second as i32 } }
}

impl pair<WasmOpcode, InstructionStatistics_Entry> {
    #[inline]
    pub unsafe fn new_WasmOpcode_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const u32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_WasmOpcode_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_WasmOpcode_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const u32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const WasmOpcode>(__first_args),
            second: InstructionStatistics_Entry::new(),
        }
    }
}
