//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::LessVoid;
use crate::lib::hash_table::{HashNodeInstructionStatisticsEntry, HashTableEmplaceUniqueClosureWasmOpcode, __hash_iterator};
use crate::lib::memory::allocator;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::tree::TreeIteratorDevToolsSession;
use crate::lib::tuple::{get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{
    PairExpectationTreeIterator, PairI32ValueTypeContext, PairI32ValueTypeU32,
    PairStringValueTypeTypeParameterizedTestSuiteInfo, PairU16Const, PairU16ValueType,
    PairUntypedFunctionMockerBaseTreeIterator, PairVoidValueTypeMockObjectState, PairWasmOpcode, __integer_sequence,
    __integer_sequence_0, __lazy_compare_result, __priority_tag_1, pair, piecewise_construct_t,
};
use crate::lib::vector::vector;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::source_location::SOURCE_LOCATION_IMPL_VALUE;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    CallReaction, Expectation, ExpectationLess, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;

impl __lazy_compare_result<LessVoid, WasmOpcode> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_wasm_opcode(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_wasm_opcode(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<ExpectationLess, Expectation> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__rhs, (*this).__lhs);
        result
    }
}

impl pair<WasmValue, WasmValue> {
    #[inline]
    pub unsafe fn with_t1_wasm_value(__t1: *const WasmValue, __t2: *const WasmValue) -> Self {
        Self { first: *__t1, second: *__t2 }
    }
}

impl pair<i32, i32> {
    #[inline]
    pub unsafe fn from_pair(__p: pair<i32, u32>) -> Self { Self { first: __p.first, second: __p.second as i32 } }
}

impl pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>> {
    #[inline]
    pub unsafe fn with_pc_dev_tools_session(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut i32>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_dev_tools_session(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_dev_tools_session(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut i32>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_3::<i32>(__first_args),
            second: BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::new(SourceLocation::current(
                source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() },
            )),
        }
    }
}

impl PairU16Const {
    #[inline]
    pub unsafe fn with_pc_module(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const vector<u16, allocator<u16>>>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_module(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_module(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const vector<u16, allocator<u16>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: vector::<u16, allocator<u16>>::new_copy(get_mut_tuple_ref_2::<vector<u16, allocator<u16>>>(
                __first_args,
            )),
            second: Global::<Module>::new(),
        }
    }
}

impl pair<usize, CallReaction> {
    #[inline]
    pub unsafe fn with_pc_call_reaction(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const usize>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_call_reaction(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_call_reaction_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut usize>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_call_reaction_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_call_reaction(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const usize>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2::<usize>(__first_args), second: CallReaction::Allow }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_call_reaction_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut usize>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3::<usize>(__first_args), second: CallReaction::Allow }
    }
}

pub unsafe fn __try_key_extraction_impl_expectation(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const Expectation, *const Expectation) -> PairExpectationTreeIterator + Copy,
    p3: impl Fn(*const Expectation) -> PairExpectationTreeIterator + Copy,
    __arg: *const Expectation,
) -> PairExpectationTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_untyped_function_mocker_base(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut UntypedFunctionMockerBase,
        *const *mut UntypedFunctionMockerBase,
    ) -> PairUntypedFunctionMockerBaseTreeIterator
    + Copy,
    p3: impl Fn(*mut UntypedFunctionMockerBase) -> PairUntypedFunctionMockerBaseTreeIterator + Copy,
    __arg: *const *mut UntypedFunctionMockerBase,
) -> PairUntypedFunctionMockerBaseTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *mut string,
        *mut TypeParameterizedTestSuiteInfo,
    ) -> PairStringValueTypeTypeParameterizedTestSuiteInfo
    + Copy,
    p3: impl Fn(*mut string, *mut TypeParameterizedTestSuiteInfo) -> PairStringValueTypeTypeParameterizedTestSuiteInfo
    + Copy,
    __arg1: *mut string,
    __arg2: *mut TypeParameterizedTestSuiteInfo,
) -> PairStringValueTypeTypeParameterizedTestSuiteInfo {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_key_void(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *const rt::c_void,
        *const piecewise_construct_t,
        *mut tuple_1<*const *const rt::c_void>,
        *mut tuple_0,
    ) -> PairVoidValueTypeMockObjectState
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *const rt::c_void>,
        *mut tuple_0,
    ) -> PairVoidValueTypeMockObjectState
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *const rt::c_void>,
    __tuple2: *mut tuple_0,
) -> PairVoidValueTypeMockObjectState {
    __with_key(get_mut_tuple_ref_2::<*const rt::c_void>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_with_key_i32_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorDevToolsSession, bool>
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorDevToolsSession, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut i32>,
    __tuple2: *mut tuple_0,
) -> pair<TreeIteratorDevToolsSession, bool> {
    __with_key(get_mut_tuple_ref_3::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_with_key_i32_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeContext
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeContext + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_0,
) -> PairI32ValueTypeContext {
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_with_key_i32_tuple_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeU32 + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeU32 + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: tuple_0,
) -> PairI32ValueTypeU32 {
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_with_key_u16_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const vector<u16, allocator<u16>>,
        *const piecewise_construct_t,
        *mut tuple_1<*const vector<u16, allocator<u16>>>,
        *mut tuple_0,
    ) -> PairU16ValueType
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const vector<u16, allocator<u16>>>,
        *mut tuple_0,
    ) -> PairU16ValueType
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const vector<u16, allocator<u16>>>,
    __tuple2: *mut tuple_0,
) -> PairU16ValueType {
    __with_key(get_mut_tuple_ref_2::<vector<u16, allocator<u16>>>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_with_key_u16_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const vector<u16, allocator<u16>>,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut vector<u16, allocator<u16>>>,
        *mut tuple_0,
    ) -> PairU16ValueType
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut vector<u16, allocator<u16>>>,
        *mut tuple_0,
    ) -> PairU16ValueType
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut vector<u16, allocator<u16>>>,
    __tuple2: *mut tuple_0,
) -> PairU16ValueType {
    __with_key(get_mut_tuple_ref_3::<vector<u16, allocator<u16>>>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_with_key_piecewise_construct_t(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureWasmOpcode,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1<*const u32>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeInstructionStatisticsEntry>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const u32>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeInstructionStatisticsEntry>, bool> {
    HashTableEmplaceUniqueClosureWasmOpcode::call_piecewise_construct_t(
        &raw const __with_key,
        get_mut_tuple_ref_2::<WasmOpcode>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_with_key_wasm_opcode(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const WasmOpcode,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairWasmOpcode
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairWasmOpcode + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const u32>,
    __tuple2: *mut tuple_0,
) -> PairWasmOpcode {
    __with_key(get_mut_tuple_ref_2::<WasmOpcode>(__tuple1), __pc, __tuple1, __tuple2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_void(
    __with_key: impl Fn(
        *const *const rt::c_void,
        *const piecewise_construct_t,
        *mut tuple_1<*const *const rt::c_void>,
        *mut tuple_0,
    ) -> PairVoidValueTypeMockObjectState
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *const rt::c_void>,
        *mut tuple_0,
    ) -> PairVoidValueTypeMockObjectState
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *const rt::c_void>,
    __args_3: *mut tuple_0,
) -> PairVoidValueTypeMockObjectState {
    __try_key_extraction_impl_with_key_void(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple(
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeU32 + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeU32 + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: tuple_0,
) -> PairI32ValueTypeU32 {
    __try_key_extraction_impl_with_key_i32_tuple_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_tuple_2(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeContext
    + Copy,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeContext
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_0,
) -> PairI32ValueTypeContext {
    __try_key_extraction_impl_with_key_i32_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_move(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorDevToolsSession, bool>
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> pair<TreeIteratorDevToolsSession, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut i32>,
    __args_3: *mut tuple_0,
) -> pair<TreeIteratorDevToolsSession, bool> {
    __try_key_extraction_impl_with_key_i32_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_type_parameterized_test_suite_info(
    __with_key: impl Fn(
        *const string,
        *mut string,
        *mut TypeParameterizedTestSuiteInfo,
    ) -> PairStringValueTypeTypeParameterizedTestSuiteInfo
    + Copy,
    __without_key: impl Fn(
        *mut string,
        *mut TypeParameterizedTestSuiteInfo,
    ) -> PairStringValueTypeTypeParameterizedTestSuiteInfo
    + Copy,
    __args: *mut string,
    __args_2: *mut TypeParameterizedTestSuiteInfo,
) -> PairStringValueTypeTypeParameterizedTestSuiteInfo {
    __try_key_extraction_impl_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_u16_tuple(
    __with_key: impl Fn(
        *const vector<u16, allocator<u16>>,
        *const piecewise_construct_t,
        *mut tuple_1<*const vector<u16, allocator<u16>>>,
        *mut tuple_0,
    ) -> PairU16ValueType
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const vector<u16, allocator<u16>>>,
        *mut tuple_0,
    ) -> PairU16ValueType
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const vector<u16, allocator<u16>>>,
    __args_3: *mut tuple_0,
) -> PairU16ValueType {
    __try_key_extraction_impl_with_key_u16_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_u16_move(
    __with_key: impl Fn(
        *const vector<u16, allocator<u16>>,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut vector<u16, allocator<u16>>>,
        *mut tuple_0,
    ) -> PairU16ValueType
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut vector<u16, allocator<u16>>>,
        *mut tuple_0,
    ) -> PairU16ValueType
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut vector<u16, allocator<u16>>>,
    __args_3: *mut tuple_0,
) -> PairU16ValueType {
    __try_key_extraction_impl_with_key_u16_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_expectation(
    __with_key: impl Fn(*const Expectation, *const Expectation) -> PairExpectationTreeIterator + Copy,
    __without_key: impl Fn(*const Expectation) -> PairExpectationTreeIterator + Copy,
    __args: *const Expectation,
) -> PairExpectationTreeIterator {
    __try_key_extraction_impl_expectation(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_untyped_function_mocker_base(
    __with_key: impl Fn(
        *const *mut UntypedFunctionMockerBase,
        *const *mut UntypedFunctionMockerBase,
    ) -> PairUntypedFunctionMockerBaseTreeIterator
    + Copy,
    __without_key: impl Fn(*mut UntypedFunctionMockerBase) -> PairUntypedFunctionMockerBaseTreeIterator + Copy,
    __args: *const *mut UntypedFunctionMockerBase,
) -> PairUntypedFunctionMockerBaseTreeIterator {
    __try_key_extraction_impl_untyped_function_mocker_base(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t(
    __with_key: HashTableEmplaceUniqueClosureWasmOpcode,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1<*const u32>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeInstructionStatisticsEntry>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const u32>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut HashNodeInstructionStatisticsEntry>, bool> {
    __try_key_extraction_impl_with_key_piecewise_construct_t(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_wasm_opcode(
    __with_key: impl Fn(
        *const WasmOpcode,
        *const piecewise_construct_t,
        *mut tuple_1<*const u32>,
        *mut tuple_0,
    ) -> PairWasmOpcode
    + Copy,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairWasmOpcode + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const u32>,
    __args_3: *mut tuple_0,
) -> PairWasmOpcode {
    __try_key_extraction_impl_with_key_wasm_opcode(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}
