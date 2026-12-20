// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::commands::minimize_command;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::internal::str_format::bind::{FormatSpecTemplate262148V, FormatSpecTemplate_2};
use crate::lib::absl::strings::str_format::str_format_str;
use crate::lib::absl::types::span::{Span, SpanWasmOpcode};
use crate::lib::algorithm::all_of;
use crate::lib::array::{Array0, array, to_array_2, to_array_5, to_array_6};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalU32Tuple;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleFloat32_2, TupleImplFloat32_2, __tuple_impl, __tuple_leaf, tuple, tuple_2};
use crate::src::base::macros::bit_cast;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, Vector, vector_of};
use crate::src::copies::base::small_vector::INLINE_SIZE_5;
use crate::src::maglev::maglev_graph_builder;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::ostreams::{PrintIteratorRange, print_collection};
use crate::src::wasm::wasm_opcodes::{
    EXPR_F32_ABS, EXPR_F32_ADD, EXPR_F32_CEIL, EXPR_F32_CONST, EXPR_F32_COPY_SIGN, EXPR_F32_DIV, EXPR_F32_FLOOR,
    EXPR_F32_MAX, EXPR_F32_MIN, EXPR_F32_MUL, EXPR_F32_NEAREST_INT, EXPR_F32_NEG, EXPR_F32_REINTERPRET_I32,
    EXPR_F32_SQRT, EXPR_F32_SUB, EXPR_F32_TRUNC, EXPR_I32_CONST, EXPR_I32_REINTERPRET_F32, EXPR_LOCAL_GET, WasmOpcode,
    WasmOpcodes,
};
use crate::test_::common::wasm::wasm_run_utils;
use crate::test_::common::wasm::wasm_run_utils::{
    Call_2, Call_3, CommonWasmRunner, CommonWasmRunnerF32F32, CommonWasmRunnerU32U32, CommonWasmRunner_2,
    CommonWasmRunner_3, Construct, ManuallyImportedJSFunction, TestExecutionTier, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::lib::absl::strings::str_format::str_format_float32;
use crate::test_::unittests::copies::src::base::small_vector::INLINE_SIZE_9;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::regexp::regexp_fuzzer;
use crate::test_::unittests::test_utils::WithInternalIsolateMixinTestWithContext;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary, element_of_array, reversible_map_arbitrary_float32_closure,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapterVtable, GoogleTestFixtureAdapterVtable_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplWasmOpcode, AggregateOfImplWasmOpcodeWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBaseArbitraryFloat32Closure;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    TypedDomainConceptFloat32, TypedDomainConceptVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::ReversibleMapImplArbitraryFloat32Closure;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBaseFloat32, DefaultRegistrationBase_4, RegistrationWasmOpcodeDefaultRegistrationBase,
    RegistrationWasmOpcodeDefaultRegistrationBaseFloat32, RegistrationWasmOpcodeRegistrationWithDomainsBase,
    RegistrationWasmOpcodeRegistrationWithDomainsBaseFloat32,
    RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBase,
    RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseFloat32,
    RegistrationWithDomainsBaseFloat32, RegistrationWithSeedsBase, RegistrationWithSeedsBaseWasmOpcode,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest {
    pub base_fixture: WithInternalIsolateMixinTestWithContext,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl Float32CrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy_base(
            this as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
            vtt.add(1),
        );
    }
}

/// IntRepresentation and FloatRepresentation allow to parameterize the test
/// for either passing integer values or floating point values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntRepresentation {
    pub _empty: u8,
}

impl IntRepresentation {
    #[inline]
    pub unsafe fn from_float32(val: Float32) -> u32 { val.get_bits() }

    #[inline]
    pub unsafe fn to_float32(val: u32) -> Float32 { Float32::from_bits(val) }
}

pub static TO_F32: rt::Const<array<u8, 1>> =
    rt::Const::new(array::<u8, 1> { __elems: [EXPR_F32_REINTERPRET_I32 as u8] });

pub static FROM_F32: rt::Const<array<u8, 1>> =
    rt::Const::new(array::<u8, 1> { __elems: [EXPR_I32_REINTERPRET_F32 as u8] });

impl IntRepresentation {
    #[inline]
    pub unsafe fn constant(value: Float32) -> array<u8, 6> {
        to_array_6::<*mut [u8; 6], u8>(&mut [
            EXPR_I32_CONST as u8,
            ((value.get_bits() & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
            (((value.get_bits() as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((value.get_bits() as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((value.get_bits() as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((value.get_bits() as i32 >> 28) & ((1 << 7) - 1)) as u8,
        ])
    }

    #[inline]
    pub unsafe fn param(param_idx: i32) -> array<u8, 2> {
        to_array_2::<*mut [u8; 2], u8>(&mut [EXPR_LOCAL_GET as u8, param_idx as u8])
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTestFloatRepresentation {
    pub _empty: u8,
}

impl Float32CrossCompilerDeterminismTestFloatRepresentation {
    #[inline]
    pub unsafe fn from_float32(val: Float32) -> f32 { Float32::get_scalar(&raw const val) }

    #[inline]
    pub unsafe fn to_float32(val: f32) -> Float32 { Float32::from_non_signalling_float(val) }
}

pub static FLOAT_REPRESENTATION_TO_F32: rt::Const<Array0<u8, 1>> = rt::Const::new(rt::zeroed());

pub static FLOAT_REPRESENTATION_FROM_F32: rt::Const<Array0<u8, 1>> = rt::Const::new(rt::zeroed());

impl Float32CrossCompilerDeterminismTestFloatRepresentation {
    #[inline]
    pub unsafe fn constant(value: Float32) -> array<u8, 5> {
        to_array_5::<*mut [u8; 5], u8>(&mut [
            EXPR_F32_CONST as u8,
            bit_cast::<f32, i32>(&Float32::get_scalar(&raw const value)) as u8,
            (bit_cast::<f32, u32>(&Float32::get_scalar(&raw const value)) >> 8) as u8,
            (bit_cast::<f32, u32>(&Float32::get_scalar(&raw const value)) >> 16) as u8,
            (bit_cast::<f32, u32>(&Float32::get_scalar(&raw const value)) >> 24) as u8,
        ])
    }

    #[inline]
    pub unsafe fn param(param_idx: i32) -> array<u8, 2> {
        to_array_2::<*mut [u8; 2], u8>(&mut [EXPR_LOCAL_GET as u8, param_idx as u8])
    }
}

/// Those structs allow to reuse the same test logic for passing or embedding
/// values differently (constants or parameters or mixed).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantInputs<ValueRepresentation> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ValueRepresentation>,
}

impl<ValueRepresentation: Copy> ConstantInputs<ValueRepresentation> {
    #[inline]
    pub unsafe fn get_param<const N: usize>(value: Float32) -> array<u8, N>
    where
        ValueRepresentation: Constant<N>,
    {
        <ValueRepresentation as Constant<N>>::constant(value)
    }

    /// This can be called with one or two parameters (for unops or binops).
    #[inline]
    pub unsafe fn call<Args0: Copy>(runner: *mut CommonWasmRunner_3<Args0>, p2: Args0, p3: Args0) -> Args0
    where
        CommonWasmRunner_3<Args0>: Call_2<Args0>,
    {
        <CommonWasmRunner_3<Args0> as Call_2<Args0>>::call(runner)
    }

    #[inline]
    pub unsafe fn call_common_wasm_runner_ref<Args0: Copy>(runner: *mut CommonWasmRunner_3<Args0>, p2: Args0) -> Args0
    where
        CommonWasmRunner_3<Args0>: Call_2<Args0>,
    {
        <CommonWasmRunner_3<Args0> as Call_2<Args0>>::call(runner)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamAndConstantInput<ValueRepresentation, const INDEX_OF_PARAM: i32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ValueRepresentation>,
}

impl<ValueRepresentation: Copy, const INDEX_OF_PARAM: i32> ParamAndConstantInput<ValueRepresentation, INDEX_OF_PARAM> {
    #[inline]
    pub unsafe fn get_param_2(value: Float32) -> array<u8, 2>
    where
        ValueRepresentation: Param,
    {
        <ValueRepresentation as Param>::param(0)
    }

    #[inline]
    pub unsafe fn get_param<const N: usize>(value: Float32) -> array<u8, N>
    where
        ValueRepresentation: Constant<N>,
    {
        <ValueRepresentation as Constant<N>>::constant(value)
    }
}

impl<ValueRepresentation: Copy> ParamAndConstantInput<ValueRepresentation, 0> {
    #[inline]
    pub unsafe fn call<T: Copy>(runner: *mut CommonWasmRunner<T, T>, lhs: T, rhs: T) -> T
    where
        CommonWasmRunner<T, T>: wasm_run_utils::Call<T, T>,
    {
        <CommonWasmRunner<T, T> as wasm_run_utils::Call<T, T>>::call(runner, lhs)
    }
}

impl<ValueRepresentation: Copy> ParamAndConstantInput<ValueRepresentation, 1> {
    #[inline]
    pub unsafe fn call_2<T: Copy>(runner: *mut CommonWasmRunner<T, T>, lhs: T, rhs: T) -> T
    where
        CommonWasmRunner<T, T>: wasm_run_utils::Call<T, T>,
    {
        <CommonWasmRunner<T, T> as wasm_run_utils::Call<T, T>>::call(runner, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TwoParamInputs<ValueRepresentation> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ValueRepresentation>,
}

impl<ValueRepresentation: Copy> TwoParamInputs<ValueRepresentation> {
    #[inline]
    pub unsafe fn get_param<const PARAM_IDX: i32>(value: Float32) -> array<u8, 2>
    where
        ValueRepresentation: Param,
    {
        <ValueRepresentation as Param>::param(PARAM_IDX)
    }

    #[inline]
    pub unsafe fn call<T: Copy>(runner: *mut CommonWasmRunner_2<T, T, T>, lhs: T, rhs: T) -> T
    where
        CommonWasmRunner_2<T, T, T>: Call_3<T, T>,
    {
        <CommonWasmRunner_2<T, T, T> as Call_3<T, T>>::call(runner, lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneParamInput<ValueRepresentation> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ValueRepresentation>,
}

impl<ValueRepresentation: Copy> OneParamInput<ValueRepresentation> {
    #[inline]
    pub unsafe fn get_param(value: Float32) -> array<u8, 2>
    where
        ValueRepresentation: Param,
    {
        <ValueRepresentation as Param>::param(0)
    }

    #[inline]
    pub unsafe fn call<T: Copy>(runner: *mut CommonWasmRunner<T, T>, input: T) -> T
    where
        CommonWasmRunner<T, T>: wasm_run_utils::Call<T, T>,
    {
        <CommonWasmRunner<T, T> as wasm_run_utils::Call<T, T>>::call(runner, input)
    }
}

impl Float32CrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::construct_base(
            this as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
    }

    pub unsafe fn test_bin_op_plain(p0: *mut Self, p1: WasmOpcode, p2: u32, p3: u32) {
        Self::test_bin_op(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn test_un_op_plain(p0: *mut Self, p1: WasmOpcode, p2: u32) {
        Self::test_un_op(p0, p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn get_bin_op_result_float_representation(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner_3::<f32>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct());
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, 5>, array<u8, 5>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            &ConstantInputs::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param::<5>(lhs),
        );
        <SmallVector<u8, 16>>::insert_2::<Array0<u8, 1>, Array0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, 5>, array<u8, 5>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            &ConstantInputs::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param::<5>(rhs),
        );
        <SmallVector<u8, 16>>::insert_2::<Array0<u8, 1>, Array0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 16>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 16>>::insert_2::<Array0<u8, 1>, Array0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            *FLOAT_REPRESENTATION_FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 16>, u8>(bytecode).to_u8_vector(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(ConstantInputs::<
            Float32CrossCompilerDeterminismTestFloatRepresentation,
        >::call::<f32>(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(lhs),
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(rhs),
        ))
    }

    #[inline]
    pub unsafe fn get_bin_op_result_int_representation(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner_3::<u32>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct());
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, 6>, array<u8, 6>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            &ConstantInputs::<IntRepresentation>::get_param::<6>(lhs),
        );
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, 6>, array<u8, 6>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            &ConstantInputs::<IntRepresentation>::get_param::<6>(rhs),
        );
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 16>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 16>, u8>(bytecode).to_u8_vector(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(ConstantInputs::<IntRepresentation>::call::<u32>(
            runner,
            IntRepresentation::from_float32(lhs),
            IntRepresentation::from_float32(rhs),
        ))
    }

    #[inline]
    pub unsafe fn get_bin_op_result<T: Copy, const N: usize, Config: Copy, const M: usize>(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32
    where
        T: rt::Destroy + Construct,
        Config: GetParam<N, 0> + GetParam<M, 1> + Call<T, f32>,
    {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            T,
            runner = <T as Construct>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct());
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, N>, array<u8, N>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            &<Config as GetParam<N, 0>>::get_param(lhs),
        );
        <SmallVector<u8, 16>>::insert_2::<Array0<u8, 1>, Array0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            &<Config as GetParam<M, 1>>::get_param(rhs),
        );
        <SmallVector<u8, 16>>::insert_2::<Array0<u8, 1>, Array0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 16>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 16>>::insert_2::<Array0<u8, 1>, Array0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            *FLOAT_REPRESENTATION_FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 16>, u8>(bytecode).to_u8_vector(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(<Config as Call<T, f32>>::call(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(lhs),
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(rhs),
        ))
    }

    #[inline]
    pub unsafe fn get_bin_op_result_2<T: Copy, const N: usize, Config: Copy, const M: usize>(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32
    where
        T: rt::Destroy + Construct,
        Config: GetParam<N, 0> + GetParam<M, 1> + Call<T, u32>,
    {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            T,
            runner = <T as Construct>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct());
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, N>, array<u8, N>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            &<Config as GetParam<N, 0>>::get_param(lhs),
        );
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            &<Config as GetParam<M, 1>>::get_param(rhs),
        );
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 16>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 16>>::insert_2::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end(bytecode),
            FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 16>, u8>(bytecode).to_u8_vector(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(<Config as Call<T, u32>>::call(
            runner,
            IntRepresentation::from_float32(lhs),
            IntRepresentation::from_float32(rhs),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_float_representation_constant_inputs(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner_3::<f32>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct_10());
        <SmallVector<u8, 10>>::insert_2::<*const array<u8, 5>, array<u8, 5>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            &ConstantInputs::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param::<5>(input),
        );
        <SmallVector<u8, 10>>::insert_2::<Array0<u8, 1>, Array0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 10>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 10>>::insert_2::<Array0<u8, 1>, Array0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            *FLOAT_REPRESENTATION_FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 10>, u8>(bytecode).to_u8_vector(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(ConstantInputs::<
            Float32CrossCompilerDeterminismTestFloatRepresentation,
        >::call_common_wasm_runner_ref::<f32>(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(input),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_int_representation_constant_inputs(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner_3::<u32>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct_10());
        <SmallVector<u8, 10>>::insert_2::<*const array<u8, 6>, array<u8, 6>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            &ConstantInputs::<IntRepresentation>::get_param::<6>(input),
        );
        <SmallVector<u8, 10>>::insert_2::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 10>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 10>>::insert_2::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 10>, u8>(bytecode).to_u8_vector(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(ConstantInputs::<IntRepresentation>::call_common_wasm_runner_ref::<u32>(
            runner,
            IntRepresentation::from_float32(input),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_float_representation_one_param_input(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner::<f32, f32>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct_10());
        <SmallVector<u8, 10>>::insert_2::<*const array<u8, 2>, array<u8, 2>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            &OneParamInput::<Float32CrossCompilerDeterminismTestFloatRepresentation>::get_param(input),
        );
        <SmallVector<u8, 10>>::insert_2::<Array0<u8, 1>, Array0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 10>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 10>>::insert_2::<Array0<u8, 1>, Array0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            *FLOAT_REPRESENTATION_FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 10>, u8>(bytecode).to_u8_vector(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(OneParamInput::<
            Float32CrossCompilerDeterminismTestFloatRepresentation,
        >::call::<f32>(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(input),
        ))
    }

    #[inline]
    pub unsafe fn get_un_op_result_int_representation_one_param_input(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            runner = CommonWasmRunner::<u32, u32>::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 10>, bytecode = <SmallVector<u8, 10>>::construct_10());
        <SmallVector<u8, 10>>::insert_2::<*const array<u8, 2>, array<u8, 2>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            &OneParamInput::<IntRepresentation>::get_param(input),
        );
        <SmallVector<u8, 10>>::insert_2::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 10>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 10>>::insert_2::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 10>>::end(bytecode),
            FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 10>, u8>(bytecode).to_u8_vector(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(OneParamInput::<IntRepresentation>::call::<u32>(
            runner,
            IntRepresentation::from_float32(input),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTestVtable {
    pub destroy: unsafe fn(*mut Float32CrossCompilerDeterminismTest),
    pub delete: unsafe fn(*mut Float32CrossCompilerDeterminismTest),
    pub set_up: unsafe fn(*mut Float32CrossCompilerDeterminismTest),
    pub tear_down: unsafe fn(*mut Float32CrossCompilerDeterminismTest),
    pub test_body: unsafe fn(*mut Float32CrossCompilerDeterminismTest),
    pub setup: unsafe fn(*mut Float32CrossCompilerDeterminismTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE: rt::Const<(
    rt::VTableOf<Float32CrossCompilerDeterminismTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Float32CrossCompilerDeterminismTestVtable {
            destroy: Float32CrossCompilerDeterminismTest::destroy,
            delete: |p0| unsafe {
                Float32CrossCompilerDeterminismTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(
                    p0 as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::test_body(
                    p0 as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type) as isize),
            -(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type) as isize),
            -(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Float32CrossCompilerDeterminismTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type))
                        as *mut Float32CrossCompilerDeterminismTest,
                )
            },
            delete: |p0| unsafe {
                Float32CrossCompilerDeterminismTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type))
                        as *mut Float32CrossCompilerDeterminismTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(
                    (p0 as *mut u8).sub(88)
                        as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(
                    (p0 as *mut u8).sub(88)
                        as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
        },
    },
));

static FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable_2<WithInternalIsolateMixinTestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable_2::<WithInternalIsolateMixinTestWithContext> {
            destroy: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up,
            tear_down: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down,
            test_body: GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-88, -88, -88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ),
                )
                    as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>)
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ))
                        as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                    base_instantiation_type
                )) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up((p0 as *mut u8).sub(
                    offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ),
                )
                    as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>)
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(
                    (p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                        base_instantiation_type
                    ))
                        as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>,
                )
            },
        },
    },
));
pub static FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE.0.0.slots as *const rt::Table,
    &raw const FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE.0.1.slots as *const rt::Table,
]);

impl modules_fuzztest::Construct for Float32CrossCompilerDeterminismTest {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Float32CrossCompilerDeterminismTest::construct(this) }
}

pub trait Constant<const N: usize>: Sized {
    unsafe fn constant(value: Float32) -> array<u8, N>;
}

impl Constant<6> for IntRepresentation {
    #[inline(always)]
    unsafe fn constant(value: Float32) -> array<u8, 6> { IntRepresentation::constant(value) }
}

pub trait Param: Sized {
    unsafe fn param(param_idx: i32) -> array<u8, 2>;
}

impl Param for IntRepresentation {
    #[inline(always)]
    unsafe fn param(param_idx: i32) -> array<u8, 2> { IntRepresentation::param(param_idx) }
}

impl Constant<5> for Float32CrossCompilerDeterminismTestFloatRepresentation {
    #[inline(always)]
    unsafe fn constant(value: Float32) -> array<u8, 5> {
        Float32CrossCompilerDeterminismTestFloatRepresentation::constant(value)
    }
}

impl Param for Float32CrossCompilerDeterminismTestFloatRepresentation {
    #[inline(always)]
    unsafe fn param(param_idx: i32) -> array<u8, 2> {
        Float32CrossCompilerDeterminismTestFloatRepresentation::param(param_idx)
    }
}

pub trait GetParam<const N: usize, const PARAM_IDX: i32>: Sized {
    unsafe fn get_param(value: Float32) -> array<u8, N>;
}

impl<const INDEX_OF_PARAM: i32, ValueRepresentation: Copy> GetParam<2, INDEX_OF_PARAM>
    for ParamAndConstantInput<ValueRepresentation, INDEX_OF_PARAM>
where
    ValueRepresentation: Param,
{
    #[inline(always)]
    unsafe fn get_param(value: Float32) -> array<u8, 2> {
        ParamAndConstantInput::<ValueRepresentation, INDEX_OF_PARAM>::get_param_2(value)
    }
}

impl<const N: i32, const M: i32> GetParam<5, N>
    for ParamAndConstantInput<Float32CrossCompilerDeterminismTestFloatRepresentation, M>
{
    #[inline(always)]
    unsafe fn get_param(value: Float32) -> array<u8, 5> {
        ParamAndConstantInput::<Float32CrossCompilerDeterminismTestFloatRepresentation, M>::get_param::<5>(value)
    }
}

impl<const N: i32, const M: i32> GetParam<6, N> for ParamAndConstantInput<IntRepresentation, M> {
    #[inline(always)]
    unsafe fn get_param(value: Float32) -> array<u8, 6> {
        ParamAndConstantInput::<IntRepresentation, M>::get_param::<6>(value)
    }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(runner: *mut T, lhs: U, rhs: U) -> U;
}

impl<T: Copy, ValueRepresentation: Copy> Call<CommonWasmRunner<T, T>, T>
    for ParamAndConstantInput<ValueRepresentation, 0>
where
    CommonWasmRunner<T, T>: wasm_run_utils::Call<T, T>,
{
    #[inline(always)]
    unsafe fn call(runner: *mut CommonWasmRunner<T, T>, lhs: T, rhs: T) -> T {
        ParamAndConstantInput::<ValueRepresentation, 0>::call::<T>(runner, lhs, rhs)
    }
}

impl<T: Copy, ValueRepresentation: Copy> Call<CommonWasmRunner<T, T>, T>
    for ParamAndConstantInput<ValueRepresentation, 1>
where
    CommonWasmRunner<T, T>: wasm_run_utils::Call<T, T>,
{
    #[inline(always)]
    unsafe fn call(runner: *mut CommonWasmRunner<T, T>, lhs: T, rhs: T) -> T {
        ParamAndConstantInput::<ValueRepresentation, 1>::call_2::<T>(runner, lhs, rhs)
    }
}

impl<const PARAM_IDX: i32, ValueRepresentation: Copy> GetParam<2, PARAM_IDX> for TwoParamInputs<ValueRepresentation>
where
    ValueRepresentation: Param,
{
    #[inline(always)]
    unsafe fn get_param(value: Float32) -> array<u8, 2> {
        TwoParamInputs::<ValueRepresentation>::get_param::<PARAM_IDX>(value)
    }
}

impl<T: Copy, ValueRepresentation: Copy> Call<CommonWasmRunner_2<T, T, T>, T> for TwoParamInputs<ValueRepresentation>
where
    CommonWasmRunner_2<T, T, T>: Call_3<T, T>,
{
    #[inline(always)]
    unsafe fn call(runner: *mut CommonWasmRunner_2<T, T, T>, lhs: T, rhs: T) -> T {
        TwoParamInputs::<ValueRepresentation>::call::<T>(runner, lhs, rhs)
    }
}

#[inline]
pub unsafe fn all_results_equal(results: ConstVector<Float32>) -> bool {
    let equals_first = AllResultsEqualClosure { first: *results.index(0) };
    all_of::<*const Float32, AllResultsEqualClosure>(results.begin().add(1), results.end(), equals_first)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllResultsEqualClosure {
    pub first: Float32,
}

impl AllResultsEqualClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, v: Float32) -> bool { v.eq((*this).first) }
}

impl minimize_command::Call<Float32, bool, 0, (), 0> for AllResultsEqualClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: Float32) -> bool { AllResultsEqualClosure::call(this, v) }
}

impl Float32CrossCompilerDeterminismTest {
    pub unsafe fn test_bin_op(this: *mut Self, opcode: WasmOpcode, lhs: Float32, rhs: Float32) {
        // For some binops, the bit pattern of one of the inputs is preserved,
        // including the signalling bit.
        // Those tests cannot run in the configurations that pass the input as
        // floating point numbers.
        let preserve_signalling_nan =
            Float32::is_nan(&raw const lhs) && !Float32::is_quiet_nan(&raw const lhs) && opcode == EXPR_F32_COPY_SIGN;
        let has_signalling_nan_and_nan_inputs = Float32::is_nan(&raw const lhs)
            && Float32::is_nan(&raw const rhs)
            && (!Float32::is_quiet_nan(&raw const lhs) || !Float32::is_quiet_nan(&raw const rhs));
        // Remember all values from all configurations.
        // Liftoff does not special-handle float32 constants, so we only test this
        // one Liftoff mode.
        // Turbofan, inputs as i32.
        rt::object!(SmallVector<Float32, 9>, results = <SmallVector<Float32, 9>>::construct_with_init::<{ INLINE_SIZE_9 }>(initializer_list::<Float32> { __begin: &[Self::get_bin_op_result_int_representation(this, test_execution_tier::LIFTOFF, opcode, lhs, rhs), Self::get_bin_op_result_int_representation(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs), Self::get_bin_op_result_2::<CommonWasmRunner<u32, u32>, 2, ParamAndConstantInput<IntRepresentation, 0>, 6>(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs), Self::get_bin_op_result_2::<CommonWasmRunner<u32, u32>, 6, ParamAndConstantInput<IntRepresentation, 1>, 2>(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs), Self::get_bin_op_result_2::<CommonWasmRunnerU32U32, 2, TwoParamInputs<IntRepresentation>, 2>(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs)] as *const [Float32; 5] as *const Float32, __size: 5 }, rt::zeroed!(allocator<Float32>)));
        if preserve_signalling_nan {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            Float32::is_nan(<SmallVector<Float32, 9>>::index(results, 0))
                                && !Float32::is_quiet_nan(<SmallVector<Float32, 9>>::index(results, 0))
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                    .as_ptr(),
                                __size: 72,
                                _of: std::marker::PhantomData,
                            },
                            208,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"results[0].is_nan() && !results[0].is_quiet_nan()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        } else {
            // Turbofan, inputs as f32.
            <SmallVector<Float32, 9>>::push_back(
                results,
                Self::get_bin_op_result_float_representation(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs),
            );
            // Combining NaN and SNaN or having both inputs as SNaN could have
            // different results when passed as f32. JSToWasmWrapper currently uses
            // WasmTaggedToFloat32 to pass FP parameters which may turn SNaN params to
            // QNaN which may change the final result.
            if !has_signalling_nan_and_nan_inputs {
                <SmallVector<Float32, 9>>::push_back(
                    results,
                    Self::get_bin_op_result::<
                        CommonWasmRunner<f32, f32>,
                        2,
                        ParamAndConstantInput<Float32CrossCompilerDeterminismTestFloatRepresentation, 0>,
                        5,
                    >(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs),
                );
                <SmallVector<Float32, 9>>::push_back(
                    results,
                    Self::get_bin_op_result::<
                        CommonWasmRunner<f32, f32>,
                        5,
                        ParamAndConstantInput<Float32CrossCompilerDeterminismTestFloatRepresentation, 1>,
                        2,
                    >(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs),
                );
                <SmallVector<Float32, 9>>::push_back(
                    results,
                    Self::get_bin_op_result::<
                        CommonWasmRunnerF32F32,
                        2,
                        TwoParamInputs<Float32CrossCompilerDeterminismTestFloatRepresentation>,
                        2,
                    >(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs),
                );
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(all_results_equal(
                        vector_of::<SmallVector<Float32, 9>, Float32>(results).to_float32_vector()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    let mut t_2 = rt::room!(FormatSpecTemplate262148V);
                    rt::temp!(t_3, basic_string<i8>);
                    let mut t_4 = rt::room!(PrintIteratorRange<*mut Float32>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_2::<*const PrintIteratorRange<*mut Float32>, *mut Float32>(
                        Message::shl_i8_array::<42>(
                            Message::shl_string(t.live(), {
                                str_format_float32(
                                    t_3.p(),
                                    {
                                        t_2 = FormatSpecTemplate262148V::new(
                                            c"Operation %s on inputs %v and %v\n".as_ptr(),
                                        );
                                        &raw const t_2
                                    },
                                    WasmOpcodes::opcode_name(opcode),
                                    &raw const lhs,
                                    &raw const rhs,
                                );
                                t_3.live()
                            }),
                            rt::literal(b"Different results for different configs: \0"),
                        ),
                        {
                            t_4 = print_collection::<Vector<Float32>, *mut Float32, Vector<Float32>>(vector_of::<
                                SmallVector<Float32, 9>,
                                Float32,
                            >(
                                results
                            ));
                            &raw const t_4
                        },
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_6.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        229,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::assign(t_6.live(), a);
                }
                return;
            }
        }
    }

    pub unsafe fn test_un_op(this: *mut Self, opcode: WasmOpcode, input: Float32) {
        // Some unops (neg and abs) do preserve the bit pattern, including the
        // signalling bit.
        // Those tests cannot run in the configurations that pass the input as
        // floating point numbers.
        let preserve_signalling_nan = Float32::is_nan(&raw const input)
            && !Float32::is_quiet_nan(&raw const input)
            && (opcode == EXPR_F32_NEG || opcode == EXPR_F32_ABS);
        // Liftoff does not special-handle float32 constants, so we only test this
        // one Liftoff mode.
        // Turbofan, inputs as i32.
        rt::object!(SmallVector<Float32, 5>, results = <SmallVector<Float32, 5>>::construct_with_init::<{ INLINE_SIZE_5 }>(initializer_list::<Float32> { __begin: &[Self::get_un_op_result_int_representation_constant_inputs(this, test_execution_tier::LIFTOFF, opcode, input), Self::get_un_op_result_int_representation_constant_inputs(this, test_execution_tier::TURBOFAN, opcode, input), Self::get_un_op_result_int_representation_one_param_input(this, test_execution_tier::TURBOFAN, opcode, input)] as *const [Float32; 3] as *const Float32, __size: 3 }, rt::zeroed!(allocator<Float32>)));
        if preserve_signalling_nan {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            Float32::is_nan(<SmallVector<Float32, 5>>::index(results, 0))
                                && !Float32::is_quiet_nan(<SmallVector<Float32, 5>>::index(results, 0))
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                    .as_ptr(),
                                __size: 72,
                                _of: std::marker::PhantomData,
                            },
                            258,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"results[0].is_nan() && !results[0].is_quiet_nan()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        } else {
            // Turbofan, inputs as f32.
            <SmallVector<Float32, 5>>::push_back(
                results,
                Self::get_un_op_result_float_representation_constant_inputs(
                    this,
                    test_execution_tier::TURBOFAN,
                    opcode,
                    input,
                ),
            );
            <SmallVector<Float32, 5>>::push_back(
                results,
                Self::get_un_op_result_float_representation_one_param_input(
                    this,
                    test_execution_tier::TURBOFAN,
                    opcode,
                    input,
                ),
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(all_results_equal(
                        vector_of::<SmallVector<Float32, 5>, Float32>(results).to_float32_vector()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    let mut t_2 = rt::room!(FormatSpecTemplate_2<262148, 524288>);
                    rt::temp!(t_3, basic_string<i8>);
                    let mut t_4 = rt::room!(PrintIteratorRange<*mut Float32>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_2::<*const PrintIteratorRange<*mut Float32>, *mut Float32>(
                        Message::shl_i8_array::<42>(
                            Message::shl_string(t.live(), {
                                str_format_str::<524288, Float32>(
                                    t_3.p(),
                                    {
                                        t_2 = FormatSpecTemplate_2::<262148, 524288>::new(
                                            c"Operation %s on input %v\n".as_ptr(),
                                        );
                                        &raw const t_2
                                    },
                                    WasmOpcodes::opcode_name(opcode),
                                    &raw const input,
                                );
                                t_3.live()
                            }),
                            rt::literal(b"Different results for different configs: \0"),
                        ),
                        {
                            t_4 = print_collection::<Vector<Float32>, *mut Float32, Vector<Float32>>(vector_of::<
                                SmallVector<Float32, 5>,
                                Float32,
                            >(
                                results
                            ));
                            &raw const t_4
                        },
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_6.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        267,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::assign(t_6.live(), a);
                }
                return;
            }
        }
    }
}

#[inline]
pub unsafe fn arbitrary_float32(ret: *mut Domain<Float32>) {
    // Mapping function.
    // Inverse mapping function, for mapping back initial seeds.
    // Input to the mapping function.
    *ret = {
        rt::temp!(t, ArbitraryImpl<u32>);
        rt::temp!(t_2, ReversibleMapImplArbitraryFloat32Closure);
        reversible_map_arbitrary_float32_closure(
            t_2.p(),
            ArbitraryFloat32Closure { _empty: 0 },
            ArbitraryFloat32Closure_2 { _empty: 0 },
            {
                arbitrary::<u32>(t.p());
                t.live()
            },
        );
        Domain::<Float32>::new::<DomainBaseArbitraryFloat32Closure, ReversibleMapImplArbitraryFloat32Closure>(
            t_2.live() as *mut DomainBaseArbitraryFloat32Closure,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFloat32Closure {
    pub _empty: u8,
}

impl ArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn call(this: *const Self, bits: u32) -> Float32 { Float32::from_bits(bits) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFloat32Closure_2 {
    pub _empty: u8,
}

impl ArbitraryFloat32Closure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, f: Float32) -> OptionalU32Tuple {
        OptionalU32Tuple::from_v_move(tuple::<u32>::from_u_2(f.get_bits()))
    }
}

impl regexp_fuzzer::Call<u32, Float32> for ArbitraryFloat32Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, bits: u32) -> Float32 { ArbitraryFloat32Closure::call(this, bits) }
}

impl
    maglev_graph_builder::Call<
        *const ArbitraryFloat32Closure_2,
        Float32,
        OptionalU32Tuple,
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
    > for ArbitraryFloat32Closure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, f: Float32) -> OptionalU32Tuple { ArbitraryFloat32Closure_2::call(this, f) }
}

pub static BIN_OPS: rt::Const<array<WasmOpcode, 7>> = rt::Const::new(array::<WasmOpcode, 7> {
    __elems: [EXPR_F32_ADD, EXPR_F32_SUB, EXPR_F32_MUL, EXPR_F32_DIV, EXPR_F32_MIN, EXPR_F32_MAX, EXPR_F32_COPY_SIGN],
});

pub static BIN_OP_SEEDS: rt::Const<[TupleFloat32_2; 10]> = rt::Const::new([
    TupleFloat32_2 {
        __base: TupleImplFloat32_2 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7fc00000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0x7fc00000 } },
        },
    },
    TupleFloat32_2 {
        __base: TupleImplFloat32_2 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7fc00000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0xffc00000 } },
        },
    },
    TupleFloat32_2 {
        __base: TupleImplFloat32_2 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7f800000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0xff800000 } },
        },
    },
    TupleFloat32_2 {
        __base: TupleImplFloat32_2 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_SUB },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7f800000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0x7f800000 } },
        },
    },
    TupleFloat32_2 {
        __base: TupleImplFloat32_2 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_MUL },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0x7f800000 } },
        },
    },
    TupleFloat32_2 {
        __base: TupleImplFloat32_2 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_DIV },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 2147483648 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0 } },
        },
    },
    TupleFloat32_2 {
        __base: TupleImplFloat32_2 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_DIV },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0xffc00000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 2147483648 } },
        },
    },
    TupleFloat32_2 {
        __base: TupleImplFloat32_2 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_DIV },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0xff800000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0x7f800000 } },
        },
    },
    TupleFloat32_2 {
        __base: TupleImplFloat32_2 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_MIN },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7fc00000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0xffc00000 } },
        },
    },
    TupleFloat32_2 {
        __base: TupleImplFloat32_2 {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_COPY_SIGN },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 4288115981 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 167790889 } },
        },
    },
]);

pub static UN_OPS: rt::Const<array<WasmOpcode, 7>> = rt::Const::new(array::<WasmOpcode, 7> {
    __elems: [
        EXPR_F32_ABS,
        EXPR_F32_NEG,
        EXPR_F32_CEIL,
        EXPR_F32_FLOOR,
        EXPR_F32_TRUNC,
        EXPR_F32_NEAREST_INT,
        EXPR_F32_SQRT,
    ],
});

pub static UN_OP_SEEDS: rt::Const<[tuple_2<WasmOpcode, Float32>; 2]> = rt::Const::new([
    tuple_2::<WasmOpcode, Float32> {
        __base: __tuple_impl::<WasmOpcode, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_SQRT },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7fc00000 } },
        },
    },
    tuple_2::<WasmOpcode, Float32> {
        __base: __tuple_impl::<WasmOpcode, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_NEG },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 2143223486 } },
        },
    },
]);

pub static FUZZTEST_REG_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_TEST_BIN_OP: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_float32_cross_compiler_determinism_test_test_bin_op() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_3, RegistrationWasmOpcodeDefaultRegistrationBaseFloat32);
        rt::temp!(t_6, ElementOfImplWasmOpcode);
        rt::temp!(t_7, Domain<Float32>);
        rt::temp!(t_8, Domain<Float32>);
        rt::temp!(t_2, RegistrationWasmOpcodeRegistrationWithDomainsBaseFloat32);
        rt::temp!(t_9, RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseFloat32);
        *RegistrationToken::assign_2::<
            Float32CrossCompilerDeterminismTest,
            RegistrationWithSeedsBase<RegistrationWithDomainsBaseFloat32>,
            TupleFloat32_2,
            unsafe fn(*mut TypedDomainConceptVtable<TupleFloat32_2>, BitGenRef) -> TupleFloat32_2,
            unsafe fn(*const TypedDomainConceptVtable<TupleFloat32_2>, *const CopyableAny) -> TupleFloat32_2,
            AggregateOfImplWasmOpcode,
            (),
            (),
            (),
            (),
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationWasmOpcodeRegistrationWithDomainsBaseFloat32::with_seeds::<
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
                AggregateOfImplWasmOpcode,
                0,
            >(
                t_9.p(),
                {
                    RegistrationWasmOpcodeDefaultRegistrationBaseFloat32::with_domains_move_domain::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplCorpusType,
                        unsafe fn(*mut TypedDomainConceptVtable<TupleFloat32_2>, BitGenRef) -> TupleFloat32_2,
                        unsafe fn(
                            *const TypedDomainConceptVtable<TupleFloat32_2>,
                            *const CopyableAny,
                        ) -> TupleFloat32_2,
                    >(
                        t_2.p(),
                        {
                            get_registration_with_fixture::<
                                Float32CrossCompilerDeterminismTest,
                                DefaultRegistrationBaseFloat32,
                            >(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"Float32CrossCompilerDeterminismTest".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_4.p(),
                                        c"TestBinOp".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_5.p(),
                                        c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                            .as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                                336,
                                rt::MemberFn::new(
                                    Float32CrossCompilerDeterminismTest::test_bin_op_plain
                                        as unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32, u32),
                                ),
                            );
                            t_3.live()
                        },
                        {
                            element_of_array::<ElementOfImplWasmOpcode, 7>(t_6.p(), *BIN_OPS.p());
                            t_6.live()
                        },
                        {
                            arbitrary_float32(t_7.p());
                            t_7.live()
                        },
                        {
                            arbitrary_float32(t_8.p());
                            t_8.live()
                        },
                    );
                    t_2.live()
                },
                <Span<TupleFloat32_2>>::from_wasm_opcode::<10>(BIN_OP_SEEDS.p()),
            );
            t_9.live()
        })
    };
}

pub static FUZZTEST_REG_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_TEST_UN_OP: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_float32_cross_compiler_determinism_test_test_un_op() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_3, RegistrationWasmOpcodeDefaultRegistrationBase);
        rt::temp!(t_6, ElementOfImplWasmOpcode);
        rt::temp!(t_7, Domain<Float32>);
        rt::temp!(t_2, RegistrationWasmOpcodeRegistrationWithDomainsBase);
        rt::temp!(t_8, RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBase);
        *RegistrationToken::assign_2::<
            Float32CrossCompilerDeterminismTest,
            RegistrationWithSeedsBaseWasmOpcode,
            tuple_2<WasmOpcode, Float32>,
            unsafe fn(*mut TypedDomainConceptFloat32, BitGenRef) -> tuple_2<WasmOpcode, Float32>,
            unsafe fn(*const TypedDomainConceptFloat32, *const CopyableAny) -> tuple_2<WasmOpcode, Float32>,
            AggregateOfImplWasmOpcodeWasmOpcode,
            (),
            (),
            (),
            (),
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationWasmOpcodeRegistrationWithDomainsBase::with_seeds::<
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
                AggregateOfImplWasmOpcodeWasmOpcode,
                0,
            >(
                t_8.p(),
                {
                    RegistrationWasmOpcodeDefaultRegistrationBase::with_domains_move_float32(
                        t_2.p(),
                        {
                            get_registration_with_fixture::<
                                Float32CrossCompilerDeterminismTest,
                                DefaultRegistrationBase_4<WasmOpcode, Float32>,
                            >(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"Float32CrossCompilerDeterminismTest".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_4.p(),
                                        c"TestUnOp".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_5.p(),
                                        c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                            .as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                                346,
                                rt::MemberFn::new(
                                    Float32CrossCompilerDeterminismTest::test_un_op_plain
                                        as unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32),
                                ),
                            );
                            t_3.live()
                        },
                        {
                            element_of_array::<ElementOfImplWasmOpcode, 7>(t_6.p(), *UN_OPS.p());
                            t_6.live()
                        },
                        {
                            arbitrary_float32(t_7.p());
                            t_7.live()
                        },
                    );
                    t_2.live()
                },
                SpanWasmOpcode::from_wasm_opcode::<2>(UN_OP_SEEDS.p()),
            );
            t_8.live()
        })
    };
}
