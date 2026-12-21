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

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphFuzzTest;
use crate::lib::absl::functional::any_invocable::New;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::types::span::Span;
use crate::lib::functional::{InvokeExecuteMainThreadWhileParkedClosure, invoke, invoke_6, invoke_move};
use crate::lib::memory::{allocator, default_delete, unique_ptr, unique_ptr_2};
use crate::lib::new::launder;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple, tuple_1_2, tuple_4,
};
use crate::lib::type_traits::CallWithTest;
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    Destroy, SequenceContainerOfImplU8,
};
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
use rt::{Place as _, Ptr, Text as _};

/// An implementation of std::invoke_r of C++23.
pub unsafe fn invoke_r_get_fuzz_test_fuzzer_factory_closure<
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
    T2_8: Copy,
    T2_9: Copy,
>(
    f: Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
    args: Ptr<FuzzTest>,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>
where
    GetFuzzTestFuzzerFactoryClosure<T, U, V, W>:
        CallWithTest<X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>,
{
    invoke::<_, _, _, _, _, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>(f, args)
}

pub unsafe fn invoke_r<F: Copy>(f: Ptr<F>)
where
    Ptr<F>: InvokeExecuteMainThreadWhileParkedClosure<F>,
{
    invoke_6::<F, _>(f);
}

pub unsafe fn invoke_r_runtime_closure(f: Ptr<RuntimeClosure>, args: string_view, args_2: Span<string>) {
    invoke_move(f, args, args_2);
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
    pub unsafe fn storage(&self) -> Ptr<[u8; 16]> { Ptr::new(&raw const self.remote as *mut [u8; 16]) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeErasedStateStruct {
    /// A pointer to the type-erased object when remotely stored
    pub target: Ptr<rt::c_void>,
    /// The size of the object for `remote_manager_trivial`
    pub size: usize,
}

/// A typed accessor for the object in `TypeErasedState` storage
pub unsafe fn object_in_local_storage<T: Copy>(state: Ptr<TypeErasedState>) -> Ptr<T> {
    // We launder here because the storage may be reused with the same type.
    launder::<T>(state.storage().cast())
}

/// The manager that is used when AnyInvocable is empty
#[inline]
pub unsafe fn empty_manager(p1: FunctionToCall, p2: Ptr<TypeErasedState>, p3: Ptr<TypeErasedState>) {}

pub unsafe fn empty_manager_plain(p0: FunctionToCall, p1: *mut TypeErasedState, p2: *mut TypeErasedState) {
    empty_manager(p0, Ptr::new(p1), Ptr::new(p2))
}

/// The manager that is used when a target function is in local storage and is
/// a trivially copyable type.
#[inline]
pub unsafe fn local_manager_trivial(p1: FunctionToCall, from: Ptr<TypeErasedState>, to: Ptr<TypeErasedState>) {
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
    *to.m() = *from;
    // Note: Because the type is trivially copyable, the destructor does not need
    // to be called ("trivially copyable" requires a trivial destructor).
}

pub unsafe fn local_manager_trivial_plain(p0: FunctionToCall, p1: *mut TypeErasedState, p2: *mut TypeErasedState) {
    local_manager_trivial(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn local_invoker_plain_run_in_unit_test_mode_closure(p0: *mut TypeErasedState) {
    local_invoker::<RunInUnitTestModeClosure>(Ptr::new(p0))
}

/// The invoker that is used when a target function is in local storage
/// Note: QualTRef here is the target function type along with cv and reference
/// qualifiers that must be used when calling the function.
pub unsafe fn local_invoker<T: Copy>(state: Ptr<TypeErasedState>)
where
    Ptr<T>: InvokeExecuteMainThreadWhileParkedClosure<T>,
{
    let f = object_in_local_storage::<T>(state);
    invoke_r(f);
}

pub unsafe fn local_invoker_plain_run_one_input_closure(p0: *mut TypeErasedState) {
    local_invoker::<RunOneInputClosure>(Ptr::new(p0))
}

pub unsafe fn local_invoker_plain_runtime_closure(
    p0: *mut TypeErasedState,
    p1: *mut string_view,
    p2: *mut Span<string>,
) {
    local_invoker_runtime_closure(Ptr::new(p0), *p1, *p2)
}

pub unsafe fn local_invoker_runtime_closure(state: Ptr<TypeErasedState>, args: string_view, args_2: Span<string>) {
    let f = object_in_local_storage::<RuntimeClosure>(state);
    invoke_r_runtime_closure(f, args, args_2);
}

/// The manager that is used when a target function is in remote storage and it
/// has a trivial destructor
#[inline]
pub unsafe fn remote_manager_trivial(operation: FunctionToCall, from: Ptr<TypeErasedState>, to: Ptr<TypeErasedState>) {
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            to.m().remote = from.remote;
            return;
        }
        function_to_call::DISPOSE => {
            rt::operator_delete(from.remote.target);
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_trivial_plain(p0: FunctionToCall, p1: *mut TypeErasedState, p2: *mut TypeErasedState) {
    remote_manager_trivial(p0, Ptr::new(p1), Ptr::new(p2))
}

/// The manager that is used when a target function is in remote storage and the
/// destructor of the type is not trivial
pub unsafe fn remote_manager_nontrivial<T: Copy, U: Copy, V: Copy, W: Copy>(
    operation: FunctionToCall,
    from: Ptr<TypeErasedState>,
    to: Ptr<TypeErasedState>,
) where
    Domain<W>: Destroy,
{
    match operation {
        function_to_call::RELOCATE_FROM_TO | function_to_call::RELOCATE_FROM_TO_AND_QUERY_RUST => {
            // NOTE: Requires that the left-hand operand is already empty.
            to.m().remote.target = from.remote.target;
            return;
        }
        function_to_call::DISPOSE => {
            if !from.remote.target.cast::<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>().is_null() {
                from.remote.target.cast::<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>().destroy();
                rt::operator_delete(from.remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap();
}

pub unsafe fn remote_manager_nontrivial_plain_9(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcode>>,
        Float32CrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcode,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_10(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleStringBasicStringString>,
        NoFixture,
        Option<unsafe fn(*const string, *const string)>,
        TupleStringBasicStringString,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_8(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleModuleGraphSpec>,
        ModuleGraphFuzzTest,
        rt::MemberFn,
        TupleModuleGraphSpec,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_5(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleSimd128ArraySimd128>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleSimd128ArraySimd128,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_4(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        DefaultRegistrationBase1<string>,
        NoFixture,
        Option<unsafe fn(*mut string)>,
        TupleStringBasicStringI8,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_17(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>,
        RegExpTwoByteTest,
        rt::MemberFn,
        TupleStringBasicStringFlagsU16,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_13(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<tuple_1_2>,
        SimplifiedLoweringFuzzTest,
        rt::MemberFn,
        tuple_1_2,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain(p0: FunctionToCall, p1: *mut TypeErasedState, p2: *mut TypeErasedState) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleStringBasicStringI8>,
        JSONTest,
        rt::MemberFn,
        TupleStringBasicStringI8,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_11(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleModule>,
        TypeCanonicalizerTest,
        rt::MemberFn,
        TupleModule,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_15(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_18(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>,
        RegExpOneByteTest,
        rt::MemberFn,
        TupleStringBasicStringFlagsU8,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_16(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeSimd128Simd128,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_19(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleI32Set>,
        SafepointTableFuzzTest,
        rt::MemberFn,
        TupleI32Set,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_2(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleI32I32U8>,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32I32U8,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_14(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithDomainsBase<TupleI32VectorI32>,
        NoFixture,
        Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
        TupleI32VectorI32,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_6(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeWasmOpcodeSimd128,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_7(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithSeedsBaseWasmOpcode,
        Float32CrossCompilerDeterminismTest,
        rt::MemberFn,
        tuple<WasmOpcode, Float32, Float32>,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_3(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeBoolSimd128,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_manager_nontrivial_plain_12(
    p0: FunctionToCall,
    p1: *mut TypeErasedState,
    p2: *mut TypeErasedState,
) {
    remote_manager_nontrivial::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32I32U8Allocator,
    >(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_8(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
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
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_11(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>,
        RegExpTwoByteTest,
        rt::MemberFn,
        TupleStringBasicStringFlagsU16,
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<u16, allocator<u16>>>,
        ASTNode,
        CopyableAny,
        CopyableAny,
        (),
        (),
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
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_2(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        DefaultRegistrationBase1<string>,
        NoFixture,
        Option<unsafe fn(*mut string)>,
        TupleStringBasicStringI8,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_18(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>,
        RegExpOneByteTest,
        rt::MemberFn,
        TupleStringBasicStringFlagsU8,
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<u8, allocator<u8>>>,
        ASTNode,
        CopyableAny,
        CopyableAny,
        (),
        (),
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
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_4(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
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
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_14(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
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
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_6(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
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
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_19(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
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
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_16(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeBoolSimd128,
        ElementOfImplWasmOpcode,
        AggregateOfImplSimd128DomainSimd128,
        InRangeImpl<i32>,
        ArbitraryImplBool,
        ElementOfImplCorpusType,
        tuple<CopyableAny, CopyableAny, CopyableAny>,
        i32,
        bool,
        i32,
        bool,
        unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128,
        unsafe fn(
            *const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>,
            *const CopyableAny,
        ) -> TupleWasmOpcodeBoolSimd128,
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_3(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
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
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_12(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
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
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_7(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithDomainsBase<TupleI32VectorI32>,
        NoFixture,
        Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
        TupleI32VectorI32,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_13(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithDomainsBase<TupleStringBasicStringString>,
        NoFixture,
        Option<unsafe fn(*const string, *const string)>,
        TupleStringBasicStringString,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_9(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32I32U8Allocator,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        ArbitraryImplBool,
        i32,
        i32,
        vector<u8, allocator<u8>>,
        bool,
        vector<u8, allocator<u8>>,
        bool,
        unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef),
        unsafe fn(*mut TupleI32I32U8Allocator, *const TypedDomainConcept<TupleI32I32U8Allocator>, *const CopyableAny),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_15(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithSeedsBaseWasmOpcode,
        Float32CrossCompilerDeterminismTest,
        rt::MemberFn,
        tuple<WasmOpcode, Float32, Float32>,
        ElementOfImplWasmOpcode,
        Domain<Float32>,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
        (),
        (),
        unsafe fn(
            *mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
            BitGenRef,
        ) -> tuple<WasmOpcode, Float32, Float32>,
        unsafe fn(
            *const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
            *const CopyableAny,
        ) -> tuple<WasmOpcode, Float32, Float32>,
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_17(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithDomainsBase<TupleSimd128ArraySimd128>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleSimd128ArraySimd128,
        AggregateOfImplSimd128DomainSimd128Domain,
        Domain<FuzzExtMulPairwiseTree>,
        InRangeImpl<i32>,
        ArbitraryImplBool,
        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
        CopyableAny,
        i32,
        bool,
        i32,
        bool,
        unsafe fn(*mut TypedDomainConcept<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128,
        unsafe fn(*const TypedDomainConcept<TupleSimd128ArraySimd128>, *const CopyableAny) -> TupleSimd128ArraySimd128,
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_5(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        ElementOfImplWasmOpcode,
        ElementOfImplWasmOpcode,
        Domain<Simd128>,
        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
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
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithDomainsBase<tuple_1_2>,
        SimplifiedLoweringFuzzTest,
        rt::MemberFn,
        tuple_1_2,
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
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn remote_invoker_plain_fuzz_test_fuzzer_10(
    p0: *mut TypeErasedState,
    p1: *const FuzzTest,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
    remote_invoker::<
        RegistrationWithDomainsBase<TupleI32I32U8>,
        ModuleGenerationTest,
        rt::MemberFn,
        TupleI32I32U8,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        i32,
        i32,
        vector<u8, allocator<u8>>,
        (),
        (),
        unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
        unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
        (),
        (),
    >(Ptr::new(p0), Ptr::new(p1))
}

/// The invoker that is used when a target function is in remote storage
pub unsafe fn remote_invoker<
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
    T2_8: Copy,
    T2_9: Copy,
>(
    state: Ptr<TypeErasedState>,
    args: Ptr<FuzzTest>,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>
where
    GetFuzzTestFuzzerFactoryClosure<T, U, V, W>:
        CallWithTest<X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>,
{
    let f = state.remote.target.cast::<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>();
    invoke_r_get_fuzz_test_fuzzer_factory_closure::<
        _,
        _,
        _,
        _,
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
        T2_8,
        T2_9,
    >(f, args)
}

pub unsafe fn remote_invoker_plain_void(p0: *mut TypeErasedState) { remote_invoker_void(Ptr::new(p0)) }

pub unsafe fn remote_invoker_void(state: Ptr<TypeErasedState>) {
    let f = state.remote.target.cast::<RunInFuzzingModeClosure>();
    invoke_r(f);
}

/// A constructor name-tag used with CoreImpl (below) to request the
/// conversion-constructor. QualDecayedTRef is the decayed-type of the object to
/// wrap, along with the cv and reference qualifiers that must be applied when
/// performing an invocation of the wrapped object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedConversionConstruct<QualDecayedTRef> {
    pub _empty: u8,
    pub _of: PhantomData<QualDecayedTRef>,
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
    pub unsafe fn call(self, target: Ptr<rt::c_void>) { rt::operator_delete(target); }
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
        p1: TypedConversionConstruct<Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>>,
        f: Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
    ) -> Self
    where
        Self: InitializeStorage<T, U, V, W, Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>>,
    {
        let this = Self { state: rt::room!(TypeErasedState), manager: None, invoker: None };
        <Self as InitializeStorage<T, U, V, W, Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>>>::initialize_storage(
            &this, f,
        );
        this
    }
}

impl<T: Copy> CoreImpl<T> {
    #[inline]
    pub unsafe fn construct<U: Copy>(&self, p1: TypedConversionConstruct<Ptr<U>>, f: Ptr<U>)
    where
        Self: InitializeStorageRuntimeClosure<U, Ptr<U>>,
    {
        <Self as InitializeStorageRuntimeClosure<U, Ptr<U>>>::initialize_storage(self, f);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::known(self.manager)(function_to_call::DISPOSE, self.state.p().raw(), self.state.p().raw());
    }
}

impl CoreImpl<unsafe fn(*mut TypeErasedState)> {
    #[inline]
    pub unsafe fn new_run_in_fuzzing_mode_closure(
        p1: TypedConversionConstruct<Ptr<RunInFuzzingModeClosure>>,
        f: Ptr<RunInFuzzingModeClosure>,
    ) -> Self {
        let this = Self { state: rt::room!(TypeErasedState), manager: None, invoker: None };
        this.initialize_storage_run_in_fuzzing_mode_closure(f);
        this
    }

    /// Use local (inline) storage for applicable target object types.
    #[inline]
    pub unsafe fn initialize_storage_run_in_unit_test_mode_closure(&self, args: Ptr<RunInUnitTestModeClosure>) {
        rt::new_at(self.state.storage().cast::<RunInUnitTestModeClosure>(), *args);
        self.m().invoker = Some(local_invoker_plain_run_in_unit_test_mode_closure);
        // We can simplify our manager if we know the type is trivially copyable.
        self.m().manager = Some(local_manager_trivial_plain);
    }

    #[inline]
    pub unsafe fn initialize_storage_run_one_input_closure(&self, args: Ptr<RunOneInputClosure>) {
        rt::new_at(self.state.storage().cast::<RunOneInputClosure>(), *args);
        self.m().invoker = Some(local_invoker_plain_run_one_input_closure);
        // We can simplify our manager if we know the type is trivially copyable.
        self.m().manager = Some(local_manager_trivial_plain);
    }

    #[inline]
    pub unsafe fn initialize_storage_run_in_fuzzing_mode_closure(&self, args: Ptr<RunInFuzzingModeClosure>) {
        self.initialize_remote_manager_run_in_fuzzing_mode_closure(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_void);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_run_in_fuzzing_mode_closure(&self, args: Ptr<RunInFuzzingModeClosure>) {
        // unique_ptr is used for exception-safety in case construction throws.
        rt::scoped!(unique_ptr_2<(), TrivialDeleter, rt::c_void>, uninitialized_target = unique_ptr_2::<(), TrivialDeleter, rt::c_void>::with_ptr_move(rt::operator_new(size_of::<RunInFuzzingModeClosure>()), TrivialDeleter::new(size_of::<RunInFuzzingModeClosure>())));
        rt::new_at(uninitialized_target.get_2().cast::<RunInFuzzingModeClosure>(), *args);
        self.m().state.remote.target = uninitialized_target.release();
        self.m().state.remote.size = size_of::<RunInFuzzingModeClosure>();
        self.m().manager = Some(remote_manager_trivial_plain);
    }
}

impl CoreImplFuzzTestFuzzer {
    #[inline]
    pub unsafe fn construct_move_fuzz_test_fuzzer(&self, other: Ptr<Self>) {
        rt::known(other.manager)(function_to_call::RELOCATE_FROM_TO, other.state.p().raw(), self.state.p().raw());
        self.m().manager = other.manager;
        self.m().invoker = other.invoker;
        other.m().manager = Some(empty_manager_plain);
        other.m().invoker = None;
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_3(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI32>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_3(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_6(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureU8>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_6(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_10);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_16(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureWasmOpcode>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_16(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_4);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_9(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureModule>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_9(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_8);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_14(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI32_2>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_14(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_16);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_18(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_18(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_18);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_13(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureFloat32>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_13(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_15);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_11(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureWasmOpcode_2>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_11(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_12);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_19(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_19(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_11);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_4(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI8CharTraits>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_4(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_13);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_10(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureBool>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_10(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_17);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_7(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI32Less>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_7(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_19);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_15(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureFuzzBinopOp>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_15(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_5);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_17(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureSimd128>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_17(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_6);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_5(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureModuleGraphSpec>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_5(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_14);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI32Allocator>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_7);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_12(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureU8Vector>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_12(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_9);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_2(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_2(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_2);
    }

    #[inline]
    pub unsafe fn initialize_storage_get_fuzz_test_fuzzer_factory_closure_8(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase>,
    ) {
        self.initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_8(args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        self.m().invoker = Some(remote_invoker_plain_fuzz_test_fuzzer_3);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_3(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI32>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI32>())
            .cast::<GetFuzzTestFuzzerFactoryClosureI32>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_13);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_6(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureU8>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureU8>())
            .cast::<GetFuzzTestFuzzerFactoryClosureU8>();
        p.construct_move::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, i32, i32, vector<u8, allocator<u8>>, (), (), unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef), unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_2);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_16(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureWasmOpcode>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureWasmOpcode>())
            .cast::<GetFuzzTestFuzzerFactoryClosureWasmOpcode>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_6);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_9(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureModule>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureModule>())
            .cast::<GetFuzzTestFuzzerFactoryClosureModule>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_11);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_14(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI32_2>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI32_2>())
            .cast::<GetFuzzTestFuzzerFactoryClosureI32_2>();
        p.construct_move::<ElementOfImplWasmOpcode, AggregateOfImplSimd128DomainSimd128, InRangeImpl<i32>, ArbitraryImplBool, ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool, i32, bool, unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128, unsafe fn(*const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, *const CopyableAny) -> TupleWasmOpcodeBoolSimd128>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_3);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_18(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest>())
            .cast::<GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest>();
        p.construct_move::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u8, allocator<u8>>>, ASTNode, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TupleStringBasicStringFlagsU8, *mut TypedDomainConcept<TupleStringBasicStringFlagsU8>, BitGenRef), unsafe fn(*mut TupleStringBasicStringFlagsU8, *const TypedDomainConcept<TupleStringBasicStringFlagsU8>, *const CopyableAny), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_18);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_13(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureFloat32>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureFloat32>())
            .cast::<GetFuzzTestFuzzerFactoryClosureFloat32>();
        p.construct_move::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, ElementOfImplCorpusType, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>, BitGenRef) -> tuple<WasmOpcode, Float32, Float32>, unsafe fn(*const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>, *const CopyableAny) -> tuple<WasmOpcode, Float32, Float32>, (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_7);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_11(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureWasmOpcode_2>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureWasmOpcode_2>())
            .cast::<GetFuzzTestFuzzerFactoryClosureWasmOpcode_2>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_9);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_19(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest>())
            .cast::<GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest>();
        p.construct_move::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u16, allocator<u16>>>, ASTNode, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TupleStringBasicStringFlagsU16, *mut TypedDomainConcept<TupleStringBasicStringFlagsU16>, BitGenRef), unsafe fn(*mut TupleStringBasicStringFlagsU16, *const TypedDomainConcept<TupleStringBasicStringFlagsU16>, *const CopyableAny), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_17);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_4(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI8CharTraits>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI8CharTraits>())
            .cast::<GetFuzzTestFuzzerFactoryClosureI8CharTraits>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_10);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_10(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureBool>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureBool>())
            .cast::<GetFuzzTestFuzzerFactoryClosureBool>();
        p.construct_move::<AggregateOfImplSimd128DomainSimd128Domain, Domain<FuzzExtMulPairwiseTree>, InRangeImpl<i32>, ArbitraryImplBool, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool, i32, bool, unsafe fn(*mut TypedDomainConcept<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128, unsafe fn(*const TypedDomainConcept<TupleSimd128ArraySimd128>, *const CopyableAny) -> TupleSimd128ArraySimd128>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_5);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_7(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI32Less>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI32Less>())
            .cast::<GetFuzzTestFuzzerFactoryClosureI32Less>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_19);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_15(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureFuzzBinopOp>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureFuzzBinopOp>())
            .cast::<GetFuzzTestFuzzerFactoryClosureFuzzBinopOp>();
        p.construct_move::<ElementOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Simd128>, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny, CopyableAny, CopyableAny, unsafe fn(*mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, *mut TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, BitGenRef), unsafe fn(*mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, *const TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, *const CopyableAny)>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_15);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_17(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureSimd128>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureSimd128>())
            .cast::<GetFuzzTestFuzzerFactoryClosureSimd128>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_16);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_5(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureModuleGraphSpec>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureModuleGraphSpec>())
            .cast::<GetFuzzTestFuzzerFactoryClosureModuleGraphSpec>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_8);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI32Allocator>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI32Allocator>())
            .cast::<GetFuzzTestFuzzerFactoryClosureI32Allocator>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_14);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_12(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureU8Vector>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureU8Vector>())
            .cast::<GetFuzzTestFuzzerFactoryClosureU8Vector>();
        p.construct_move::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool, i32, i32, vector<u8, allocator<u8>>, bool, vector<u8, allocator<u8>>, bool, unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef), unsafe fn(*mut TupleI32I32U8Allocator, *const TypedDomainConcept<TupleI32I32U8Allocator>, *const CopyableAny)>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_12);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_2(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase>())
            .cast::<GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain_4);
    }

    #[inline]
    pub unsafe fn initialize_remote_manager_get_fuzz_test_fuzzer_factory_closure_8(
        &self,
        args: Ptr<GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase>,
    ) {
        let p = rt::operator_new(size_of::<GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase>())
            .cast::<GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase>();
        p.construct_move::<(), (), (), (), (), (), (), (), (), (), (), ()>(args);
        self.m().state.remote.target = p.cast();
        self.m().manager = Some(remote_manager_nontrivial_plain);
    }
}

impl CoreImpl<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)> {
    #[inline]
    pub unsafe fn construct_move_void(&self, other: Ptr<Self>) {
        rt::known(other.manager)(function_to_call::RELOCATE_FROM_TO, other.state.p().raw(), self.state.p().raw());
        self.m().manager = other.manager;
        self.m().invoker = other.invoker;
        other.m().manager = Some(empty_manager_plain);
        other.m().invoker = None;
    }

    #[inline]
    pub unsafe fn initialize_storage_runtime_closure(&self, args: Ptr<RuntimeClosure>) {
        rt::new_at(self.state.storage().cast::<RuntimeClosure>(), *args);
        self.m().invoker = Some(local_invoker_plain_runtime_closure);
        // We can simplify our manager if we know the type is trivially copyable.
        self.m().manager = Some(local_manager_trivial_plain);
    }
}

pub trait InitializeStorage<T, U, V, W, QualTRef>: Sized {
    unsafe fn initialize_storage(&self, args: QualTRef);
}

pub trait InitializeStorageRuntimeClosure<T, QualTRef>: Sized {
    unsafe fn initialize_storage(&self, args: QualTRef);
}

rt::forward!(CoreImplFuzzTestFuzzer as ConstructMove: construct_move(&self, other: Ptr<CoreImplFuzzTestFuzzer>) = Self::construct_move_fuzz_test_fuzzer);
rt::forward!(CoreImpl<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)> as ConstructMove: construct_move(&self, other: Ptr<CoreImpl<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>>) = Self::construct_move_void);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<tuple_1_2>, SimplifiedLoweringFuzzTest, rt::MemberFn, tuple_1_2, Ptr<GetFuzzTestFuzzerFactoryClosureI32>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureI32>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_3);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleI32I32U8>, ModuleGenerationTest, rt::MemberFn, TupleI32I32U8, Ptr<GetFuzzTestFuzzerFactoryClosureU8>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureU8>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_6);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>, SimdCrossCompilerDeterminismTest, rt::MemberFn, TupleWasmOpcodeWasmOpcodeSimd128, Ptr<GetFuzzTestFuzzerFactoryClosureWasmOpcode>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureWasmOpcode>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_16);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleModule>, TypeCanonicalizerTest, rt::MemberFn, TupleModule, Ptr<GetFuzzTestFuzzerFactoryClosureModule>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureModule>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_9);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>, SimdCrossCompilerDeterminismTest, rt::MemberFn, TupleWasmOpcodeBoolSimd128, Ptr<GetFuzzTestFuzzerFactoryClosureI32_2>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureI32_2>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_14);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>, RegExpOneByteTest, rt::MemberFn, TupleStringBasicStringFlagsU8, Ptr<GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_18);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithSeedsBaseWasmOpcode, Float32CrossCompilerDeterminismTest, rt::MemberFn, tuple<WasmOpcode, Float32, Float32>, Ptr<GetFuzzTestFuzzerFactoryClosureFloat32>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureFloat32>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_13);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcode>>, Float32CrossCompilerDeterminismTest, rt::MemberFn, TupleWasmOpcode, Ptr<GetFuzzTestFuzzerFactoryClosureWasmOpcode_2>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureWasmOpcode_2>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_11);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>, RegExpTwoByteTest, rt::MemberFn, TupleStringBasicStringFlagsU16, Ptr<GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_19);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleStringBasicStringString>, NoFixture, Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString, Ptr<GetFuzzTestFuzzerFactoryClosureI8CharTraits>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureI8CharTraits>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_4);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleSimd128ArraySimd128>, SimdCrossCompilerDeterminismTest, rt::MemberFn, TupleSimd128ArraySimd128, Ptr<GetFuzzTestFuzzerFactoryClosureBool>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureBool>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_10);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleI32Set>, SafepointTableFuzzTest, rt::MemberFn, TupleI32Set, Ptr<GetFuzzTestFuzzerFactoryClosureI32Less>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureI32Less>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_7);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, SimdCrossCompilerDeterminismTest, rt::MemberFn, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, Ptr<GetFuzzTestFuzzerFactoryClosureFuzzBinopOp>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureFuzzBinopOp>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_15);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>, SimdCrossCompilerDeterminismTest, rt::MemberFn, TupleWasmOpcodeSimd128Simd128, Ptr<GetFuzzTestFuzzerFactoryClosureSimd128>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureSimd128>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_17);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleModuleGraphSpec>, ModuleGraphFuzzTest, rt::MemberFn, TupleModuleGraphSpec, Ptr<GetFuzzTestFuzzerFactoryClosureModuleGraphSpec>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureModuleGraphSpec>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_5);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleI32VectorI32>, NoFixture, Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>, TupleI32VectorI32, Ptr<GetFuzzTestFuzzerFactoryClosureI32Allocator>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureI32Allocator>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>, ModuleGenerationTest, rt::MemberFn, TupleI32I32U8Allocator, Ptr<GetFuzzTestFuzzerFactoryClosureU8Vector>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureU8Vector>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_12);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<DefaultRegistrationBase1<string>, NoFixture, Option<unsafe fn(*mut string)>, TupleStringBasicStringI8, Ptr<GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_2);
rt::forward!(CoreImplFuzzTestFuzzer as InitializeStorage<RegistrationWithDomainsBase<TupleStringBasicStringI8>, JSONTest, rt::MemberFn, TupleStringBasicStringI8, Ptr<GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase>>: initialize_storage(&self, args: Ptr<GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase>) = Self::initialize_storage_get_fuzz_test_fuzzer_factory_closure_8);
rt::forward!(CoreImpl<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)> as InitializeStorageRuntimeClosure<RuntimeClosure, Ptr<RuntimeClosure>>: initialize_storage(&self, args: Ptr<RuntimeClosure>) = Self::initialize_storage_runtime_closure);
rt::forward!(CoreImpl<unsafe fn(*mut TypeErasedState)> as InitializeStorageRuntimeClosure<RunInUnitTestModeClosure, Ptr<RunInUnitTestModeClosure>>: initialize_storage(&self, args: Ptr<RunInUnitTestModeClosure>) = Self::initialize_storage_run_in_unit_test_mode_closure);
rt::forward!(CoreImpl<unsafe fn(*mut TypeErasedState)> as InitializeStorageRuntimeClosure<RunOneInputClosure, Ptr<RunOneInputClosure>>: initialize_storage(&self, args: Ptr<RunOneInputClosure>) = Self::initialize_storage_run_one_input_closure);

/// A constructor name-tag used with Impl to request the
/// conversion-constructor
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionConstruct {
    pub _empty: u8,
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(&self, other: Ptr<Self>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Impl_2<T> {
    pub base: CoreImpl<T>,
}

rt::derives!([T: Copy] Impl_2<T>, base: CoreImpl<T>);

pub type Impl_3 = Impl_2<
    unsafe fn(*mut TypeErasedState, *const FuzzTest) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>,
>;

impl<T: Copy> Impl_2<T> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        CoreImpl<T>: ConstructMove,
    {
        <CoreImpl<T> as ConstructMove>::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) { CoreImpl::<T>::destroy(self); }

    #[inline]
    pub unsafe fn extract_invoker(&self) -> Option<T> {
        let invoker = self.invoker;
        invoker
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> New<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>> for Impl_3
where
    CoreImplFuzzTestFuzzer: InitializeStorage<T, U, V, W, Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>>,
{
    #[inline(always)]
    unsafe fn new(p1: ConversionConstruct, f: Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>) -> Self {
        Impl_3::new::<T, U, V, W>(p1, f)
    }
}

impl Impl_3 {
    #[inline]
    pub unsafe fn new<T: Copy, U: Copy, V: Copy, W: Copy>(
        p1: ConversionConstruct,
        f: Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
    ) -> Self
    where
        CoreImplFuzzTestFuzzer: InitializeStorage<T, U, V, W, Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>>,
    {
        Self {
            base: CoreImplFuzzTestFuzzer::new::<T, U, V, W>(
                rt::zeroed::<TypedConversionConstruct<Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>>>(),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn call(&self, args: Ptr<FuzzTest>) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
        rt::known(self.extract_invoker())(self.state.p().raw(), args.raw())
    }
}

impl Impl_2<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)> {
    #[inline]
    pub unsafe fn construct(&self, p1: ConversionConstruct, f: Ptr<RuntimeClosure>) {
        CoreImpl::<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>::construct::<RuntimeClosure>(
            self,
            rt::zeroed!(TypedConversionConstruct<Ptr<RuntimeClosure>>),
            f,
        );
    }

    #[inline]
    pub unsafe fn call_string_view(&self, mut args: string_view, mut args_2: Span<string>) {
        rt::known(self.extract_invoker())(self.state.p().raw(), args.p().raw(), args_2.p().raw());
    }
}

/// Rvalue-ref-qualified partial specializations
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Impl {
    pub base: CoreImpl<unsafe fn(*mut TypeErasedState)>,
}

rt::derives!(Impl, base: CoreImpl<unsafe fn(*mut TypeErasedState)>);

impl Impl {
    #[inline]
    pub unsafe fn destroy(&self) { CoreImpl::<unsafe fn(*mut TypeErasedState)>::destroy(self); }

    #[inline]
    pub unsafe fn extract_invoker(&self) -> Option<unsafe fn(*mut TypeErasedState)> {
        // Rvalue-ref-qualified partial specializations
        let invoker = self.invoker;
        invoker
    }

    #[inline]
    pub unsafe fn construct<F: Copy>(&self, p1: ConversionConstruct, f: Ptr<F>)
    where
        CoreImpl<unsafe fn(*mut TypeErasedState)>: InitializeStorageRuntimeClosure<F, Ptr<F>>,
    {
        CoreImpl::<unsafe fn(*mut TypeErasedState)>::construct::<F>(
            self,
            rt::zeroed::<TypedConversionConstruct<Ptr<F>>>(),
            f,
        );
        // Rvalue-ref-qualified partial specializations
    }

    #[inline]
    pub unsafe fn new(p1: ConversionConstruct, f: Ptr<RunInFuzzingModeClosure>) -> Self {
        Self {
            base: CoreImpl::<unsafe fn(*mut TypeErasedState)>::new_run_in_fuzzing_mode_closure(
                rt::zeroed!(TypedConversionConstruct<Ptr<RunInFuzzingModeClosure>>),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn call(&self) {
        // Rvalue-ref-qualified partial specializations
        rt::known(self.extract_invoker())(self.state.p().raw());
    }
}

rt::forward!(Impl as New<RunInFuzzingModeClosure>: new(p1: ConversionConstruct, f: Ptr<RunInFuzzingModeClosure>) -> Self = Self::new);
