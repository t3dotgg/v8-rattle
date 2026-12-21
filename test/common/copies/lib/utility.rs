//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h

use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::map::MapU32I32Allocator;
use crate::lib::memory::allocator;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::tuple::{get_mut_tuple_ref_2, tuple_0, tuple_1};
use crate::lib::utility::{
    PairU16Const, __integer_sequence, __integer_sequence_0, __lazy_compare_result, pair, piecewise_construct_t,
};
use crate::lib::vector::vector;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::source_location::SOURCE_LOCATION_IMPL_2_VALUE;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{Expectation, ExpectationLess};
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;
use rt::{Place as _, Ptr, Text as _};

impl __lazy_compare_result<ExpectationLess, Expectation> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(self.__lhs, self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(self.__rhs, self.__lhs);
        result
    }
}

impl pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn with_pc_dev_tools_session(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<i32>>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_dev_tools_session(
            __pc,
            __first_args.p(),
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_dev_tools_session(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<i32>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_2(__first_args),
            second: BasicPersistent::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_2_VALUE.p(),
            })),
        }
    }
}

impl pair<string, TypeParameterizedTestSuiteInfo> {
    #[inline]
    pub unsafe fn destroy_type_parameterized_test_suite_info(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn new_copy_string_const(other: Ptr<Self>) -> Self {
        Self {
            first: string::new_copy(other.first.p()),
            second: TypeParameterizedTestSuiteInfo::new_copy(other.second.p()),
        }
    }
}

impl PairU16Const {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn with_pc_module(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<vector<u16, allocator<u16>>>>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_module(
            __pc,
            __first_args.p(),
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_module(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<vector<u16, allocator<u16>>>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: vector::new_copy(get_mut_tuple_ref_2(__first_args)), second: Global::new() }
    }
}

impl pair<WasmOpcode, MapU32I32Allocator> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy_4(); }
}

impl pair<Ptr<rt::c_void>, MockObjectState> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<Ptr<rt::c_void>>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        self.m().first = *get_mut_tuple_ref_2(__first_args);
        self.second.construct();
    }
}

impl pair<WasmValue, WasmValue> {
    #[inline]
    pub unsafe fn with_t1_wasm_value(__t1: Ptr<WasmValue>, __t2: Ptr<WasmValue>) -> Self {
        Self { first: *__t1, second: *__t2 }
    }
}

impl pair<i32, i32> {
    #[inline]
    pub unsafe fn from_pair(__p: pair<i32, u32>) -> Self { Self { first: __p.first, second: __p.second as i32 } }
}
