// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::absl::strings::internal::str_format::bind::{FormatSpecTemplate2, FormatSpecTemplate3};
use crate::lib::absl::strings::str_format::format_conversion_char_set;
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::all_of;
use crate::lib::array::{array, array_0, to_array_2, to_array_5, to_array_6};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalU32Tuple;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{__tuple_impl, __tuple_impl_3, __tuple_leaf, tuple, tuple_1_4};
use crate::src::base::macros::bit_cast;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::copies::base::small_vector::INLINE_SIZE_5;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::ostreams::{PrintIteratorRange, print_collection};
use crate::src::wasm::wasm_opcodes::{
    EXPR_F32_ABS, EXPR_F32_ADD, EXPR_F32_CEIL, EXPR_F32_CONST, EXPR_F32_COPY_SIGN, EXPR_F32_DIV, EXPR_F32_FLOOR,
    EXPR_F32_MAX, EXPR_F32_MIN, EXPR_F32_MUL, EXPR_F32_NEAREST_INT, EXPR_F32_NEG, EXPR_F32_REINTERPRET_I32,
    EXPR_F32_SQRT, EXPR_F32_SUB, EXPR_F32_TRUNC, EXPR_I32_CONST, EXPR_I32_REINTERPRET_F32, EXPR_LOCAL_GET, WasmOpcode,
    WasmOpcodes,
};
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunner0, CommonWasmRunner2, ManuallyImportedJSFunction, TestExecutionTier,
    WasmRunnerBase, test_execution_tier,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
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
use crate::lib::absl::strings::str_format::str_format;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::strings::str_format::str_format_float32;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::TupleWasmOpcode;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::small_vector::INLINE_SIZE_9;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::TestWithNativeContext;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary, element_of_array, reversible_map_arbitrary_float32_closure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplFloat32, AggregateOfImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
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
use rt::{Place as _, Ptr, Text as _};

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest {
    pub base_fixture: TestWithNativeContext,
    pub base_instantiation_type: PerFuzzTestFixture,
}

#[cfg(feature = "unittests")]
rt::derives!(Float32CrossCompilerDeterminismTest, base_fixture: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl Float32CrossCompilerDeterminismTest {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<Float32CrossCompilerDeterminismTestVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().destroy_base(vtt.add(1));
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

#[cfg(feature = "unittests")]
pub static TO_F32: rt::Const<array<u8, 1>> =
    rt::Const::new(array::<u8, 1> { __elems: [EXPR_F32_REINTERPRET_I32 as u8] });

#[cfg(feature = "unittests")]
pub static FROM_F32: rt::Const<array<u8, 1>> =
    rt::Const::new(array::<u8, 1> { __elems: [EXPR_I32_REINTERPRET_F32 as u8] });

impl IntRepresentation {
    #[inline]
    pub unsafe fn constant(value: Float32) -> array<u8, 6> {
        to_array_6(Ptr::to(&mut [
            EXPR_I32_CONST as u8,
            ((value.get_bits() & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
            (((value.get_bits() as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((value.get_bits() as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((value.get_bits() as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((value.get_bits() as i32 >> 28) & ((1 << 7) - 1)) as u8,
        ]))
    }

    #[inline]
    pub unsafe fn param(param_idx: i32) -> array<u8, 2> {
        to_array_2(Ptr::to(&mut [EXPR_LOCAL_GET as u8, param_idx as u8]))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTestFloatRepresentation {
    pub _empty: u8,
}

impl Float32CrossCompilerDeterminismTestFloatRepresentation {
    #[inline]
    pub unsafe fn from_float32(val: Float32) -> f32 { val.get_scalar() }

    #[inline]
    pub unsafe fn to_float32(val: f32) -> Float32 { Float32::from_non_signalling_float(val) }
}

#[cfg(feature = "unittests")]
pub static FLOAT_REPRESENTATION_TO_F32: rt::Const<array_0<u8, 1>> = rt::Const::new(rt::zeroed());

#[cfg(feature = "unittests")]
pub static FLOAT_REPRESENTATION_FROM_F32: rt::Const<array_0<u8, 1>> = rt::Const::new(rt::zeroed());

impl Float32CrossCompilerDeterminismTestFloatRepresentation {
    #[inline]
    pub unsafe fn constant(value: Float32) -> array<u8, 5> {
        to_array_5(Ptr::to(&mut [
            EXPR_F32_CONST as u8,
            bit_cast::<i32, _>(Ptr::to(&mut value.get_scalar())) as u8,
            (bit_cast::<u32, _>(Ptr::to(&mut value.get_scalar())) >> 8) as u8,
            (bit_cast::<u32, _>(Ptr::to(&mut value.get_scalar())) >> 16) as u8,
            (bit_cast::<u32, _>(Ptr::to(&mut value.get_scalar())) >> 24) as u8,
        ]))
    }

    #[inline]
    pub unsafe fn param(param_idx: i32) -> array<u8, 2> {
        to_array_2(Ptr::to(&mut [EXPR_LOCAL_GET as u8, param_idx as u8]))
    }
}

/// Those structs allow to reuse the same test logic for passing or embedding
/// values differently (constants or parameters or mixed).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantInputs<ValueRepresentation> {
    pub _empty: u8,
    pub _of: PhantomData<ValueRepresentation>,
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
    pub unsafe fn call<Args0: Copy>(runner: Ptr<CommonWasmRunner0<Args0>>, p2: Args0, p3: Args0) -> Args0
    where
        CommonWasmRunner0<Args0>: Call<Args0>,
    {
        <CommonWasmRunner0<Args0> as Call<Args0>>::call(&runner)
    }

    #[inline]
    pub unsafe fn call_common_wasm_runner_ref<Args0: Copy>(runner: Ptr<CommonWasmRunner0<Args0>>, p2: Args0) -> Args0
    where
        CommonWasmRunner0<Args0>: Call<Args0>,
    {
        <CommonWasmRunner0<Args0> as Call<Args0>>::call(&runner)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamAndConstantInput<ValueRepresentation, const INDEX_OF_PARAM: i32> {
    pub _empty: u8,
    pub _of: PhantomData<ValueRepresentation>,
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
    pub unsafe fn call<T: Copy>(runner: Ptr<CommonWasmRunner<T, T>>, lhs: T, rhs: T) -> T
    where
        CommonWasmRunner<T, T>: CallWithF64<T, T>,
    {
        <CommonWasmRunner<T, T> as CallWithF64<T, T>>::call(&runner, lhs)
    }
}

impl<ValueRepresentation: Copy> ParamAndConstantInput<ValueRepresentation, 1> {
    #[inline]
    pub unsafe fn call<T: Copy>(runner: Ptr<CommonWasmRunner<T, T>>, lhs: T, rhs: T) -> T
    where
        CommonWasmRunner<T, T>: CallWithF64<T, T>,
    {
        <CommonWasmRunner<T, T> as CallWithF64<T, T>>::call(&runner, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TwoParamInputs<ValueRepresentation> {
    pub _empty: u8,
    pub _of: PhantomData<ValueRepresentation>,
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
    pub unsafe fn call<T: Copy>(runner: Ptr<CommonWasmRunner2<T, T, T>>, lhs: T, rhs: T) -> T
    where
        CommonWasmRunner2<T, T, T>: CallWith2Values<T, T>,
    {
        <CommonWasmRunner2<T, T, T> as CallWith2Values<T, T>>::call(&runner, lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneParamInput<ValueRepresentation> {
    pub _empty: u8,
    pub _of: PhantomData<ValueRepresentation>,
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
    pub unsafe fn call<T: Copy>(runner: Ptr<CommonWasmRunner<T, T>>, input: T) -> T
    where
        CommonWasmRunner<T, T>: CallWithF64<T, T>,
    {
        <CommonWasmRunner<T, T> as CallWithF64<T, T>>::call(&runner, input)
    }
}

#[cfg(feature = "unittests")]
impl Float32CrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().m() =
            PerFuzzTestFixture::new();
        self.construct_base(FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().construct_base(vtt.add(1));
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
    }

    pub unsafe fn test_bin_op_plain(p0: *mut Self, p1: WasmOpcode, p2: u32, p3: u32) {
        (*p0).test_bin_op(p1, rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn test_un_op_plain(p0: *mut Self, p1: WasmOpcode, p2: u32) { (*p0).test_un_op(p1, rt::same_bytes(p2)) }

    #[inline]
    pub unsafe fn get_bin_op_result<Config: Copy, T: Copy, const N: usize, const M: usize>(
        &self,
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
        rt::object!(T, runner = <T as Construct>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct());
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <Config as GetParam<N, 0>>::get_param(lhs)),
        );
        bytecode.insert_as(bytecode.end_mut(), *FLOAT_REPRESENTATION_TO_F32.p());
        bytecode.insert_as::<_, Ptr<array<u8, M>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <Config as GetParam<M, 1>>::get_param(rhs)),
        );
        bytecode.insert_as(bytecode.end_mut(), *FLOAT_REPRESENTATION_TO_F32.p());
        bytecode.push_back(opcode as u8);
        bytecode.insert_as(bytecode.end_mut(), *FLOAT_REPRESENTATION_FROM_F32.p());
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.cast::<WasmRunnerBase>().build_vector(vector_of::<_, u8, SmallVector<u8, 16>>(bytecode).to_vector());
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTestFloatRepresentation::to_float32(<Config as CallWithRunner<T, f32>>::call(
            runner,
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(lhs),
            Float32CrossCompilerDeterminismTestFloatRepresentation::from_float32(rhs),
        ))
    }

    #[inline]
    pub unsafe fn get_bin_op_result_2<Config: Copy, T: Copy, const N: usize, const M: usize>(
        &self,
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
        rt::object!(T, runner = <T as Construct>::construct(self.isolate(), tier, Ptr::null(), c"main".p()));
        // Build the bytecode.
        rt::object!(SmallVector<u8, 16>, bytecode = <SmallVector<u8, 16>>::construct());
        bytecode.insert_as::<_, Ptr<array<u8, N>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <Config as GetParam<N, 0>>::get_param(lhs)),
        );
        bytecode.insert_as::<_, Ptr<array<u8, 1>>, _>(bytecode.end_mut(), TO_F32.p());
        bytecode.insert_as::<_, Ptr<array<u8, M>>, _>(
            bytecode.end_mut(),
            Ptr::to(&mut <Config as GetParam<M, 1>>::get_param(rhs)),
        );
        bytecode.insert_as::<_, Ptr<array<u8, 1>>, _>(bytecode.end_mut(), TO_F32.p());
        bytecode.push_back(opcode as u8);
        bytecode.insert_as::<_, Ptr<array<u8, 1>>, _>(bytecode.end_mut(), FROM_F32.p());
        // Compile.
        // DCHECK_GE(kMaxBytecodeSize, bytecode.size());
        runner.cast::<WasmRunnerBase>().build_vector(vector_of::<_, u8, SmallVector<u8, 16>>(bytecode).to_vector());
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
        type_info: ptr::null(),
        slots: Float32CrossCompilerDeterminismTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithNativeContext>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithNativeContext>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithNativeContext>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type) as isize),
            -(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type) as isize),
            -(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type))
                    .cast::<Float32CrossCompilerDeterminismTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type))
                    .cast::<Float32CrossCompilerDeterminismTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(Float32CrossCompilerDeterminismTest, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(88).cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(88).cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().tear_down()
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
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithNativeContext> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [-88, -88, -88],
        offset_to_top: -88,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GoogleTestFixtureAdapter<TestWithNativeContext>, base_instantiation_type))
                    .cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>()
                    .tear_down()
            },
        },
    },
));
#[cfg(feature = "unittests")]
pub static FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE)),
    Ptr::new(rt::table!(FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES)),
    Ptr::new(rt::table!(FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTT_TABLES, 1)),
    Ptr::new(rt::table!(FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE, 1)),
]);

rt::forward!(IntRepresentation as Constant<6>: constant(value: Float32) -> array<u8, 6> = Self::constant);
rt::forward!(IntRepresentation as Param: param(param_idx: i32) -> array<u8, 2> = Self::param);
rt::forward!(Float32CrossCompilerDeterminismTestFloatRepresentation as Constant<5>: constant(value: Float32) -> array<u8, 5> = Self::constant);
rt::forward!(Float32CrossCompilerDeterminismTestFloatRepresentation as Param: param(param_idx: i32) -> array<u8, 2> = Self::param);

pub trait Constant<const N: usize>: Sized {
    unsafe fn constant(value: Float32) -> array<u8, N>;
}

pub trait Call<ReturnType>: Sized {
    unsafe fn call(&self) -> ReturnType;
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

pub trait CallWithF64<ParamTypes0, ReturnType>: Sized {
    unsafe fn call(&self, p: ParamTypes0) -> ReturnType;
}

impl<T: Copy, ValueRepresentation: Copy> CallWithRunner<CommonWasmRunner<T, T>, T>
    for ParamAndConstantInput<ValueRepresentation, 0>
where
    CommonWasmRunner<T, T>: CallWithF64<T, T>,
{
    #[inline(always)]
    unsafe fn call(runner: Ptr<CommonWasmRunner<T, T>>, lhs: T, rhs: T) -> T {
        ParamAndConstantInput::<ValueRepresentation, 0>::call::<T>(runner, lhs, rhs)
    }
}

impl<T: Copy, ValueRepresentation: Copy> CallWithRunner<CommonWasmRunner<T, T>, T>
    for ParamAndConstantInput<ValueRepresentation, 1>
where
    CommonWasmRunner<T, T>: CallWithF64<T, T>,
{
    #[inline(always)]
    unsafe fn call(runner: Ptr<CommonWasmRunner<T, T>>, lhs: T, rhs: T) -> T {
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

pub trait CallWith2Values<ParamTypes0, ReturnType>: Sized {
    unsafe fn call(&self, p: ParamTypes0, p_2: ParamTypes0) -> ReturnType;
}

impl<T: Copy, ValueRepresentation: Copy> CallWithRunner<CommonWasmRunner2<T, T, T>, T>
    for TwoParamInputs<ValueRepresentation>
where
    CommonWasmRunner2<T, T, T>: CallWith2Values<T, T>,
{
    #[inline(always)]
    unsafe fn call(runner: Ptr<CommonWasmRunner2<T, T, T>>, lhs: T, rhs: T) -> T {
        TwoParamInputs::<ValueRepresentation>::call::<T>(runner, lhs, rhs)
    }
}

pub trait Construct: Sized {
    unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        execution_tier: TestExecutionTier,
        maybe_import: Ptr<ManuallyImportedJSFunction>,
        main_fn_name: Ptr<i8>,
    );
}

pub trait GetParam<const N: usize, const PARAM_IDX: i32>: Sized {
    unsafe fn get_param(value: Float32) -> array<u8, N>;
}

pub trait CallWithRunner<T, U>: Sized {
    unsafe fn call(runner: Ptr<T>, lhs: U, rhs: U) -> U;
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn all_results_equal(results: Vector<Float32>) -> bool {
    // DCHECK(!results.empty());
    let first = *results.index(0);
    let equals_first = move |v: Float32| v.eq(first);
    all_of(results.begin().add(1), results.end(), equals_first)
}

#[cfg(feature = "unittests")]
impl Float32CrossCompilerDeterminismTest {
    pub unsafe fn test_bin_op(&self, opcode: WasmOpcode, lhs: Float32, rhs: Float32) {
        // For some binops, the bit pattern of one of the inputs is preserved,
        // including the signalling bit.
        // Those tests cannot run in the configurations that pass the input as
        // floating point numbers.
        let preserve_signalling_nan = lhs.is_nan() && !lhs.is_quiet_nan() && opcode == EXPR_F32_COPY_SIGN;
        let has_signalling_nan_and_nan_inputs =
            lhs.is_nan() && rhs.is_nan() && (!lhs.is_quiet_nan() || !rhs.is_quiet_nan());
        // Remember all values from all configurations.
        // Liftoff does not special-handle float32 constants, so we only test this
        // one Liftoff mode.
        // Turbofan, inputs as i32.
        rt::object!(SmallVector<Float32, 9>, results = <SmallVector<Float32, 9>>::construct_with_init::<{ INLINE_SIZE_9 }>(initializer_list::of(&[self.get_bin_op_result_int_representation(test_execution_tier::LIFTOFF, opcode, lhs, rhs), self.get_bin_op_result_int_representation(test_execution_tier::TURBOFAN, opcode, lhs, rhs), self.get_bin_op_result_2::<ParamAndConstantInput<IntRepresentation, 0>, _, 2, _>(test_execution_tier::TURBOFAN, opcode, lhs, rhs), self.get_bin_op_result_2::<ParamAndConstantInput<IntRepresentation, 1>, _, _, 2>(test_execution_tier::TURBOFAN, opcode, lhs, rhs), self.get_bin_op_result_2::<TwoParamInputs<IntRepresentation>, _, _, _>(test_execution_tier::TURBOFAN, opcode, lhs, rhs)]), rt::zeroed!(allocator<Float32>)));
        if preserve_signalling_nan {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        results.index_mut(0).is_nan() && !results.index_mut(0).is_quiet_nan()
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    let a =
                        string_view::of(c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"results[0].is_nan() && !results[0].is_quiet_nan()".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::FatalFailure,
                            a,
                            208,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
                return;
            }
        } else {
            // Turbofan, inputs as f32.
            results.push_back(self.get_bin_op_result_float_representation(
                test_execution_tier::TURBOFAN,
                opcode,
                lhs,
                rhs,
            ));
            // Combining NaN and SNaN or having both inputs as SNaN could have
            // different results when passed as f32. JSToWasmWrapper currently uses
            // WasmTaggedToFloat32 to pass FP parameters which may turn SNaN params to
            // QNaN which may change the final result.
            if !has_signalling_nan_and_nan_inputs {
                results.push_back(self.get_bin_op_result::<ParamAndConstantInput<Float32CrossCompilerDeterminismTestFloatRepresentation, 0>, _, 2, _>(test_execution_tier::TURBOFAN, opcode, lhs, rhs));
                results.push_back(self.get_bin_op_result::<ParamAndConstantInput<Float32CrossCompilerDeterminismTestFloatRepresentation, 1>, _, _, 2>(test_execution_tier::TURBOFAN, opcode, lhs, rhs));
                results.push_back(self.get_bin_op_result::<TwoParamInputs<Float32CrossCompilerDeterminismTestFloatRepresentation>, _, _, _>(test_execution_tier::TURBOFAN, opcode, lhs, rhs));
            }
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(all_results_equal(
                    vector_of::<_, Float32, SmallVector<Float32, 9>>(results).to_vector()
                )),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::temp!(t, Message);
            let mut t_2 = rt::room!(FormatSpecTemplate3<262148, { format_conversion_char_set::V }, { format_conversion_char_set::V }>);
            rt::temp!(t_3, string);
            let mut t_4 = rt::room!(PrintIteratorRange<Ptr<Float32>>);
            t.p().construct();
            let a = t
                .live()
                .shl_string({
                    t_2 = FormatSpecTemplate3::<
                        262148,
                        { format_conversion_char_set::V },
                        { format_conversion_char_set::V },
                    >::new(c"Operation %s on inputs %v and %v\n".p());
                    str_format_float32(t_3.p(), t_2.p(), WasmOpcodes::opcode_name(opcode), lhs.p(), rhs.p());
                    t_3.live()
                })
                .shl_i8_array::<42>(Ptr::new(rt::literal(b"Different results for different configs: \0")))
                .shl_3::<Ptr<PrintIteratorRange<Ptr<Float32>>>, _>({
                    t_4 = print_collection(vector_of::<_, Float32, SmallVector<Float32, 9>>(results));
                    t_4.p()
                });
            let a_2 = string_view::of(c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc");
            rt::object!(
                string,
                t_5 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"AllResultsEqual(base::VectorOf(results))".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_6 = AssertHelper::construct_string_view(
                    TestPartResultType::FatalFailure,
                    a_2,
                    229,
                    t_5.to_basic_string_view()
                )
            );
            t_6.assign(a);
        }
    }

    pub unsafe fn test_un_op(&self, opcode: WasmOpcode, input: Float32) {
        // Some unops (neg and abs) do preserve the bit pattern, including the
        // signalling bit.
        // Those tests cannot run in the configurations that pass the input as
        // floating point numbers.
        let preserve_signalling_nan =
            input.is_nan() && !input.is_quiet_nan() && (opcode == EXPR_F32_NEG || opcode == EXPR_F32_ABS);
        // Liftoff does not special-handle float32 constants, so we only test this
        // one Liftoff mode.
        // Turbofan, inputs as i32.
        rt::object!(SmallVector<Float32, 5>, results = <SmallVector<Float32, 5>>::construct_with_init::<{ INLINE_SIZE_5 }>(initializer_list::of(&[self.get_un_op_result_int_representation_constant_inputs(test_execution_tier::LIFTOFF, opcode, input), self.get_un_op_result_int_representation_constant_inputs(test_execution_tier::TURBOFAN, opcode, input), self.get_un_op_result_int_representation_one_param_input(test_execution_tier::TURBOFAN, opcode, input)]), rt::zeroed!(allocator<Float32>)));
        if preserve_signalling_nan {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        results.index_mut(0).is_nan() && !results.index_mut(0).is_quiet_nan()
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    let a =
                        string_view::of(c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"results[0].is_nan() && !results[0].is_quiet_nan()".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::FatalFailure,
                            a,
                            258,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
                return;
            }
        } else {
            // Turbofan, inputs as f32.
            results.push_back(self.get_un_op_result_float_representation_constant_inputs(
                test_execution_tier::TURBOFAN,
                opcode,
                input,
            ));
            results.push_back(self.get_un_op_result_float_representation_one_param_input(
                test_execution_tier::TURBOFAN,
                opcode,
                input,
            ));
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(all_results_equal(
                    vector_of::<_, Float32, SmallVector<Float32, 5>>(results).to_vector()
                )),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::temp!(t, Message);
            let mut t_2 = rt::room!(FormatSpecTemplate2<262148, { format_conversion_char_set::V }>);
            rt::temp!(t_3, string);
            let mut t_4 = rt::room!(PrintIteratorRange<Ptr<Float32>>);
            t.p().construct();
            let a = t
                .live()
                .shl_string({
                    t_2 = FormatSpecTemplate2::<262148, { format_conversion_char_set::V }>::new(
                        c"Operation %s on input %v\n".p(),
                    );
                    str_format(t_3.p(), t_2.p(), WasmOpcodes::opcode_name(opcode), input.p());
                    t_3.live()
                })
                .shl_i8_array::<42>(Ptr::new(rt::literal(b"Different results for different configs: \0")))
                .shl_3::<Ptr<PrintIteratorRange<Ptr<Float32>>>, _>({
                    t_4 = print_collection(vector_of::<_, Float32, SmallVector<Float32, 5>>(results));
                    t_4.p()
                });
            let a_2 = string_view::of(c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc");
            rt::object!(
                string,
                t_5 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"AllResultsEqual(base::VectorOf(results))".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_6 = AssertHelper::construct_string_view(
                    TestPartResultType::FatalFailure,
                    a_2,
                    267,
                    t_5.to_basic_string_view()
                )
            );
            t_6.assign(a);
        }
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn arbitrary_float32(ret: Ptr<Domain<Float32>>) {
    // Mapping function.
    // Inverse mapping function, for mapping back initial seeds.
    // Input to the mapping function.
    *ret.m() = {
        let a = ArbitraryFloat32Closure { _empty: 0 };
        let a_2 = ArbitraryFloat32Closure_2 { _empty: 0 };
        rt::object!(ArbitraryImpl<u32>, t = arbitrary::<u32>());
        rt::object!(
            ReversibleMapImplArbitraryFloat32Closure,
            t_2 = reversible_map_arbitrary_float32_closure(a, a_2, t)
        );
        Domain::<Float32>::new::<ReversibleMapImplArbitraryFloat32Closure, tuple_1_4>(t_2.cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFloat32Closure {
    pub _empty: u8,
}

impl ArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn call(&self, bits: u32) -> Float32 { Float32::from_bits(bits) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFloat32Closure_2 {
    pub _empty: u8,
}

impl ArbitraryFloat32Closure_2 {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, f: Float32) -> OptionalU32Tuple {
        OptionalU32Tuple::from_value(tuple_1_4::new(f.get_bits()))
    }
}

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
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_2::<RegistrationWithSeedsBaseWasmOpcode, Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>, ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, ElementOfImplCorpusType, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>, BitGenRef) -> tuple<WasmOpcode, Float32, Float32>, unsafe fn(*const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>, *const CopyableAny) -> tuple<WasmOpcode, Float32, Float32>, _, _>({
            *t.p().m() = string::with_value(c"Float32CrossCompilerDeterminismTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_7.p().m() = string::with_value(c"TestBinOp".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_7.live();
            *t_8.p().m() = string::with_value(c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<Float32CrossCompilerDeterminismTest, DefaultRegistrationBase<WasmOpcode, Float32, Float32>>(t_3.p(), a, a_2, t_8.live(), 336, rt::MemberFn::new(Float32CrossCompilerDeterminismTest::test_bin_op_plain as unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32, u32)));
            t_3.live().with_domains_move(t_2.p(), {
                element_of_array(t_4.p(), *BIN_OPS.p());
                t_4.live()
            }, {
                arbitrary_float32(t_5.p());
                t_5.live()
            }, {
                arbitrary_float32(t_6.p());
                t_6.live()
            });
            t_2.live().with_seeds::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, ElementOfImplCorpusType, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>, BitGenRef) -> tuple<WasmOpcode, Float32, Float32>, unsafe fn(*const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>, *const CopyableAny) -> tuple<WasmOpcode, Float32, Float32>, (), (), AggregateOfImplFloat32, 0>(t_9.p(), Span::<tuple<WasmOpcode, Float32, Float32>>::from_wasm_opcode::<10>(BIN_OP_SEEDS.p()));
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
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_2::<RegistrationWithSeedsBase<
            RegistrationWithDomainsBase<TupleWasmOpcode>,
        >, Float32CrossCompilerDeterminismTest, TupleWasmOpcode, _, _, _, _, _, _, (), (), _, _, _, _>(
            {
            *t.p().m() = string::with_value(c"Float32CrossCompilerDeterminismTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_6.p().m() = string::with_value(c"TestUnOp".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_6.live();
            *t_7.p().m() = string::with_value(
                c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc".p(),
                rt::zeroed!(allocator<i8>),
            );
            get_registration_with_fixture::<
                Float32CrossCompilerDeterminismTest,
                DefaultRegistrationBase2<WasmOpcode, Float32>,
            >(
                t_3.p(),
                a,
                a_2,
                t_7.live(),
                346,
                rt::MemberFn::new(
                    Float32CrossCompilerDeterminismTest::test_un_op_plain
                        as unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32),
                ),
            );
            t_3.live().with_domains_move_wasm_opcode(
                t_2.p(),
                {
                    element_of_array(t_4.p(), *UN_OPS.p());
                    t_4.live()
                },
                {
                    arbitrary_float32(t_5.p());
                    t_5.live()
                },
            );
            t_2.live().with_seeds::<(), (), (), (), (), (), (), (), (), (), (), (), AggregateOfImplWasmOpcode, 0>(
                t_8.p(),
                Span::<TupleWasmOpcode>::from_wasm_opcode::<2>(UN_OP_SEEDS.p()),
            );
            t_8.live()
        }
        )
    };
}
