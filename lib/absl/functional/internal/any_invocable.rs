// Copyright 2022 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// Implementation details for `absl::AnyInvocable`
//
// From third_party/abseil-cpp/absl/functional/internal/any_invocable.h

use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphFuzzTest, ModuleGraphSpec};
use crate::experimental::redline::commands::roundtrip_command;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::types::span::Span;
use crate::lib::functional::{invoke_4, invoke_move_2, invoke_move_3};
use crate::lib::list::ListI32Allocator;
use crate::lib::memory::{UniquePtrFuzzTestFuzzer, UniquePtrVoid};
use crate::lib::new::launder;
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleCopyableAnyCopyableAnyCopyableAny_2, TupleCopyableAnyCopyableAny_2, TupleFlagsFlagsU16, TupleFlagsFlagsU8,
    TupleFloat32_2, TupleFuzzExtMulPairwiseTreeSimd128, TupleI32U8U8, TupleI32U8U8Allocator, TupleSimd128ArraySimd128,
    TupleStringBasicStringString, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128,
    TupleWasmOpcodeWasmOpcodeSimd128, tuple, tuple_2,
};
use crate::lib::vector::{
    VectorFuzzBinopOpAllocator, VectorI32Allocator, VectorModuleAllocator, VectorU16Allocator, VectorWasmType,
};
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::common::simd128::Simd128;
use crate::src::maglev::maglev_graph_builder::Call;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringFuzzTest;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTwoByteTest};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzExtMulPairwiseTree, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::TypeCanonicalizerTest;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplSimd128Domain, AggregateOfImplSimd128DomainSimd128Domain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImplI32, SequenceContainerOfImplI32, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    TypedDomainConceptFloat32, TypedDomainConceptI32, TypedDomainConceptI32Set, TypedDomainConceptVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase_2, NoFixture, RegistrationWithDomainsBaseFloat32, RegistrationWithDomainsBaseFuzzBinopOp,
    RegistrationWithDomainsBaseI32, RegistrationWithDomainsBaseI8Allocator, RegistrationWithDomainsBaseI8CharTraitsU16,
    RegistrationWithDomainsBaseI8CharTraitsU8, RegistrationWithDomainsBaseSimd128Simd128,
    RegistrationWithDomainsBaseSimd128WasmOpcode, RegistrationWithDomainsBaseU8,
    RegistrationWithDomainsBaseU8Allocator, RegistrationWithDomainsBaseU8Array, RegistrationWithDomainsBase_3,
    RegistrationWithDomainsBase_4, RegistrationWithSeedsBase, RegistrationWithSeedsBaseWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::{
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure, RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp, RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less, RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128, RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzerImplRunInFuzzingModeClosure, FuzzTestFuzzerImplRunInUnitTestModeClosure,
    RunOneInputClosure, RuntimeClosure,
};

/// An implementation of std::invoke_r of C++23.
pub unsafe fn invoke_r<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
    T2_6: Copy,
    T2_7: Copy,
>(
    f: *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer
where
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>: Call<
            *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
            *const FuzzTest,
            UniquePtrFuzzTestFuzzer,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
        >,
{
    invoke_4::<
        RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
        *const FuzzTest,
        UniquePtrFuzzTestFuzzer,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        T2_4,
        T2_5,
        T2_6,
        T2_7,
    >(f, args)
}

pub unsafe fn invoke_r_2<F: Copy>(f: *mut F)
where
    F: roundtrip_command::Call,
{
    invoke_move_3::<F>(f);
}

pub unsafe fn invoke_r_runtime_closure(
    f: *const RuntimeClosure,
    args: basic_string_view<i8, CharTraitsI8>,
    args_3: Span<basic_string<i8>>,
) {
    invoke_move_2::<*const RuntimeClosure, basic_string_view<i8, CharTraitsI8>, Span<basic_string<i8>>>(
        f, args, args_3,
    );
}

//
//

/// A discriminator when calling the "manager" function that describes operation
/// type-erased operation should be invoked.
///
/// "dispose" specifies that the manager should perform a destroy.
///
/// "relocate_from_to" specifies that the manager should perform a move.
///
/// "relocate_from_to_and_query_rust" is identical to "relocate_from_to" for C++
/// managers, but instructs Rust managers to perform a special operation that
/// can be detected by the caller.
pub type FunctionToCall = u8;
pub mod function_to_call {
    pub const DISPOSE: u8 = 0;
    pub const RELOCATE_FROM_TO: u8 = 1;
    pub const RELOCATE_FROM_TO_AND_QUERY_RUST: u8 = 2;
}

/// The portion of `AnyInvocable` state that contains either a pointer to the
/// target object or the object itself in local storage
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct TypeErasedState {
    pub remote: TypeErasedStateStruct,
}

impl TypeErasedState {
    /// Local-storage for the type-erased object when small and trivial enough
    #[inline(always)]
    pub unsafe fn storage(&self) -> *mut [u8; 16] { &raw const self.remote as *mut [u8; 16] }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeErasedStateStruct {
    /// A pointer to the type-erased object when remotely stored
    pub target: *mut rt::c_void,
    /// The size of the object for `remote_manager_trivial`
    pub size: usize,
}

/// A typed accessor for the object in `TypeErasedState` storage
pub unsafe fn object_in_local_storage<T: Copy>(state: *mut TypeErasedState) -> *mut T {
    // We launder here because the storage may be reused with the same type.
    launder::<*mut T>((*state).storage() as *mut T)
}

/// The manager that is used when AnyInvocable is empty
#[inline]
pub unsafe fn empty_manager(p1: FunctionToCall, p2: *mut TypeErasedState, p3: *mut TypeErasedState) {}

/// The manager that is used when a target function is in local storage and is
/// a trivially copyable type.
#[inline]
pub unsafe fn local_manager_trivial(p1: FunctionToCall, from: *mut TypeErasedState, to: *mut TypeErasedState) {
    // This single statement without branching handles both possible operations.
    //
    // For FunctionToCall::dispose, "from" and "to" point to the same state, and
    // so this assignment logically would do nothing.
    //
    // Note: Correctness here relies on http://wg21.link/p0593, which has only
    // become standard in C++20, though implementations do not break it in
    // practice for earlier versions of C++.
    //
    // The correct way to do this without that paper is to first placement-new a
    // default-constructed T in "to->storage" prior to the memmove, but doing so
    // requires a different function to be created for each T that is stored
    // locally, which can cause unnecessary bloat and be less cache friendly.
    *to = *from;
    // Note: Because the type is trivially copyable, the destructor does not need
    // to be called ("trivially copyable" requires a trivial destructor).
}

/// The invoker that is used when a target function is in local storage
/// Note: QualTRef here is the target function type along with cv and reference
/// qualifiers that must be used when calling the function.
pub unsafe fn local_invoker_run_in_unit_test_mode_closure(state: *mut TypeErasedState) {
    let f = object_in_local_storage::<FuzzTestFuzzerImplRunInUnitTestModeClosure>(state);
    invoke_r_2::<FuzzTestFuzzerImplRunInUnitTestModeClosure>(f);
}

pub unsafe fn local_invoker_run_one_input_closure(state: *mut TypeErasedState) {
    let f = object_in_local_storage::<RunOneInputClosure>(state);
    invoke_r_2::<RunOneInputClosure>(f);
}

pub unsafe fn local_invoker_plain(
    p0: *mut TypeErasedState,
    p1: *mut basic_string_view<i8, CharTraitsI8>,
    p2: *mut Span<basic_string<i8>>,
) {
    local_invoker_runtime_closure(p0, *p1, *p2)
}

pub unsafe fn local_invoker_runtime_closure(
    state: *mut TypeErasedState,
    args: basic_string_view<i8, CharTraitsI8>,
    args_3: Span<basic_string<i8>>,
) {
    let f = object_in_local_storage::<RuntimeClosure>(state);
    invoke_r_runtime_closure(f, args, args_3);
}

/// The manager that is used when a target function is in remote storage and it
/// has a trivial destructor
#[inline]
pub unsafe fn remote_manager_trivial(operation: FunctionToCall, from: *mut TypeErasedState, to: *mut TypeErasedState) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote = (*from).remote;
            return;
        }
        function_to_call::DISPOSE => {
            rt::operator_delete((*from).remote.target);
            return;
        }
        _ => {}
    }
    rt::trap();
}

/// The manager that is used when a target function is in remote storage and the
/// destructor of the type is not trivial
pub unsafe fn remote_manager_nontrivial_3(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32::destroy_2(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_6(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8::destroy(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_16(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode::destroy_2(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_9(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule::destroy(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_14(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2::destroy_2(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_18(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest)
                .is_null()
            {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest::destroy(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_13(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32::destroy_2(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_11(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2::destroy_2(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_19(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest)
                .is_null()
            {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest::destroy(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_4(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits::destroy(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_10(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool::destroy_2(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_7(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less::destroy(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_15(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp::destroy(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_17(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128::destroy_2(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_5(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec)
                .is_null()
            {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec::destroy(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator::destroy(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_12(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector).is_null() {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector::destroy(
                    (*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_2(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target
                as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase)
                .is_null()
            {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase::destroy((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase);
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_8(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !((*from).remote.target
                as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase)
                .is_null()
            {
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase::destroy((*from).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase);
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

/// The invoker that is used when a target function is in remote storage
pub unsafe fn remote_invoker_fuzz_test_fuzzer_3(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32;
    invoke_r::<
        RegistrationWithDomainsBase_4<i32>,
        SimplifiedLoweringFuzzTest,
        rt::MemberFn,
        tuple<i32>,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_6(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8;
    invoke_r::<
        RegistrationWithDomainsBaseU8Allocator,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32U8U8Allocator,
        unsafe fn(*mut TupleI32U8U8Allocator, *mut TypedDomainConceptVtable<TupleI32U8U8Allocator>, BitGenRef),
        unsafe fn(
            *mut TupleI32U8U8Allocator,
            *const TypedDomainConceptVtable<TupleI32U8U8Allocator>,
            *const CopyableAny,
        ),
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        i32,
        i32,
        VectorWasmType,
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_16(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode;
    invoke_r::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBaseI32>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeWasmOpcodeSimd128,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_9(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule;
    invoke_r::<
        RegistrationWithDomainsBase_4<VectorModuleAllocator>,
        TypeCanonicalizerTest,
        rt::MemberFn,
        tuple<VectorModuleAllocator>,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_14(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2;
    invoke_r::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBaseSimd128WasmOpcode>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleSimd128ArraySimd128,
        unsafe fn(*mut TypedDomainConceptVtable<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128,
        unsafe fn(
            *const TypedDomainConceptVtable<TupleSimd128ArraySimd128>,
            *const CopyableAny,
        ) -> TupleSimd128ArraySimd128,
        ElementOfImplWasmOpcode,
        AggregateOfImplSimd128Domain,
        InRangeImpl<i32>,
        ArbitraryImplBool,
        ElementOfImplCorpusType,
        TupleCopyableAnyCopyableAny_2,
        i32,
        bool,
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_18(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest;
    invoke_r::<
        RegistrationWithDomainsBaseI8CharTraitsU8,
        RegExpOneByteTest,
        rt::MemberFn,
        TupleFlagsFlagsU8,
        unsafe fn(*mut TupleFlagsFlagsU8, *mut TypedDomainConceptVtable<TupleFlagsFlagsU8>, BitGenRef),
        unsafe fn(*mut TupleFlagsFlagsU8, *const TypedDomainConceptVtable<TupleFlagsFlagsU8>, *const CopyableAny),
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<VectorWasmType>,
        ASTNode,
        CopyableAny,
        CopyableAny,
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_13(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32;
    invoke_r::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBaseFloat32>,
        Float32CrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleFloat32_2,
        unsafe fn(*mut TypedDomainConceptVtable<TupleFloat32_2>, BitGenRef) -> TupleFloat32_2,
        unsafe fn(*const TypedDomainConceptVtable<TupleFloat32_2>, *const CopyableAny) -> TupleFloat32_2,
        ElementOfImplWasmOpcode,
        Domain<Float32>,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_11(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2;
    invoke_r::<
        RegistrationWithSeedsBaseWasmOpcode,
        Float32CrossCompilerDeterminismTest,
        rt::MemberFn,
        tuple_2<WasmOpcode, Float32>,
        unsafe fn(*mut TypedDomainConceptFloat32, BitGenRef) -> tuple_2<WasmOpcode, Float32>,
        unsafe fn(*const TypedDomainConceptFloat32, *const CopyableAny) -> tuple_2<WasmOpcode, Float32>,
        ElementOfImplWasmOpcode,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_19(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest;
    invoke_r::<
        RegistrationWithDomainsBaseI8CharTraitsU16,
        RegExpTwoByteTest,
        rt::MemberFn,
        TupleFlagsFlagsU16,
        unsafe fn(*mut TupleFlagsFlagsU16, *mut TypedDomainConceptVtable<TupleFlagsFlagsU16>, BitGenRef),
        unsafe fn(*mut TupleFlagsFlagsU16, *const TypedDomainConceptVtable<TupleFlagsFlagsU16>, *const CopyableAny),
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<VectorU16Allocator>,
        ASTNode,
        CopyableAny,
        CopyableAny,
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_4(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits;
    invoke_r::<
        RegistrationWithDomainsBaseI8Allocator,
        NoFixture,
        Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
        TupleStringBasicStringString,
        unsafe fn(
            *mut TupleStringBasicStringString,
            *mut TypedDomainConceptVtable<TupleStringBasicStringString>,
            BitGenRef,
        ),
        unsafe fn(
            *mut TupleStringBasicStringString,
            *const TypedDomainConceptVtable<TupleStringBasicStringString>,
            *const CopyableAny,
        ),
        SequenceContainerOfImplI8InRangeImpl,
        SequenceContainerOfImplI8InRangeImpl,
        basic_string<i8>,
        basic_string<i8>,
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_10(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool;
    invoke_r::<
        RegistrationWithDomainsBaseSimd128Simd128,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleFuzzExtMulPairwiseTreeSimd128,
        unsafe fn(
            *mut TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
            BitGenRef,
        ) -> TupleFuzzExtMulPairwiseTreeSimd128,
        unsafe fn(
            *const TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
            *const CopyableAny,
        ) -> TupleFuzzExtMulPairwiseTreeSimd128,
        AggregateOfImplSimd128DomainSimd128Domain,
        Domain<FuzzExtMulPairwiseTree>,
        InRangeImpl<i32>,
        ArbitraryImplBool,
        TupleCopyableAnyCopyableAnyCopyableAny_2,
        CopyableAny,
        i32,
        bool,
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_7(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less;
    invoke_r::<
        RegistrationWithDomainsBase_3<SetI32Allocator, SetI32Allocator>,
        SafepointTableFuzzTest,
        rt::MemberFn,
        tuple_2<SetI32Allocator, SetI32Allocator>,
        unsafe fn(*mut tuple_2<SetI32Allocator, SetI32Allocator>, *mut TypedDomainConceptI32Set, BitGenRef),
        unsafe fn(*mut tuple_2<SetI32Allocator, SetI32Allocator>, *const TypedDomainConceptI32Set, *const CopyableAny),
        AssociativeContainerOfImplI32,
        AssociativeContainerOfImplI32,
        ListI32Allocator,
        ListI32Allocator,
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_15(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp;
    invoke_r::<
        RegistrationWithDomainsBaseFuzzBinopOp,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        unsafe fn(
            *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            *mut TypedDomainConceptVtable<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            BitGenRef,
        ),
        unsafe fn(
            *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            *const TypedDomainConceptVtable<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            *const CopyableAny,
        ),
        ElementOfImplWasmOpcode,
        ElementOfImplWasmOpcode,
        Domain<Simd128>,
        FilterImpl<VectorFuzzBinopOpAllocator>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_17(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128;
    invoke_r::<
        RegistrationWithDomainsBaseU8Array,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeSimd128Simd128,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_5(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec;
    invoke_r::<
        RegistrationWithDomainsBase_4<ModuleGraphSpec>,
        ModuleGraphFuzzTest,
        rt::MemberFn,
        tuple<ModuleGraphSpec>,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator;
    invoke_r::<
        RegistrationWithDomainsBase_3<VectorI32Allocator, i32>,
        NoFixture,
        Option<unsafe fn(*mut VectorI32Allocator, i32)>,
        tuple_2<VectorI32Allocator, i32>,
        unsafe fn(*mut tuple_2<VectorI32Allocator, i32>, *mut TypedDomainConceptI32, BitGenRef),
        unsafe fn(*mut tuple_2<VectorI32Allocator, i32>, *const TypedDomainConceptI32, *const CopyableAny),
        SequenceContainerOfImplI32,
        InRangeImpl<i32>,
        VectorI32Allocator,
        i32,
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_12(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector;
    invoke_r::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBaseU8>,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32U8U8,
        unsafe fn(*mut TupleI32U8U8, *mut TypedDomainConceptVtable<TupleI32U8U8>, BitGenRef),
        unsafe fn(*mut TupleI32U8U8, *const TypedDomainConceptVtable<TupleI32U8U8>, *const CopyableAny),
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        ArbitraryImplBool,
        i32,
        i32,
        VectorWasmType,
        bool,
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_2(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target
        as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase;
    invoke_r::<
        DefaultRegistrationBase_2<basic_string<i8>>,
        NoFixture,
        Option<unsafe fn(*mut basic_string<i8>)>,
        tuple<basic_string<i8>>,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_8(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> UniquePtrFuzzTestFuzzer {
    let f = (*state).remote.target
        as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase;
    invoke_r::<
        RegistrationWithDomainsBase_4<basic_string<i8>>,
        JSONTest,
        rt::MemberFn,
        tuple<basic_string<i8>>,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_void(state: *mut TypeErasedState) {
    let f = (*state).remote.target as *mut FuzzTestFuzzerImplRunInFuzzingModeClosure;
    invoke_r_2::<FuzzTestFuzzerImplRunInFuzzingModeClosure>(f);
}

//
//

/// A constructor name-tag used with CoreImpl (below) to request the
/// conversion-constructor. QualDecayedTRef is the decayed-type of the object to
/// wrap, along with the cv and reference qualifiers that must be applied when
/// performing an invocation of the wrapped object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedConversionConstruct<QualDecayedTRef> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<QualDecayedTRef>,
}

// A std::unique_ptr deleter that deletes memory allocated via ::operator new.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrivialDeleter {
    pub size: usize,
}

impl TrivialDeleter {
    #[inline]
    pub unsafe fn new(size: usize) -> Self { Self { size } }

    #[inline]
    pub unsafe fn call(self, target: *mut rt::c_void) { rt::operator_delete(target); }
}

/// A helper base class for all core operations of AnyInvocable that do not
/// depend on the cv/ref qualifiers of the function type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoreImplFuzzTest {
    //
    //
    pub state: TypeErasedState,
    pub manager: Option<unsafe fn(FunctionToCall, *mut TypeErasedState, *mut TypeErasedState)>,
    pub invoker: Option<unsafe fn(*mut TypeErasedState, *const FuzzTest) -> UniquePtrFuzzTestFuzzer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoreImplStringView {
    //
    //
    pub state: TypeErasedState,
    pub manager: Option<unsafe fn(FunctionToCall, *mut TypeErasedState, *mut TypeErasedState)>,
    pub invoker:
        Option<unsafe fn(*mut TypeErasedState, *mut basic_string_view<i8, CharTraitsI8>, *mut Span<basic_string<i8>>)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoreImpl {
    //
    //
    pub state: TypeErasedState,
    pub manager: Option<unsafe fn(FunctionToCall, *mut TypeErasedState, *mut TypeErasedState)>,
    pub invoker: Option<unsafe fn(*mut TypeErasedState)>,
}

impl CoreImplFuzzTest {
    /// Note: QualDecayedTRef here includes the cv-ref qualifiers associated with
    /// the invocation of the Invocable. The unqualified type is the target object
    /// type to be stored.
    #[inline]
    pub unsafe fn new<T: Copy, U: Copy, V: Copy, W: Copy>(
        p1: TypedConversionConstruct<*const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
        f: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
    ) -> Self
    where
        Self: InitializeStorage<T, U, V, W, *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
    {
        let mut this = Self { state: rt::room!(TypeErasedState), manager: None, invoker: None };
        <Self as InitializeStorage<T, U, V, W, *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>>>::initialize_storage(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        rt::known((*other).manager)(
            function_to_call::RELOCATE_FROM_TO,
            &raw mut (*other).state,
            &raw mut (*this).state,
        );
        (*this).manager = (*other).manager;
        (*this).invoker = (*other).invoker;
        (*other).manager = Some(empty_manager);
        (*other).invoker = None;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::known((*this).manager)(function_to_call::DISPOSE, &raw mut (*this).state, &raw mut (*this).state);
    }

    /// Use local (inline) storage for applicable target object types.
    #[inline]
    pub unsafe fn initialize_storage_3(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32,
    ) {
        Self::initialize_remote_manager_3(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_3);
    }

    #[inline]
    pub unsafe fn initialize_storage_6(this: *mut Self, args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8) {
        Self::initialize_remote_manager_6(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_6);
    }

    #[inline]
    pub unsafe fn initialize_storage_16(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode,
    ) {
        Self::initialize_remote_manager_16(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_16);
    }

    #[inline]
    pub unsafe fn initialize_storage_9(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule,
    ) {
        Self::initialize_remote_manager_9(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_9);
    }

    #[inline]
    pub unsafe fn initialize_storage_14(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2,
    ) {
        Self::initialize_remote_manager_14(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_14);
    }

    #[inline]
    pub unsafe fn initialize_storage_18(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest,
    ) {
        Self::initialize_remote_manager_18(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_18);
    }

    #[inline]
    pub unsafe fn initialize_storage_13(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32,
    ) {
        Self::initialize_remote_manager_13(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_13);
    }

    #[inline]
    pub unsafe fn initialize_storage_11(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2,
    ) {
        Self::initialize_remote_manager_11(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_11);
    }

    #[inline]
    pub unsafe fn initialize_storage_19(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest,
    ) {
        Self::initialize_remote_manager_19(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_19);
    }

    #[inline]
    pub unsafe fn initialize_storage_4(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits,
    ) {
        Self::initialize_remote_manager_4(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_4);
    }

    #[inline]
    pub unsafe fn initialize_storage_10(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool,
    ) {
        Self::initialize_remote_manager_10(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_10);
    }

    #[inline]
    pub unsafe fn initialize_storage_7(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less,
    ) {
        Self::initialize_remote_manager_7(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_7);
    }

    #[inline]
    pub unsafe fn initialize_storage_15(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp,
    ) {
        Self::initialize_remote_manager_15(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_15);
    }

    #[inline]
    pub unsafe fn initialize_storage_17(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128,
    ) {
        Self::initialize_remote_manager_17(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_17);
    }

    #[inline]
    pub unsafe fn initialize_storage_5(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec,
    ) {
        Self::initialize_remote_manager_5(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_5);
    }

    #[inline]
    pub unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator,
    ) {
        Self::initialize_remote_manager(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer);
    }

    #[inline]
    pub unsafe fn initialize_storage_12(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector,
    ) {
        Self::initialize_remote_manager_12(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_12);
    }

    #[inline]
    pub unsafe fn initialize_storage_2(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase,
    ) {
        Self::initialize_remote_manager_2(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_2);
    }

    #[inline]
    pub unsafe fn initialize_storage_8(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase,
    ) {
        Self::initialize_remote_manager_8(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_8);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_3(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32::construct_move::<(), (), (), (), (), (), (), (), (), ()>(
            p, args,
        );
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_3);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_6(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8::construct_move::<
            unsafe fn(*mut TupleI32U8U8Allocator, *mut TypedDomainConceptVtable<TupleI32U8U8Allocator>, BitGenRef),
            unsafe fn(
                *mut TupleI32U8U8Allocator,
                *const TypedDomainConceptVtable<TupleI32U8U8Allocator>,
                *const CopyableAny,
            ),
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            i32,
            i32,
            VectorWasmType,
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_6);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_16(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode::construct_move::<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_16);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_9(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule::construct_move::<(), (), (), (), (), (), (), (), (), ()>(
            p, args,
        );
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_9);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_14(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2::construct_move::<
            unsafe fn(*mut TypedDomainConceptVtable<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleSimd128ArraySimd128>,
                *const CopyableAny,
            ) -> TupleSimd128ArraySimd128,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128Domain,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            ElementOfImplCorpusType,
            TupleCopyableAnyCopyableAny_2,
            i32,
            bool,
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_14);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_18(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest::construct_move::<
            unsafe fn(*mut TupleFlagsFlagsU8, *mut TypedDomainConceptVtable<TupleFlagsFlagsU8>, BitGenRef),
            unsafe fn(*mut TupleFlagsFlagsU8, *const TypedDomainConceptVtable<TupleFlagsFlagsU8>, *const CopyableAny),
            InGrammarImpl,
            Domain<FlagsPropertyHandlerFlags>,
            Domain<VectorWasmType>,
            ASTNode,
            CopyableAny,
            CopyableAny,
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_18);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_13(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32::construct_move::<
            unsafe fn(*mut TypedDomainConceptVtable<TupleFloat32_2>, BitGenRef) -> TupleFloat32_2,
            unsafe fn(*const TypedDomainConceptVtable<TupleFloat32_2>, *const CopyableAny) -> TupleFloat32_2,
            ElementOfImplWasmOpcode,
            Domain<Float32>,
            Domain<Float32>,
            ElementOfImplCorpusType,
            CopyableAny,
            CopyableAny,
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_13);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_11(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2::construct_move::<
            unsafe fn(*mut TypedDomainConceptFloat32, BitGenRef) -> tuple_2<WasmOpcode, Float32>,
            unsafe fn(*const TypedDomainConceptFloat32, *const CopyableAny) -> tuple_2<WasmOpcode, Float32>,
            ElementOfImplWasmOpcode,
            Domain<Float32>,
            ElementOfImplCorpusType,
            CopyableAny,
            (),
            (),
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_11);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_19(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest::construct_move::<
            unsafe fn(*mut TupleFlagsFlagsU16, *mut TypedDomainConceptVtable<TupleFlagsFlagsU16>, BitGenRef),
            unsafe fn(*mut TupleFlagsFlagsU16, *const TypedDomainConceptVtable<TupleFlagsFlagsU16>, *const CopyableAny),
            InGrammarImpl,
            Domain<FlagsPropertyHandlerFlags>,
            Domain<VectorU16Allocator>,
            ASTNode,
            CopyableAny,
            CopyableAny,
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_19);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_4(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits::construct_move::<
            unsafe fn(
                *mut TupleStringBasicStringString,
                *mut TypedDomainConceptVtable<TupleStringBasicStringString>,
                BitGenRef,
            ),
            unsafe fn(
                *mut TupleStringBasicStringString,
                *const TypedDomainConceptVtable<TupleStringBasicStringString>,
                *const CopyableAny,
            ),
            SequenceContainerOfImplI8InRangeImpl,
            SequenceContainerOfImplI8InRangeImpl,
            basic_string<i8>,
            basic_string<i8>,
            (),
            (),
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_4);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_10(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool::construct_move::<
            unsafe fn(
                *mut TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
                BitGenRef,
            ) -> TupleFuzzExtMulPairwiseTreeSimd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
                *const CopyableAny,
            ) -> TupleFuzzExtMulPairwiseTreeSimd128,
            AggregateOfImplSimd128DomainSimd128Domain,
            Domain<FuzzExtMulPairwiseTree>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            CopyableAny,
            i32,
            bool,
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_10);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_7(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less::construct_move::<
            unsafe fn(*mut tuple_2<SetI32Allocator, SetI32Allocator>, *mut TypedDomainConceptI32Set, BitGenRef),
            unsafe fn(
                *mut tuple_2<SetI32Allocator, SetI32Allocator>,
                *const TypedDomainConceptI32Set,
                *const CopyableAny,
            ),
            AssociativeContainerOfImplI32,
            AssociativeContainerOfImplI32,
            ListI32Allocator,
            ListI32Allocator,
            (),
            (),
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_7);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_15(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp::construct_move::<
            unsafe fn(
                *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                *mut TypedDomainConceptVtable<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                BitGenRef,
            ),
            unsafe fn(
                *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                *const TypedDomainConceptVtable<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                *const CopyableAny,
            ),
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            Domain<Simd128>,
            FilterImpl<VectorFuzzBinopOpAllocator>,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            CopyableAny,
            CopyableAny,
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_15);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_17(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128::construct_move::<(), (), (), (), (), (), (), (), (), ()>(
            p, args,
        );
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_17);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_5(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec::construct_move::<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_5);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator::construct_move::<
            unsafe fn(*mut tuple_2<VectorI32Allocator, i32>, *mut TypedDomainConceptI32, BitGenRef),
            unsafe fn(*mut tuple_2<VectorI32Allocator, i32>, *const TypedDomainConceptI32, *const CopyableAny),
            SequenceContainerOfImplI32,
            InRangeImpl<i32>,
            VectorI32Allocator,
            i32,
            (),
            (),
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_12(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector,
    ) {
        let p = rt::operator_new(size_of::<RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector>())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector::construct_move::<
            unsafe fn(*mut TupleI32U8U8, *mut TypedDomainConceptVtable<TupleI32U8U8>, BitGenRef),
            unsafe fn(*mut TupleI32U8U8, *const TypedDomainConceptVtable<TupleI32U8U8>, *const CopyableAny),
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            ArbitraryImplBool,
            i32,
            i32,
            VectorWasmType,
            bool,
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_12);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_2(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase,
    ) {
        let p = rt::operator_new(size_of::<
            RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase,
        >())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase::construct_move::<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_2);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_8(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase,
    ) {
        let p = rt::operator_new(size_of::<
            RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase,
        >())
            as *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase;
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase::construct_move::<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_8);
    }
}

impl CoreImplStringView {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: TypedConversionConstruct<*const RuntimeClosure>,
        f: *mut RuntimeClosure,
    ) {
        Self::initialize_storage(this, f);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        rt::known((*other).manager)(
            function_to_call::RELOCATE_FROM_TO,
            &raw mut (*other).state,
            &raw mut (*this).state,
        );
        (*this).manager = (*other).manager;
        (*this).invoker = (*other).invoker;
        (*other).manager = Some(empty_manager);
        (*other).invoker = None;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::known((*this).manager)(function_to_call::DISPOSE, &raw mut (*this).state, &raw mut (*this).state);
    }

    #[inline]
    pub unsafe fn initialize_storage(this: *mut Self, args: *mut RuntimeClosure) {
        rt::new_at((*this).state.storage() as *mut RuntimeClosure, *args);
        (*this).invoker = Some(local_invoker_plain);
        // We can simplify our manager if we know the type is trivially copyable.
        (*this).manager = Some(local_manager_trivial);
    }
}

impl CoreImpl {
    #[inline]
    pub unsafe fn construct<F: Copy>(this: *mut Self, p1: TypedConversionConstruct<*mut F>, f: *mut F)
    where
        Self: InitializeStorage_2<F, *mut F>,
    {
        <Self as InitializeStorage_2<F, *mut F>>::initialize_storage(this, f);
    }

    #[inline]
    pub unsafe fn new(
        p1: TypedConversionConstruct<*mut FuzzTestFuzzerImplRunInFuzzingModeClosure>,
        f: *mut FuzzTestFuzzerImplRunInFuzzingModeClosure,
    ) -> Self {
        let mut this = Self { state: rt::room!(TypeErasedState), manager: None, invoker: None };
        Self::initialize_storage_run_in_fuzzing_mode_closure(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::known((*this).manager)(function_to_call::DISPOSE, &raw mut (*this).state, &raw mut (*this).state);
    }

    #[inline]
    pub unsafe fn initialize_storage_run_in_unit_test_mode_closure(
        this: *mut Self,
        args: *mut FuzzTestFuzzerImplRunInUnitTestModeClosure,
    ) {
        rt::new_at((*this).state.storage() as *mut FuzzTestFuzzerImplRunInUnitTestModeClosure, *args);
        (*this).invoker = Some(local_invoker_run_in_unit_test_mode_closure);
        // We can simplify our manager if we know the type is trivially copyable.
        (*this).manager = Some(local_manager_trivial);
    }

    #[inline]
    pub unsafe fn initialize_storage_run_one_input_closure(this: *mut Self, args: *mut RunOneInputClosure) {
        rt::new_at((*this).state.storage() as *mut RunOneInputClosure, *args);
        (*this).invoker = Some(local_invoker_run_one_input_closure);
        // We can simplify our manager if we know the type is trivially copyable.
        (*this).manager = Some(local_manager_trivial);
    }

    #[inline]
    pub unsafe fn initialize_storage_run_in_fuzzing_mode_closure(
        this: *mut Self,
        args: *mut FuzzTestFuzzerImplRunInFuzzingModeClosure,
    ) {
        Self::initialize_remote_manager(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_void);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager(this: *mut Self, args: *mut FuzzTestFuzzerImplRunInFuzzingModeClosure) {
        {
            // unique_ptr is used for exception-safety in case construction throws.
            rt::scoped!(
                UniquePtrVoid,
                uninitialized_target = UniquePtrVoid::with_p_move(
                    rt::operator_new(size_of::<FuzzTestFuzzerImplRunInFuzzingModeClosure>()),
                    TrivialDeleter::new(size_of::<FuzzTestFuzzerImplRunInFuzzingModeClosure>())
                )
            );
            rt::new_at(uninitialized_target.get_2() as *mut FuzzTestFuzzerImplRunInFuzzingModeClosure, *args);
            (*this).state.remote.target = UniquePtrVoid::release(&raw mut uninitialized_target);
            (*this).state.remote.size = size_of::<FuzzTestFuzzerImplRunInFuzzingModeClosure>();
            (*this).manager = Some(remote_manager_trivial);
        }
    }
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, other: *mut Self);
}

impl ConstructMove for CoreImplFuzzTest {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) { CoreImplFuzzTest::construct_move(this, other) }
}

impl ConstructMove for CoreImplStringView {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) { CoreImplStringView::construct_move(this, other) }
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl Destroy_2 for CoreImplFuzzTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CoreImplFuzzTest::destroy(this) }
}

impl Destroy_2 for CoreImplStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CoreImplStringView::destroy(this) }
}

pub trait InitializeStorage<T, U, V, W, QualTRef>: Sized {
    unsafe fn initialize_storage(
        this: *mut CoreImplFuzzTest,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
    );
}

pub trait InitializeStorage_2<Args0, QualTRef>: Sized {
    unsafe fn initialize_storage(this: *mut CoreImpl, args: QualTRef);
}

impl
    InitializeStorage<
        RegistrationWithDomainsBase_4<i32>,
        SimplifiedLoweringFuzzTest,
        rt::MemberFn,
        tuple<i32>,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32) {
        CoreImplFuzzTest::initialize_storage_3(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBaseU8Allocator,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32U8U8Allocator,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8) {
        CoreImplFuzzTest::initialize_storage_6(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithSeedsBase<RegistrationWithDomainsBaseI32>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeWasmOpcodeSimd128,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode,
    ) {
        CoreImplFuzzTest::initialize_storage_16(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBase_4<VectorModuleAllocator>,
        TypeCanonicalizerTest,
        rt::MemberFn,
        tuple<VectorModuleAllocator>,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule) {
        CoreImplFuzzTest::initialize_storage_9(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithSeedsBase<RegistrationWithDomainsBaseSimd128WasmOpcode>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleSimd128ArraySimd128,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2) {
        CoreImplFuzzTest::initialize_storage_14(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBaseI8CharTraitsU8,
        RegExpOneByteTest,
        rt::MemberFn,
        TupleFlagsFlagsU8,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest,
    ) {
        CoreImplFuzzTest::initialize_storage_18(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithSeedsBase<RegistrationWithDomainsBaseFloat32>,
        Float32CrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleFloat32_2,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32) {
        CoreImplFuzzTest::initialize_storage_13(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithSeedsBaseWasmOpcode,
        Float32CrossCompilerDeterminismTest,
        rt::MemberFn,
        tuple_2<WasmOpcode, Float32>,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2,
    ) {
        CoreImplFuzzTest::initialize_storage_11(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBaseI8CharTraitsU16,
        RegExpTwoByteTest,
        rt::MemberFn,
        TupleFlagsFlagsU16,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest,
    ) {
        CoreImplFuzzTest::initialize_storage_19(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBaseI8Allocator,
        NoFixture,
        Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
        TupleStringBasicStringString,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits,
    ) {
        CoreImplFuzzTest::initialize_storage_4(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBaseSimd128Simd128,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleFuzzExtMulPairwiseTreeSimd128,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool) {
        CoreImplFuzzTest::initialize_storage_10(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBase_3<SetI32Allocator, SetI32Allocator>,
        SafepointTableFuzzTest,
        rt::MemberFn,
        tuple_2<SetI32Allocator, SetI32Allocator>,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less) {
        CoreImplFuzzTest::initialize_storage_7(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBaseFuzzBinopOp,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp,
    ) {
        CoreImplFuzzTest::initialize_storage_15(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBaseU8Array,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeSimd128Simd128,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128) {
        CoreImplFuzzTest::initialize_storage_17(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBase_4<ModuleGraphSpec>,
        ModuleGraphFuzzTest,
        rt::MemberFn,
        tuple<ModuleGraphSpec>,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec,
    ) {
        CoreImplFuzzTest::initialize_storage_5(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBase_3<VectorI32Allocator, i32>,
        NoFixture,
        Option<unsafe fn(*mut VectorI32Allocator, i32)>,
        tuple_2<VectorI32Allocator, i32>,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator,
    ) {
        CoreImplFuzzTest::initialize_storage(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithSeedsBase<RegistrationWithDomainsBaseU8>,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32U8U8,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector) {
        CoreImplFuzzTest::initialize_storage_12(this, args)
    }
}

impl
    InitializeStorage<
        DefaultRegistrationBase_2<basic_string<i8>>,
        NoFixture,
        Option<unsafe fn(*mut basic_string<i8>)>,
        tuple<basic_string<i8>>,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase,
    ) {
        CoreImplFuzzTest::initialize_storage_2(this, args)
    }
}

impl
    InitializeStorage<
        RegistrationWithDomainsBase_4<basic_string<i8>>,
        JSONTest,
        rt::MemberFn,
        tuple<basic_string<i8>>,
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase,
    > for CoreImplFuzzTest
{
    #[inline(always)]
    unsafe fn initialize_storage(
        this: *mut Self,
        args: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase,
    ) {
        CoreImplFuzzTest::initialize_storage_8(this, args)
    }
}

impl InitializeStorage_2<FuzzTestFuzzerImplRunInUnitTestModeClosure, *mut FuzzTestFuzzerImplRunInUnitTestModeClosure>
    for CoreImpl
{
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut FuzzTestFuzzerImplRunInUnitTestModeClosure) {
        CoreImpl::initialize_storage_run_in_unit_test_mode_closure(this, args)
    }
}

impl InitializeStorage_2<RunOneInputClosure, *mut RunOneInputClosure> for CoreImpl {
    #[inline(always)]
    unsafe fn initialize_storage(this: *mut Self, args: *mut RunOneInputClosure) {
        CoreImpl::initialize_storage_run_one_input_closure(this, args)
    }
}

/// A constructor name-tag used with Impl to request the
/// conversion-constructor
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionConstruct {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Impl_2<T> {
    pub base: T,
}

impl<T: Copy> Impl_2<T> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        T: ConstructMove,
    {
        <T as ConstructMove>::construct_move(this as *mut T, p1 as *mut T);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_2,
    {
        <T as Destroy_2>::destroy(this as *mut T);
    }
}

pub trait New<F>: Sized {
    unsafe fn new(p1: ConversionConstruct, f: *mut F) -> Self;
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait Construct<F>: Sized {
    unsafe fn construct(this: *mut Self, p1: ConversionConstruct, f: *mut F);
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> New<RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>>
    for Impl_2<CoreImplFuzzTest>
where
    CoreImplFuzzTest:
        InitializeStorage<T, U, V, W, *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
{
    #[inline(always)]
    unsafe fn new(
        p1: ConversionConstruct,
        f: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
    ) -> Self {
        Impl_2::<CoreImplFuzzTest>::new::<T, U, V, W>(p1, f)
    }
}

impl<T: Copy> Destroy for Impl_2<T>
where
    T: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Impl_2::<T>::destroy(this) }
}

impl Construct<RuntimeClosure> for Impl_2<CoreImplStringView> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: ConversionConstruct, f: *mut RuntimeClosure) {
        Impl_2::<CoreImplStringView>::construct(this, p1, f)
    }
}

impl Impl_2<CoreImplFuzzTest> {
    #[inline]
    pub unsafe fn extract_invoker(
        this: *const Self,
    ) -> Option<unsafe fn(*mut TypeErasedState, *const FuzzTest) -> UniquePtrFuzzTestFuzzer> {
        let invoker = (*this).base.invoker;
        invoker
    }

    #[inline]
    pub unsafe fn call(this: *const Self, args: *const FuzzTest) -> UniquePtrFuzzTestFuzzer {
        rt::known(Self::extract_invoker(this))(&raw const (*this).base.state as *mut TypeErasedState, args)
    }

    #[inline]
    pub unsafe fn new<T: Copy, U: Copy, V: Copy, W: Copy>(
        p1: ConversionConstruct,
        f: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
    ) -> Self
    where
        CoreImplFuzzTest:
            InitializeStorage<T, U, V, W, *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
    {
        Self {
            base: CoreImplFuzzTest::new::<T, U, V, W>(
                rt::zeroed::<
                    TypedConversionConstruct<*const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
                >(),
                f,
            ),
        }
    }
}

impl Impl_2<CoreImplStringView> {
    #[inline]
    pub unsafe fn extract_invoker(
        this: *const Self,
    ) -> Option<unsafe fn(*mut TypeErasedState, *mut basic_string_view<i8, CharTraitsI8>, *mut Span<basic_string<i8>>)>
    {
        let invoker = (*this).base.invoker;
        invoker
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: ConversionConstruct, f: *mut RuntimeClosure) {
        CoreImplStringView::construct(
            this as *mut CoreImplStringView,
            rt::zeroed!(TypedConversionConstruct<*const RuntimeClosure>),
            f,
        );
    }

    #[inline]
    pub unsafe fn call_string_view(
        this: *const Self,
        mut args: basic_string_view<i8, CharTraitsI8>,
        mut args_2: Span<basic_string<i8>>,
    ) {
        rt::known(Self::extract_invoker(this))(
            &raw const (*this).base.state as *mut TypeErasedState,
            &raw mut args,
            &raw mut args_2,
        );
    }
}

/// Rvalue-ref-qualified partial specializations
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Impl {
    pub base: CoreImpl,
}

impl Impl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CoreImpl::destroy(this as *mut CoreImpl); }

    #[inline]
    pub unsafe fn extract_invoker(this: *mut Self) -> Option<unsafe fn(*mut TypeErasedState)> {
        // Rvalue-ref-qualified partial specializations
        let invoker = (*this).base.invoker;
        invoker
    }

    #[inline]
    pub unsafe fn construct<F: Copy>(this: *mut Self, p1: ConversionConstruct, f: *mut F)
    where
        CoreImpl: InitializeStorage_2<F, *mut F>,
    {
        CoreImpl::construct::<F>(this as *mut CoreImpl, rt::zeroed::<TypedConversionConstruct<*mut F>>(), f);
        // Rvalue-ref-qualified partial specializations
    }

    #[inline]
    pub unsafe fn new(p1: ConversionConstruct, f: *mut FuzzTestFuzzerImplRunInFuzzingModeClosure) -> Self {
        Self {
            base: CoreImpl::new(
                rt::zeroed!(TypedConversionConstruct<*mut FuzzTestFuzzerImplRunInFuzzingModeClosure>),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        // Rvalue-ref-qualified partial specializations
        rt::known(Self::extract_invoker(this))(&raw mut (*this).base.state);
    }
}

impl<F: Copy> Construct<F> for Impl
where
    CoreImpl: InitializeStorage_2<F, *mut F>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: ConversionConstruct, f: *mut F) { Impl::construct::<F>(this, p1, f) }
}

impl New<FuzzTestFuzzerImplRunInFuzzingModeClosure> for Impl {
    #[inline(always)]
    unsafe fn new(p1: ConversionConstruct, f: *mut FuzzTestFuzzerImplRunInFuzzingModeClosure) -> Self {
        Impl::new(p1, f)
    }
}

impl Destroy for Impl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Impl::destroy(this) }
}
