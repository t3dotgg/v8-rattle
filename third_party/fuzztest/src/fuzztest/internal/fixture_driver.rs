// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/fixture_driver.cc, third_party/fuzztest/src/fuzztest/internal/fixture_driver.h

use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphSpec, ModuleGraphTest};
use crate::imports::ctor_i8_ptr_i32_i8_ptr;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_fa15c;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::internal_any_invocable_Impl_fn_53605;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::flags::Flags;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_u8};
use crate::src::copies::lib::array::array_u8_16;
use crate::src::copies::lib::set::set_i32;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringTest;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::__wrap_iter_const_CopyableAny_ptr;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_0132, make_unique_1a97, make_unique_JSONTest_0, make_unique_ModuleGenerationTest_0,
    make_unique_ModuleGraphFuzzTest_0, make_unique_RegExpOneByteTest_0, make_unique_RegExpTwoByteTest_0,
    make_unique_SafepointTableFuzzTest_0, make_unique_SimplifiedLoweringFuzzTest_0,
    make_unique_TypeCanonicalizerTest_0, op_eq_4872, op_eq_5ff6, op_eq_606a, op_eq_6a88, op_eq_7ada,
    op_eq_JSONTest_default_delete_JSONTest, op_eq_cd6c, op_eq_de4d, op_eq_de7e, op_eq_ec80, unique_ptr_JSONTest,
    unique_ptr_ModuleGenerationTest, unique_ptr_ModuleGraphFuzzTest, unique_ptr_RegExpOneByteTest,
    unique_ptr_RegExpTwoByteTest, unique_ptr_SafepointTableFuzzTest, unique_ptr_SimdCrossCompilerDeterminismTest,
    unique_ptr_SimplifiedLoweringFuzzTest, unique_ptr_TypeCanonicalizerTest, unique_ptr_aab0,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_CopyableAny, vector_FuzzBinopOp, vector_Module};
use crate::test_::unittests::copies::lib::array::{array_Simd128_2, array_Simd128_3, array_Simd128_4};
use crate::test_::unittests::copies::lib::tuple::{
    __Cr_apply_Lambda_tuple_i32_ref_Lambda_ref_tuple_i32_ref_1370_3f19a,
    __Cr_apply_Lambda_tuple_string_ref_Lambda_ref_tuple_string_ref_1370_9ae59,
    __Cr_apply_Lambda_tuple_string_ref_Lambda_ref_tuple_string_ref_1370_fe065,
    __Cr_apply_Lambda_tuple_string_string_ref_Lambda_ref_tuple_string_string_ref_1370_36ae7,
    __Cr_apply_Lambda_tuple_vector_i32_i32_ref_Lambda_ref_tuple_vector_i32_i32_ref_1370_fad30, apply_Lambda_1b93,
    apply_Lambda_5da3, apply_Lambda_61c1, apply_Lambda_6977, apply_Lambda_6a23, apply_Lambda_ba63, apply_Lambda_bf9c,
    apply_Lambda_cb39, apply_Lambda_ce48, apply_Lambda_e907, apply_Lambda_fd58, apply_Lambda_tuple_ModuleGraphSpec_ref,
    apply_Lambda_tuple_set_i32_set_i32_ref, apply_Lambda_tuple_vector_Module_ref,
};
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpTest_u16, RegExpTest_u8};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzExtMulPairwiseTree, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::TypeCanonicalizerTest;
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_14c1, GoogleTestFixtureAdapter_4459, GoogleTestFixtureAdapter_ModuleGraphTest_a649,
    GoogleTestFixtureAdapter_TestWithContext_c75b, GoogleTestFixtureAdapter_TestWithPlatform_a22b,
    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::{AnyBase, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain_38bd, Domain_5b9d, Domain_7d8e, Domain_e303, Domain_e5c6, Domain_tuple_ModuleGraphSpec,
    Domain_tuple_WasmOpcode_Float32, Domain_tuple_WasmOpcode_Float32_Float32, Domain_tuple_i32,
    Domain_tuple_i32_i32_vector_u8, Domain_tuple_i32_i32_vector_u8_bool, Domain_tuple_set_i32_set_i32,
    Domain_tuple_string, Domain_tuple_string_Flags_vector_u16, Domain_tuple_string_Flags_vector_u8,
    Domain_tuple_string_string, Domain_tuple_vector_Module, Domain_tuple_vector_i32_i32, UntypedDomain,
};

impl UntypedFixtureDriver {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const UntypedFixtureDriver_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
    }

    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

// The interface for test fixtures with setup and teardown methods that need to
// be explicitly called by the testing framework.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureWithExplicitSetUp_vtable {
    pub destroy: unsafe fn(*mut FixtureWithExplicitSetUp),
    pub delete: unsafe fn(*mut FixtureWithExplicitSetUp),
    pub SetUp: unsafe fn(*mut FixtureWithExplicitSetUp),
    pub TearDown: unsafe fn(*mut FixtureWithExplicitSetUp),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureWithExplicitSetUp {
    pub vptr: *const rt::Table,
}

pub static FixtureWithExplicitSetUp_VTABLE: rt::Const<(rt::VTable<FixtureWithExplicitSetUp_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureWithExplicitSetUp_vtable {
            destroy: FixtureWithExplicitSetUp::dtor,
            delete: |p0| unsafe {
                FixtureWithExplicitSetUp::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| rt::pure_virtual(),
            TearDown: |p0| rt::pure_virtual(),
        },
    },));

impl FixtureWithExplicitSetUp {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const FixtureWithExplicitSetUp_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerFuzzTestFixture {
    pub base: FixtureWithExplicitSetUp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerFuzzTestFixture_vtable {
    pub destroy: unsafe fn(*mut PerFuzzTestFixture),
    pub delete: unsafe fn(*mut PerFuzzTestFixture),
    pub SetUp: unsafe fn(*mut PerFuzzTestFixture),
    pub TearDown: unsafe fn(*mut PerFuzzTestFixture),
}

pub static PerFuzzTestFixture_VTABLE: rt::Const<(rt::VTable<PerFuzzTestFixture_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: PerFuzzTestFixture::dtor,
            delete: |p0| unsafe {
                PerFuzzTestFixture::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| rt::pure_virtual(),
            TearDown: |p0| rt::pure_virtual(),
        },
    },));

impl PerFuzzTestFixture {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FixtureWithExplicitSetUp::new() };
        this.base.vptr = &raw const PerFuzzTestFixture_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureWithExplicitSetUp::dtor(this as *mut FixtureWithExplicitSetUp); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFixtureDriver_vtable {
    pub destroy: unsafe fn(*mut UntypedFixtureDriver),
    pub delete: unsafe fn(*mut UntypedFixtureDriver),
    pub RunFuzzTest: unsafe fn(*mut UntypedFixtureDriver, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut UntypedFixtureDriver, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const UntypedFixtureDriver, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const UntypedFixtureDriver),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const UntypedFixtureDriver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFixtureDriver {
    pub vptr: *const rt::Table,
}

pub static UntypedFixtureDriver_VTABLE: rt::Const<(rt::VTable<UntypedFixtureDriver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UntypedFixtureDriver_vtable {
            destroy: |p0| rt::pure_virtual(),
            delete: |p0| rt::pure_virtual(),
            RunFuzzTest: UntypedFixtureDriver::RunFuzzTest,
            RunFuzzTestIteration: UntypedFixtureDriver::RunFuzzTestIteration,
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: |p0, p1| rt::pure_virtual(),
            GetDomains: |p0, p1| rt::pure_virtual(),
        },
    },));

impl UntypedFixtureDriver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const UntypedFixtureDriver_VTABLE.0.0.slots as *const rt::Table } }
}

// Typed subinterface with functionality that depends on knowing `ValueType`.
// `SeedProvider` is the type of the function returning dynamically initialized
// seeds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_72a5 {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_i32_i32_vector_u8_bool,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_72a5_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_72a5),
    pub delete: unsafe fn(*mut TypedFixtureDriver_72a5),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_72a5, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_72a5, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_72a5, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_72a5),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_72a5),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_72a5),
}

pub static TypedFixtureDriver_72a5_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_72a5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_72a5_vtable {
            destroy: TypedFixtureDriver_72a5::dtor,
            delete: |p0| unsafe {
                TypedFixtureDriver_72a5::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver_72a5::GetSeeds,
            GetDomains: TypedFixtureDriver_72a5::GetDomains,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TypedFixtureDriver_72a5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_72a5_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_i32_i32_vector_u8_bool::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_i32_i32_vector_u8,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr),
    pub delete: unsafe fn(*mut TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr),
    pub RunFuzzTest:
        unsafe fn(*mut TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration:
        unsafe fn(*mut TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr),
    pub GetSeedsFromSeedProvider:
        unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr),
}

pub static TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr_vtable {
        destroy: TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::dtor,
        delete: |p0| unsafe {
            TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::GetSeeds,
        GetDomains: TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::GetDomains,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
    },
},));

impl TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_i32_i32_vector_u8::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_i32_void_ptr {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_i32,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_i32_void_ptr_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_tuple_i32_void_ptr),
    pub delete: unsafe fn(*mut TypedFixtureDriver_tuple_i32_void_ptr),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_tuple_i32_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_tuple_i32_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_tuple_i32_void_ptr, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_i32_void_ptr),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_tuple_i32_void_ptr),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_i32_void_ptr),
}

pub static TypedFixtureDriver_tuple_i32_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_tuple_i32_void_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_tuple_i32_void_ptr_vtable {
        destroy: TypedFixtureDriver_tuple_i32_void_ptr::dtor,
        delete: |p0| unsafe {
            TypedFixtureDriver_tuple_i32_void_ptr::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver_tuple_i32_void_ptr::GetSeeds,
        GetDomains: TypedFixtureDriver_tuple_i32_void_ptr::GetDomains,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
    },
},));

impl TypedFixtureDriver_tuple_i32_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_tuple_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_i32::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_5064 {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_7d8e,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_5064_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_5064),
    pub delete: unsafe fn(*mut TypedFixtureDriver_5064),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_5064, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_5064, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_5064, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_5064),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_5064),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_5064),
}

pub static TypedFixtureDriver_5064_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_5064_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_5064_vtable {
            destroy: TypedFixtureDriver_5064::dtor,
            delete: |p0| unsafe {
                TypedFixtureDriver_5064::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver_5064::GetSeeds,
            GetDomains: TypedFixtureDriver_5064::GetDomains,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TypedFixtureDriver_5064 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_5064_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_7d8e::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_set_i32_set_i32,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr),
    pub delete: unsafe fn(*mut TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration:
        unsafe fn(*mut TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr),
    pub GetSeedsFromSeedProvider:
        unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr),
}

pub static TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr_vtable {
        destroy: TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::dtor,
        delete: |p0| unsafe {
            TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::GetSeeds,
        GetDomains: TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::GetDomains,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
    },
},));

impl TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_set_i32_set_i32::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_string_string_void_ptr {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_string_string,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_string_string_void_ptr_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_tuple_string_string_void_ptr),
    pub delete: unsafe fn(*mut TypedFixtureDriver_tuple_string_string_void_ptr),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_tuple_string_string_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration:
        unsafe fn(*mut TypedFixtureDriver_tuple_string_string_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_tuple_string_string_void_ptr, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_string_string_void_ptr),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_tuple_string_string_void_ptr),
    pub GetSeedsFromSeedProvider:
        unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_string_string_void_ptr),
}

pub static TypedFixtureDriver_tuple_string_string_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_tuple_string_string_void_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_tuple_string_string_void_ptr_vtable {
        destroy: TypedFixtureDriver_tuple_string_string_void_ptr::dtor,
        delete: |p0| unsafe {
            TypedFixtureDriver_tuple_string_string_void_ptr::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver_tuple_string_string_void_ptr::GetSeeds,
        GetDomains: TypedFixtureDriver_tuple_string_string_void_ptr::GetDomains,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
    },
},));

impl TypedFixtureDriver_tuple_string_string_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_string_string_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_string_string::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_a40c {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_string_Flags_vector_u8,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_a40c_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_a40c),
    pub delete: unsafe fn(*mut TypedFixtureDriver_a40c),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_a40c, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_a40c, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_a40c, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_a40c),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_a40c),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_a40c),
}

pub static TypedFixtureDriver_a40c_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_a40c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_a40c_vtable {
            destroy: TypedFixtureDriver_a40c::dtor,
            delete: |p0| unsafe {
                TypedFixtureDriver_a40c::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver_a40c::GetSeeds,
            GetDomains: TypedFixtureDriver_a40c::GetDomains,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TypedFixtureDriver_a40c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_a40c_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_string_Flags_vector_u8::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_3fd3 {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_string_Flags_vector_u16,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_3fd3_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_3fd3),
    pub delete: unsafe fn(*mut TypedFixtureDriver_3fd3),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_3fd3, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_3fd3, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_3fd3, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_3fd3),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_3fd3),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_3fd3),
}

pub static TypedFixtureDriver_3fd3_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_3fd3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_3fd3_vtable {
            destroy: TypedFixtureDriver_3fd3::dtor,
            delete: |p0| unsafe {
                TypedFixtureDriver_3fd3::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver_3fd3::GetSeeds,
            GetDomains: TypedFixtureDriver_3fd3::GetDomains,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TypedFixtureDriver_3fd3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_3fd3_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_string_Flags_vector_u16::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_string_void_ptr {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_string,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_string_void_ptr_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_tuple_string_void_ptr),
    pub delete: unsafe fn(*mut TypedFixtureDriver_tuple_string_void_ptr),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_tuple_string_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_tuple_string_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_tuple_string_void_ptr, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_string_void_ptr),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_tuple_string_void_ptr),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_string_void_ptr),
}

pub static TypedFixtureDriver_tuple_string_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_tuple_string_void_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_tuple_string_void_ptr_vtable {
        destroy: TypedFixtureDriver_tuple_string_void_ptr::dtor,
        delete: |p0| unsafe {
            TypedFixtureDriver_tuple_string_void_ptr::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver_tuple_string_void_ptr::GetSeeds,
        GetDomains: TypedFixtureDriver_tuple_string_void_ptr::GetDomains,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
    },
},));

impl TypedFixtureDriver_tuple_string_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_tuple_string_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_string::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_vector_i32_i32_void_ptr {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_vector_i32_i32,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_vector_i32_i32_void_ptr_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_tuple_vector_i32_i32_void_ptr),
    pub delete: unsafe fn(*mut TypedFixtureDriver_tuple_vector_i32_i32_void_ptr),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_tuple_vector_i32_i32_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration:
        unsafe fn(*mut TypedFixtureDriver_tuple_vector_i32_i32_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr),
    pub GetSeedsFromSeedProvider:
        unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr),
}

pub static TypedFixtureDriver_tuple_vector_i32_i32_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_tuple_vector_i32_i32_void_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_tuple_vector_i32_i32_void_ptr_vtable {
        destroy: TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::dtor,
        delete: |p0| unsafe {
            TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::GetSeeds,
        GetDomains: TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::GetDomains,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
    },
},));

impl TypedFixtureDriver_tuple_vector_i32_i32_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_vector_i32_i32::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_vector_Module_void_ptr {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_vector_Module,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_vector_Module_void_ptr_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_tuple_vector_Module_void_ptr),
    pub delete: unsafe fn(*mut TypedFixtureDriver_tuple_vector_Module_void_ptr),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_tuple_vector_Module_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration:
        unsafe fn(*mut TypedFixtureDriver_tuple_vector_Module_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_tuple_vector_Module_void_ptr, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_vector_Module_void_ptr),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_tuple_vector_Module_void_ptr),
    pub GetSeedsFromSeedProvider:
        unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_vector_Module_void_ptr),
}

pub static TypedFixtureDriver_tuple_vector_Module_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_tuple_vector_Module_void_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_tuple_vector_Module_void_ptr_vtable {
        destroy: TypedFixtureDriver_tuple_vector_Module_void_ptr::dtor,
        delete: |p0| unsafe {
            TypedFixtureDriver_tuple_vector_Module_void_ptr::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver_tuple_vector_Module_void_ptr::GetSeeds,
        GetDomains: TypedFixtureDriver_tuple_vector_Module_void_ptr::GetDomains,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
    },
},));

impl TypedFixtureDriver_tuple_vector_Module_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_vector_Module_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_vector_Module::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_ModuleGraphSpec,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr),
    pub delete: unsafe fn(*mut TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration:
        unsafe fn(*mut TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr),
    pub GetSeedsFromSeedProvider:
        unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr),
}

pub static TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr_vtable {
        destroy: TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::dtor,
        delete: |p0| unsafe {
            TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::GetSeeds,
        GetDomains: TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::GetDomains,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
    },
},));

impl TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_ModuleGraphSpec::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_8994 {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_e303,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_8994_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_8994),
    pub delete: unsafe fn(*mut TypedFixtureDriver_8994),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_8994, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_8994, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_8994, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_8994),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_8994),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_8994),
}

pub static TypedFixtureDriver_8994_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_8994_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_8994_vtable {
            destroy: TypedFixtureDriver_8994::dtor,
            delete: |p0| unsafe {
                TypedFixtureDriver_8994::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver_8994::GetSeeds,
            GetDomains: TypedFixtureDriver_8994::GetDomains,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TypedFixtureDriver_8994 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_8994_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_e303::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_f2e4 {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_WasmOpcode_Float32_Float32,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_f2e4_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_f2e4),
    pub delete: unsafe fn(*mut TypedFixtureDriver_f2e4),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_f2e4, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_f2e4, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_f2e4, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_f2e4),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_f2e4),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_f2e4),
}

pub static TypedFixtureDriver_f2e4_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_f2e4_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_f2e4_vtable {
            destroy: TypedFixtureDriver_f2e4::dtor,
            delete: |p0| unsafe {
                TypedFixtureDriver_f2e4::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver_f2e4::GetSeeds,
            GetDomains: TypedFixtureDriver_f2e4::GetDomains,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TypedFixtureDriver_f2e4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_f2e4_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_WasmOpcode_Float32_Float32::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_0cf1 {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_tuple_WasmOpcode_Float32,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_0cf1_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_0cf1),
    pub delete: unsafe fn(*mut TypedFixtureDriver_0cf1),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_0cf1, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_0cf1, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_0cf1, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_0cf1),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_0cf1),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_0cf1),
}

pub static TypedFixtureDriver_0cf1_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_0cf1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_0cf1_vtable {
            destroy: TypedFixtureDriver_0cf1::dtor,
            delete: |p0| unsafe {
                TypedFixtureDriver_0cf1::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver_0cf1::GetSeeds,
            GetDomains: TypedFixtureDriver_0cf1::GetDomains,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TypedFixtureDriver_0cf1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_0cf1_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_tuple_WasmOpcode_Float32::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_abb0 {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_5b9d,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_abb0_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_abb0),
    pub delete: unsafe fn(*mut TypedFixtureDriver_abb0),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_abb0, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_abb0, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_abb0, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_abb0),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_abb0),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_abb0),
}

pub static TypedFixtureDriver_abb0_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_abb0_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_abb0_vtable {
            destroy: TypedFixtureDriver_abb0::dtor,
            delete: |p0| unsafe {
                TypedFixtureDriver_abb0::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver_abb0::GetSeeds,
            GetDomains: TypedFixtureDriver_abb0::GetDomains,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TypedFixtureDriver_abb0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_abb0_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_5b9d::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_2e7d {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_e5c6,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_2e7d_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_2e7d),
    pub delete: unsafe fn(*mut TypedFixtureDriver_2e7d),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_2e7d, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_2e7d, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_2e7d, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_2e7d),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_2e7d),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_2e7d),
}

pub static TypedFixtureDriver_2e7d_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_2e7d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_2e7d_vtable {
            destroy: TypedFixtureDriver_2e7d::dtor,
            delete: |p0| unsafe {
                TypedFixtureDriver_2e7d::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver_2e7d::GetSeeds,
            GetDomains: TypedFixtureDriver_2e7d::GetDomains,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TypedFixtureDriver_2e7d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_2e7d_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_e5c6::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_c752 {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain_38bd,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_c752_vtable {
    pub destroy: unsafe fn(*mut TypedFixtureDriver_c752),
    pub delete: unsafe fn(*mut TypedFixtureDriver_c752),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver_c752, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver_c752, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const TypedFixtureDriver_c752, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_c752),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver_c752),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver_c752),
}

pub static TypedFixtureDriver_c752_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_c752_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_c752_vtable {
            destroy: TypedFixtureDriver_c752::dtor,
            delete: |p0| unsafe {
                TypedFixtureDriver_c752::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver_c752::GetSeeds,
            GetDomains: TypedFixtureDriver_c752::GetDomains,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TypedFixtureDriver_c752 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_c752_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        Domain_38bd::dtor(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }
}

impl TypedFixtureDriver_72a5 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_i32_i32_vector_u8_bool,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_72a5_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_i32_i32_vector_u8_bool::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_i32_i32_vector_u8,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_i32_i32_vector_u8::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_tuple_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_i32,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_tuple_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_i32::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_5064 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_7d8e,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_5064_VTABLE.0.0.slots as *const rt::Table;
        Domain_7d8e::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_set_i32_set_i32,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_set_i32_set_i32::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_tuple_string_string_void_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_string_string,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_string_string_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_string_string::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_a40c {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_string_Flags_vector_u8,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_a40c_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_string_Flags_vector_u8::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_3fd3 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_string_Flags_vector_u16,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_3fd3_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_string_Flags_vector_u16::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_tuple_string_void_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_string,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_tuple_string_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_string::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_tuple_vector_i32_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_vector_i32_i32,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_vector_i32_i32::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_tuple_vector_Module_void_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_vector_Module,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_vector_Module_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_vector_Module::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_ModuleGraphSpec,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_ModuleGraphSpec::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_8994 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_e303,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_8994_VTABLE.0.0.slots as *const rt::Table;
        Domain_e303::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_f2e4 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_WasmOpcode_Float32_Float32,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_f2e4_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_WasmOpcode_Float32_Float32::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_0cf1 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_tuple_WasmOpcode_Float32,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_0cf1_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_WasmOpcode_Float32::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_abb0 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_5b9d,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_abb0_VTABLE.0.0.slots as *const rt::Table;
        Domain_5b9d::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_2e7d {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_e5c6,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_2e7d_VTABLE.0.0.slots as *const rt::Table;
        Domain_e5c6::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_c752 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain_38bd,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_c752_VTABLE.0.0.slots as *const rt::Table;
        Domain_38bd::ctor(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
        (*this).seed_provider_ = seed_provider;
    }
}

impl TypedFixtureDriver_72a5 {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_92dc::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_92dc);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_e5b8::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_e5b8);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_tuple_i32_void_ptr {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_Domain_tuple_i32_e2f4::GetSeedsFromSeedProvider(
            ret,
            this as *const FixtureDriver_Domain_tuple_i32_e2f4,
        );
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_5064 {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_cd50::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_cd50);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_aed5::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_aed5);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_tuple_string_string_void_ptr {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_fb50::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_fb50);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_a40c {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_6485::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_6485);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_3fd3 {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_a77e::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_a77e);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_tuple_string_void_ptr {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        ((**(this as *const *const TypedFixtureDriver_tuple_string_void_ptr_vtable)).GetSeedsFromSeedProvider)(
            ret, this,
        );
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_tuple_vector_i32_i32_void_ptr {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_1bca::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_1bca);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_tuple_vector_Module_void_ptr {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_4df8::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_4df8);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_1281::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_1281);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_8994 {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_116e::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_116e);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_f2e4 {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_475f::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_475f);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_0cf1 {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_78cc::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_78cc);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_abb0 {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_dfd3::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_dfd3);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_2e7d {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_e88d::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_e88d);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_c752 {
    #[inline]
    pub unsafe fn GetSeeds(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_d8bb::GetSeedsFromSeedProvider(ret, this as *const FixtureDriver_d8bb);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::reserve(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter_const_CopyableAny_ptr::new_CopyableAny_ptr_0(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        _seeds.forget();
    }
}

impl TypedFixtureDriver_72a5 {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_i32_i32_vector_u8_bool(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_i32_i32_vector_u8(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_tuple_i32_void_ptr {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_i32(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_5064 {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_6dae(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_set_i32_set_i32(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_tuple_string_string_void_ptr {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_string_string(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_a40c {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_string_Flags_vector_u8(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_3fd3 {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_string_Flags_vector_u16(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_tuple_string_void_ptr {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_string(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_tuple_vector_i32_i32_void_ptr {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_vector_i32_i32(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_tuple_vector_Module_void_ptr {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_vector_Module(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_ModuleGraphSpec(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_8994 {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_cd6f(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_f2e4 {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_WasmOpcode_Float32_Float32(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_0cf1 {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_WasmOpcode_Float32(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_abb0 {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_8a59(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_2e7d {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_e405(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_c752 {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_8815(&raw const (*this).domain_);
    }
}

impl TypedFixtureDriver_72a5 {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_tuple_i32_void_ptr {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_5064 {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_tuple_string_string_void_ptr {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_a40c {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_3fd3 {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_tuple_string_void_ptr {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_tuple_vector_i32_i32_void_ptr {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_tuple_vector_Module_void_ptr {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_8994 {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_f2e4 {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_0cf1 {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_abb0 {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_2e7d {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

impl TypedFixtureDriver_c752 {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

pub unsafe fn ForceVectorForStringView_bool_bool(src: *mut bool) -> *mut bool {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_set_i32_ref_set_i32(src: *mut set_i32) -> *mut set_i32 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_string_ref_string(src: *mut string) -> *mut string {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_vector_u8_ref_vector_u8(src: *mut vector_u8) -> *mut vector_u8 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_vector_u16_ref_vector_u16(
    src: *mut __Cr_vector_u16_afb8d,
) -> *mut __Cr_vector_u16_afb8d {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_vector_Module_ref_vector_Module(src: *mut vector_Module) -> *mut vector_Module {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_e9a2(src: *mut ModuleGraphSpec) -> *mut ModuleGraphSpec {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_Flags_ref_Flags(src: *mut Flags) -> *mut Flags {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_i32_i32(src: *mut i32) -> *mut i32 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_array_u8_16_array_u8_16(src: *mut array_u8_16) -> *mut array_u8_16 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_array_Simd128_2_array_Simd128_2(
    src: *mut array_Simd128_2,
) -> *mut array_Simd128_2 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_array_Simd128_3_array_Simd128_3(
    src: *mut array_Simd128_3,
) -> *mut array_Simd128_3 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_array_Simd128_4_array_Simd128_4(
    src: *mut array_Simd128_4,
) -> *mut array_Simd128_4 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_string_string(src: *mut string) -> *mut string {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_vector_i32_vector_i32(src: *mut vector_i32) -> *mut vector_i32 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_2412(src: *mut vector_FuzzBinopOp) -> *mut vector_FuzzBinopOp {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_u8_u8(src: *mut u8) -> *mut u8 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_Float32_Float32(src: *mut Float32) -> *mut Float32 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_Simd128_Simd128(src: *mut Simd128) -> *mut Simd128 {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_1cef(src: *mut FuzzExtMulPairwiseTree) -> *mut FuzzExtMulPairwiseTree {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

pub unsafe fn ForceVectorForStringView_WasmOpcode_WasmOpcode(src: *mut WasmOpcode) -> *mut WasmOpcode {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

// Specialization for `TargetFunction = void(BaseFixture::*)(Args...)`
//
// The new type parameters are:
//   - `BaseFixture` -- the class from which `Fixture` is derived and which has
//                      the target function.
//   - `Args...` -- the types of the target function's parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_92dc {
    pub base: TypedFixtureDriver_72a5,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_ModuleGenerationTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_92dc_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_92dc),
    pub delete: unsafe fn(*mut FixtureDriver_92dc),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_92dc, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_92dc, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_92dc, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_92dc),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_92dc),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_92dc),
}

pub static FixtureDriver_92dc_VTABLE: rt::Const<(rt::VTable<FixtureDriver_92dc_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_92dc_vtable {
            destroy: FixtureDriver_92dc::dtor,
            delete: |p0| unsafe {
                FixtureDriver_92dc::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_92dc::Test,
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_72a5::GetSeeds(p0, p1 as *const TypedFixtureDriver_72a5) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_72a5::GetDomains(p0, p1 as *const TypedFixtureDriver_72a5)
            },
            GetSeedsFromSeedProvider: FixtureDriver_92dc::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_92dc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_92dc_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ModuleGenerationTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_72a5::dtor(this as *mut TypedFixtureDriver_72a5);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_e5b8 {
    pub base: TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_ModuleGenerationTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_e5b8_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_e5b8),
    pub delete: unsafe fn(*mut FixtureDriver_e5b8),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_e5b8, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_e5b8, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_e5b8, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_e5b8),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_e5b8),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_e5b8),
}

pub static FixtureDriver_e5b8_VTABLE: rt::Const<(rt::VTable<FixtureDriver_e5b8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_e5b8_vtable {
            destroy: FixtureDriver_e5b8::dtor,
            delete: |p0| unsafe {
                FixtureDriver_e5b8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_e5b8::Test,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_e5b8::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_e5b8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_e5b8_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ModuleGenerationTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::dtor(
            this as *mut TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_Domain_tuple_i32_e2f4 {
    pub base: TypedFixtureDriver_tuple_i32_void_ptr,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_SimplifiedLoweringFuzzTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_Domain_tuple_i32_e2f4_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_Domain_tuple_i32_e2f4),
    pub delete: unsafe fn(*mut FixtureDriver_Domain_tuple_i32_e2f4),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_Domain_tuple_i32_e2f4, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_Domain_tuple_i32_e2f4, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_Domain_tuple_i32_e2f4, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_Domain_tuple_i32_e2f4),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_Domain_tuple_i32_e2f4),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_Domain_tuple_i32_e2f4),
}

pub static FixtureDriver_Domain_tuple_i32_e2f4_VTABLE: rt::Const<(
    rt::VTable<FixtureDriver_Domain_tuple_i32_e2f4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriver_Domain_tuple_i32_e2f4_vtable {
        destroy: FixtureDriver_Domain_tuple_i32_e2f4::dtor,
        delete: |p0| unsafe {
            FixtureDriver_Domain_tuple_i32_e2f4::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: FixtureDriver_Domain_tuple_i32_e2f4::Test,
        GetSeeds: |p0, p1| unsafe {
            TypedFixtureDriver_tuple_i32_void_ptr::GetSeeds(p0, p1 as *const TypedFixtureDriver_tuple_i32_void_ptr)
        },
        GetDomains: |p0, p1| unsafe {
            TypedFixtureDriver_tuple_i32_void_ptr::GetDomains(p0, p1 as *const TypedFixtureDriver_tuple_i32_void_ptr)
        },
        GetSeedsFromSeedProvider: FixtureDriver_Domain_tuple_i32_e2f4::GetSeedsFromSeedProvider,
    },
},));

impl FixtureDriver_Domain_tuple_i32_e2f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_Domain_tuple_i32_e2f4_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimplifiedLoweringFuzzTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_tuple_i32_void_ptr::dtor(this as *mut TypedFixtureDriver_tuple_i32_void_ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_cd50 {
    pub base: TypedFixtureDriver_5064,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_SimdCrossCompilerDeterminismTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_cd50_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_cd50),
    pub delete: unsafe fn(*mut FixtureDriver_cd50),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_cd50, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_cd50, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_cd50, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_cd50),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_cd50),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_cd50),
}

pub static FixtureDriver_cd50_VTABLE: rt::Const<(rt::VTable<FixtureDriver_cd50_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_cd50_vtable {
            destroy: FixtureDriver_cd50::dtor,
            delete: |p0| unsafe {
                FixtureDriver_cd50::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_cd50::Test,
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_5064::GetSeeds(p0, p1 as *const TypedFixtureDriver_5064) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_5064::GetDomains(p0, p1 as *const TypedFixtureDriver_5064)
            },
            GetSeedsFromSeedProvider: FixtureDriver_cd50::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_cd50 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_cd50_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimdCrossCompilerDeterminismTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_5064::dtor(this as *mut TypedFixtureDriver_5064);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_aed5 {
    pub base: TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_SafepointTableFuzzTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_aed5_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_aed5),
    pub delete: unsafe fn(*mut FixtureDriver_aed5),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_aed5, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_aed5, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_aed5, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_aed5),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_aed5),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_aed5),
}

pub static FixtureDriver_aed5_VTABLE: rt::Const<(rt::VTable<FixtureDriver_aed5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_aed5_vtable {
            destroy: FixtureDriver_aed5::dtor,
            delete: |p0| unsafe {
                FixtureDriver_aed5::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_aed5::Test,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_aed5::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_aed5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_aed5_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SafepointTableFuzzTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::dtor(
            this as *mut TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_6485 {
    pub base: TypedFixtureDriver_a40c,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_RegExpOneByteTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_6485_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_6485),
    pub delete: unsafe fn(*mut FixtureDriver_6485),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_6485, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_6485, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_6485, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_6485),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_6485),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_6485),
}

pub static FixtureDriver_6485_VTABLE: rt::Const<(rt::VTable<FixtureDriver_6485_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_6485_vtable {
            destroy: FixtureDriver_6485::dtor,
            delete: |p0| unsafe {
                FixtureDriver_6485::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_6485::Test,
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_a40c::GetSeeds(p0, p1 as *const TypedFixtureDriver_a40c) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_a40c::GetDomains(p0, p1 as *const TypedFixtureDriver_a40c)
            },
            GetSeedsFromSeedProvider: FixtureDriver_6485::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_6485 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_6485_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_RegExpOneByteTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_a40c::dtor(this as *mut TypedFixtureDriver_a40c);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_a77e {
    pub base: TypedFixtureDriver_3fd3,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_RegExpTwoByteTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_a77e_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_a77e),
    pub delete: unsafe fn(*mut FixtureDriver_a77e),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_a77e, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_a77e, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_a77e, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_a77e),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_a77e),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_a77e),
}

pub static FixtureDriver_a77e_VTABLE: rt::Const<(rt::VTable<FixtureDriver_a77e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_a77e_vtable {
            destroy: FixtureDriver_a77e::dtor,
            delete: |p0| unsafe {
                FixtureDriver_a77e::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_a77e::Test,
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_3fd3::GetSeeds(p0, p1 as *const TypedFixtureDriver_3fd3) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_3fd3::GetDomains(p0, p1 as *const TypedFixtureDriver_3fd3)
            },
            GetSeedsFromSeedProvider: FixtureDriver_a77e::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_a77e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_a77e_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_RegExpTwoByteTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_3fd3::dtor(this as *mut TypedFixtureDriver_3fd3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_7925 {
    pub base: TypedFixtureDriver_tuple_string_void_ptr,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_JSONTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_7925_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_7925),
    pub delete: unsafe fn(*mut FixtureDriver_7925),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_7925, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_7925, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_7925, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_7925),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_7925),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_7925),
}

pub static FixtureDriver_7925_VTABLE: rt::Const<(rt::VTable<FixtureDriver_7925_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_7925_vtable {
            destroy: FixtureDriver_7925::dtor,
            delete: |p0| unsafe {
                FixtureDriver_7925::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_7925::Test,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_7925::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_7925 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_7925_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_JSONTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_tuple_string_void_ptr::dtor(this as *mut TypedFixtureDriver_tuple_string_void_ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_4df8 {
    pub base: TypedFixtureDriver_tuple_vector_Module_void_ptr,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_TypeCanonicalizerTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_4df8_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_4df8),
    pub delete: unsafe fn(*mut FixtureDriver_4df8),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_4df8, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_4df8, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_4df8, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_4df8),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_4df8),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_4df8),
}

pub static FixtureDriver_4df8_VTABLE: rt::Const<(rt::VTable<FixtureDriver_4df8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_4df8_vtable {
            destroy: FixtureDriver_4df8::dtor,
            delete: |p0| unsafe {
                FixtureDriver_4df8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_4df8::Test,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_vector_Module_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_vector_Module_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_vector_Module_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_vector_Module_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_4df8::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_4df8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_4df8_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_TypeCanonicalizerTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_tuple_vector_Module_void_ptr::dtor(
            this as *mut TypedFixtureDriver_tuple_vector_Module_void_ptr,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_1281 {
    pub base: TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_ModuleGraphFuzzTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_1281_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_1281),
    pub delete: unsafe fn(*mut FixtureDriver_1281),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_1281, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_1281, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_1281, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_1281),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_1281),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_1281),
}

pub static FixtureDriver_1281_VTABLE: rt::Const<(rt::VTable<FixtureDriver_1281_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_1281_vtable {
            destroy: FixtureDriver_1281::dtor,
            delete: |p0| unsafe {
                FixtureDriver_1281::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_1281::Test,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_1281::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_1281 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_1281_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ModuleGraphFuzzTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::dtor(
            this as *mut TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_116e {
    pub base: TypedFixtureDriver_8994,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_SimdCrossCompilerDeterminismTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_116e_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_116e),
    pub delete: unsafe fn(*mut FixtureDriver_116e),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_116e, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_116e, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_116e, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_116e),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_116e),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_116e),
}

pub static FixtureDriver_116e_VTABLE: rt::Const<(rt::VTable<FixtureDriver_116e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_116e_vtable {
            destroy: FixtureDriver_116e::dtor,
            delete: |p0| unsafe {
                FixtureDriver_116e::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_116e::Test,
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_8994::GetSeeds(p0, p1 as *const TypedFixtureDriver_8994) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_8994::GetDomains(p0, p1 as *const TypedFixtureDriver_8994)
            },
            GetSeedsFromSeedProvider: FixtureDriver_116e::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_116e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_116e_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimdCrossCompilerDeterminismTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_8994::dtor(this as *mut TypedFixtureDriver_8994);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_475f {
    pub base: TypedFixtureDriver_f2e4,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_aab0,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_475f_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_475f),
    pub delete: unsafe fn(*mut FixtureDriver_475f),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_475f, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_475f, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_475f, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_475f),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_475f),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_475f),
}

pub static FixtureDriver_475f_VTABLE: rt::Const<(rt::VTable<FixtureDriver_475f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_475f_vtable {
            destroy: FixtureDriver_475f::dtor,
            delete: |p0| unsafe {
                FixtureDriver_475f::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_475f::Test,
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_f2e4::GetSeeds(p0, p1 as *const TypedFixtureDriver_f2e4) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_f2e4::GetDomains(p0, p1 as *const TypedFixtureDriver_f2e4)
            },
            GetSeedsFromSeedProvider: FixtureDriver_475f::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_475f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_475f_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_aab0::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_f2e4::dtor(this as *mut TypedFixtureDriver_f2e4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_78cc {
    pub base: TypedFixtureDriver_0cf1,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_aab0,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_78cc_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_78cc),
    pub delete: unsafe fn(*mut FixtureDriver_78cc),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_78cc, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_78cc, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_78cc, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_78cc),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_78cc),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_78cc),
}

pub static FixtureDriver_78cc_VTABLE: rt::Const<(rt::VTable<FixtureDriver_78cc_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_78cc_vtable {
            destroy: FixtureDriver_78cc::dtor,
            delete: |p0| unsafe {
                FixtureDriver_78cc::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_78cc::Test,
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_0cf1::GetSeeds(p0, p1 as *const TypedFixtureDriver_0cf1) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_0cf1::GetDomains(p0, p1 as *const TypedFixtureDriver_0cf1)
            },
            GetSeedsFromSeedProvider: FixtureDriver_78cc::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_78cc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_78cc_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_aab0::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_0cf1::dtor(this as *mut TypedFixtureDriver_0cf1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_dfd3 {
    pub base: TypedFixtureDriver_abb0,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_SimdCrossCompilerDeterminismTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_dfd3_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_dfd3),
    pub delete: unsafe fn(*mut FixtureDriver_dfd3),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_dfd3, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_dfd3, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_dfd3, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_dfd3),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_dfd3),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_dfd3),
}

pub static FixtureDriver_dfd3_VTABLE: rt::Const<(rt::VTable<FixtureDriver_dfd3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_dfd3_vtable {
            destroy: FixtureDriver_dfd3::dtor,
            delete: |p0| unsafe {
                FixtureDriver_dfd3::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_dfd3::Test,
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_abb0::GetSeeds(p0, p1 as *const TypedFixtureDriver_abb0) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_abb0::GetDomains(p0, p1 as *const TypedFixtureDriver_abb0)
            },
            GetSeedsFromSeedProvider: FixtureDriver_dfd3::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_dfd3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_dfd3_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimdCrossCompilerDeterminismTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_abb0::dtor(this as *mut TypedFixtureDriver_abb0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_e88d {
    pub base: TypedFixtureDriver_2e7d,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_SimdCrossCompilerDeterminismTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_e88d_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_e88d),
    pub delete: unsafe fn(*mut FixtureDriver_e88d),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_e88d, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_e88d, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_e88d, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_e88d),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_e88d),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_e88d),
}

pub static FixtureDriver_e88d_VTABLE: rt::Const<(rt::VTable<FixtureDriver_e88d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_e88d_vtable {
            destroy: FixtureDriver_e88d::dtor,
            delete: |p0| unsafe {
                FixtureDriver_e88d::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_e88d::Test,
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_2e7d::GetSeeds(p0, p1 as *const TypedFixtureDriver_2e7d) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_2e7d::GetDomains(p0, p1 as *const TypedFixtureDriver_2e7d)
            },
            GetSeedsFromSeedProvider: FixtureDriver_e88d::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_e88d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_e88d_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimdCrossCompilerDeterminismTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_2e7d::dtor(this as *mut TypedFixtureDriver_2e7d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_d8bb {
    pub base: TypedFixtureDriver_c752,
    // The fixture managed by the fixture driver.
    pub fixture_: unique_ptr_SimdCrossCompilerDeterminismTest,
    pub target_function_: rt::MemberFn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_d8bb_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_d8bb),
    pub delete: unsafe fn(*mut FixtureDriver_d8bb),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_d8bb, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_d8bb, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_d8bb, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_d8bb),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_d8bb),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_d8bb),
}

pub static FixtureDriver_d8bb_VTABLE: rt::Const<(rt::VTable<FixtureDriver_d8bb_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_d8bb_vtable {
            destroy: FixtureDriver_d8bb::dtor,
            delete: |p0| unsafe {
                FixtureDriver_d8bb::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_d8bb::Test,
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_c752::GetSeeds(p0, p1 as *const TypedFixtureDriver_c752) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_c752::GetDomains(p0, p1 as *const TypedFixtureDriver_c752)
            },
            GetSeedsFromSeedProvider: FixtureDriver_d8bb::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_d8bb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_d8bb_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimdCrossCompilerDeterminismTest::dtor(&raw mut (*this).fixture_);
        TypedFixtureDriver_c752::dtor(this as *mut TypedFixtureDriver_c752);
    }
}

impl FixtureDriver_92dc {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_i32_i32_vector_u8_bool,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_i32_i32_vector_u8_bool);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_i32_i32_vector_u8_bool::ctor(t_1.p(), domain);
            TypedFixtureDriver_72a5::ctor(
                this as *mut TypedFixtureDriver_72a5,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_92dc_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_ModuleGenerationTest::new_558f();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_e5b8 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_i32_i32_vector_u8,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_i32_i32_vector_u8);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_i32_i32_vector_u8::ctor(t_1.p(), domain);
            TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::ctor(
                this as *mut TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_e5b8_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_ModuleGenerationTest::new_558f();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_Domain_tuple_i32_e2f4 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_i32,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_i32);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_i32::ctor(t_1.p(), domain);
            TypedFixtureDriver_tuple_i32_void_ptr::ctor(
                this as *mut TypedFixtureDriver_tuple_i32_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_Domain_tuple_i32_e2f4_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimplifiedLoweringFuzzTest::new_c8cd();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_cd50 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_7d8e,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_7d8e);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_7d8e::ctor(t_1.p(), domain);
            TypedFixtureDriver_5064::ctor(
                this as *mut TypedFixtureDriver_5064,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_cd50_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimdCrossCompilerDeterminismTest::new_2968();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_aed5 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_set_i32_set_i32,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_set_i32_set_i32);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_set_i32_set_i32::ctor(t_1.p(), domain);
            TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::ctor(
                this as *mut TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_aed5_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SafepointTableFuzzTest::new_0f0b();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_6485 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_string_Flags_vector_u8,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_string_Flags_vector_u8);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_string_Flags_vector_u8::ctor(t_1.p(), domain);
            TypedFixtureDriver_a40c::ctor(
                this as *mut TypedFixtureDriver_a40c,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_6485_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_RegExpOneByteTest::new_d482();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_a77e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_string_Flags_vector_u16,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_string_Flags_vector_u16);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_string_Flags_vector_u16::ctor(t_1.p(), domain);
            TypedFixtureDriver_3fd3::ctor(
                this as *mut TypedFixtureDriver_3fd3,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_a77e_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_RegExpTwoByteTest::new_138b();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_7925 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_string,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_string);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_string::ctor(t_1.p(), domain);
            TypedFixtureDriver_tuple_string_void_ptr::ctor(
                this as *mut TypedFixtureDriver_tuple_string_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_7925_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_JSONTest::new_default_delete_JSONTest_0();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_4df8 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_vector_Module,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_vector_Module);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_vector_Module::ctor(t_1.p(), domain);
            TypedFixtureDriver_tuple_vector_Module_void_ptr::ctor(
                this as *mut TypedFixtureDriver_tuple_vector_Module_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_4df8_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_TypeCanonicalizerTest::new_5993();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_1281 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_ModuleGraphSpec,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_ModuleGraphSpec);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_ModuleGraphSpec::ctor(t_1.p(), domain);
            TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::ctor(
                this as *mut TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_1281_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_ModuleGraphFuzzTest::new_5713();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_116e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_e303,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_e303);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_e303::ctor(t_1.p(), domain);
            TypedFixtureDriver_8994::ctor(
                this as *mut TypedFixtureDriver_8994,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_116e_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimdCrossCompilerDeterminismTest::new_2968();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_475f {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_WasmOpcode_Float32_Float32,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_WasmOpcode_Float32_Float32);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_WasmOpcode_Float32_Float32::ctor(t_1.p(), domain);
            TypedFixtureDriver_f2e4::ctor(
                this as *mut TypedFixtureDriver_f2e4,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_475f_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_aab0::new_6cb8();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_78cc {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_WasmOpcode_Float32,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_WasmOpcode_Float32);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_WasmOpcode_Float32::ctor(t_1.p(), domain);
            TypedFixtureDriver_0cf1::ctor(
                this as *mut TypedFixtureDriver_0cf1,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_78cc_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_aab0::new_6cb8();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_dfd3 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_5b9d,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_5b9d);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_5b9d::ctor(t_1.p(), domain);
            TypedFixtureDriver_abb0::ctor(
                this as *mut TypedFixtureDriver_abb0,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_dfd3_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimdCrossCompilerDeterminismTest::new_2968();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_e88d {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_e5c6,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_e5c6);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_e5c6::ctor(t_1.p(), domain);
            TypedFixtureDriver_2e7d::ctor(
                this as *mut TypedFixtureDriver_2e7d,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_e88d_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimdCrossCompilerDeterminismTest::new_2968();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_d8bb {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_38bd,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_38bd);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_38bd::ctor(t_1.p(), domain);
            TypedFixtureDriver_c752::ctor(
                this as *mut TypedFixtureDriver_c752,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_d8bb_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimdCrossCompilerDeterminismTest::new_2968();
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_92dc {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_ec80((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_6a23(
            &mut FixtureDriver_92dc_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_i32_i32_vector_u8_bool(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_e5b8 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_ec80((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_6977(
            &mut FixtureDriver_e5b8_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_i32_i32_vector_u8(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_Domain_tuple_i32_e2f4 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_6a88((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        __Cr_apply_Lambda_tuple_i32_ref_Lambda_ref_tuple_i32_ref_1370_3f19a(
            &mut FixtureDriver_Domain_tuple_i32_e2f4_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_i32(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_cd50 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_de4d((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_5da3(
            &mut FixtureDriver_cd50_Test_Lambda { this_: this },
            AnyBase::GetAs_74e0(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_aed5 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_606a((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_tuple_set_i32_set_i32_ref(
            &mut FixtureDriver_aed5_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_set_i32_set_i32(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_6485 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_5ff6((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_1b93(
            &mut FixtureDriver_6485_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_string_Flags_vector_u8(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_a77e {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_7ada((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_61c1(
            &mut FixtureDriver_a77e_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_string_Flags_vector_u16(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_7925 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_JSONTest_default_delete_JSONTest((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        __Cr_apply_Lambda_tuple_string_ref_Lambda_ref_tuple_string_ref_1370_fe065(
            &mut FixtureDriver_7925_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_string(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_4df8 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_4872((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_tuple_vector_Module_ref(
            &mut FixtureDriver_4df8_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_vector_Module(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_1281 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_cd6c((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_tuple_ModuleGraphSpec_ref(
            &mut FixtureDriver_1281_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_ModuleGraphSpec(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_116e {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_de4d((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_bf9c(
            &mut FixtureDriver_116e_Test_Lambda { this_: this },
            AnyBase::GetAs_4a69(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_475f {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_de7e((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_e907(
            &mut FixtureDriver_475f_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_WasmOpcode_Float32_Float32(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_78cc {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_de7e((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_cb39(
            &mut FixtureDriver_78cc_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_WasmOpcode_Float32(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_dfd3 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_de4d((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_ce48(
            &mut FixtureDriver_dfd3_Test_Lambda { this_: this },
            AnyBase::GetAs_8c82(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_e88d {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_de4d((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_ba63(
            &mut FixtureDriver_e88d_Test_Lambda { this_: this },
            AnyBase::GetAs_7d21(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_d8bb {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_de4d((*this).fixture_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_82(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_fd58(
            &mut FixtureDriver_d8bb_Test_Lambda { this_: this },
            AnyBase::GetAs_c35f(args_untyped as *mut AnyBase),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_1281_Test_Lambda {
    pub this_: *const FixtureDriver_1281,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_7925_Test_Lambda {
    pub this_: *const FixtureDriver_7925,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_a77e_Test_Lambda {
    pub this_: *const FixtureDriver_a77e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_e5b8_Test_Lambda {
    pub this_: *const FixtureDriver_e5b8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_d8bb_Test_Lambda {
    pub this_: *const FixtureDriver_d8bb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_e88d_Test_Lambda {
    pub this_: *const FixtureDriver_e88d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_dfd3_Test_Lambda {
    pub this_: *const FixtureDriver_dfd3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_6485_Test_Lambda {
    pub this_: *const FixtureDriver_6485,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_116e_Test_Lambda {
    pub this_: *const FixtureDriver_116e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_Domain_tuple_i32_e2f4_Test_Lambda {
    pub this_: *const FixtureDriver_Domain_tuple_i32_e2f4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_4df8_Test_Lambda {
    pub this_: *const FixtureDriver_4df8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_78cc_Test_Lambda {
    pub this_: *const FixtureDriver_78cc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_cd50_Test_Lambda {
    pub this_: *const FixtureDriver_cd50,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_aed5_Test_Lambda {
    pub this_: *const FixtureDriver_aed5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_92dc_Test_Lambda {
    pub this_: *const FixtureDriver_92dc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_475f_Test_Lambda {
    pub this_: *const FixtureDriver_475f,
}

impl FixtureDriver_92dc_Test_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref_7b82(
        this: *const Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut vector_u8,
        args_4: *mut bool,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector_u8, bool), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView_i32_i32(args),
            *ForceVectorForStringView_i32_i32(args_2),
            ForceVectorForStringView_vector_u8_ref_vector_u8(args_3),
            *ForceVectorForStringView_bool_bool(args_4),
        );
    }
}

impl FixtureDriver_e5b8_Test_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref_vector_u8_ref(
        this: *const Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut vector_u8,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector_u8), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView_i32_i32(args),
            *ForceVectorForStringView_i32_i32(args_2),
            ForceVectorForStringView_vector_u8_ref_vector_u8(args_3),
        );
    }
}

impl FixtureDriver_Domain_tuple_i32_e2f4_Test_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref(this: *const Self, args: *mut i32) {
        let this_1 = (*(*this).this_).fixture_.get() as *mut SimplifiedLoweringTest;
        (*(*this).this_).target_function_.get::<unsafe fn(*mut SimplifiedLoweringTest, i32), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView_i32_i32(args),
        );
    }
}

impl FixtureDriver_cd50_Test_Lambda {
    #[inline]
    pub unsafe fn call_738e(
        this: *const Self,
        args: *mut array_Simd128_4,
        args_2: *mut FuzzExtMulPairwiseTree,
        args_3: *mut i32,
        args_4: *mut bool,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_).target_function_.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            array_Simd128_4,
            FuzzExtMulPairwiseTree,
            i32,
            bool,
        ), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView_array_Simd128_4_array_Simd128_4(args),
            *ForceVectorForStringView_1cef(args_2),
            *ForceVectorForStringView_i32_i32(args_3),
            *ForceVectorForStringView_bool_bool(args_4),
        );
    }
}

impl FixtureDriver_aed5_Test_Lambda {
    #[inline]
    pub unsafe fn call_set_i32_ref_set_i32_ref(this: *const Self, args: *mut set_i32, args_2: *mut set_i32) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut SafepointTableFuzzTest, *const set_i32, *const set_i32), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            ForceVectorForStringView_set_i32_ref_set_i32(args),
            ForceVectorForStringView_set_i32_ref_set_i32(args_2),
        );
    }
}

impl FixtureDriver_6485_Test_Lambda {
    #[inline]
    pub unsafe fn call_string_ref_20f9(
        this: *const Self,
        args: *mut string,
        args_2: *mut Flags,
        args_3: *mut vector_u8,
    ) {
        let this_1 = (*(*this).this_).fixture_.get() as *mut RegExpTest_u8;
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut RegExpTest_u8, *const string, *const Flags, *const vector_u8), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            ForceVectorForStringView_string_ref_string(args),
            ForceVectorForStringView_Flags_ref_Flags(args_2),
            ForceVectorForStringView_vector_u8_ref_vector_u8(args_3),
        );
    }
}

impl FixtureDriver_a77e_Test_Lambda {
    #[inline]
    pub unsafe fn call_string_ref_d680(
        this: *const Self,
        args: *mut string,
        args_2: *mut Flags,
        args_3: *mut __Cr_vector_u16_afb8d,
    ) {
        let this_1 = (*(*this).this_).fixture_.get() as *mut RegExpTest_u16;
        (*(*this).this_).target_function_.get::<unsafe fn(
            *mut RegExpTest_u16,
            *const string,
            *const Flags,
            *const __Cr_vector_u16_afb8d,
        ), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            ForceVectorForStringView_string_ref_string(args),
            ForceVectorForStringView_Flags_ref_Flags(args_2),
            ForceVectorForStringView_vector_u16_ref_vector_u16(args_3),
        );
    }
}

impl FixtureDriver_7925_Test_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, args: *mut string) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_).target_function_.get::<unsafe fn(*mut JSONTest, *const string), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            ForceVectorForStringView_string_ref_string(args),
        );
    }
}

impl FixtureDriver_4df8_Test_Lambda {
    #[inline]
    pub unsafe fn call_vector_Module_ref(this: *const Self, args: *mut vector_Module) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_).target_function_.get::<unsafe fn(*mut TypeCanonicalizerTest, *const vector_Module), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            ForceVectorForStringView_vector_Module_ref_vector_Module(args),
        );
    }
}

impl FixtureDriver_1281_Test_Lambda {
    #[inline]
    pub unsafe fn call_ModuleGraphSpec_ref(this: *const Self, args: *mut ModuleGraphSpec) {
        let this_1 = (*(*this).this_).fixture_.get() as *mut ModuleGraphTest;
        (*(*this).this_).target_function_.get::<unsafe fn(*mut ModuleGraphTest, *const ModuleGraphSpec), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            ForceVectorForStringView_e9a2(args),
        );
    }
}

impl FixtureDriver_116e_Test_Lambda {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref_ce97(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut array_Simd128_3,
        args_3: *mut i32,
        args_4: *mut bool,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_).target_function_.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            WasmOpcode,
            array_Simd128_3,
            i32,
            bool,
        ), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args),
            *ForceVectorForStringView_array_Simd128_3_array_Simd128_3(args_2),
            *ForceVectorForStringView_i32_i32(args_3),
            *ForceVectorForStringView_bool_bool(args_4),
        );
    }
}

impl FixtureDriver_475f_Test_Lambda {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref_d537(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut Float32,
        args_3: *mut Float32,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32, u32), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args),
            rt::same_bytes(*ForceVectorForStringView_Float32_Float32(args_2)),
            rt::same_bytes(*ForceVectorForStringView_Float32_Float32(args_3)),
        );
    }
}

impl FixtureDriver_78cc_Test_Lambda {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref_Float32_ref(this: *const Self, args: *mut WasmOpcode, args_2: *mut Float32) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args),
            rt::same_bytes(*ForceVectorForStringView_Float32_Float32(args_2)),
        );
    }
}

impl FixtureDriver_dfd3_Test_Lambda {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref_fc9b(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut WasmOpcode,
        args_3: *mut Simd128,
        args_4: *mut vector_FuzzBinopOp,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_).target_function_.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            WasmOpcode,
            WasmOpcode,
            Simd128,
            *mut vector_FuzzBinopOp,
        ), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args_2),
            *ForceVectorForStringView_Simd128_Simd128(args_3),
            &mut rt::scoped(vector_FuzzBinopOp::new_vector_FuzzBinopOp_ref(ForceVectorForStringView_2412(args_4))).0,
        );
    }
}

impl FixtureDriver_e88d_Test_Lambda {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref_7644(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut WasmOpcode,
        args_3: *mut WasmOpcode,
        args_4: *mut array_Simd128_4,
        args_5: *mut array_u8_16,
        args_6: *mut array_u8_16,
        args_7: *mut array_u8_16,
        args_8: *mut array_u8_16,
        args_9: *mut array_u8_16,
        args_10: *mut array_u8_16,
        args_11: *mut i32,
        args_12: *mut bool,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_).target_function_.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            WasmOpcode,
            WasmOpcode,
            WasmOpcode,
            array_Simd128_4,
            array_u8_16,
            array_u8_16,
            array_u8_16,
            array_u8_16,
            array_u8_16,
            array_u8_16,
            i32,
            bool,
        ), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args_2),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args_3),
            *ForceVectorForStringView_array_Simd128_4_array_Simd128_4(args_4),
            *ForceVectorForStringView_array_u8_16_array_u8_16(args_5),
            *ForceVectorForStringView_array_u8_16_array_u8_16(args_6),
            *ForceVectorForStringView_array_u8_16_array_u8_16(args_7),
            *ForceVectorForStringView_array_u8_16_array_u8_16(args_8),
            *ForceVectorForStringView_array_u8_16_array_u8_16(args_9),
            *ForceVectorForStringView_array_u8_16_array_u8_16(args_10),
            *ForceVectorForStringView_i32_i32(args_11),
            *ForceVectorForStringView_bool_bool(args_12),
        );
    }
}

impl FixtureDriver_d8bb_Test_Lambda {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref_31d2(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut WasmOpcode,
        args_3: *mut WasmOpcode,
        args_4: *mut WasmOpcode,
        args_5: *mut array_Simd128_2,
        args_6: *mut i32,
        args_7: *mut u8,
        args_8: *mut i32,
        args_9: *mut bool,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_).target_function_.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            WasmOpcode,
            WasmOpcode,
            WasmOpcode,
            WasmOpcode,
            array_Simd128_2,
            i32,
            u8,
            i32,
            bool,
        ), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args_2),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args_3),
            *ForceVectorForStringView_WasmOpcode_WasmOpcode(args_4),
            *ForceVectorForStringView_array_Simd128_2_array_Simd128_2(args_5),
            *ForceVectorForStringView_i32_i32(args_6),
            *ForceVectorForStringView_u8_u8(args_7),
            *ForceVectorForStringView_i32_i32(args_8),
            *ForceVectorForStringView_bool_bool(args_9),
        );
    }
}

impl FixtureDriver_92dc {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_72a5::seed_provider(this as *const TypedFixtureDriver_72a5)).is_null() {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_e5b8 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::seed_provider(
            this as *const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_Domain_tuple_i32_e2f4 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_tuple_i32_void_ptr::seed_provider(this as *const TypedFixtureDriver_tuple_i32_void_ptr))
            .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_cd50 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_5064::seed_provider(this as *const TypedFixtureDriver_5064)).is_null() {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_aed5 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::seed_provider(
            this as *const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_6485 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_a40c::seed_provider(this as *const TypedFixtureDriver_a40c)).is_null() {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_a77e {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_3fd3::seed_provider(this as *const TypedFixtureDriver_3fd3)).is_null() {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_7925 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_tuple_string_void_ptr::seed_provider(
            this as *const TypedFixtureDriver_tuple_string_void_ptr,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_4df8 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_tuple_vector_Module_void_ptr::seed_provider(
            this as *const TypedFixtureDriver_tuple_vector_Module_void_ptr,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_1281 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::seed_provider(
            this as *const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_116e {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_8994::seed_provider(this as *const TypedFixtureDriver_8994)).is_null() {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_475f {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_f2e4::seed_provider(this as *const TypedFixtureDriver_f2e4)).is_null() {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_78cc {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_0cf1::seed_provider(this as *const TypedFixtureDriver_0cf1)).is_null() {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_dfd3 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_abb0::seed_provider(this as *const TypedFixtureDriver_abb0)).is_null() {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_e88d {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_2e7d::seed_provider(this as *const TypedFixtureDriver_2e7d)).is_null() {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_d8bb {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_c752::seed_provider(this as *const TypedFixtureDriver_c752)).is_null() {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

// Specialization for `Fixture = NoFixture`.
// This is used for FUZZ_TEST invocations that do not require a fixture.
// TargetFunction must be `void(*)(Args...)`
//
// The new type parameters are:
//   - `Args...` -- the types of the target function's parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_fb50 {
    pub base: TypedFixtureDriver_tuple_string_string_void_ptr,
    pub target_function_: Option<unsafe fn(*const string, *const string)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_fb50_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_fb50),
    pub delete: unsafe fn(*mut FixtureDriver_fb50),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_fb50, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_fb50, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_fb50, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_fb50),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_fb50),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_fb50),
}

pub static FixtureDriver_fb50_VTABLE: rt::Const<(rt::VTable<FixtureDriver_fb50_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_fb50_vtable {
            destroy: FixtureDriver_fb50::dtor,
            delete: |p0| unsafe {
                FixtureDriver_fb50::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_fb50::Test,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_string_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_string_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_string_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_string_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_fb50::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_fb50 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TypedFixtureDriver_tuple_string_string_void_ptr::dtor(
            this as *mut TypedFixtureDriver_tuple_string_string_void_ptr,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_7529 {
    pub base: TypedFixtureDriver_tuple_string_void_ptr,
    pub target_function_: Option<unsafe fn(*mut string)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_7529_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_7529),
    pub delete: unsafe fn(*mut FixtureDriver_7529),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_7529, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_7529, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_7529, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_7529),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_7529),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_7529),
}

pub static FixtureDriver_7529_VTABLE: rt::Const<(rt::VTable<FixtureDriver_7529_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_7529_vtable {
            destroy: FixtureDriver_7529::dtor,
            delete: |p0| unsafe {
                FixtureDriver_7529::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_7529::Test,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_7529::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_7529 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TypedFixtureDriver_tuple_string_void_ptr::dtor(this as *mut TypedFixtureDriver_tuple_string_void_ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_1bca {
    pub base: TypedFixtureDriver_tuple_vector_i32_i32_void_ptr,
    pub target_function_: Option<unsafe fn(*mut vector_i32, i32)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_1bca_vtable {
    pub destroy: unsafe fn(*mut FixtureDriver_1bca),
    pub delete: unsafe fn(*mut FixtureDriver_1bca),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriver_1bca, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriver_1bca, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriver_1bca, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_1bca),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriver_1bca),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriver_1bca),
}

pub static FixtureDriver_1bca_VTABLE: rt::Const<(rt::VTable<FixtureDriver_1bca_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_1bca_vtable {
            destroy: FixtureDriver_1bca::dtor,
            delete: |p0| unsafe {
                FixtureDriver_1bca::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_1bca::Test,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_1bca::GetSeedsFromSeedProvider,
        },
    },));

impl FixtureDriver_1bca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::dtor(
            this as *mut TypedFixtureDriver_tuple_vector_i32_i32_void_ptr,
        );
    }
}

impl FixtureDriver_fb50 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: Option<unsafe fn(*const string, *const string)>,
        domain: *mut Domain_tuple_string_string,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_string_string);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_string_string::ctor(t_1.p(), domain);
            TypedFixtureDriver_tuple_string_string_void_ptr::ctor(
                this as *mut TypedFixtureDriver_tuple_string_string_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_fb50_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_7529 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: Option<unsafe fn(*mut string)>,
        domain: *mut Domain_tuple_string,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_string);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_string::ctor(t_1.p(), domain);
            TypedFixtureDriver_tuple_string_void_ptr::ctor(
                this as *mut TypedFixtureDriver_tuple_string_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_7529_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_1bca {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: Option<unsafe fn(*mut vector_i32, i32)>,
        domain: *mut Domain_tuple_vector_i32_i32,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_vector_i32_i32);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_vector_i32_i32::ctor(t_1.p(), domain);
            TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::ctor(
                this as *mut TypedFixtureDriver_tuple_vector_i32_i32_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::new_vector_CopyableAny_ref(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_1bca_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_function_ = target_function;
    }
}

impl FixtureDriver_fb50 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        __Cr_apply_Lambda_tuple_string_string_ref_Lambda_ref_tuple_string_string_ref_1370_36ae7(
            &mut FixtureDriver_fb50_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_string_string(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_7529 {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        __Cr_apply_Lambda_tuple_string_ref_Lambda_ref_tuple_string_ref_1370_9ae59(
            &mut FixtureDriver_7529_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_string(args_untyped as *mut AnyBase),
        );
    }
}

impl FixtureDriver_1bca {
    #[inline]
    pub unsafe fn Test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        __Cr_apply_Lambda_tuple_vector_i32_i32_ref_Lambda_ref_tuple_vector_i32_i32_ref_1370_fad30(
            &mut FixtureDriver_1bca_Test_Lambda { this_: this },
            AnyBase::GetAs_tuple_vector_i32_i32(args_untyped as *mut AnyBase),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_fb50_Test_Lambda {
    pub this_: *const FixtureDriver_fb50,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_1bca_Test_Lambda {
    pub this_: *const FixtureDriver_1bca,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_7529_Test_Lambda {
    pub this_: *const FixtureDriver_7529,
}

impl FixtureDriver_fb50_Test_Lambda {
    #[inline]
    pub unsafe fn call_string_ref_string_ref(this: *const Self, args: *mut string, args_2: *mut string) {
        rt::known((*(*this).this_).target_function_)(
            ForceVectorForStringView_string_ref_string(args),
            ForceVectorForStringView_string_ref_string(args_2),
        );
    }
}

impl FixtureDriver_7529_Test_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, args: *mut string) {
        {
            rt::temp!(t_1, string);
            rt::known((*(*this).this_).target_function_)({
                string::__Cr_ctor_string_ref_c350e(t_1.p(), ForceVectorForStringView_string_string(args));
                t_1.live()
            });
        }
    }
}

impl FixtureDriver_1bca_Test_Lambda {
    #[inline]
    pub unsafe fn call_vector_i32_ref_i32_ref(this: *const Self, args: *mut vector_i32, args_2: *mut i32) {
        rt::known((*(*this).this_).target_function_)(
            &mut rt::scoped(vector_i32::new_vector_i32_ref(ForceVectorForStringView_vector_i32_vector_i32(args))).0,
            *ForceVectorForStringView_i32_i32(args_2),
        );
    }
}

impl FixtureDriver_fb50 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_tuple_string_string_void_ptr::seed_provider(
            this as *const TypedFixtureDriver_tuple_string_string_void_ptr,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_7529 {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_tuple_string_void_ptr::seed_provider(
            this as *const TypedFixtureDriver_tuple_string_void_ptr,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

impl FixtureDriver_1bca {
    #[inline]
    pub unsafe fn GetSeedsFromSeedProvider(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::seed_provider(
            this as *const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

// The fixture driver for "NoFixture", which is the tag used for the FUZZ_TEST
// macro that uses no fixtures. No fixture is created.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_15de {
    pub base: FixtureDriver_fb50,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_15de_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_15de),
    pub delete: unsafe fn(*mut FixtureDriverImpl_15de),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_15de, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_15de, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_15de, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_15de),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_15de),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_15de),
}

pub static FixtureDriverImpl_15de_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_15de_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_15de_vtable {
            destroy: FixtureDriverImpl_15de::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_15de::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| unsafe { FixtureDriver_fb50::Test(p0 as *const FixtureDriver_fb50, p1) },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_string_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_string_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_string_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_string_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_fb50::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_fb50)
            },
        },
    },));

impl FixtureDriverImpl_15de {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: Option<unsafe fn(*const string, *const string)>,
        p2: *mut Domain_tuple_string_string,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_fb50::ctor(this as *mut FixtureDriver_fb50, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_15de_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_fb50::dtor(this as *mut FixtureDriver_fb50); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_ae27 {
    pub base: FixtureDriver_7529,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_ae27_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_ae27),
    pub delete: unsafe fn(*mut FixtureDriverImpl_ae27),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_ae27, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_ae27, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_ae27, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_ae27),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_ae27),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_ae27),
}

pub static FixtureDriverImpl_ae27_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_ae27_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_ae27_vtable {
            destroy: FixtureDriverImpl_ae27::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_ae27::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| unsafe { FixtureDriver_7529::Test(p0 as *const FixtureDriver_7529, p1) },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_7529::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_7529)
            },
        },
    },));

impl FixtureDriverImpl_ae27 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: Option<unsafe fn(*mut string)>,
        p2: *mut Domain_tuple_string,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_7529::ctor(this as *mut FixtureDriver_7529, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_ae27_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_7529::dtor(this as *mut FixtureDriver_7529); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_095c {
    pub base: FixtureDriver_1bca,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_095c_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_095c),
    pub delete: unsafe fn(*mut FixtureDriverImpl_095c),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_095c, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_095c, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_095c, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_095c),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_095c),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_095c),
}

pub static FixtureDriverImpl_095c_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_095c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_095c_vtable {
            destroy: FixtureDriverImpl_095c::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_095c::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| unsafe { FixtureDriver_1bca::Test(p0 as *const FixtureDriver_1bca, p1) },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_vector_i32_i32_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_1bca::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_1bca)
            },
        },
    },));

impl FixtureDriverImpl_095c {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: Option<unsafe fn(*mut vector_i32, i32)>,
        p2: *mut Domain_tuple_vector_i32_i32,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_1bca::ctor(this as *mut FixtureDriver_1bca, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_095c_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_1bca::dtor(this as *mut FixtureDriver_1bca); }
}

// The fixture driver for test fixtures with explicit setup that assume the
// "per-fuzz-test" semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_3024 {
    pub base: FixtureDriver_92dc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_3024_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_3024),
    pub delete: unsafe fn(*mut FixtureDriverImpl_3024),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_3024, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_3024, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_3024, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_3024),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_3024),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_3024),
}

pub static FixtureDriverImpl_3024_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_3024_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_3024_vtable {
            destroy: FixtureDriverImpl_3024::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_3024::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_3024::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_3024::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_92dc::Test(p0 as *const FixtureDriver_92dc, p1) },
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_72a5::GetSeeds(p0, p1 as *const TypedFixtureDriver_72a5) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_72a5::GetDomains(p0, p1 as *const TypedFixtureDriver_72a5)
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_92dc::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_92dc)
            },
        },
    },));

impl FixtureDriverImpl_3024 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_i32_i32_vector_u8_bool,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_92dc::ctor(this as *mut FixtureDriver_92dc, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_3024_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_92dc::dtor(this as *mut FixtureDriver_92dc); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_0433 {
    pub base: FixtureDriver_e5b8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_0433_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_0433),
    pub delete: unsafe fn(*mut FixtureDriverImpl_0433),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_0433, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_0433, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_0433, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_0433),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_0433),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_0433),
}

pub static FixtureDriverImpl_0433_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_0433_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_0433_vtable {
            destroy: FixtureDriverImpl_0433::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_0433::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_0433::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_0433::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_e5b8::Test(p0 as *const FixtureDriver_e5b8, p1) },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_e5b8::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_e5b8)
            },
        },
    },));

impl FixtureDriverImpl_0433 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_i32_i32_vector_u8,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_e5b8::ctor(this as *mut FixtureDriver_e5b8, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_0433_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_e5b8::dtor(this as *mut FixtureDriver_e5b8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_Domain_tuple_i32_2a76 {
    pub base: FixtureDriver_Domain_tuple_i32_e2f4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_Domain_tuple_i32_2a76_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_Domain_tuple_i32_2a76),
    pub delete: unsafe fn(*mut FixtureDriverImpl_Domain_tuple_i32_2a76),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_Domain_tuple_i32_2a76, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_Domain_tuple_i32_2a76, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_Domain_tuple_i32_2a76, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_Domain_tuple_i32_2a76),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_Domain_tuple_i32_2a76),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_Domain_tuple_i32_2a76),
}

pub static FixtureDriverImpl_Domain_tuple_i32_2a76_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImpl_Domain_tuple_i32_2a76_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImpl_Domain_tuple_i32_2a76_vtable {
        destroy: FixtureDriverImpl_Domain_tuple_i32_2a76::dtor,
        delete: |p0| unsafe {
            FixtureDriverImpl_Domain_tuple_i32_2a76::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: FixtureDriverImpl_Domain_tuple_i32_2a76::RunFuzzTest,
        RunFuzzTestIteration: FixtureDriverImpl_Domain_tuple_i32_2a76::RunFuzzTestIteration,
        Test: |p0, p1| unsafe {
            FixtureDriver_Domain_tuple_i32_e2f4::Test(p0 as *const FixtureDriver_Domain_tuple_i32_e2f4, p1)
        },
        GetSeeds: |p0, p1| unsafe {
            TypedFixtureDriver_tuple_i32_void_ptr::GetSeeds(p0, p1 as *const TypedFixtureDriver_tuple_i32_void_ptr)
        },
        GetDomains: |p0, p1| unsafe {
            TypedFixtureDriver_tuple_i32_void_ptr::GetDomains(p0, p1 as *const TypedFixtureDriver_tuple_i32_void_ptr)
        },
        GetSeedsFromSeedProvider: |p0, p1| unsafe {
            FixtureDriver_Domain_tuple_i32_e2f4::GetSeedsFromSeedProvider(
                p0,
                p1 as *const FixtureDriver_Domain_tuple_i32_e2f4,
            )
        },
    },
},));

impl FixtureDriverImpl_Domain_tuple_i32_2a76 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_i32,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_Domain_tuple_i32_e2f4::ctor(this as *mut FixtureDriver_Domain_tuple_i32_e2f4, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) =
            &raw const FixtureDriverImpl_Domain_tuple_i32_2a76_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FixtureDriver_Domain_tuple_i32_e2f4::dtor(this as *mut FixtureDriver_Domain_tuple_i32_e2f4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_ff54 {
    pub base: FixtureDriver_cd50,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_ff54_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_ff54),
    pub delete: unsafe fn(*mut FixtureDriverImpl_ff54),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_ff54, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_ff54, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_ff54, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_ff54),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_ff54),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_ff54),
}

pub static FixtureDriverImpl_ff54_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_ff54_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_ff54_vtable {
            destroy: FixtureDriverImpl_ff54::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_ff54::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_ff54::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_ff54::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_cd50::Test(p0 as *const FixtureDriver_cd50, p1) },
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_5064::GetSeeds(p0, p1 as *const TypedFixtureDriver_5064) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_5064::GetDomains(p0, p1 as *const TypedFixtureDriver_5064)
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_cd50::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_cd50)
            },
        },
    },));

impl FixtureDriverImpl_ff54 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_7d8e,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_cd50::ctor(this as *mut FixtureDriver_cd50, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_ff54_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_cd50::dtor(this as *mut FixtureDriver_cd50); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_d387 {
    pub base: FixtureDriver_aed5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_d387_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_d387),
    pub delete: unsafe fn(*mut FixtureDriverImpl_d387),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_d387, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_d387, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_d387, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_d387),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_d387),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_d387),
}

pub static FixtureDriverImpl_d387_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_d387_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_d387_vtable {
            destroy: FixtureDriverImpl_d387::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_d387::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_d387::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_d387::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_aed5::Test(p0 as *const FixtureDriver_aed5, p1) },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_aed5::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_aed5)
            },
        },
    },));

impl FixtureDriverImpl_d387 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_set_i32_set_i32,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_aed5::ctor(this as *mut FixtureDriver_aed5, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_d387_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_aed5::dtor(this as *mut FixtureDriver_aed5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_9c25 {
    pub base: FixtureDriver_6485,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_9c25_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_9c25),
    pub delete: unsafe fn(*mut FixtureDriverImpl_9c25),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_9c25, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_9c25, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_9c25, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_9c25),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_9c25),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_9c25),
}

pub static FixtureDriverImpl_9c25_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_9c25_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_9c25_vtable {
            destroy: FixtureDriverImpl_9c25::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_9c25::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_9c25::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_9c25::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_6485::Test(p0 as *const FixtureDriver_6485, p1) },
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_a40c::GetSeeds(p0, p1 as *const TypedFixtureDriver_a40c) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_a40c::GetDomains(p0, p1 as *const TypedFixtureDriver_a40c)
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_6485::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_6485)
            },
        },
    },));

impl FixtureDriverImpl_9c25 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_string_Flags_vector_u8,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_6485::ctor(this as *mut FixtureDriver_6485, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_9c25_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_6485::dtor(this as *mut FixtureDriver_6485); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_a6e7 {
    pub base: FixtureDriver_a77e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_a6e7_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_a6e7),
    pub delete: unsafe fn(*mut FixtureDriverImpl_a6e7),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_a6e7, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_a6e7, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_a6e7, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_a6e7),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_a6e7),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_a6e7),
}

pub static FixtureDriverImpl_a6e7_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_a6e7_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_a6e7_vtable {
            destroy: FixtureDriverImpl_a6e7::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_a6e7::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_a6e7::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_a6e7::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_a77e::Test(p0 as *const FixtureDriver_a77e, p1) },
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_3fd3::GetSeeds(p0, p1 as *const TypedFixtureDriver_3fd3) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_3fd3::GetDomains(p0, p1 as *const TypedFixtureDriver_3fd3)
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_a77e::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_a77e)
            },
        },
    },));

impl FixtureDriverImpl_a6e7 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_string_Flags_vector_u16,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_a77e::ctor(this as *mut FixtureDriver_a77e, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_a6e7_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_a77e::dtor(this as *mut FixtureDriver_a77e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_8556 {
    pub base: FixtureDriver_7925,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_8556_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_8556),
    pub delete: unsafe fn(*mut FixtureDriverImpl_8556),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_8556, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_8556, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_8556, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_8556),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_8556),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_8556),
}

pub static FixtureDriverImpl_8556_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_8556_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_8556_vtable {
            destroy: FixtureDriverImpl_8556::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_8556::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_8556::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_8556::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_7925::Test(p0 as *const FixtureDriver_7925, p1) },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_7925::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_7925)
            },
        },
    },));

impl FixtureDriverImpl_8556 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_string,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_7925::ctor(this as *mut FixtureDriver_7925, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_8556_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_7925::dtor(this as *mut FixtureDriver_7925); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_b29e {
    pub base: FixtureDriver_4df8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_b29e_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_b29e),
    pub delete: unsafe fn(*mut FixtureDriverImpl_b29e),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_b29e, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_b29e, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_b29e, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_b29e),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_b29e),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_b29e),
}

pub static FixtureDriverImpl_b29e_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_b29e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_b29e_vtable {
            destroy: FixtureDriverImpl_b29e::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_b29e::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_b29e::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_b29e::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_4df8::Test(p0 as *const FixtureDriver_4df8, p1) },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_vector_Module_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_vector_Module_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_vector_Module_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_vector_Module_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_4df8::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_4df8)
            },
        },
    },));

impl FixtureDriverImpl_b29e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_vector_Module,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_4df8::ctor(this as *mut FixtureDriver_4df8, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_b29e_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_4df8::dtor(this as *mut FixtureDriver_4df8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_72ec {
    pub base: FixtureDriver_1281,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_72ec_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_72ec),
    pub delete: unsafe fn(*mut FixtureDriverImpl_72ec),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_72ec, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_72ec, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_72ec, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_72ec),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_72ec),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_72ec),
}

pub static FixtureDriverImpl_72ec_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_72ec_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_72ec_vtable {
            destroy: FixtureDriverImpl_72ec::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_72ec::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_72ec::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_72ec::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_1281::Test(p0 as *const FixtureDriver_1281, p1) },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::GetSeeds(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr::GetDomains(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_1281::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_1281)
            },
        },
    },));

impl FixtureDriverImpl_72ec {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_ModuleGraphSpec,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_1281::ctor(this as *mut FixtureDriver_1281, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_72ec_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_1281::dtor(this as *mut FixtureDriver_1281); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_636c {
    pub base: FixtureDriver_116e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_636c_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_636c),
    pub delete: unsafe fn(*mut FixtureDriverImpl_636c),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_636c, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_636c, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_636c, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_636c),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_636c),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_636c),
}

pub static FixtureDriverImpl_636c_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_636c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_636c_vtable {
            destroy: FixtureDriverImpl_636c::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_636c::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_636c::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_636c::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_116e::Test(p0 as *const FixtureDriver_116e, p1) },
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_8994::GetSeeds(p0, p1 as *const TypedFixtureDriver_8994) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_8994::GetDomains(p0, p1 as *const TypedFixtureDriver_8994)
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_116e::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_116e)
            },
        },
    },));

impl FixtureDriverImpl_636c {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_e303,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_116e::ctor(this as *mut FixtureDriver_116e, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_636c_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_116e::dtor(this as *mut FixtureDriver_116e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_281c {
    pub base: FixtureDriver_475f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_281c_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_281c),
    pub delete: unsafe fn(*mut FixtureDriverImpl_281c),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_281c, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_281c, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_281c, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_281c),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_281c),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_281c),
}

pub static FixtureDriverImpl_281c_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_281c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_281c_vtable {
            destroy: FixtureDriverImpl_281c::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_281c::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_281c::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_281c::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_475f::Test(p0 as *const FixtureDriver_475f, p1) },
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_f2e4::GetSeeds(p0, p1 as *const TypedFixtureDriver_f2e4) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_f2e4::GetDomains(p0, p1 as *const TypedFixtureDriver_f2e4)
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_475f::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_475f)
            },
        },
    },));

impl FixtureDriverImpl_281c {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_WasmOpcode_Float32_Float32,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_475f::ctor(this as *mut FixtureDriver_475f, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_281c_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_475f::dtor(this as *mut FixtureDriver_475f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_94cb {
    pub base: FixtureDriver_78cc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_94cb_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_94cb),
    pub delete: unsafe fn(*mut FixtureDriverImpl_94cb),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_94cb, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_94cb, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_94cb, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_94cb),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_94cb),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_94cb),
}

pub static FixtureDriverImpl_94cb_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_94cb_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_94cb_vtable {
            destroy: FixtureDriverImpl_94cb::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_94cb::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_94cb::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_94cb::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_78cc::Test(p0 as *const FixtureDriver_78cc, p1) },
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_0cf1::GetSeeds(p0, p1 as *const TypedFixtureDriver_0cf1) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_0cf1::GetDomains(p0, p1 as *const TypedFixtureDriver_0cf1)
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_78cc::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_78cc)
            },
        },
    },));

impl FixtureDriverImpl_94cb {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_WasmOpcode_Float32,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_78cc::ctor(this as *mut FixtureDriver_78cc, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_94cb_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_78cc::dtor(this as *mut FixtureDriver_78cc); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_5dd9 {
    pub base: FixtureDriver_dfd3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_5dd9_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_5dd9),
    pub delete: unsafe fn(*mut FixtureDriverImpl_5dd9),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_5dd9, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_5dd9, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_5dd9, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_5dd9),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_5dd9),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_5dd9),
}

pub static FixtureDriverImpl_5dd9_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_5dd9_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_5dd9_vtable {
            destroy: FixtureDriverImpl_5dd9::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_5dd9::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_5dd9::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_5dd9::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_dfd3::Test(p0 as *const FixtureDriver_dfd3, p1) },
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_abb0::GetSeeds(p0, p1 as *const TypedFixtureDriver_abb0) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_abb0::GetDomains(p0, p1 as *const TypedFixtureDriver_abb0)
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_dfd3::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_dfd3)
            },
        },
    },));

impl FixtureDriverImpl_5dd9 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_5b9d,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_dfd3::ctor(this as *mut FixtureDriver_dfd3, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_5dd9_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_dfd3::dtor(this as *mut FixtureDriver_dfd3); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_9880 {
    pub base: FixtureDriver_e88d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_9880_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_9880),
    pub delete: unsafe fn(*mut FixtureDriverImpl_9880),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_9880, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_9880, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_9880, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_9880),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_9880),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_9880),
}

pub static FixtureDriverImpl_9880_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_9880_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_9880_vtable {
            destroy: FixtureDriverImpl_9880::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_9880::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_9880::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_9880::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_e88d::Test(p0 as *const FixtureDriver_e88d, p1) },
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_2e7d::GetSeeds(p0, p1 as *const TypedFixtureDriver_2e7d) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_2e7d::GetDomains(p0, p1 as *const TypedFixtureDriver_2e7d)
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_e88d::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_e88d)
            },
        },
    },));

impl FixtureDriverImpl_9880 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_e5c6,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_e88d::ctor(this as *mut FixtureDriver_e88d, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_9880_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_e88d::dtor(this as *mut FixtureDriver_e88d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_4abb {
    pub base: FixtureDriver_d8bb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl_4abb_vtable {
    pub destroy: unsafe fn(*mut FixtureDriverImpl_4abb),
    pub delete: unsafe fn(*mut FixtureDriverImpl_4abb),
    pub RunFuzzTest: unsafe fn(*mut FixtureDriverImpl_4abb, *mut absl_AnyInvocable_fn_fa15c),
    pub RunFuzzTestIteration: unsafe fn(*mut FixtureDriverImpl_4abb, *mut absl_AnyInvocable_fn_fa15c),
    pub Test: unsafe fn(*const FixtureDriverImpl_4abb, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_4abb),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl_4abb),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const FixtureDriverImpl_4abb),
}

pub static FixtureDriverImpl_4abb_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_4abb_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_4abb_vtable {
            destroy: FixtureDriverImpl_4abb::dtor,
            delete: |p0| unsafe {
                FixtureDriverImpl_4abb::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_4abb::RunFuzzTest,
            RunFuzzTestIteration: FixtureDriverImpl_4abb::RunFuzzTestIteration,
            Test: |p0, p1| unsafe { FixtureDriver_d8bb::Test(p0 as *const FixtureDriver_d8bb, p1) },
            GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_c752::GetSeeds(p0, p1 as *const TypedFixtureDriver_c752) },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_c752::GetDomains(p0, p1 as *const TypedFixtureDriver_c752)
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_d8bb::GetSeedsFromSeedProvider(p0, p1 as *const FixtureDriver_d8bb)
            },
        },
    },));

impl FixtureDriverImpl_4abb {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_38bd,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_d8bb::ctor(this as *mut FixtureDriver_d8bb, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_4abb_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixtureDriver_d8bb::dtor(this as *mut FixtureDriver_d8bb); }
}

impl FixtureDriverImpl_3024 {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_ModuleGenerationTest::op_assign_unique_ptr_ModuleGenerationTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_ModuleGenerationTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(this_2);
        unique_ptr_ModuleGenerationTest::op_assign(&raw mut (*this).base.fixture_, std::ptr::null_mut::<rt::c_void>());
    }
}

impl FixtureDriverImpl_0433 {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_ModuleGenerationTest::op_assign_unique_ptr_ModuleGenerationTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_ModuleGenerationTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(this_2);
        unique_ptr_ModuleGenerationTest::op_assign(&raw mut (*this).base.fixture_, std::ptr::null_mut::<rt::c_void>());
    }
}

impl FixtureDriverImpl_Domain_tuple_i32_2a76 {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_SimplifiedLoweringFuzzTest::op_assign_unique_ptr_SimplifiedLoweringFuzzTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_SimplifiedLoweringFuzzTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_4459;
        GoogleTestFixtureAdapter_4459::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_4459;
        GoogleTestFixtureAdapter_4459::TearDown(this_2);
        unique_ptr_SimplifiedLoweringFuzzTest::op_assign(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl FixtureDriverImpl_ff54 {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign_unique_ptr_SimdCrossCompilerDeterminismTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_1a97()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl FixtureDriverImpl_d387 {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_SafepointTableFuzzTest::op_assign_unique_ptr_SafepointTableFuzzTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_SafepointTableFuzzTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture;
        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture;
        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDown(this_2);
        unique_ptr_SafepointTableFuzzTest::op_assign(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl FixtureDriverImpl_9c25 {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_RegExpOneByteTest::op_assign_unique_ptr_RegExpOneByteTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_RegExpOneByteTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(this_2);
        unique_ptr_RegExpOneByteTest::op_assign(&raw mut (*this).base.fixture_, std::ptr::null_mut::<rt::c_void>());
    }
}

impl FixtureDriverImpl_a6e7 {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_RegExpTwoByteTest::op_assign_unique_ptr_RegExpTwoByteTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_RegExpTwoByteTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(this_2);
        unique_ptr_RegExpTwoByteTest::op_assign(&raw mut (*this).base.fixture_, std::ptr::null_mut::<rt::c_void>());
    }
}

impl FixtureDriverImpl_8556 {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_JSONTest::op_assign_unique_ptr_JSONTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_JSONTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(this_2);
        unique_ptr_JSONTest::op_assign(&raw mut (*this).base.fixture_, std::ptr::null_mut::<rt::c_void>());
    }
}

impl FixtureDriverImpl_b29e {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_TypeCanonicalizerTest::op_assign_unique_ptr_TypeCanonicalizerTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_TypeCanonicalizerTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b;
        GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b;
        GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDown(this_2);
        unique_ptr_TypeCanonicalizerTest::op_assign(&raw mut (*this).base.fixture_, std::ptr::null_mut::<rt::c_void>());
    }
}

impl FixtureDriverImpl_72ec {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_ModuleGraphFuzzTest::op_assign_unique_ptr_ModuleGraphFuzzTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_ModuleGraphFuzzTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649;
        GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649;
        GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDown(this_2);
        unique_ptr_ModuleGraphFuzzTest::op_assign(&raw mut (*this).base.fixture_, std::ptr::null_mut::<rt::c_void>());
    }
}

impl FixtureDriverImpl_636c {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign_unique_ptr_SimdCrossCompilerDeterminismTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_1a97()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl FixtureDriverImpl_281c {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_aab0::op_assign_unique_ptr_aab0_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_0132()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_aab0::op_assign(&raw mut (*this).base.fixture_, std::ptr::null_mut::<rt::c_void>());
    }
}

impl FixtureDriverImpl_94cb {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_aab0::op_assign_unique_ptr_aab0_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_0132()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_aab0::op_assign(&raw mut (*this).base.fixture_, std::ptr::null_mut::<rt::c_void>());
    }
}

impl FixtureDriverImpl_5dd9 {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign_unique_ptr_SimdCrossCompilerDeterminismTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_1a97()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl FixtureDriverImpl_9880 {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign_unique_ptr_SimdCrossCompilerDeterminismTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_1a97()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl FixtureDriverImpl_4abb {
    #[inline]
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut absl_AnyInvocable_fn_fa15c) {
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign_unique_ptr_SimdCrossCompilerDeterminismTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_1a97()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        internal_any_invocable_Impl_fn_53605::call(run_test as *mut internal_any_invocable_Impl_fn_53605);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl FixtureDriverImpl_3024 {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_0433 {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_Domain_tuple_i32_2a76 {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_ff54 {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_d387 {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_9c25 {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_a6e7 {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_8556 {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_b29e {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_72ec {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_636c {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_281c {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_94cb {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_5dd9 {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_9880 {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}

impl FixtureDriverImpl_4abb {
    #[inline]
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut absl_AnyInvocable_fn_fa15c) {
        internal_any_invocable_Impl_fn_53605::call(run_iteration as *mut internal_any_invocable_Impl_fn_53605);
    }
}
