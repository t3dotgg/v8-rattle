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
use crate::lib::hash_table::{HashTableEmplaceUniqueClosureWasmOpcode, HashTableEmplaceUniqueClosureWasmOpcode_2};
use crate::lib::source_location::source_location;
use crate::lib::tuple::{get_0, tuple, tuple_5};
use crate::lib::utility::{
    IntegerSequence0_3, PairI32ConstDevToolsSession, PairU16VectorConst, PairWasmOpcode, PriorityTag1,
    __integer_sequence, __lazy_compare_result, pair, piecewise_construct_t,
};
use crate::lib::vector::VectorU16Allocator;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::source_location::SOURCE_LOCATION_IMPL_VALUE;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    CallReaction, Expectation, ExpectationLess,
};

impl __lazy_compare_result<LessVoid, WasmOpcode> {
    #[inline]
    pub unsafe fn __less_wasm_opcode(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_wasm_opcode(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_wasm_opcode(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_wasm_opcode(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<ExpectationLess, Expectation> {
    #[inline]
    pub unsafe fn __less_expectation(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_expectation(this: *const Self) -> bool {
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
    pub unsafe fn from_pair_move_u32(__p: pair<i32, u32>) -> Self {
        Self { first: __p.first, second: __p.second as i32 }
    }
}

impl PairI32ConstDevToolsSession {
    #[inline]
    pub unsafe fn with_pc_i32_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut i32>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_i32_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_i32_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut i32>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: *get_0::<*mut i32>(__first_args),
            second: BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::new(SourceLocation::current(
                source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() },
            )),
        }
    }
}

impl PairU16VectorConst {
    #[inline]
    pub unsafe fn with_pc_u16(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut VectorU16Allocator>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_u16(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_u16(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut VectorU16Allocator>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: VectorU16Allocator::new_move(get_0::<*mut VectorU16Allocator>(__first_args)),
            second: Global::<Module>::new(),
        }
    }
}

impl pair<usize, CallReaction> {
    #[inline]
    pub unsafe fn with_pc_usize(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const usize>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_usize(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_usize_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut usize>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_usize_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_usize(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const usize>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*const usize>(__first_args), second: CallReaction::Allow }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_usize_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut usize>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*mut usize>(__first_args), second: CallReaction::Allow }
    }
}

pub unsafe fn __try_key_extraction_impl(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureWasmOpcode,
    p3: HashTableEmplaceUniqueClosureWasmOpcode_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const u32>,
    __tuple2: *mut tuple_5,
) -> PairWasmOpcode {
    HashTableEmplaceUniqueClosureWasmOpcode::call_wasm_opcode(
        &raw const __with_key,
        get_0::<*const WasmOpcode>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction(
    __with_key: HashTableEmplaceUniqueClosureWasmOpcode,
    __without_key: HashTableEmplaceUniqueClosureWasmOpcode_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const u32>,
    __args_5: *mut tuple_5,
) -> PairWasmOpcode {
    __try_key_extraction_impl(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4, __args_5)
}
