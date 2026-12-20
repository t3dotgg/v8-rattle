// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::optional_tuple_u32;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::{__Cr_array_8103f, __Cr_array_b7f31, __Cr_to_array_T_584_998ed, __Cr_to_array_T_584_b10eb};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_262148_524288_524288, str_format_internal_FormatSpecTemplate_9b98b,
};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::tuple::{
    __Cr___tuple_leaf_ee905, __Cr_tuple_39ed7, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::small_vector::{
    base_SmallVector_fb147, base_kInlineSize_ce903, base_kInlineSize_d7631, base_kInlineSize_fe6e9,
};
use crate::src::base::vector::{base_VectorOf_T_256_5c07f, base_Vector_d161b};
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::ostreams::{PrintIteratorRange, internal_PrintCollection_T_186_9badd};
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, WasmOpcodes, kExprF32Abs, kExprF32Add, kExprF32Ceil, kExprF32Const, kExprF32CopySign, kExprF32Div,
    kExprF32Floor, kExprF32Max, kExprF32Min, kExprF32Mul, kExprF32NearestInt, kExprF32Neg, kExprF32ReinterpretI32,
    kExprF32Sqrt, kExprF32Sub, kExprF32Trunc, kExprI32Const, kExprI32ReinterpretF32, kExprLocalGet,
};
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_f32_f32_f32, CommonWasmRunner_u32_u32_u32, ManuallyImportedJSFunction, TestExecutionTier,
    WasmRunnerBase, test_execution_tier, wasm_CommonWasmRunner_43501, wasm_CommonWasmRunner_ed68f,
};
use crate::test_::unittests::copies::lib::__algorithm::all_of::all_of_const_Float32_ptr_Lambda;
use crate::test_::unittests::copies::lib::array::to_array_u8_5;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    StrFormat_const_i8_ptr_Float32, StrFormat_const_i8_ptr_Float32_Float32,
};
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_44ae, __tuple_impl_7b27};
use crate::test_::unittests::copies::src::base::small_vector::base_kInlineSize_b9ba5;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_WasmOpcode;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary_u32, ElementOf, ReversibleMap_Lambda_Lambda_ArbitraryImpl_u32,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_14c1, GoogleTestFixtureAdapter_14c1_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase_4eac;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase_WasmOpcode_Float32_Float32, GetRegistrationWithFixture, Registration_236f,
    Registration_3a70, Registration_93e9, Registration_97c5, Registration_b0f0, Registration_be76,
    internal_DefaultRegistrationBase_3fa65,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::src::gtest::GetBoolAssertionFailureMessage;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest {
    pub base_TestWithNativeContext: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest_vtable {
    pub destroy: unsafe fn(*mut Float32CrossCompilerDeterminismTest),
    pub delete: unsafe fn(*mut Float32CrossCompilerDeterminismTest),
    pub SetUp: unsafe fn(*mut Float32CrossCompilerDeterminismTest),
    pub TearDown: unsafe fn(*mut Float32CrossCompilerDeterminismTest),
    pub TestBody: unsafe fn(*mut Float32CrossCompilerDeterminismTest),
    pub Setup: unsafe fn(*mut Float32CrossCompilerDeterminismTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Float32CrossCompilerDeterminismTest_VTABLE: rt::Const<(
    rt::VTableOf<Float32CrossCompilerDeterminismTest_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(Float32CrossCompilerDeterminismTest, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Float32CrossCompilerDeterminismTest_vtable {
            destroy: Float32CrossCompilerDeterminismTest::dtor,
            delete: |p0| unsafe {
                Float32CrossCompilerDeterminismTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { GoogleTestFixtureAdapter_14c1::SetUp(p0 as *mut GoogleTestFixtureAdapter_14c1) },
            TearDown: |p0| unsafe { GoogleTestFixtureAdapter_14c1::TearDown(p0 as *mut GoogleTestFixtureAdapter_14c1) },
            TestBody: |p0| unsafe { GoogleTestFixtureAdapter_14c1::TestBody(p0 as *mut GoogleTestFixtureAdapter_14c1) },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(Float32CrossCompilerDeterminismTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(Float32CrossCompilerDeterminismTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(Float32CrossCompilerDeterminismTest, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(Float32CrossCompilerDeterminismTest, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                Float32CrossCompilerDeterminismTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(Float32CrossCompilerDeterminismTest, base_PerFuzzTestFixture))
                        as *mut Float32CrossCompilerDeterminismTest,
                )
            },
            delete: |p0| unsafe {
                Float32CrossCompilerDeterminismTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(Float32CrossCompilerDeterminismTest, base_PerFuzzTestFixture))
                        as *mut Float32CrossCompilerDeterminismTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(Float32CrossCompilerDeterminismTest, base_PerFuzzTestFixture))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::SetUp((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1)
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::TearDown((p0 as *mut u8).sub(88) as *mut GoogleTestFixtureAdapter_14c1)
            },
        },
    },
));

static Float32CrossCompilerDeterminismTest_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_14c1_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_14c1_vtable {
            destroy: GoogleTestFixtureAdapter_14c1::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_14c1::SetUp,
            TearDown: GoogleTestFixtureAdapter_14c1::TearDown,
            TestBody: GoogleTestFixtureAdapter_14c1::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [-88, -88, -88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_14c1,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::dtor(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_14c1,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::SetUp(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_14c1,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_14c1::TearDown(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter_14c1, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_14c1,
                )
            },
        },
    },
));
pub static Float32CrossCompilerDeterminismTest_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const Float32CrossCompilerDeterminismTest_VTABLE.0.0.slots as *const rt::Table,
    &raw const Float32CrossCompilerDeterminismTest_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const Float32CrossCompilerDeterminismTest_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const Float32CrossCompilerDeterminismTest_VTABLE.0.1.slots as *const rt::Table,
]);

impl Float32CrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, Float32CrossCompilerDeterminismTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_14c1::dtor_base(this as *mut GoogleTestFixtureAdapter_14c1, vtt.add(1));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::ctor_base(this, Float32CrossCompilerDeterminismTest_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_14c1::ctor_base(this as *mut GoogleTestFixtureAdapter_14c1, vtt.add(1));
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
    }

    pub unsafe fn TestBinOp_plain(p0: *mut Self, p1: WasmOpcode, p2: u32, p3: u32) {
        Self::TestBinOp(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn TestUnOp_plain(p0: *mut Self, p1: WasmOpcode, p2: u32) { Self::TestUnOp(p0, p1, rt::same_bytes(p2)) }
}

/// IntRepresentation and FloatRepresentation allow to parameterize the test
/// for either passing integer values or floating point values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest_IntRepresentation {
    pub _empty: u8,
}

impl Float32CrossCompilerDeterminismTest_IntRepresentation {
    #[inline]
    pub unsafe fn FromFloat32(val: Float32) -> u32 { val.get_bits() }

    #[inline]
    pub unsafe fn ToFloat32(val: u32) -> Float32 { Float32::FromBits(val) }
}

pub static Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32: rt::Const<__Cr_array_b7f31<u8, 1>> =
    rt::Const::new(__Cr_array_b7f31::<u8, 1> { __elems_: [kExprF32ReinterpretI32 as u8] });

pub static Float32CrossCompilerDeterminismTest_IntRepresentation_from_f32: rt::Const<__Cr_array_b7f31<u8, 1>> =
    rt::Const::new(__Cr_array_b7f31::<u8, 1> { __elems_: [kExprI32ReinterpretF32 as u8] });

impl Float32CrossCompilerDeterminismTest_IntRepresentation {
    #[inline]
    pub unsafe fn Constant(value: Float32) -> __Cr_array_b7f31<u8, 6> {
        __Cr_to_array_T_584_998ed::<u8>(&mut [
            kExprI32Const as u8,
            ((value.get_bits() & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
            (((value.get_bits() as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((value.get_bits() as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((value.get_bits() as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((value.get_bits() as i32 >> 28) & ((1 << 7) - 1)) as u8,
        ])
    }

    #[inline]
    pub unsafe fn Param(param_idx: i32) -> __Cr_array_b7f31<u8, 2> {
        __Cr_to_array_T_584_b10eb::<u8>(&mut [kExprLocalGet as u8, param_idx as u8])
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest_FloatRepresentation {
    pub _empty: u8,
}

impl Float32CrossCompilerDeterminismTest_FloatRepresentation {
    #[inline]
    pub unsafe fn FromFloat32(val: Float32) -> f32 { Float32::get_scalar(&raw const val) }

    #[inline]
    pub unsafe fn ToFloat32(val: f32) -> Float32 { Float32::FromNonSignallingFloat(val) }
}

pub static Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32: rt::Const<__Cr_array_8103f<u8, 1>> =
    rt::Const::new(rt::zeroed());

pub static Float32CrossCompilerDeterminismTest_FloatRepresentation_from_f32: rt::Const<__Cr_array_8103f<u8, 1>> =
    rt::Const::new(rt::zeroed());

impl Float32CrossCompilerDeterminismTest_FloatRepresentation {
    #[inline]
    pub unsafe fn Constant(value: Float32) -> __Cr_array_b7f31<u8, 5> {
        to_array_u8_5(&mut [
            kExprF32Const as u8,
            base_bit_cast_T_144_2b5b3::<f32, i32>(&Float32::get_scalar(&raw const value)) as u8,
            (base_bit_cast_T_144_2b5b3::<f32, u32>(&Float32::get_scalar(&raw const value)) >> 8) as u8,
            (base_bit_cast_T_144_2b5b3::<f32, u32>(&Float32::get_scalar(&raw const value)) >> 16) as u8,
            (base_bit_cast_T_144_2b5b3::<f32, u32>(&Float32::get_scalar(&raw const value)) >> 24) as u8,
        ])
    }

    #[inline]
    pub unsafe fn Param(param_idx: i32) -> __Cr_array_b7f31<u8, 2> {
        __Cr_to_array_T_584_b10eb::<u8>(&mut [kExprLocalGet as u8, param_idx as u8])
    }
}

/// Those structs allow to reuse the same test logic for passing or embedding
/// values differently (constants or parameters or mixed).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest_ConstantInputs<ValueRepresentation> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ValueRepresentation>,
}

impl Float32CrossCompilerDeterminismTest_ConstantInputs<Float32CrossCompilerDeterminismTest_FloatRepresentation> {
    #[inline]
    pub unsafe fn wasm_GetParam_Float32_67_273b7(value: Float32) -> __Cr_array_b7f31<u8, 5> {
        Float32CrossCompilerDeterminismTest_FloatRepresentation::Constant(value)
    }
}

impl Float32CrossCompilerDeterminismTest_ConstantInputs<Float32CrossCompilerDeterminismTest_IntRepresentation> {
    #[inline]
    pub unsafe fn wasm_GetParam_Float32_67_d9d57(value: Float32) -> __Cr_array_b7f31<u8, 6> {
        Float32CrossCompilerDeterminismTest_IntRepresentation::Constant(value)
    }
}

impl Float32CrossCompilerDeterminismTest_ConstantInputs<Float32CrossCompilerDeterminismTest_FloatRepresentation> {
    /// This can be called with one or two parameters (for unops or binops).
    #[inline]
    pub unsafe fn Call_f32_f32(runner: *mut wasm_CommonWasmRunner_43501<f32>, p2: f32, p3: f32) -> f32 {
        wasm_CommonWasmRunner_43501::<f32>::wasm_Call_6b94f(runner)
    }

    #[inline]
    pub unsafe fn Call_f32(runner: *mut wasm_CommonWasmRunner_43501<f32>, p2: f32) -> f32 {
        wasm_CommonWasmRunner_43501::<f32>::wasm_Call_6b94f(runner)
    }
}

impl Float32CrossCompilerDeterminismTest_ConstantInputs<Float32CrossCompilerDeterminismTest_IntRepresentation> {
    #[inline]
    pub unsafe fn Call_u32_u32(runner: *mut wasm_CommonWasmRunner_43501<u32>, p2: u32, p3: u32) -> u32 {
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(runner)
    }

    #[inline]
    pub unsafe fn Call_u32(runner: *mut wasm_CommonWasmRunner_43501<u32>, p2: u32) -> u32 {
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(runner)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest_ParamAndConstantInput<ValueRepresentation, const kIndexOfParam: i32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ValueRepresentation>,
}

impl<const kIndexOfParam: i32>
    Float32CrossCompilerDeterminismTest_ParamAndConstantInput<
        Float32CrossCompilerDeterminismTest_FloatRepresentation,
        kIndexOfParam,
    >
{
    #[inline]
    pub unsafe fn wasm_GetParam_Float32_84_fbabd(value: Float32) -> __Cr_array_b7f31<u8, 2> {
        Float32CrossCompilerDeterminismTest_FloatRepresentation::Param(0)
    }

    #[inline]
    pub unsafe fn wasm_GetParam_Float32_84_7e727(value: Float32) -> __Cr_array_b7f31<u8, 5> {
        Float32CrossCompilerDeterminismTest_FloatRepresentation::Constant(value)
    }
}

impl<const kIndexOfParam: i32>
    Float32CrossCompilerDeterminismTest_ParamAndConstantInput<
        Float32CrossCompilerDeterminismTest_IntRepresentation,
        kIndexOfParam,
    >
{
    #[inline]
    pub unsafe fn wasm_GetParam_Float32_84_b007f(value: Float32) -> __Cr_array_b7f31<u8, 2> {
        Float32CrossCompilerDeterminismTest_IntRepresentation::Param(0)
    }

    #[inline]
    pub unsafe fn wasm_GetParam_Float32_84_99453(value: Float32) -> __Cr_array_b7f31<u8, 6> {
        Float32CrossCompilerDeterminismTest_IntRepresentation::Constant(value)
    }
}

impl
    Float32CrossCompilerDeterminismTest_ParamAndConstantInput<
        Float32CrossCompilerDeterminismTest_FloatRepresentation,
        0,
    >
{
    #[inline]
    pub unsafe fn wasm_Call_CommonWasmRunner_f32_f32_ref_f32_f32_0e703(
        runner: *mut wasm_CommonWasmRunner_ed68f<f32, f32>,
        lhs: f32,
        rhs: f32,
    ) -> f32 {
        wasm_CommonWasmRunner_ed68f::<f32, f32>::wasm_Call_f32_a8e9b(runner, lhs)
    }
}

impl
    Float32CrossCompilerDeterminismTest_ParamAndConstantInput<
        Float32CrossCompilerDeterminismTest_FloatRepresentation,
        1,
    >
{
    #[inline]
    pub unsafe fn wasm_Call_CommonWasmRunner_f32_f32_ref_f32_f32_9d916(
        runner: *mut wasm_CommonWasmRunner_ed68f<f32, f32>,
        lhs: f32,
        rhs: f32,
    ) -> f32 {
        wasm_CommonWasmRunner_ed68f::<f32, f32>::wasm_Call_f32_a8e9b(runner, rhs)
    }
}

impl
    Float32CrossCompilerDeterminismTest_ParamAndConstantInput<Float32CrossCompilerDeterminismTest_IntRepresentation, 0>
{
    #[inline]
    pub unsafe fn wasm_Call_CommonWasmRunner_u32_u32_ref_u32_u32_f310e(
        runner: *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        lhs: u32,
        rhs: u32,
    ) -> u32 {
        wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_Call_u32_0db4a(runner, lhs)
    }
}

impl
    Float32CrossCompilerDeterminismTest_ParamAndConstantInput<Float32CrossCompilerDeterminismTest_IntRepresentation, 1>
{
    #[inline]
    pub unsafe fn wasm_Call_CommonWasmRunner_u32_u32_ref_u32_u32_4e37a(
        runner: *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        lhs: u32,
        rhs: u32,
    ) -> u32 {
        wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_Call_u32_0db4a(runner, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest_TwoParamInputs<ValueRepresentation> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ValueRepresentation>,
}

impl Float32CrossCompilerDeterminismTest_TwoParamInputs<Float32CrossCompilerDeterminismTest_FloatRepresentation> {
    #[inline]
    pub unsafe fn wasm_GetParam_Float32_102_85e2d<const PARAM_IDX: i32>(value: Float32) -> __Cr_array_b7f31<u8, 2> {
        Float32CrossCompilerDeterminismTest_FloatRepresentation::Param(PARAM_IDX)
    }
}

impl Float32CrossCompilerDeterminismTest_TwoParamInputs<Float32CrossCompilerDeterminismTest_IntRepresentation> {
    #[inline]
    pub unsafe fn wasm_GetParam_Float32_102_a35b9<const PARAM_IDX: i32>(value: Float32) -> __Cr_array_b7f31<u8, 2> {
        Float32CrossCompilerDeterminismTest_IntRepresentation::Param(PARAM_IDX)
    }
}

impl Float32CrossCompilerDeterminismTest_TwoParamInputs<Float32CrossCompilerDeterminismTest_FloatRepresentation> {
    #[inline]
    pub unsafe fn Call(runner: *mut CommonWasmRunner_f32_f32_f32, lhs: f32, rhs: f32) -> f32 {
        CommonWasmRunner_f32_f32_f32::wasm_Call_f32_f32_5361e(runner, lhs, rhs)
    }
}

impl Float32CrossCompilerDeterminismTest_TwoParamInputs<Float32CrossCompilerDeterminismTest_IntRepresentation> {
    #[inline]
    pub unsafe fn Call_CommonWasmRunner_u32_u32_u32_ref(
        runner: *mut CommonWasmRunner_u32_u32_u32,
        lhs: u32,
        rhs: u32,
    ) -> u32 {
        CommonWasmRunner_u32_u32_u32::wasm_Call_u32_u32_9e937(runner, lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32CrossCompilerDeterminismTest_OneParamInput<ValueRepresentation> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ValueRepresentation>,
}

impl Float32CrossCompilerDeterminismTest_OneParamInput<Float32CrossCompilerDeterminismTest_FloatRepresentation> {
    #[inline]
    pub unsafe fn wasm_GetParam_0_Float32_116_73e57(value: Float32) -> __Cr_array_b7f31<u8, 2> {
        Float32CrossCompilerDeterminismTest_FloatRepresentation::Param(0)
    }

    #[inline]
    pub unsafe fn Call(runner: *mut wasm_CommonWasmRunner_ed68f<f32, f32>, input: f32) -> f32 {
        wasm_CommonWasmRunner_ed68f::<f32, f32>::wasm_Call_f32_a8e9b(runner, input)
    }
}

impl Float32CrossCompilerDeterminismTest_OneParamInput<Float32CrossCompilerDeterminismTest_IntRepresentation> {
    #[inline]
    pub unsafe fn wasm_GetParam_0_Float32_116_57657(value: Float32) -> __Cr_array_b7f31<u8, 2> {
        Float32CrossCompilerDeterminismTest_IntRepresentation::Param(0)
    }

    #[inline]
    pub unsafe fn Call_CommonWasmRunner_u32_u32_ref(
        runner: *mut wasm_CommonWasmRunner_ed68f<u32, u32>,
        input: u32,
    ) -> u32 {
        wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_Call_u32_0db4a(runner, input)
    }
}

impl Float32CrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn GetBinOpResult_4c7d(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, wasm_CommonWasmRunner_43501<f32>);
        wasm_CommonWasmRunner_43501::<f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_4a5ad(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 16>);
        <base_SmallVector_fb147<u8, 16>>::ctor::<{ base_kInlineSize_d7631 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<5>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ConstantInputs::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
            >::wasm_GetParam_Float32_67_273b7(lhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<5>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ConstantInputs::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
            >::wasm_GetParam_Float32_67_273b7(rhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 16>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_FloatRepresentation::ToFloat32(Float32CrossCompilerDeterminismTest_ConstantInputs::<Float32CrossCompilerDeterminismTest_FloatRepresentation>::Call_f32_f32(runner, Float32CrossCompilerDeterminismTest_FloatRepresentation::FromFloat32(lhs), Float32CrossCompilerDeterminismTest_FloatRepresentation::FromFloat32(rhs)))
    }

    #[inline]
    pub unsafe fn GetBinOpResult_ConstantInputs_IntRepresentation(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, wasm_CommonWasmRunner_43501<u32>);
        wasm_CommonWasmRunner_43501::<u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_16384(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 16>);
        <base_SmallVector_fb147<u8, 16>>::ctor::<{ base_kInlineSize_d7631 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<6>(bytecode, <base_SmallVector_fb147<u8, 16>>::end(bytecode), &Float32CrossCompilerDeterminismTest_ConstantInputs::<Float32CrossCompilerDeterminismTest_IntRepresentation>::wasm_GetParam_Float32_67_d9d57(lhs));
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<6>(bytecode, <base_SmallVector_fb147<u8, 16>>::end(bytecode), &Float32CrossCompilerDeterminismTest_ConstantInputs::<Float32CrossCompilerDeterminismTest_IntRepresentation>::wasm_GetParam_Float32_67_d9d57(rhs));
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 16>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_IntRepresentation::ToFloat32(Float32CrossCompilerDeterminismTest_ConstantInputs::<Float32CrossCompilerDeterminismTest_IntRepresentation>::Call_u32_u32(runner, Float32CrossCompilerDeterminismTest_IntRepresentation::FromFloat32(lhs), Float32CrossCompilerDeterminismTest_IntRepresentation::FromFloat32(rhs)))
    }

    #[inline]
    pub unsafe fn GetBinOpResult_d8d5(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, wasm_CommonWasmRunner_ed68f<f32, f32>);
        wasm_CommonWasmRunner_ed68f::<f32, f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_07618(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 16>);
        <base_SmallVector_fb147<u8, 16>>::ctor::<{ base_kInlineSize_d7631 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<2>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
                0,
            >::wasm_GetParam_Float32_84_fbabd(lhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<5>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
                0,
            >::wasm_GetParam_Float32_84_7e727(rhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 16>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_FloatRepresentation::ToFloat32(
            Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
                0,
            >::wasm_Call_CommonWasmRunner_f32_f32_ref_f32_f32_0e703(
                runner,
                Float32CrossCompilerDeterminismTest_FloatRepresentation::FromFloat32(lhs),
                Float32CrossCompilerDeterminismTest_FloatRepresentation::FromFloat32(rhs),
            ),
        )
    }

    #[inline]
    pub unsafe fn GetBinOpResult_7cf3(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, wasm_CommonWasmRunner_ed68f<f32, f32>);
        wasm_CommonWasmRunner_ed68f::<f32, f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_07618(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 16>);
        <base_SmallVector_fb147<u8, 16>>::ctor::<{ base_kInlineSize_d7631 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<5>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
                1,
            >::wasm_GetParam_Float32_84_7e727(lhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<2>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
                1,
            >::wasm_GetParam_Float32_84_fbabd(rhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 16>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_FloatRepresentation::ToFloat32(
            Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
                1,
            >::wasm_Call_CommonWasmRunner_f32_f32_ref_f32_f32_9d916(
                runner,
                Float32CrossCompilerDeterminismTest_FloatRepresentation::FromFloat32(lhs),
                Float32CrossCompilerDeterminismTest_FloatRepresentation::FromFloat32(rhs),
            ),
        )
    }

    #[inline]
    pub unsafe fn GetBinOpResult_7717(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, wasm_CommonWasmRunner_ed68f<u32, u32>);
        wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e788e(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 16>);
        <base_SmallVector_fb147<u8, 16>>::ctor::<{ base_kInlineSize_d7631 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<2>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_IntRepresentation,
                0,
            >::wasm_GetParam_Float32_84_b007f(lhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<6>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_IntRepresentation,
                0,
            >::wasm_GetParam_Float32_84_99453(rhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 16>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_IntRepresentation::ToFloat32(
            Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_IntRepresentation,
                0,
            >::wasm_Call_CommonWasmRunner_u32_u32_ref_u32_u32_f310e(
                runner,
                Float32CrossCompilerDeterminismTest_IntRepresentation::FromFloat32(lhs),
                Float32CrossCompilerDeterminismTest_IntRepresentation::FromFloat32(rhs),
            ),
        )
    }

    #[inline]
    pub unsafe fn GetBinOpResult_0ce7(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, wasm_CommonWasmRunner_ed68f<u32, u32>);
        wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e788e(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 16>);
        <base_SmallVector_fb147<u8, 16>>::ctor::<{ base_kInlineSize_d7631 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<6>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_IntRepresentation,
                1,
            >::wasm_GetParam_Float32_84_99453(lhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<2>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_IntRepresentation,
                1,
            >::wasm_GetParam_Float32_84_b007f(rhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 16>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_IntRepresentation::ToFloat32(
            Float32CrossCompilerDeterminismTest_ParamAndConstantInput::<
                Float32CrossCompilerDeterminismTest_IntRepresentation,
                1,
            >::wasm_Call_CommonWasmRunner_u32_u32_ref_u32_u32_4e37a(
                runner,
                Float32CrossCompilerDeterminismTest_IntRepresentation::FromFloat32(lhs),
                Float32CrossCompilerDeterminismTest_IntRepresentation::FromFloat32(rhs),
            ),
        )
    }

    #[inline]
    pub unsafe fn GetBinOpResult_aa31(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, CommonWasmRunner_f32_f32_f32);
        CommonWasmRunner_f32_f32_f32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_b88e9(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 16>);
        <base_SmallVector_fb147<u8, 16>>::ctor::<{ base_kInlineSize_d7631 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<2>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_TwoParamInputs::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
            >::wasm_GetParam_Float32_102_85e2d::<0>(lhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<2>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_TwoParamInputs::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
            >::wasm_GetParam_Float32_102_85e2d::<1>(rhs),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 16>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_FloatRepresentation::ToFloat32(Float32CrossCompilerDeterminismTest_TwoParamInputs::<Float32CrossCompilerDeterminismTest_FloatRepresentation>::Call(runner, Float32CrossCompilerDeterminismTest_FloatRepresentation::FromFloat32(lhs), Float32CrossCompilerDeterminismTest_FloatRepresentation::FromFloat32(rhs)))
    }

    #[inline]
    pub unsafe fn GetBinOpResult_TwoParamInputs_IntRepresentation(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        lhs: Float32,
        rhs: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, CommonWasmRunner_u32_u32_u32);
        CommonWasmRunner_u32_u32_u32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_be5f4(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 16>);
        <base_SmallVector_fb147<u8, 16>>::ctor::<{ base_kInlineSize_d7631 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<2>(bytecode, <base_SmallVector_fb147<u8, 16>>::end(bytecode), &Float32CrossCompilerDeterminismTest_TwoParamInputs::<Float32CrossCompilerDeterminismTest_IntRepresentation>::wasm_GetParam_Float32_102_a35b9::<0>(lhs));
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<2>(bytecode, <base_SmallVector_fb147<u8, 16>>::end(bytecode), &Float32CrossCompilerDeterminismTest_TwoParamInputs::<Float32CrossCompilerDeterminismTest_IntRepresentation>::wasm_GetParam_Float32_102_a35b9::<1>(rhs));
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 16>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 16>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 16>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 16>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert arguments from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_IntRepresentation::ToFloat32(Float32CrossCompilerDeterminismTest_TwoParamInputs::<Float32CrossCompilerDeterminismTest_IntRepresentation>::Call_CommonWasmRunner_u32_u32_u32_ref(runner, Float32CrossCompilerDeterminismTest_IntRepresentation::FromFloat32(lhs), Float32CrossCompilerDeterminismTest_IntRepresentation::FromFloat32(rhs)))
    }

    #[inline]
    pub unsafe fn GetUnOpResult_524f(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, wasm_CommonWasmRunner_43501<f32>);
        wasm_CommonWasmRunner_43501::<f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_4a5ad(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 10>);
        <base_SmallVector_fb147<u8, 10>>::ctor::<{ base_kInlineSize_ce903 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_T_277::<5>(
            bytecode,
            <base_SmallVector_fb147<u8, 10>>::end(bytecode),
            &Float32CrossCompilerDeterminismTest_ConstantInputs::<
                Float32CrossCompilerDeterminismTest_FloatRepresentation,
            >::wasm_GetParam_Float32_67_273b7(input),
        );
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 10>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 10>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 10>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 10>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_FloatRepresentation::ToFloat32(Float32CrossCompilerDeterminismTest_ConstantInputs::<Float32CrossCompilerDeterminismTest_FloatRepresentation>::Call_f32(runner, Float32CrossCompilerDeterminismTest_FloatRepresentation::FromFloat32(input)))
    }

    #[inline]
    pub unsafe fn GetUnOpResult_ConstantInputs_IntRepresentation(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, wasm_CommonWasmRunner_43501<u32>);
        wasm_CommonWasmRunner_43501::<u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_16384(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 10>);
        <base_SmallVector_fb147<u8, 10>>::ctor::<{ base_kInlineSize_ce903 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_T_277::<6>(bytecode, <base_SmallVector_fb147<u8, 10>>::end(bytecode), &Float32CrossCompilerDeterminismTest_ConstantInputs::<Float32CrossCompilerDeterminismTest_IntRepresentation>::wasm_GetParam_Float32_67_d9d57(input));
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 10>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 10>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 10>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 10>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_IntRepresentation::ToFloat32(Float32CrossCompilerDeterminismTest_ConstantInputs::<Float32CrossCompilerDeterminismTest_IntRepresentation>::Call_u32(runner, Float32CrossCompilerDeterminismTest_IntRepresentation::FromFloat32(input)))
    }

    #[inline]
    pub unsafe fn GetUnOpResult_50c1(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, wasm_CommonWasmRunner_ed68f<f32, f32>);
        wasm_CommonWasmRunner_ed68f::<f32, f32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_07618(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 10>);
        <base_SmallVector_fb147<u8, 10>>::ctor::<{ base_kInlineSize_ce903 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_T_277::<2>(bytecode, <base_SmallVector_fb147<u8, 10>>::end(bytecode), &Float32CrossCompilerDeterminismTest_OneParamInput::<Float32CrossCompilerDeterminismTest_FloatRepresentation>::wasm_GetParam_0_Float32_116_73e57(input));
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 10>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 10>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_array_u8_0_ref_277(
            bytecode,
            <base_SmallVector_fb147<u8, 10>>::end(bytecode),
            *Float32CrossCompilerDeterminismTest_FloatRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 10>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_FloatRepresentation::ToFloat32(Float32CrossCompilerDeterminismTest_OneParamInput::<Float32CrossCompilerDeterminismTest_FloatRepresentation>::Call(runner, Float32CrossCompilerDeterminismTest_FloatRepresentation::FromFloat32(input)))
    }

    #[inline]
    pub unsafe fn GetUnOpResult_OneParamInput_IntRepresentation(
        this: *mut Self,
        tier: TestExecutionTier,
        opcode: WasmOpcode,
        input: Float32,
    ) -> Float32 {
        // Instantiate the WasmRunner of the right type.
        rt::local!(runner, wasm_CommonWasmRunner_ed68f<u32, u32>);
        wasm_CommonWasmRunner_ed68f::<u32, u32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e788e(
            runner,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
        let _runner = rt::guard(runner);
        // Build the bytecode.
        rt::local!(bytecode, base_SmallVector_fb147<u8, 10>);
        <base_SmallVector_fb147<u8, 10>>::ctor::<{ base_kInlineSize_ce903 }>(bytecode);
        let _bytecode = rt::guard(bytecode);
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_T_277::<2>(bytecode, <base_SmallVector_fb147<u8, 10>>::end(bytecode), &Float32CrossCompilerDeterminismTest_OneParamInput::<Float32CrossCompilerDeterminismTest_IntRepresentation>::wasm_GetParam_0_Float32_116_57657(input));
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 10>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_to_f32.p(),
        );
        <base_SmallVector_fb147<u8, 10>>::base_push_back_T_aa061(bytecode, opcode as u8);
        <base_SmallVector_fb147<u8, 10>>::insert_u8_ptr_T_277::<1>(
            bytecode,
            <base_SmallVector_fb147<u8, 10>>::end(bytecode),
            Float32CrossCompilerDeterminismTest_IntRepresentation_from_f32.p(),
        );
        // Compile.
        WasmRunnerBase::Build(
            runner as *mut WasmRunnerBase,
            base_VectorOf_T_256_5c07f::<u8, 10>(bytecode).to_Vector_const_u8_u8(),
        );
        // Convert argument from Float32, call Wasm, convert result to Float32.
        Float32CrossCompilerDeterminismTest_IntRepresentation::ToFloat32(Float32CrossCompilerDeterminismTest_OneParamInput::<Float32CrossCompilerDeterminismTest_IntRepresentation>::Call_CommonWasmRunner_u32_u32_ref(runner, Float32CrossCompilerDeterminismTest_IntRepresentation::FromFloat32(input)))
    }
}

#[inline]
pub unsafe fn AllResultsEqual(results: base_Vector_d161b<Float32>) -> bool {
    let equals_first = AllResultsEqual_Lambda { first: *results.op_index(0) };
    all_of_const_Float32_ptr_Lambda(results.begin().add(1), results.end(), equals_first)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllResultsEqual_Lambda {
    pub first: Float32,
}

impl AllResultsEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, v: Float32) -> bool { v.op_eq((*this).first) }
}

impl Float32CrossCompilerDeterminismTest {
    pub unsafe fn TestBinOp(this: *mut Self, opcode: WasmOpcode, lhs: Float32, rhs: Float32) {
        // For some binops, the bit pattern of one of the inputs is preserved,
        // including the signalling bit.
        // Those tests cannot run in the configurations that pass the input as
        // floating point numbers.
        let preserve_signalling_nan =
            Float32::is_nan(&raw const lhs) && !Float32::is_quiet_nan(&raw const lhs) && opcode == kExprF32CopySign;
        let has_signalling_nan_and_nan_inputs = Float32::is_nan(&raw const lhs)
            && Float32::is_nan(&raw const rhs)
            && (!Float32::is_quiet_nan(&raw const lhs) || !Float32::is_quiet_nan(&raw const rhs));
        // Remember all values from all configurations.
        // Liftoff does not special-handle float32 constants, so we only test this
        // one Liftoff mode.
        // Turbofan, inputs as i32.
        rt::local!(results, base_SmallVector_fb147<Float32, 9>);
        <base_SmallVector_fb147<Float32, 9>>::base_ctor_T_T_d881b::<{ base_kInlineSize_b9ba5 }>(
            results,
            initializer_list::<Float32> {
                __begin_: &[
                    Self::GetBinOpResult_ConstantInputs_IntRepresentation(
                        this,
                        test_execution_tier::kLiftoff,
                        opcode,
                        lhs,
                        rhs,
                    ),
                    Self::GetBinOpResult_ConstantInputs_IntRepresentation(
                        this,
                        test_execution_tier::kTurbofan,
                        opcode,
                        lhs,
                        rhs,
                    ),
                    Self::GetBinOpResult_7717(this, test_execution_tier::kTurbofan, opcode, lhs, rhs),
                    Self::GetBinOpResult_0ce7(this, test_execution_tier::kTurbofan, opcode, lhs, rhs),
                    Self::GetBinOpResult_TwoParamInputs_IntRepresentation(
                        this,
                        test_execution_tier::kTurbofan,
                        opcode,
                        lhs,
                        rhs,
                    ),
                ] as *const [Float32; 5] as *const Float32,
                __size_: 5,
            },
            rt::zeroed!(allocator<Float32>),
        );
        let _results = rt::guard(results);
        if preserve_signalling_nan {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        Float32::is_nan(<base_SmallVector_fb147<Float32, 9>>::op_index(results, 0))
                            && !Float32::is_quiet_nan(<base_SmallVector_fb147<Float32, 9>>::op_index(results, 0)),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                    .as_ptr(),
                                __size_: 72,
                                _of: std::marker::PhantomData,
                            },
                            208,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"results[0].is_nan() && !results[0].is_quiet_nan()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        } else {
            // Turbofan, inputs as f32.
            <base_SmallVector_fb147<Float32, 9>>::base_push_back_T_935c9(
                results,
                Self::GetBinOpResult_4c7d(this, test_execution_tier::kTurbofan, opcode, lhs, rhs),
            );
            // Combining NaN and SNaN or having both inputs as SNaN could have
            // different results when passed as f32. JSToWasmWrapper currently uses
            // WasmTaggedToFloat32 to pass FP parameters which may turn SNaN params to
            // QNaN which may change the final result.
            if !has_signalling_nan_and_nan_inputs {
                <base_SmallVector_fb147<Float32, 9>>::base_push_back_T_935c9(
                    results,
                    Self::GetBinOpResult_d8d5(this, test_execution_tier::kTurbofan, opcode, lhs, rhs),
                );
                <base_SmallVector_fb147<Float32, 9>>::base_push_back_T_935c9(
                    results,
                    Self::GetBinOpResult_7cf3(this, test_execution_tier::kTurbofan, opcode, lhs, rhs),
                );
                <base_SmallVector_fb147<Float32, 9>>::base_push_back_T_935c9(
                    results,
                    Self::GetBinOpResult_aa31(this, test_execution_tier::kTurbofan, opcode, lhs, rhs),
                );
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AllResultsEqual(
                    base_VectorOf_T_256_5c07f::<Float32, 9>(results).to_Vector_const_Float32_Float32(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    let mut t_10 = rt::room!(FormatSpecTemplate_262148_524288_524288);
                    rt::temp!(t_6, basic_string<i8>);
                    let mut t_11 = rt::room!(PrintIteratorRange<*mut Float32>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_7 = Message::op_shl_PrintIteratorRange_Float32_ptr(
                        Message::op_shl_i8_array_ref::<42>(
                            Message::op_shl_string(t_5.live(), {
                                StrFormat_const_i8_ptr_Float32_Float32(
                                    t_6.p(),
                                    {
                                        t_10 = FormatSpecTemplate_262148_524288_524288::new(
                                            c"Operation %s on inputs %v and %v\n".as_ptr(),
                                        );
                                        &raw const t_10
                                    },
                                    WasmOpcodes::OpcodeName(opcode),
                                    &raw const lhs,
                                    &raw const rhs,
                                );
                                t_6.live()
                            }),
                            rt::literal(b"Different results for different configs: \0"),
                        ),
                        {
                            t_11 =
                                internal_PrintCollection_T_186_9badd::<Float32>(
                                    base_VectorOf_T_256_5c07f::<Float32, 9>(results),
                                );
                            &raw const t_11
                        },
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        229,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
    }

    pub unsafe fn TestUnOp(this: *mut Self, opcode: WasmOpcode, input: Float32) {
        // Some unops (neg and abs) do preserve the bit pattern, including the
        // signalling bit.
        // Those tests cannot run in the configurations that pass the input as
        // floating point numbers.
        let preserve_signalling_nan = Float32::is_nan(&raw const input)
            && !Float32::is_quiet_nan(&raw const input)
            && (opcode == kExprF32Neg || opcode == kExprF32Abs);
        // Liftoff does not special-handle float32 constants, so we only test this
        // one Liftoff mode.
        // Turbofan, inputs as i32.
        rt::local!(results, base_SmallVector_fb147<Float32, 5>);
        <base_SmallVector_fb147<Float32, 5>>::base_ctor_T_T_d881b::<{ base_kInlineSize_fe6e9 }>(
            results,
            initializer_list::<Float32> {
                __begin_: &[
                    Self::GetUnOpResult_ConstantInputs_IntRepresentation(
                        this,
                        test_execution_tier::kLiftoff,
                        opcode,
                        input,
                    ),
                    Self::GetUnOpResult_ConstantInputs_IntRepresentation(
                        this,
                        test_execution_tier::kTurbofan,
                        opcode,
                        input,
                    ),
                    Self::GetUnOpResult_OneParamInput_IntRepresentation(
                        this,
                        test_execution_tier::kTurbofan,
                        opcode,
                        input,
                    ),
                ] as *const [Float32; 3] as *const Float32,
                __size_: 3,
            },
            rt::zeroed!(allocator<Float32>),
        );
        let _results = rt::guard(results);
        if preserve_signalling_nan {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        Float32::is_nan(<base_SmallVector_fb147<Float32, 5>>::op_index(results, 0))
                            && !Float32::is_quiet_nan(<base_SmallVector_fb147<Float32, 5>>::op_index(results, 0)),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                    .as_ptr(),
                                __size_: 72,
                                _of: std::marker::PhantomData,
                            },
                            258,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"results[0].is_nan() && !results[0].is_quiet_nan()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        } else {
            // Turbofan, inputs as f32.
            <base_SmallVector_fb147<Float32, 5>>::base_push_back_T_935c9(
                results,
                Self::GetUnOpResult_524f(this, test_execution_tier::kTurbofan, opcode, input),
            );
            <base_SmallVector_fb147<Float32, 5>>::base_push_back_T_935c9(
                results,
                Self::GetUnOpResult_50c1(this, test_execution_tier::kTurbofan, opcode, input),
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AllResultsEqual(
                    base_VectorOf_T_256_5c07f::<Float32, 5>(results).to_Vector_const_Float32_Float32(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    let mut t_10 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<262148, 524288>);
                    rt::temp!(t_6, basic_string<i8>);
                    let mut t_11 = rt::room!(PrintIteratorRange<*mut Float32>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_7 = Message::op_shl_PrintIteratorRange_Float32_ptr(
                        Message::op_shl_i8_array_ref::<42>(
                            Message::op_shl_string(t_5.live(), {
                                StrFormat_const_i8_ptr_Float32(
                                    t_6.p(),
                                    {
                                        t_10 = str_format_internal_FormatSpecTemplate_9b98b::<262148, 524288>::new(
                                            c"Operation %s on input %v\n".as_ptr(),
                                        );
                                        &raw const t_10
                                    },
                                    WasmOpcodes::OpcodeName(opcode),
                                    &raw const input,
                                );
                                t_6.live()
                            }),
                            rt::literal(b"Different results for different configs: \0"),
                        ),
                        {
                            t_11 =
                                internal_PrintCollection_T_186_9badd::<Float32>(
                                    base_VectorOf_T_256_5c07f::<Float32, 5>(results),
                                );
                            &raw const t_11
                        },
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        267,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"AllResultsEqual(base::VectorOf(results))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
    }
}

#[inline]
pub unsafe fn ArbitraryFloat32(ret: *mut Domain<Float32>) {
    // Mapping function.
    // Inverse mapping function, for mapping back initial seeds.
    // Input to the mapping function.
    *ret = {
        rt::temp!(t_2, ArbitraryImpl<u32>);
        rt::temp!(t_1, ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32);
        ReversibleMap_Lambda_Lambda_ArbitraryImpl_u32(
            t_1.p(),
            ArbitraryFloat32_Lambda_277 { _empty: 0 },
            ArbitraryFloat32_Lambda_279 { _empty: 0 },
            {
                Arbitrary_u32(t_2.p());
                t_2.live()
            },
        );
        Domain::<Float32>::new_5867(t_1.live() as *mut DomainBase_4eac)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFloat32_Lambda_277 {
    pub _empty: u8,
}

impl ArbitraryFloat32_Lambda_277 {
    #[inline]
    pub unsafe fn call(this: *const Self, bits: u32) -> Float32 { Float32::FromBits(bits) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFloat32_Lambda_279 {
    pub _empty: u8,
}

impl ArbitraryFloat32_Lambda_279 {
    #[inline]
    pub unsafe fn call(this: *const Self, f: Float32) -> optional_tuple_u32 {
        optional_tuple_u32::__Cr_new_T_389_979e9(__Cr_tuple_39ed7::<u32>::__Cr_new_T_617_7c417(f.get_bits()))
    }
}

pub static kBinOps: rt::Const<__Cr_array_b7f31<WasmOpcode, 7>> = rt::Const::new(__Cr_array_b7f31::<WasmOpcode, 7> {
    __elems_: [kExprF32Add, kExprF32Sub, kExprF32Mul, kExprF32Div, kExprF32Min, kExprF32Max, kExprF32CopySign],
});

pub static kBinOpSeeds: rt::Const<[tuple_WasmOpcode_Float32_Float32; 10]> = rt::Const::new([
    tuple_WasmOpcode_Float32_Float32 {
        __base_: __tuple_impl_7b27 {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Add },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 0x7fc00000 },
            },
            base___tuple_leaf_2_Float32_0: __Cr___tuple_leaf_ee905::<2, Float32> {
                __value_: Float32 { bit_pattern_: 0x7fc00000 },
            },
        },
        _of: std::marker::PhantomData,
    },
    tuple_WasmOpcode_Float32_Float32 {
        __base_: __tuple_impl_7b27 {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Add },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 0x7fc00000 },
            },
            base___tuple_leaf_2_Float32_0: __Cr___tuple_leaf_ee905::<2, Float32> {
                __value_: Float32 { bit_pattern_: 0xffc00000 },
            },
        },
        _of: std::marker::PhantomData,
    },
    tuple_WasmOpcode_Float32_Float32 {
        __base_: __tuple_impl_7b27 {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Add },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 0x7f800000 },
            },
            base___tuple_leaf_2_Float32_0: __Cr___tuple_leaf_ee905::<2, Float32> {
                __value_: Float32 { bit_pattern_: 0xff800000 },
            },
        },
        _of: std::marker::PhantomData,
    },
    tuple_WasmOpcode_Float32_Float32 {
        __base_: __tuple_impl_7b27 {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Sub },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 0x7f800000 },
            },
            base___tuple_leaf_2_Float32_0: __Cr___tuple_leaf_ee905::<2, Float32> {
                __value_: Float32 { bit_pattern_: 0x7f800000 },
            },
        },
        _of: std::marker::PhantomData,
    },
    tuple_WasmOpcode_Float32_Float32 {
        __base_: __tuple_impl_7b27 {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Mul },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 0 },
            },
            base___tuple_leaf_2_Float32_0: __Cr___tuple_leaf_ee905::<2, Float32> {
                __value_: Float32 { bit_pattern_: 0x7f800000 },
            },
        },
        _of: std::marker::PhantomData,
    },
    tuple_WasmOpcode_Float32_Float32 {
        __base_: __tuple_impl_7b27 {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Div },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 2147483648 },
            },
            base___tuple_leaf_2_Float32_0: __Cr___tuple_leaf_ee905::<2, Float32> {
                __value_: Float32 { bit_pattern_: 0 },
            },
        },
        _of: std::marker::PhantomData,
    },
    tuple_WasmOpcode_Float32_Float32 {
        __base_: __tuple_impl_7b27 {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Div },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 0xffc00000 },
            },
            base___tuple_leaf_2_Float32_0: __Cr___tuple_leaf_ee905::<2, Float32> {
                __value_: Float32 { bit_pattern_: 2147483648 },
            },
        },
        _of: std::marker::PhantomData,
    },
    tuple_WasmOpcode_Float32_Float32 {
        __base_: __tuple_impl_7b27 {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Div },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 0xff800000 },
            },
            base___tuple_leaf_2_Float32_0: __Cr___tuple_leaf_ee905::<2, Float32> {
                __value_: Float32 { bit_pattern_: 0x7f800000 },
            },
        },
        _of: std::marker::PhantomData,
    },
    tuple_WasmOpcode_Float32_Float32 {
        __base_: __tuple_impl_7b27 {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Min },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 0x7fc00000 },
            },
            base___tuple_leaf_2_Float32_0: __Cr___tuple_leaf_ee905::<2, Float32> {
                __value_: Float32 { bit_pattern_: 0xffc00000 },
            },
        },
        _of: std::marker::PhantomData,
    },
    tuple_WasmOpcode_Float32_Float32 {
        __base_: __tuple_impl_7b27 {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32CopySign },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 4288115981 },
            },
            base___tuple_leaf_2_Float32_0: __Cr___tuple_leaf_ee905::<2, Float32> {
                __value_: Float32 { bit_pattern_: 167790889 },
            },
        },
        _of: std::marker::PhantomData,
    },
]);

pub static kUnOps: rt::Const<__Cr_array_b7f31<WasmOpcode, 7>> = rt::Const::new(__Cr_array_b7f31::<WasmOpcode, 7> {
    __elems_: [kExprF32Abs, kExprF32Neg, kExprF32Ceil, kExprF32Floor, kExprF32Trunc, kExprF32NearestInt, kExprF32Sqrt],
});

pub static kUnOpSeeds: rt::Const<[tuple_WasmOpcode_Float32; 2]> = rt::Const::new([
    tuple_WasmOpcode_Float32 {
        __base_: __tuple_impl_44ae {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Sqrt },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 0x7fc00000 },
            },
        },
        _of: std::marker::PhantomData,
    },
    tuple_WasmOpcode_Float32 {
        __base_: __tuple_impl_44ae {
            base___tuple_leaf_0_WasmOpcode_0: __Cr___tuple_leaf_ee905::<0, u32> { __value_: kExprF32Neg },
            base___tuple_leaf_1_Float32_0: __Cr___tuple_leaf_ee905::<1, Float32> {
                __value_: Float32 { bit_pattern_: 2143223486 },
            },
        },
        _of: std::marker::PhantomData,
    },
]);

pub static fuzztest_reg___Float32CrossCompilerDeterminismTest___TestBinOp: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___Float32CrossCompilerDeterminismTest___TestBinOp() {
    _ = {
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_3, Registration_be76);
        rt::temp!(t_7, ElementOfImpl_WasmOpcode);
        rt::temp!(t_8, Domain<Float32>);
        rt::temp!(t_9, Domain<Float32>);
        rt::temp!(t_2, Registration_3a70);
        rt::temp!(t_1, Registration_93e9);
        *RegistrationToken::op_assign_728f(&mut RegistrationToken { _empty: 0 }, {
            Registration_3a70::internal_WithSeeds_Span_53df_1714e(
                t_1.p(),
                {
                    Registration_be76::WithDomains_d8da(
                        t_2.p(),
                        {
                            GetRegistrationWithFixture::<
                                Float32CrossCompilerDeterminismTest,
                                DefaultRegistrationBase_WasmOpcode_Float32_Float32,
                            >(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"Float32CrossCompilerDeterminismTest".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_5.p(),
                                        c"TestBinOp".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_6.p(),
                                        c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                            .as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_6.live()
                                },
                                336,
                                rt::MemberFn::new(
                                    Float32CrossCompilerDeterminismTest::TestBinOp_plain
                                        as unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32, u32),
                                ),
                            );
                            t_3.live()
                        },
                        {
                            ElementOf::<7>(t_7.p(), *kBinOps.p());
                            t_7.live()
                        },
                        {
                            ArbitraryFloat32(t_8.p());
                            t_8.live()
                        },
                        {
                            ArbitraryFloat32(t_9.p());
                            t_9.live()
                        },
                    );
                    t_2.live()
                },
                <Span<tuple_WasmOpcode_Float32_Float32>>::new_T_228::<10>(kBinOpSeeds.p()),
            );
            t_1.live()
        })
    };
}

pub static fuzztest_reg___Float32CrossCompilerDeterminismTest___TestUnOp: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___Float32CrossCompilerDeterminismTest___TestUnOp() {
    _ = {
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_3, Registration_b0f0);
        rt::temp!(t_7, ElementOfImpl_WasmOpcode);
        rt::temp!(t_8, Domain<Float32>);
        rt::temp!(t_2, Registration_97c5);
        rt::temp!(t_1, Registration_236f);
        *RegistrationToken::op_assign_b95f(&mut RegistrationToken { _empty: 0 }, {
            Registration_97c5::internal_WithSeeds_Span_const_tuple_WasmOpcode_Float32_9e072(
                t_1.p(),
                {
                    Registration_b0f0::WithDomains_5852(
                        t_2.p(),
                        {
                            GetRegistrationWithFixture::<
                                Float32CrossCompilerDeterminismTest,
                                internal_DefaultRegistrationBase_3fa65<WasmOpcode, Float32>,
                            >(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"Float32CrossCompilerDeterminismTest".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_5.p(),
                                        c"TestUnOp".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_6.p(),
                                        c"../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc"
                                            .as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_6.live()
                                },
                                346,
                                rt::MemberFn::new(
                                    Float32CrossCompilerDeterminismTest::TestUnOp_plain
                                        as unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32),
                                ),
                            );
                            t_3.live()
                        },
                        {
                            ElementOf::<7>(t_7.p(), *kUnOps.p());
                            t_7.live()
                        },
                        {
                            ArbitraryFloat32(t_8.p());
                            t_8.live()
                        },
                    );
                    t_2.live()
                },
                <Span<tuple_WasmOpcode_Float32>>::new_T_228::<2>(kUnOpSeeds.p()),
            );
            t_1.live()
        })
    };
}
