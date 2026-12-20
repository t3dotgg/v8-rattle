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

use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphFuzzTest;
use crate::lib::absl::functional::any_invocable::{Construct, Destroy, New};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::types::span::Span;
use crate::lib::functional::{invoke_5, invoke_8, invoke_move};
use crate::lib::memory::{allocator, default_delete, unique_ptr, unique_ptr_2};
use crate::lib::new::launder;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple, tuple_1_3, tuple_4,
};
use crate::lib::type_traits::{CallWithTest, Call_2};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringFuzzTest;
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTwoByteTest};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzBinopOp, FuzzExtMulPairwiseTree, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::TypeCanonicalizerTest;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImplU8;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase1, NoFixture, RegistrationWithDomainsBase, RegistrationWithSeedsBase,
    RegistrationWithSeedsBaseWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::{
    GetFuzzTestFuzzerFactoryClosure, GetFuzzTestFuzzerFactoryClosureBool, GetFuzzTestFuzzerFactoryClosureFloat32,
    GetFuzzTestFuzzerFactoryClosureFuzzBinopOp, GetFuzzTestFuzzerFactoryClosureI32,
    GetFuzzTestFuzzerFactoryClosureI32Allocator, GetFuzzTestFuzzerFactoryClosureI32Less,
    GetFuzzTestFuzzerFactoryClosureI32_2, GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase,
    GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase, GetFuzzTestFuzzerFactoryClosureI8CharTraits,
    GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest, GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest,
    GetFuzzTestFuzzerFactoryClosureModule, GetFuzzTestFuzzerFactoryClosureModuleGraphSpec,
    GetFuzzTestFuzzerFactoryClosureSimd128, GetFuzzTestFuzzerFactoryClosureU8, GetFuzzTestFuzzerFactoryClosureU8Vector,
    GetFuzzTestFuzzerFactoryClosureWasmOpcode, GetFuzzTestFuzzerFactoryClosureWasmOpcode_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzer, RunInFuzzingModeClosure, RunInUnitTestModeClosure, RunOneInputClosure, RuntimeClosure,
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
    f: *const GetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>
where
    GetFuzzTestFuzzerFactoryClosure<T, U, V, W>: CallWithTest<
            *const GetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
            *const FuzzTest,
            unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>,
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
    invoke_5::<
        GetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
        *const FuzzTest,
        unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>,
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
    F: Call_2,
{
    invoke_8::<F>(f);
}

pub unsafe fn invoke_r_runtime_closure(f: *const RuntimeClosure, args: string_view, args_2: Span<string>) {
    invoke_move::<*const RuntimeClosure, string_view, Span<string>>(f, args, args_2);
}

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
    let f = object_in_local_storage::<RunInUnitTestModeClosure>(state);
    invoke_r_2::<RunInUnitTestModeClosure>(f);
}

pub unsafe fn local_invoker_run_one_input_closure(state: *mut TypeErasedState) {
    let f = object_in_local_storage::<RunOneInputClosure>(state);
    invoke_r_2::<RunOneInputClosure>(f);
}

pub unsafe fn local_invoker_plain(p0: *mut TypeErasedState, p1: *mut string_view, p2: *mut Span<string>) {
    local_invoker_runtime_closure(p0, *p1, *p2)
}

pub unsafe fn local_invoker_runtime_closure(state: *mut TypeErasedState, args: string_view, args_2: Span<string>) {
    let f = object_in_local_storage::<RuntimeClosure>(state);
    invoke_r_runtime_closure(f, args, args_2);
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
pub unsafe fn remote_manager_nontrivial_2<T: Copy, U: Copy, V: Copy>(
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
            if !((*from).remote.target as *mut GetFuzzTestFuzzerFactoryClosure<T, U, rt::MemberFn, V>).is_null() {
                GetFuzzTestFuzzerFactoryClosure::<T, U, rt::MemberFn, V>::destroy_2(
                    (*from).remote.target as *mut GetFuzzTestFuzzerFactoryClosure<T, U, rt::MemberFn, V>,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial<T: Copy, U: Copy, V: Copy, W: Copy>(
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
            if !((*from).remote.target as *mut GetFuzzTestFuzzerFactoryClosure<T, U, V, W>).is_null() {
                GetFuzzTestFuzzerFactoryClosure::<T, U, V, W>::destroy(
                    (*from).remote.target as *mut GetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_by_pointer_2(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial_2::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcode>>,
        Float32CrossCompilerDeterminismTest,
        TupleWasmOpcode,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_17(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleStringBasicStringString>,
        NoFixture,
        Option<unsafe fn(*const string, *const string)>,
        TupleStringBasicStringString,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_18(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleModuleGraphSpec>,
        ModuleGraphFuzzTest,
        rt::MemberFn,
        TupleModuleGraphSpec,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_15(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial_2::<
        RegistrationWithDomainsBase<TupleSimd128ArraySimd128>,
        SimdCrossCompilerDeterminismTest,
        TupleSimd128ArraySimd128,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_16(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        DefaultRegistrationBase1<string>,
        NoFixture,
        Option<unsafe fn(*mut string)>,
        TupleStringBasicStringI8,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_9(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>,
        RegExpTwoByteTest,
        rt::MemberFn,
        TupleStringBasicStringFlagsU16,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_11(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial_2::<RegistrationWithDomainsBase<tuple_1_3>, SimplifiedLoweringFuzzTest, tuple_1_3>(
        operation, from, to,
    )
}

pub unsafe fn remote_manager_nontrivial_by_pointer_7(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleStringBasicStringI8>,
        JSONTest,
        rt::MemberFn,
        TupleStringBasicStringI8,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleModule>,
        TypeCanonicalizerTest,
        rt::MemberFn,
        TupleModule,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_3(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_6(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>,
        RegExpOneByteTest,
        rt::MemberFn,
        TupleStringBasicStringFlagsU8,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_13(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial_2::<
        RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>,
        SimdCrossCompilerDeterminismTest,
        TupleWasmOpcodeSimd128Simd128,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_10(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleI32Set>,
        SafepointTableFuzzTest,
        rt::MemberFn,
        TupleI32Set,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_14(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleI32I32U8>,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32I32U8,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_19(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleI32VectorI32>,
        NoFixture,
        Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
        TupleI32VectorI32,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_4(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial_2::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>,
        SimdCrossCompilerDeterminismTest,
        TupleWasmOpcodeWasmOpcodeSimd128,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_5(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial_2::<
        RegistrationWithSeedsBaseWasmOpcode,
        Float32CrossCompilerDeterminismTest,
        tuple<WasmOpcode, Float32, Float32>,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_8(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial_2::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>,
        SimdCrossCompilerDeterminismTest,
        TupleWasmOpcodeBoolSimd128,
    >(operation, from, to)
}

pub unsafe fn remote_manager_nontrivial_by_pointer_12(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32I32U8Allocator,
    >(operation, from, to)
}

/// The invoker that is used when a target function is in remote storage
pub unsafe fn remote_invoker_fuzz_test_fuzzer_3(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureI32;
    invoke_r::<
        RegistrationWithDomainsBase<tuple_1_3>,
        SimplifiedLoweringFuzzTest,
        rt::MemberFn,
        tuple_1_3,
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
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureU8;
    invoke_r::<
        RegistrationWithDomainsBase<TupleI32I32U8>,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32I32U8,
        unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
        unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        i32,
        i32,
        vector<u8, allocator<u8>>,
        (),
        (),
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_16(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode;
    invoke_r::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>,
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
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureModule;
    invoke_r::<
        RegistrationWithDomainsBase<TupleModule>,
        TypeCanonicalizerTest,
        rt::MemberFn,
        TupleModule,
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
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureI32_2;
    invoke_r::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeBoolSimd128,
        unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128,
        unsafe fn(
            *const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>,
            *const CopyableAny,
        ) -> TupleWasmOpcodeBoolSimd128,
        ElementOfImplWasmOpcode,
        AggregateOfImplSimd128DomainSimd128,
        InRangeImpl<i32>,
        ArbitraryImplBool,
        ElementOfImplCorpusType,
        tuple<CopyableAny, CopyableAny, CopyableAny>,
        i32,
        bool,
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_18(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest;
    invoke_r::<
        RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>,
        RegExpOneByteTest,
        rt::MemberFn,
        TupleStringBasicStringFlagsU8,
        unsafe fn(
            *mut TupleStringBasicStringFlagsU8,
            *mut TypedDomainConcept<TupleStringBasicStringFlagsU8>,
            BitGenRef,
        ),
        unsafe fn(
            *mut TupleStringBasicStringFlagsU8,
            *const TypedDomainConcept<TupleStringBasicStringFlagsU8>,
            *const CopyableAny,
        ),
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<u8, allocator<u8>>>,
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
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureFloat32;
    invoke_r::<
        RegistrationWithSeedsBaseWasmOpcode,
        Float32CrossCompilerDeterminismTest,
        rt::MemberFn,
        tuple<WasmOpcode, Float32, Float32>,
        unsafe fn(
            *mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
            BitGenRef,
        ) -> tuple<WasmOpcode, Float32, Float32>,
        unsafe fn(
            *const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
            *const CopyableAny,
        ) -> tuple<WasmOpcode, Float32, Float32>,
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
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode_2;
    invoke_r::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcode>>,
        Float32CrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcode,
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

pub unsafe fn remote_invoker_fuzz_test_fuzzer_19(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest;
    invoke_r::<
        RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>,
        RegExpTwoByteTest,
        rt::MemberFn,
        TupleStringBasicStringFlagsU16,
        unsafe fn(
            *mut TupleStringBasicStringFlagsU16,
            *mut TypedDomainConcept<TupleStringBasicStringFlagsU16>,
            BitGenRef,
        ),
        unsafe fn(
            *mut TupleStringBasicStringFlagsU16,
            *const TypedDomainConcept<TupleStringBasicStringFlagsU16>,
            *const CopyableAny,
        ),
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<u16, allocator<u16>>>,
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
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureI8CharTraits;
    invoke_r::<
        RegistrationWithDomainsBase<TupleStringBasicStringString>,
        NoFixture,
        Option<unsafe fn(*const string, *const string)>,
        TupleStringBasicStringString,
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

pub unsafe fn remote_invoker_fuzz_test_fuzzer_10(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureBool;
    invoke_r::<
        RegistrationWithDomainsBase<TupleSimd128ArraySimd128>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleSimd128ArraySimd128,
        unsafe fn(*mut TypedDomainConcept<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128,
        unsafe fn(*const TypedDomainConcept<TupleSimd128ArraySimd128>, *const CopyableAny) -> TupleSimd128ArraySimd128,
        AggregateOfImplSimd128DomainSimd128Domain,
        Domain<FuzzExtMulPairwiseTree>,
        InRangeImpl<i32>,
        ArbitraryImplBool,
        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
        CopyableAny,
        i32,
        bool,
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_7(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureI32Less;
    invoke_r::<
        RegistrationWithDomainsBase<TupleI32Set>,
        SafepointTableFuzzTest,
        rt::MemberFn,
        TupleI32Set,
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

pub unsafe fn remote_invoker_fuzz_test_fuzzer_15(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureFuzzBinopOp;
    invoke_r::<
        RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        unsafe fn(
            *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            *mut TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            BitGenRef,
        ),
        unsafe fn(
            *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            *const TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            *const CopyableAny,
        ),
        ElementOfImplWasmOpcode,
        ElementOfImplWasmOpcode,
        Domain<Simd128>,
        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_17(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureSimd128;
    invoke_r::<
        RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>,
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
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureModuleGraphSpec;
    invoke_r::<
        RegistrationWithDomainsBase<TupleModuleGraphSpec>,
        ModuleGraphFuzzTest,
        rt::MemberFn,
        TupleModuleGraphSpec,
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
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureI32Allocator;
    invoke_r::<
        RegistrationWithDomainsBase<TupleI32VectorI32>,
        NoFixture,
        Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
        TupleI32VectorI32,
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

pub unsafe fn remote_invoker_fuzz_test_fuzzer_12(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureU8Vector;
    invoke_r::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32I32U8Allocator,
        unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef),
        unsafe fn(*mut TupleI32I32U8Allocator, *const TypedDomainConcept<TupleI32I32U8Allocator>, *const CopyableAny),
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        ArbitraryImplBool,
        i32,
        i32,
        vector<u8, allocator<u8>>,
        bool,
    >(f, args)
}

pub unsafe fn remote_invoker_fuzz_test_fuzzer_2(
    state: *mut TypeErasedState,
    args: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase;
    invoke_r::<
        DefaultRegistrationBase1<string>,
        NoFixture,
        Option<unsafe fn(*mut string)>,
        TupleStringBasicStringI8,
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
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    let f = (*state).remote.target as *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase;
    invoke_r::<
        RegistrationWithDomainsBase<TupleStringBasicStringI8>,
        JSONTest,
        rt::MemberFn,
        TupleStringBasicStringI8,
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
    let f = (*state).remote.target as *mut RunInFuzzingModeClosure;
    invoke_r_2::<RunInFuzzingModeClosure>(f);
}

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
pub struct CoreImpl<T> {
    pub state: TypeErasedState,
    pub manager: Option<unsafe fn(FunctionToCall, *mut TypeErasedState, *mut TypeErasedState)>,
    pub invoker: Option<T>,
}

pub type CoreImplFuzzTestFuzzer = CoreImpl<
    unsafe fn(*mut TypeErasedState, *const FuzzTest) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>,
>;

impl CoreImplFuzzTestFuzzer {
    /// Note: QualDecayedTRef here includes the cv-ref qualifiers associated with
    /// the invocation of the Invocable. The unqualified type is the target object
    /// type to be stored.
    #[inline]
    pub unsafe fn new<T: Copy, U: Copy, V: Copy, W: Copy>(
        p1: TypedConversionConstruct<*const GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
        f: *mut GetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
    ) -> Self
    where
        Self: InitializeStorage<T, U, V, W, *const GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
    {
        let mut this = Self { state: rt::room!(TypeErasedState), manager: None, invoker: None };
        <Self as InitializeStorage<T, U, V, W, *const GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>>::initialize_storage(
            &raw mut this,
            f,
        );
        this
    }
}

impl<T: Copy> CoreImpl<T> {
    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy>(this: *mut Self, p1: TypedConversionConstruct<U>, f: *mut V)
    where
        Self: InitializeStorageRuntimeClosure<V, U>,
    {
        <Self as InitializeStorageRuntimeClosure<V, U>>::initialize_storage(this, f);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::known((*this).manager)(function_to_call::DISPOSE, &raw mut (*this).state, &raw mut (*this).state);
    }
}

impl CoreImpl<unsafe fn(*mut TypeErasedState)> {
    #[inline]
    pub unsafe fn new_run_in_fuzzing_mode_closure(
        p1: TypedConversionConstruct<*mut RunInFuzzingModeClosure>,
        f: *mut RunInFuzzingModeClosure,
    ) -> Self {
        let mut this = Self { state: rt::room!(TypeErasedState), manager: None, invoker: None };
        Self::initialize_storage_run_in_fuzzing_mode_closure(&raw mut this, f);
        this
    }

    /// Use local (inline) storage for applicable target object types.
    #[inline]
    pub unsafe fn initialize_storage_run_in_unit_test_mode_closure(
        this: *mut Self,
        args: *mut RunInUnitTestModeClosure,
    ) {
        rt::new_at((*this).state.storage() as *mut RunInUnitTestModeClosure, *args);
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
    pub unsafe fn initialize_storage_run_in_fuzzing_mode_closure(this: *mut Self, args: *mut RunInFuzzingModeClosure) {
        Self::initialize_remote_manager_run_in_fuzzing_mode_closure(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_void);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_run_in_fuzzing_mode_closure(
        this: *mut Self,
        args: *mut RunInFuzzingModeClosure,
    ) {
        {
            // unique_ptr is used for exception-safety in case construction throws.
            rt::scoped!(unique_ptr_2<(), TrivialDeleter, rt::c_void>, uninitialized_target = unique_ptr_2::<(), TrivialDeleter, rt::c_void>::with_p_move(rt::operator_new(size_of::<RunInFuzzingModeClosure>()), TrivialDeleter::new(size_of::<RunInFuzzingModeClosure>())));
            rt::new_at(uninitialized_target.get_2() as *mut RunInFuzzingModeClosure, *args);
            (*this).state.remote.target =
                unique_ptr_2::<(), TrivialDeleter, rt::c_void>::release(&raw mut uninitialized_target);
            (*this).state.remote.size = size_of::<RunInFuzzingModeClosure>();
            (*this).manager = Some(remote_manager_trivial);
        }
    }
}

impl CoreImplFuzzTestFuzzer {
    #[inline]
    pub unsafe fn construct_move_fuzz_test_fuzzer(this: *mut Self, other: *mut Self) {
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
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_3(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI32,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_3(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_3);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_6(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureU8,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_6(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_6);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_16(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_16(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_16);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_9(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureModule,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_9(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_9);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_14(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI32_2,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_14(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_14);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_18(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_18(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_18);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_13(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureFloat32,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_13(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_13);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_11(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode_2,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_11(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_11);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_19(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_19(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_19);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_4(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI8CharTraits,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_4(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_4);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_10(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureBool,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_10(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_10);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_7(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI32Less,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_7(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_7);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_15(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureFuzzBinopOp,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_15(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_15);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_17(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureSimd128,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_17(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_17);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_5(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureModuleGraphSpec,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_5(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_5);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI32Allocator,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_12(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureU8Vector,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_12(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_12);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_2(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_2(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_2);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_8(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase,
    ) {
        Self::initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_8(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker = Some(remote_invoker_fuzz_test_fuzzer_8);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_3(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI32,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI32>())
            as *mut GetFuzzTestFuzzerFactoryClosureI32;
        GetFuzzTestFuzzerFactoryClosureI32::construct_move::<(), (), (), (), (), (), (), (), (), ()>(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_11);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_6(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureU8,
    ) {
        let p =
            rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureU8>()) as *mut GetFuzzTestFuzzerFactoryClosureU8;
        GetFuzzTestFuzzerFactoryClosureU8::construct_move::<
            unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
            unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            i32,
            i32,
            vector<u8, allocator<u8>>,
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_14);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_16(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureWasmOpcode>())
            as *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode;
        GetFuzzTestFuzzerFactoryClosureWasmOpcode::construct_move::<(), (), (), (), (), (), (), (), (), ()>(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_4);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_9(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureModule,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureModule>())
            as *mut GetFuzzTestFuzzerFactoryClosureModule;
        GetFuzzTestFuzzerFactoryClosureModule::construct_move::<(), (), (), (), (), (), (), (), (), ()>(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_14(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI32_2,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI32_2>())
            as *mut GetFuzzTestFuzzerFactoryClosureI32_2;
        GetFuzzTestFuzzerFactoryClosureI32_2::construct_move::<
            unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128,
            unsafe fn(
                *const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeBoolSimd128,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            ElementOfImplCorpusType,
            tuple<CopyableAny, CopyableAny, CopyableAny>,
            i32,
            bool,
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_8);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_18(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest>())
            as *mut GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest;
        GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest::construct_move::<
            unsafe fn(
                *mut TupleStringBasicStringFlagsU8,
                *mut TypedDomainConcept<TupleStringBasicStringFlagsU8>,
                BitGenRef,
            ),
            unsafe fn(
                *mut TupleStringBasicStringFlagsU8,
                *const TypedDomainConcept<TupleStringBasicStringFlagsU8>,
                *const CopyableAny,
            ),
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<u8, allocator<u8>>>,
            ASTNode,
            CopyableAny,
            CopyableAny,
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_6);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_13(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureFloat32,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureFloat32>())
            as *mut GetFuzzTestFuzzerFactoryClosureFloat32;
        GetFuzzTestFuzzerFactoryClosureFloat32::construct_move::<
            unsafe fn(
                *mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
                BitGenRef,
            ) -> tuple<WasmOpcode, Float32, Float32>,
            unsafe fn(
                *const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
                *const CopyableAny,
            ) -> tuple<WasmOpcode, Float32, Float32>,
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
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_5);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_11(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode_2,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureWasmOpcode_2>())
            as *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode_2;
        GetFuzzTestFuzzerFactoryClosureWasmOpcode_2::construct_move::<(), (), (), (), (), (), (), (), (), ()>(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_2);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_19(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest>())
            as *mut GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest;
        GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest::construct_move::<
            unsafe fn(
                *mut TupleStringBasicStringFlagsU16,
                *mut TypedDomainConcept<TupleStringBasicStringFlagsU16>,
                BitGenRef,
            ),
            unsafe fn(
                *mut TupleStringBasicStringFlagsU16,
                *const TypedDomainConcept<TupleStringBasicStringFlagsU16>,
                *const CopyableAny,
            ),
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<u16, allocator<u16>>>,
            ASTNode,
            CopyableAny,
            CopyableAny,
            (),
            (),
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_9);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_4(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI8CharTraits,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI8CharTraits>())
            as *mut GetFuzzTestFuzzerFactoryClosureI8CharTraits;
        GetFuzzTestFuzzerFactoryClosureI8CharTraits::construct_move::<(), (), (), (), (), (), (), (), (), ()>(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_17);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_10(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureBool,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureBool>())
            as *mut GetFuzzTestFuzzerFactoryClosureBool;
        GetFuzzTestFuzzerFactoryClosureBool::construct_move::<
            unsafe fn(*mut TypedDomainConcept<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128,
            unsafe fn(
                *const TypedDomainConcept<TupleSimd128ArraySimd128>,
                *const CopyableAny,
            ) -> TupleSimd128ArraySimd128,
            AggregateOfImplSimd128DomainSimd128Domain,
            Domain<FuzzExtMulPairwiseTree>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            CopyableAny,
            i32,
            bool,
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_15);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_7(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI32Less,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI32Less>())
            as *mut GetFuzzTestFuzzerFactoryClosureI32Less;
        GetFuzzTestFuzzerFactoryClosureI32Less::construct_move::<(), (), (), (), (), (), (), (), (), ()>(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_10);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_15(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureFuzzBinopOp,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureFuzzBinopOp>())
            as *mut GetFuzzTestFuzzerFactoryClosureFuzzBinopOp;
        GetFuzzTestFuzzerFactoryClosureFuzzBinopOp::construct_move::<
            unsafe fn(
                *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                *mut TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                BitGenRef,
            ),
            unsafe fn(
                *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                *const TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                *const CopyableAny,
            ),
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            Domain<Simd128>,
            FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            CopyableAny,
            CopyableAny,
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_3);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_17(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureSimd128,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureSimd128>())
            as *mut GetFuzzTestFuzzerFactoryClosureSimd128;
        GetFuzzTestFuzzerFactoryClosureSimd128::construct_move::<(), (), (), (), (), (), (), (), (), ()>(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_13);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_5(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureModuleGraphSpec,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureModuleGraphSpec>())
            as *mut GetFuzzTestFuzzerFactoryClosureModuleGraphSpec;
        GetFuzzTestFuzzerFactoryClosureModuleGraphSpec::construct_move::<(), (), (), (), (), (), (), (), (), ()>(
            p, args,
        );
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_18);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI32Allocator,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI32Allocator>())
            as *mut GetFuzzTestFuzzerFactoryClosureI32Allocator;
        GetFuzzTestFuzzerFactoryClosureI32Allocator::construct_move::<(), (), (), (), (), (), (), (), (), ()>(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_19);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_12(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureU8Vector,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureU8Vector>())
            as *mut GetFuzzTestFuzzerFactoryClosureU8Vector;
        GetFuzzTestFuzzerFactoryClosureU8Vector::construct_move::<
            unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef),
            unsafe fn(
                *mut TupleI32I32U8Allocator,
                *const TypedDomainConcept<TupleI32I32U8Allocator>,
                *const CopyableAny,
            ),
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            ArbitraryImplBool,
            i32,
            i32,
            vector<u8, allocator<u8>>,
            bool,
        >(p, args);
        (*this).state.remote.target = p as *mut rt::c_void;
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_12);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_2(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase>())
            as *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase;
        GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase::construct_move::<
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
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_16);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_8(
        this: *mut Self,
        args: *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase>())
            as *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase;
        GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase::construct_move::<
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
        (*this).manager = Some(remote_manager_nontrivial_by_pointer_7);
    }
}

impl CoreImpl<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)> {
    #[inline]
    pub unsafe fn construct_move_void(this: *mut Self, other: *mut Self) {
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
    pub unsafe fn initialize_storage_runtime_closure(this: *mut Self, args: *mut RuntimeClosure) {
        rt::new_at((*this).state.storage() as *mut RuntimeClosure, *args);
        (*this).invoker = Some(local_invoker_plain);
        // We can simplify our manager if we know the type is trivially copyable.
        (*this).manager = Some(local_manager_trivial);
    }
}

pub trait InitializeStorage<T, U, V, W, QualTRef>: Sized {
    unsafe fn initialize_storage(
        this: *mut CoreImplFuzzTestFuzzer,
        args: *mut GetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
    );
}

pub trait InitializeStorageRuntimeClosure<T, QualTRef>: Sized {
    unsafe fn initialize_storage(this: *mut Self, args: *mut T);
}

rt::forward!(CoreImplFuzzTestFuzzer as ConstructMove: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move_fuzz_test_fuzzer);
rt::forward!(CoreImpl<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)> as ConstructMove: construct_move(this: *mut Self, other: *mut Self) = CoreImpl::<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>::construct_move_void);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<tuple_1_3>, SimplifiedLoweringFuzzTest, rt::MemberFn, tuple_1_3, *const GetFuzzTestFuzzerFactoryClosureI32>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureI32) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_3);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleI32I32U8>, ModuleGenerationTest, rt::MemberFn, TupleI32I32U8, *const GetFuzzTestFuzzerFactoryClosureU8>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureU8) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_6);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>, SimdCrossCompilerDeterminismTest, rt::MemberFn, TupleWasmOpcodeWasmOpcodeSimd128, *const GetFuzzTestFuzzerFactoryClosureWasmOpcode>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_16);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleModule>, TypeCanonicalizerTest, rt::MemberFn, TupleModule, *const GetFuzzTestFuzzerFactoryClosureModule>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureModule) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_9);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>, SimdCrossCompilerDeterminismTest, rt::MemberFn, TupleWasmOpcodeBoolSimd128, *const GetFuzzTestFuzzerFactoryClosureI32_2>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureI32_2) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_14);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>, RegExpOneByteTest, rt::MemberFn, TupleStringBasicStringFlagsU8, *const GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_18);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithSeedsBaseWasmOpcode, Float32CrossCompilerDeterminismTest, rt::MemberFn, tuple<WasmOpcode, Float32, Float32>, *const GetFuzzTestFuzzerFactoryClosureFloat32>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureFloat32) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_13);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcode>>, Float32CrossCompilerDeterminismTest, rt::MemberFn, TupleWasmOpcode, *const GetFuzzTestFuzzerFactoryClosureWasmOpcode_2>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode_2) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_11);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>, RegExpTwoByteTest, rt::MemberFn, TupleStringBasicStringFlagsU16, *const GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_19);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleStringBasicStringString>, NoFixture, Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString, *const GetFuzzTestFuzzerFactoryClosureI8CharTraits>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureI8CharTraits) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_4);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleSimd128ArraySimd128>, SimdCrossCompilerDeterminismTest, rt::MemberFn, TupleSimd128ArraySimd128, *const GetFuzzTestFuzzerFactoryClosureBool>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureBool) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_10);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleI32Set>, SafepointTableFuzzTest, rt::MemberFn, TupleI32Set, *const GetFuzzTestFuzzerFactoryClosureI32Less>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureI32Less) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_7);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, SimdCrossCompilerDeterminismTest, rt::MemberFn, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, *const GetFuzzTestFuzzerFactoryClosureFuzzBinopOp>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureFuzzBinopOp) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_15);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>, SimdCrossCompilerDeterminismTest, rt::MemberFn, TupleWasmOpcodeSimd128Simd128, *const GetFuzzTestFuzzerFactoryClosureSimd128>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureSimd128) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_17);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleModuleGraphSpec>, ModuleGraphFuzzTest, rt::MemberFn, TupleModuleGraphSpec, *const GetFuzzTestFuzzerFactoryClosureModuleGraphSpec>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureModuleGraphSpec) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_5);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleI32VectorI32>, NoFixture, Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>, TupleI32VectorI32, *const GetFuzzTestFuzzerFactoryClosureI32Allocator>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureI32Allocator) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>, ModuleGenerationTest, rt::MemberFn, TupleI32I32U8Allocator, *const GetFuzzTestFuzzerFactoryClosureU8Vector>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureU8Vector) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_12);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<DefaultRegistrationBase1<string>, NoFixture, Option<unsafe fn(*mut string)>, TupleStringBasicStringI8, *const GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_2);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleStringBasicStringI8>, JSONTest, rt::MemberFn, TupleStringBasicStringI8, *const GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase>: initialize_storage(this: *mut Self, args: *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_8);
rt::forward!(CoreImpl<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)> as InitializeStorageRuntimeClosure<RuntimeClosure, *const RuntimeClosure>: initialize_storage(this: *mut Self, args: *mut RuntimeClosure) = CoreImpl::<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>::initialize_storage_runtime_closure);
rt::forward!(CoreImpl<unsafe fn(*mut TypeErasedState)> as InitializeStorageRuntimeClosure<RunInUnitTestModeClosure, *mut RunInUnitTestModeClosure>: initialize_storage(this: *mut Self, args: *mut RunInUnitTestModeClosure) = CoreImpl::<unsafe fn(*mut TypeErasedState)>::initialize_storage_run_in_unit_test_mode_closure);
rt::forward!(CoreImpl<unsafe fn(*mut TypeErasedState)> as InitializeStorageRuntimeClosure<RunOneInputClosure, *mut RunOneInputClosure>: initialize_storage(this: *mut Self, args: *mut RunOneInputClosure) = CoreImpl::<unsafe fn(*mut TypeErasedState)>::initialize_storage_run_one_input_closure);

/// A constructor name-tag used with Impl to request the
/// conversion-constructor
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionConstruct {
    pub _empty: u8,
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, other: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Impl_2<T> {
    pub base: CoreImpl<T>,
}

pub type Impl_3 = Impl_2<
    unsafe fn(*mut TypeErasedState, *const FuzzTest) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>,
>;

impl<T: Copy> Impl_2<T> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        CoreImpl<T>: ConstructMove,
    {
        <CoreImpl<T> as ConstructMove>::construct_move(this as *mut CoreImpl<T>, other as *mut CoreImpl<T>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CoreImpl::<T>::destroy(this as *mut CoreImpl<T>); }

    #[inline]
    pub unsafe fn extract_invoker(this: *const Self) -> Option<T> {
        let invoker = (*this).base.invoker;
        invoker
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> New<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>> for Impl_3
where
    CoreImplFuzzTestFuzzer: InitializeStorage<T, U, V, W, *const GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
{
    #[inline(always)]
    unsafe fn new(p1: ConversionConstruct, f: *mut GetFuzzTestFuzzerFactoryClosure<T, U, V, W>) -> Self {
        Impl_3::new::<T, U, V, W>(p1, f)
    }
}

impl<T: Copy> Destroy for Impl_2<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Impl_2::<T>::destroy(this) }
}

rt::forward!(Impl_2<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)> as Construct<RuntimeClosure>: construct(this: *mut Self, p1: ConversionConstruct, f: *mut RuntimeClosure) = Impl_2::<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>::construct);

impl Impl_3 {
    #[inline]
    pub unsafe fn new<T: Copy, U: Copy, V: Copy, W: Copy>(
        p1: ConversionConstruct,
        f: *mut GetFuzzTestFuzzerFactoryClosure<T, U, V, W>,
    ) -> Self
    where
        CoreImplFuzzTestFuzzer: InitializeStorage<T, U, V, W, *const GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
    {
        Self {
            base: CoreImplFuzzTestFuzzer::new::<T, U, V, W>(
                rt::zeroed::<TypedConversionConstruct<*const GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>>(),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: *const FuzzTest,
    ) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
        rt::known(Self::extract_invoker(this))(&raw const (*this).base.state as *mut TypeErasedState, args)
    }
}

impl Impl_2<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: ConversionConstruct, f: *mut RuntimeClosure) {
        CoreImpl::<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>::construct::<
            *const RuntimeClosure,
            RuntimeClosure,
        >(
            this as *mut CoreImpl<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>,
            rt::zeroed!(TypedConversionConstruct<*const RuntimeClosure>),
            f,
        );
    }

    #[inline]
    pub unsafe fn call_string_view(this: *const Self, mut args: string_view, mut args_2: Span<string>) {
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
    pub base: CoreImpl<unsafe fn(*mut TypeErasedState)>,
}

impl Impl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CoreImpl::<unsafe fn(*mut TypeErasedState)>::destroy(this as *mut CoreImpl<unsafe fn(*mut TypeErasedState)>);
    }

    #[inline]
    pub unsafe fn extract_invoker(this: *mut Self) -> Option<unsafe fn(*mut TypeErasedState)> {
        // Rvalue-ref-qualified partial specializations
        let invoker = (*this).base.invoker;
        invoker
    }

    #[inline]
    pub unsafe fn construct<F: Copy>(this: *mut Self, p1: ConversionConstruct, f: *mut F)
    where
        CoreImpl<unsafe fn(*mut TypeErasedState)>: InitializeStorageRuntimeClosure<F, *mut F>,
    {
        CoreImpl::<unsafe fn(*mut TypeErasedState)>::construct::<*mut F, F>(
            this as *mut CoreImpl<unsafe fn(*mut TypeErasedState)>,
            rt::zeroed::<TypedConversionConstruct<*mut F>>(),
            f,
        );
        // Rvalue-ref-qualified partial specializations
    }

    #[inline]
    pub unsafe fn new(p1: ConversionConstruct, f: *mut RunInFuzzingModeClosure) -> Self {
        Self {
            base: CoreImpl::<unsafe fn(*mut TypeErasedState)>::new_run_in_fuzzing_mode_closure(
                rt::zeroed!(TypedConversionConstruct<*mut RunInFuzzingModeClosure>),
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
    CoreImpl<unsafe fn(*mut TypeErasedState)>: InitializeStorageRuntimeClosure<F, *mut F>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: ConversionConstruct, f: *mut F) { Impl::construct::<F>(this, p1, f) }
}

rt::forward!(Impl as New<RunInFuzzingModeClosure>: new(p1: ConversionConstruct, f: *mut RunInFuzzingModeClosure) -> Self = Self::new);
rt::forward!(Impl as Destroy: destroy(this: *mut Self) = Self::destroy);
