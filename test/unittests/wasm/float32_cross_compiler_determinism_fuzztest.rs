// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc

use crate::lib::memory;
use crate::lib::absl::strings::internal::str_format::bind::{FormatSpecTemplate2, FormatSpecTemplate3};
use crate::lib::absl::strings::str_format::format_conversion_char_set;
use crate::lib::absl::types::span::Span;
use crate::lib::array::{array, array_0, to_array_2, to_array_5, to_array_6};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{Delete, allocator};
use crate::lib::optional::OptionalU32Tuple;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{__tuple_impl, __tuple_impl_3, __tuple_leaf, tuple, tuple_1_5};
use crate::lib::type_traits::CallWithTest;
use crate::src::base::macros::bit_cast;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, Vector, vector_of};
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_5};
use crate::src::execution::isolate::Isolate;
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
    CommonWasmRunner, CommonWasmRunner0, CommonWasmRunner2, ManuallyImportedJSFunction, TestExecutionTier,
    WasmRunnerBase, test_execution_tier,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::str_format::str_format_str;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::strings::str_format::str_format_float32;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::algorithm::all_of_float32;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::TupleWasmOpcode;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::small_vector::INLINE_SIZE_9;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::domain_core::reversible_map_arbitrary_float32_closure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::TestWithNativeContext;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::domain_core::{arbitrary, element_of_array};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplFloat32, AggregateOfImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::ReversibleMapImplArbitraryFloat32Closure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase, DefaultRegistrationBase2, Registration, RegistrationWasmOpcodeDefaultRegistrationBase,
    RegistrationWasmOpcodeDefaultRegistrationBaseFloat32, RegistrationWasmOpcodeRegistrationWithDomainsBase,
    RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32, RegistrationWithDomainsBase, RegistrationWithSeedsBase,
    RegistrationWithSeedsBaseWasmOpcode, get_registration_with_fixture,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use rt::offset_of;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest {
    pub base_fixture: TestWithNativeContext,
    pub base_instantiation_type: PerFuzzTestFixture,
}

#[cfg(feature = "unittests")]
impl Float32CrossCompilerDeterminismTest {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const Float32CrossCompilerDeterminismTestVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<TestWithNativeContext>::destroy_base(
            this as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
            vtt.add(1),
        );
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Float32CrossCompilerDeterminismTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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

#[cfg(feature = "unittests")]
pub static TO_F32: rt::Const<array<u8, 1>> =
    rt::Const::new(array::<u8, 1> { __elems: [EXPR_F32_REINTERPRET_I32 as u8] });

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static FLOAT_REPRESENTATION_TO_F32: rt::Const<array_0<u8, 1>> = rt::Const::new(rt::zeroed());

#[cfg(feature = "unittests")]
pub static FLOAT_REPRESENTATION_FROM_F32: rt::Const<array_0<u8, 1>> = rt::Const::new(rt::zeroed());

impl Float32CrossCompilerDeterminismTestFloatRepresentation {
    #[cfg(feature = "unittests")]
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
    pub unsafe fn call<Args0: Copy>(runner: *mut CommonWasmRunner0<Args0>, p2: Args0, p3: Args0) -> Args0
    where
        CommonWasmRunner0<Args0>: Call<Args0>,
    {
        <CommonWasmRunner0<Args0> as Call<Args0>>::call(runner)
    }

    #[inline]
    pub unsafe fn call_common_wasm_runner_ref<Args0: Copy>(runner: *mut CommonWasmRunner0<Args0>, p2: Args0) -> Args0
    where
        CommonWasmRunner0<Args0>: Call<Args0>,
    {
        <CommonWasmRunner0<Args0> as Call<Args0>>::call(runner)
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
    pub unsafe fn call<T: Copy>(runner: *mut CommonWasmRunner<T, T>, lhs: T, rhs: T) -> T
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
    pub unsafe fn call<T: Copy>(runner: *mut CommonWasmRunner2<T, T, T>, lhs: T, rhs: T) -> T
    where
        CommonWasmRunner2<T, T, T>: CallWith2P<T, T>,
    {
        <CommonWasmRunner2<T, T, T> as CallWith2P<T, T>>::call(runner, lhs, rhs)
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

#[cfg(feature = "unittests")]
impl Float32CrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<TestWithNativeContext>::construct_base(
            this as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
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
    pub unsafe fn get_bin_op_result<T: Copy, const N: usize, Config: Copy, const M: usize>(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32
    where
        T: rt::Destroy + Construct,
        Config: GetParam<N, 0> + GetParam<M, 1> + CallWithRunner<T, f32>,
    {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            T,
            runner = <T as Construct>::construct(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct::<{ INLINE_SIZE_16 }>());
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, N>, array<u8, N>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            &<Config as GetParam<N, 0>>::get_param(lhs),
        );
        <SmallVector<u8, 16>>::insert_as::<array_0<u8, 1>, array_0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            &<Config as GetParam<M, 1>>::get_param(rhs),
        );
        <SmallVector<u8, 16>>::insert_as::<array_0<u8, 1>, array_0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            *FLOAT_REPRESENTATION_TO_F32.p(),
        );
        <SmallVector<u8, 16>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 16>>::insert_as::<array_0<u8, 1>, array_0<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            *FLOAT_REPRESENTATION_FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 16>, u8>(bytecode).to_u8_vector(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(<Config as CallWithRunner<T, f32>>::call(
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
        Config: GetParam<N, 0> + GetParam<M, 1> + CallWithRunner<T, u32>,
    {
        // Instantiate the WasmRunner of the right type.
        rt::object!(
            T,
            runner = <T as Construct>::construct(
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                tier,
                std::ptr::null_mut::<ManuallyImportedJSFunction>(),
                c"main".as_ptr()
            )
        );
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct::<{ INLINE_SIZE_16 }>());
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, N>, array<u8, N>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            &<Config as GetParam<N, 0>>::get_param(lhs),
        );
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, M>, array<u8, M>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            &<Config as GetParam<M, 1>>::get_param(rhs),
        );
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            TO_F32.p(),
        );
        <SmallVector<u8, 16>>::push_back_2(bytecode, opcode as u8);
        <SmallVector<u8, 16>>::insert_as::<*const array<u8, 1>, array<u8, 1>>(
            bytecode,
            <SmallVector<u8, 16>>::end_mut(bytecode),
            FROM_F32.p(),
        );
        // Compile.
        WasmRunnerBase::build_vector(
            runner as *mut WasmRunnerBase,
            vector_of::<SmallVector<u8, 16>, u8>(bytecode).to_u8_vector(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        IntRepresentation::to_float32(<Config as CallWithRunner<T, u32>>::call(
            runner,
            IntRepresentation::from_float32(lhs),
            IntRepresentation::from_float32(rhs),
        ))
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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
                GoogleTestFixtureAdapter::<TestWithNativeContext>::set_up(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::test_body(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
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
                GoogleTestFixtureAdapter::<TestWithNativeContext>::set_up(
                    (p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter<TestWithNativeContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::tear_down(
                    (p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter<TestWithNativeContext>
                )
            },
        },
    },
));

#[cfg(feature = "unittests")]
static FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithNativeContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithNativeContext> {
            destroy: GoogleTestFixtureAdapter::<TestWithNativeContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithNativeContext>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithNativeContext>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithNativeContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-88, -88, -88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::set_up(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithNativeContext>::tear_down(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithNativeContext>,
                )
            },
        },
    },
));
#[cfg(feature = "unittests")]
pub static FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    rt::table!(FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE),
    rt::table!(FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES),
    rt::table!(FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES, 1),
    rt::table!(FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE, 1),
]);

#[cfg(feature = "unittests")]
rt::forward!(Float32CrossCompilerDeterminismTest as memory::Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(IntRepresentation as Constant<6>: constant(value: Float32) -> array<u8, 6> = Self::constant);
rt::forward!(IntRepresentation as Param: param(param_idx: i32) -> array<u8, 2> = Self::param);
#[cfg(feature = "unittests")]
rt::forward!(Float32CrossCompilerDeterminismTestFloatRepresentation as Constant<5>: constant(value: Float32) -> array<u8, 5> = Self::constant);
rt::forward!(Float32CrossCompilerDeterminismTestFloatRepresentation as Param: param(param_idx: i32) -> array<u8, 2> = Self::param);

pub trait Constant<const N: usize>: Sized {
    unsafe fn constant(value: Float32) -> array<u8, N>;
}

pub trait Call<ReturnType>: Sized {
    unsafe fn call(this: *mut Self) -> ReturnType;
}

pub trait Param: Sized {
    unsafe fn param(param_idx: i32) -> array<u8, 2>;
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

#[cfg(feature = "unittests")]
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

impl<T: Copy, ValueRepresentation: Copy> CallWithRunner<CommonWasmRunner<T, T>, T>
    for ParamAndConstantInput<ValueRepresentation, 0>
where
    CommonWasmRunner<T, T>: wasm_run_utils::Call<T, T>,
{
    #[inline(always)]
    unsafe fn call(runner: *mut CommonWasmRunner<T, T>, lhs: T, rhs: T) -> T {
        ParamAndConstantInput::<ValueRepresentation, 0>::call::<T>(runner, lhs, rhs)
    }
}

impl<T: Copy, ValueRepresentation: Copy> CallWithRunner<CommonWasmRunner<T, T>, T>
    for ParamAndConstantInput<ValueRepresentation, 1>
where
    CommonWasmRunner<T, T>: wasm_run_utils::Call<T, T>,
{
    #[inline(always)]
    unsafe fn call(runner: *mut CommonWasmRunner<T, T>, lhs: T, rhs: T) -> T {
        ParamAndConstantInput::<ValueRepresentation, 1>::call::<T>(runner, lhs, rhs)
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

pub trait CallWith2P<ParamTypes0, ReturnType>: Sized {
    unsafe fn call(this: *mut Self, p: ParamTypes0, p_2: ParamTypes0) -> ReturnType;
}

impl<T: Copy, ValueRepresentation: Copy> CallWithRunner<CommonWasmRunner2<T, T, T>, T>
    for TwoParamInputs<ValueRepresentation>
where
    CommonWasmRunner2<T, T, T>: CallWith2P<T, T>,
{
    #[inline(always)]
    unsafe fn call(runner: *mut CommonWasmRunner2<T, T, T>, lhs: T, rhs: T) -> T {
        TwoParamInputs::<ValueRepresentation>::call::<T>(runner, lhs, rhs)
    }
}

pub trait Construct: Sized {
    unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    );
}

pub trait GetParam<const N: usize, const PARAM_IDX: i32>: Sized {
    unsafe fn get_param(value: Float32) -> array<u8, N>;
}

pub trait CallWithRunner<T, U>: Sized {
    unsafe fn call(runner: *mut T, lhs: U, rhs: U) -> U;
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn all_results_equal(results: ConstVector<Float32>) -> bool {
    let first = *results.index(0);
    let equals_first = move |v: Float32| v.eq(first);
    all_of_float32(results.begin().add(1), results.end(), equals_first)
}

#[cfg(feature = "unittests")]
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
        rt::object!(SmallVector<Float32, 9>, results = <SmallVector<Float32, 9>>::construct_with_init::<{ INLINE_SIZE_9 }>(initializer_list::of(&[Self::get_bin_op_result_int_representation(this, test_execution_tier::LIFTOFF, opcode, lhs, rhs), Self::get_bin_op_result_int_representation(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs), Self::get_bin_op_result_2::<CommonWasmRunner<u32, u32>, 2, ParamAndConstantInput<IntRepresentation, 0>, 6>(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs), Self::get_bin_op_result_2::<CommonWasmRunner<u32, u32>, 6, ParamAndConstantInput<IntRepresentation, 1>, 2>(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs), Self::get_bin_op_result_2::<CommonWasmRunner2<u32, u32, u32>, 2, TwoParamInputs<IntRepresentation>, 2>(this, test_execution_tier::TURBOFAN, opcode, lhs, rhs)]), rt::zeroed!(allocator<Float32>)));
        if preserve_signalling_nan {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            Float32::is_nan(<SmallVector<Float32, 9>>::index_mut(results, 0))
                                && !Float32::is_quiet_nan(<SmallVector<Float32, 9>>::index_mut(results, 0))
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(
                                c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc",
                            ),
                            208,
                            string::to_string_view({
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
                        CommonWasmRunner2<f32, f32, f32>,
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
                    let mut t_2 = rt::room!(FormatSpecTemplate3<262148, { format_conversion_char_set::V }, { format_conversion_char_set::V }>);
                    rt::temp!(t_3, string);
                    let mut t_4 = rt::room!(PrintIteratorRange<*mut Float32>);
                    rt::temp!(t_5, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<*const PrintIteratorRange<*mut Float32>, *mut Float32>(
                        Message::shl_i8_array::<42>(
                            Message::shl_string(t.live(), {
                                str_format_float32(
                                    t_3.p(),
                                    {
                                        t_2 = FormatSpecTemplate3::<
                                            262148,
                                            { format_conversion_char_set::V },
                                            { format_conversion_char_set::V },
                                        >::new(
                                            c"Operation %s on inputs %v and %v\n".as_ptr()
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
                        string_view::of(c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"),
                        229,
                        string::to_string_view({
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
        rt::object!(SmallVector<Float32, 5>, results = <SmallVector<Float32, 5>>::construct_with_init::<{ INLINE_SIZE_5 }>(initializer_list::of(&[Self::get_un_op_result_int_representation_constant_inputs(this, test_execution_tier::LIFTOFF, opcode, input), Self::get_un_op_result_int_representation_constant_inputs(this, test_execution_tier::TURBOFAN, opcode, input), Self::get_un_op_result_int_representation_one_param_input(this, test_execution_tier::TURBOFAN, opcode, input)]), rt::zeroed!(allocator<Float32>)));
        if preserve_signalling_nan {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            Float32::is_nan(<SmallVector<Float32, 5>>::index_mut(results, 0))
                                && !Float32::is_quiet_nan(<SmallVector<Float32, 5>>::index_mut(results, 0))
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(
                                c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc",
                            ),
                            258,
                            string::to_string_view({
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
                    let mut t_2 = rt::room!(FormatSpecTemplate2<262148, { format_conversion_char_set::V }>);
                    rt::temp!(t_3, string);
                    let mut t_4 = rt::room!(PrintIteratorRange<*mut Float32>);
                    rt::temp!(t_5, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_3::<*const PrintIteratorRange<*mut Float32>, *mut Float32>(
                        Message::shl_i8_array::<42>(
                            Message::shl_string(t.live(), {
                                str_format_str::<{ format_conversion_char_set::V }, Float32>(
                                    t_3.p(),
                                    {
                                        t_2 = FormatSpecTemplate2::<262148, { format_conversion_char_set::V }>::new(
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
                        string_view::of(c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"),
                        267,
                        string::to_string_view({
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

#[cfg(feature = "unittests")]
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
        Domain::<Float32>::new::<ReversibleMapImplArbitraryFloat32Closure, tuple_1_5>(
            t_2.live() as *mut DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_5>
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
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *const Self, f: Float32) -> OptionalU32Tuple {
        OptionalU32Tuple::from_v(tuple_1_5::new(f.get_bits()))
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ArbitraryFloat32Closure as map_impl::Call<u32, Float32>: call(this: *const Self, bits: u32) -> Float32 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(ArbitraryFloat32Closure_2 as CallWithTest<*const ArbitraryFloat32Closure_2, Float32, OptionalU32Tuple, (), (), (), (), (), (), (), (), (), ()>: call(this: *const Self, f: Float32) -> OptionalU32Tuple = Self::call);

#[cfg(feature = "unittests")]
pub static BIN_OPS: rt::Const<array<WasmOpcode, 7>> = rt::Const::new(array::<WasmOpcode, 7> {
    __elems: [EXPR_F32_ADD, EXPR_F32_SUB, EXPR_F32_MUL, EXPR_F32_DIV, EXPR_F32_MIN, EXPR_F32_MAX, EXPR_F32_COPY_SIGN],
});

#[cfg(feature = "unittests")]
pub static BIN_OP_SEEDS: rt::Const<[tuple<WasmOpcode, Float32, Float32>; 10]> = rt::Const::new([
    tuple::<WasmOpcode, Float32, Float32> {
        __base: __tuple_impl_3::<WasmOpcode, Float32, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7fc00000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0x7fc00000 } },
        },
    },
    tuple::<WasmOpcode, Float32, Float32> {
        __base: __tuple_impl_3::<WasmOpcode, Float32, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7fc00000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0xffc00000 } },
        },
    },
    tuple::<WasmOpcode, Float32, Float32> {
        __base: __tuple_impl_3::<WasmOpcode, Float32, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_ADD },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7f800000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0xff800000 } },
        },
    },
    tuple::<WasmOpcode, Float32, Float32> {
        __base: __tuple_impl_3::<WasmOpcode, Float32, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_SUB },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7f800000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0x7f800000 } },
        },
    },
    tuple::<WasmOpcode, Float32, Float32> {
        __base: __tuple_impl_3::<WasmOpcode, Float32, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_MUL },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0x7f800000 } },
        },
    },
    tuple::<WasmOpcode, Float32, Float32> {
        __base: __tuple_impl_3::<WasmOpcode, Float32, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_DIV },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 2147483648 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0 } },
        },
    },
    tuple::<WasmOpcode, Float32, Float32> {
        __base: __tuple_impl_3::<WasmOpcode, Float32, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_DIV },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0xffc00000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 2147483648 } },
        },
    },
    tuple::<WasmOpcode, Float32, Float32> {
        __base: __tuple_impl_3::<WasmOpcode, Float32, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_DIV },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0xff800000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0x7f800000 } },
        },
    },
    tuple::<WasmOpcode, Float32, Float32> {
        __base: __tuple_impl_3::<WasmOpcode, Float32, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_MIN },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7fc00000 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 0xffc00000 } },
        },
    },
    tuple::<WasmOpcode, Float32, Float32> {
        __base: __tuple_impl_3::<WasmOpcode, Float32, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_COPY_SIGN },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 4288115981 } },
            base___tuple_leaf__: __tuple_leaf::<2, Float32> { __value: Float32 { bit_pattern: 167790889 } },
        },
    },
]);

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static UN_OP_SEEDS: rt::Const<[TupleWasmOpcode; 2]> = rt::Const::new([
    TupleWasmOpcode {
        __base: __tuple_impl::<WasmOpcode, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_SQRT },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 0x7fc00000 } },
        },
    },
    TupleWasmOpcode {
        __base: __tuple_impl::<WasmOpcode, Float32> {
            base___tuple_leaf: __tuple_leaf::<0, u32> { __value: EXPR_F32_NEG },
            base___tuple_leaf_: __tuple_leaf::<1, Float32> { __value: Float32 { bit_pattern: 2143223486 } },
        },
    },
]);

#[cfg(feature = "unittests")]
pub static FUZZTEST_REG_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_TEST_BIN_OP: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_fuzztest_reg_float32_cross_compiler_determinism_test_test_bin_op() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_7, string);
        rt::temp!(t_8, string);
        rt::temp!(t_3, RegistrationWasmOpcodeDefaultRegistrationBaseFloat32);
        rt::temp!(t_4, ElementOfImplWasmOpcode);
        rt::temp!(t_5, Domain<Float32>);
        rt::temp!(t_6, Domain<Float32>);
        rt::temp!(t_2, RegistrationWasmOpcodeRegistrationWithDomainsBase);
        rt::temp!(t_9, Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBaseWasmOpcode>);
        *RegistrationToken::assign_2::<
            Float32CrossCompilerDeterminismTest,
            RegistrationWithSeedsBaseWasmOpcode,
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
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationWasmOpcodeRegistrationWithDomainsBase::with_seeds::<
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
                AggregateOfImplFloat32,
                0,
            >(
                t_9.p(),
                {
                    RegistrationWasmOpcodeDefaultRegistrationBaseFloat32::with_domains_move::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplCorpusType,
                        unsafe fn(
                            *mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
                            BitGenRef,
                        ) -> tuple<WasmOpcode, Float32, Float32>,
                        unsafe fn(
                            *const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
                            *const CopyableAny,
                        ) -> tuple<WasmOpcode, Float32, Float32>,
                    >(
                        t_2.p(),
                        {
                            get_registration_with_fixture::<
                                Float32CrossCompilerDeterminismTest,
                                DefaultRegistrationBase<WasmOpcode, Float32, Float32>,
                            >(
                                t_3.p(),
                                {
                                    *t.p() = string::with_s(
                                        c"Float32CrossCompilerDeterminismTest".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                {
                                    *t_7.p() = string::with_s(c"TestBinOp".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_7.live()
                                },
                                {
                                    *t_8.p() = string::with_s(
                                        c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                            .as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_8.live()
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
                            element_of_array::<ElementOfImplWasmOpcode, 7>(t_4.p(), *BIN_OPS.p());
                            t_4.live()
                        },
                        {
                            arbitrary_float32(t_5.p());
                            t_5.live()
                        },
                        {
                            arbitrary_float32(t_6.p());
                            t_6.live()
                        },
                    );
                    t_2.live()
                },
                <Span<tuple<WasmOpcode, Float32, Float32>>>::from_wasm_opcode::<10>(BIN_OP_SEEDS.p()),
            );
            t_9.live()
        })
    };
}

#[cfg(feature = "unittests")]
pub static FUZZTEST_REG_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_TEST_UN_OP: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_fuzztest_reg_float32_cross_compiler_determinism_test_test_un_op() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_3, RegistrationWasmOpcodeDefaultRegistrationBase);
        rt::temp!(t_4, ElementOfImplWasmOpcode);
        rt::temp!(t_5, Domain<Float32>);
        rt::temp!(t_2, Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase<TupleWasmOpcode>>);
        rt::temp!(t_8, RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32);
        *RegistrationToken::assign_2::<
            Float32CrossCompilerDeterminismTest,
            RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcode>>,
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
        >(&mut RegistrationToken { _empty: 0 }, {
            Registration::<
                Float32CrossCompilerDeterminismTest,
                rt::MemberFn,
                RegistrationWithDomainsBase<TupleWasmOpcode>,
            >::with_seeds::<(), (), (), (), (), (), (), (), (), (), AggregateOfImplWasmOpcode, 0>(
                t_8.p(),
                {
                    RegistrationWasmOpcodeDefaultRegistrationBase::with_domains_move_wasm_opcode(
                        t_2.p(),
                        {
                            get_registration_with_fixture::<
                                Float32CrossCompilerDeterminismTest,
                                DefaultRegistrationBase2<WasmOpcode, Float32>,
                            >(
                                t_3.p(),
                                {
                                    *t.p() = string::with_s(
                                        c"Float32CrossCompilerDeterminismTest".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                {
                                    *t_6.p() = string::with_s(c"TestUnOp".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_6.live()
                                },
                                {
                                    *t_7.p() = string::with_s(
                                        c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                            .as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_7.live()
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
                            element_of_array::<ElementOfImplWasmOpcode, 7>(t_4.p(), *UN_OPS.p());
                            t_4.live()
                        },
                        {
                            arbitrary_float32(t_5.p());
                            t_5.live()
                        },
                    );
                    t_2.live()
                },
                <Span<TupleWasmOpcode>>::from_wasm_opcode::<2>(UN_OP_SEEDS.p()),
            );
            t_8.live()
        })
    };
}
