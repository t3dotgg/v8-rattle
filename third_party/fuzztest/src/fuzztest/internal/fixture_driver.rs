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

use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphFuzzTest, ModuleGraphSpec, ModuleGraphTest};
use crate::imports::ctor_i8_ptr_i32_i8_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, op_eq, unique_ptr_JSONTest, unique_ptr_ModuleGenerationTest,
    unique_ptr_ModuleGraphFuzzTest, unique_ptr_RegExpOneByteTest, unique_ptr_RegExpTwoByteTest,
    unique_ptr_SafepointTableFuzzTest, unique_ptr_SimdCrossCompilerDeterminismTest,
    unique_ptr_SimplifiedLoweringFuzzTest, unique_ptr_TypeCanonicalizerTest, unique_ptr_aab0,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_CopyableAny, vector_FuzzBinopOp, vector_JsType, vector_Module, vector_i32,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::set::set_i32;
use crate::lib::string::{basic_string, string___short};
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::Impl_fn;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::tuple::{
    __Cr_apply_Lambda_ref_T_1370_d2f71, __Cr_tuple_39ed7, __Cr_tuple_5e5fd, __Cr_tuple_78ba7, tuple_WasmOpcode_25df,
    tuple_WasmOpcode_7741, tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32,
    tuple_WasmOpcode_ca5a, tuple_array_Simd128_4_a123, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool,
    tuple_set_i32_set_i32, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8, tuple_string_string,
    tuple_vector_i32_i32,
};
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::{SimplifiedLoweringFuzzTest, SimplifiedLoweringTest};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_2443, make_unique_JSONTest_0, make_unique_ModuleGenerationTest_0, make_unique_ModuleGraphFuzzTest_0,
    make_unique_RegExpOneByteTest_0, make_unique_RegExpTwoByteTest_0, make_unique_SafepointTableFuzzTest_0,
    make_unique_SimplifiedLoweringFuzzTest_0, make_unique_TypeCanonicalizerTest_0, make_unique_bcb0,
};
use crate::test_::unittests::copies::lib::tuple::{
    __Cr_apply_Lambda_tuple_i32_ref_Lambda_ref_tuple_i32_ref_1370_3f19a,
    __Cr_apply_Lambda_tuple_string_ref_Lambda_ref_tuple_string_ref_1370_9ae59,
    __Cr_apply_Lambda_tuple_string_string_ref_Lambda_ref_tuple_string_string_ref_1370_36ae7,
    __Cr_apply_Lambda_tuple_vector_i32_i32_ref_Lambda_ref_tuple_vector_i32_i32_ref_1370_fad30, apply_Lambda_1b93,
    apply_Lambda_5da3, apply_Lambda_61c1, apply_Lambda_6977, apply_Lambda_6a23, apply_Lambda_ba63, apply_Lambda_bf9c,
    apply_Lambda_cb39, apply_Lambda_ce48, apply_Lambda_e907, apply_Lambda_fd58, apply_Lambda_tuple_ModuleGraphSpec_ref,
    apply_Lambda_tuple_set_i32_set_i32_ref,
};
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTest, RegExpTwoByteTest};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::SimdCrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::TypeCanonicalizerTest;
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_14c1, GoogleTestFixtureAdapter_4459, GoogleTestFixtureAdapter_ModuleGraphTest_a649,
    GoogleTestFixtureAdapter_TestWithContext_c75b, GoogleTestFixtureAdapter_TestWithPlatform_a22b,
    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::{AnyBase, CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, Domain_tuple_string, UntypedDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    TypedDomainConcept, TypedDomainConcept_tuple_string,
};

impl UntypedFixtureDriver {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const UntypedFixtureDriver_VTABLE.0.0.slots as *const rt::Table;
    }

    // DESIGN - FuzzTest runtime and fixture driver should follow the protocol
    // below to run a fuzz test and its iterations:
    //
    // For any fuzz test, runtime calls `RunFuzzTest(run_test)` {
    //   Fixture driver sets up the per-test fixture;
    //   Fixture driver calls `run_test` {
    //     Runtime runs fuzzing loop - for each iteration, runtime calls
    //     `RunFuzzTestIteration(run_iteration)` {
    //       Fixture driver sets up per-iteration fixture;
    //       Fixture driver calls `run_iteration` {
    //         Runtime calls `Test(...)` {
    //           Fixture driver runs the property function;
    //         }
    //       }
    //       Fixture driver tears down the per-iteration fixture;
    //     }
    //   }
    //   Fixture driver tears down the per-test fixture;
    // }
    //
    // The reason for the nested callbacks is to support complex setup e.g.
    // where the fixutre needs to run the test in a thread whose lifetime
    // is limited within the setup.

    /// SetUp-Run-TearDowns a fuzz test using a move-only callback which should be
    /// called once and only once.
    pub unsafe fn RunFuzzTest(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        Impl_fn::call(run_test as *mut Impl_fn);
    }

    /// SetUp-Run-TearDowns a test iteration using a move-only callback which
    /// should be called once and only once.
    pub unsafe fn RunFuzzTestIteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl_fn>) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

/// The interface for test fixtures with setup and teardown methods that need to
/// be explicitly called by the testing framework.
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
    pub RunFuzzTest: unsafe fn(*mut UntypedFixtureDriver, *mut AnyInvocable<Impl_fn>),
    pub RunFuzzTestIteration: unsafe fn(*mut UntypedFixtureDriver, *mut AnyInvocable<Impl_fn>),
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

/// Typed subinterface with functionality that depends on knowing `ValueType`.
/// `SeedProvider` is the type of the function returning dynamically initialized
/// seeds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver<ValueType> {
    pub base: UntypedFixtureDriver,
    pub domain_: Domain<ValueType>,
    pub seeds_: vector_CopyableAny,
    pub seed_provider_: *const *mut rt::c_void,
    pub _of: std::marker::PhantomData<ValueType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver_vtable<ValueType> {
    pub destroy: unsafe fn(*mut TypedFixtureDriver<ValueType>),
    pub delete: unsafe fn(*mut TypedFixtureDriver<ValueType>),
    pub RunFuzzTest: unsafe fn(*mut TypedFixtureDriver<ValueType>, *mut AnyInvocable<Impl_fn>),
    pub RunFuzzTestIteration: unsafe fn(*mut TypedFixtureDriver<ValueType>, *mut AnyInvocable<Impl_fn>),
    pub Test: unsafe fn(*const TypedFixtureDriver<ValueType>, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver<ValueType>),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver<ValueType>),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const TypedFixtureDriver<ValueType>),
    pub _of: std::marker::PhantomData<ValueType>,
}

pub static TypedFixtureDriver_72a5_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<tuple_i32_i32_vector_u8_bool>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<tuple_i32_i32_vector_u8_bool> {
        destroy: TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::internal_dtor_6db9c,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::internal_dtor_6db9c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::internal_GetSeeds_const_704ea,
        GetDomains: TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::internal_GetDomains_const_605d6,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<tuple_i32_i32_vector_u8_bool> {
    #[inline]
    pub unsafe fn internal_dtor_6db9c(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_72a5_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_i32_i32_vector_u8_bool>::dtor::<
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *mut TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                *const CopyableAny,
            ),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        domain: *mut Domain<tuple_i32_i32_vector_u8_bool>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_72a5_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_i32_i32_vector_u8_bool>::ctor_Domain_tuple_i32_i32_vector_u8_bool_ref(
            &raw mut (*this).domain_,
            domain,
        );
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_704ea(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_GetSeedsFromSeedProvider_const_9e565(ret, this as *const internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_605d6(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_i32_i32_vector_u8_bool(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<tuple_i32_i32_vector_u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<tuple_i32_i32_vector_u8> {
        destroy: TypedFixtureDriver::<tuple_i32_i32_vector_u8>::internal_dtor_0702f,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple_i32_i32_vector_u8>::internal_dtor_0702f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<tuple_i32_i32_vector_u8>::internal_GetSeeds_const_2f83c,
        GetDomains: TypedFixtureDriver::<tuple_i32_i32_vector_u8>::internal_GetDomains_const_0fe9a,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<tuple_i32_i32_vector_u8> {
    #[inline]
    pub unsafe fn internal_dtor_0702f(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_i32_i32_vector_u8>::dtor::<
            unsafe fn(*mut tuple_i32_i32_vector_u8, *mut TypedDomainConcept<tuple_i32_i32_vector_u8>, BitGenRef),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8>,
                *const CopyableAny,
            ),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32_i32_vector_u8(
        this: *mut Self,
        domain: *mut Domain<tuple_i32_i32_vector_u8>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_i32_i32_vector_u8_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_i32_i32_vector_u8>::ctor_Domain_tuple_i32_i32_vector_u8_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_2f83c(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_GetSeedsFromSeedProvider_const_ab4a0(ret, this as *const internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_0fe9a(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_i32_i32_vector_u8(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_tuple_i32_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<__Cr_tuple_39ed7<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<__Cr_tuple_39ed7<i32>> {
        destroy: TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::internal_dtor_1e78f,
        delete: |p0| unsafe {
            TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::internal_dtor_1e78f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::internal_GetSeeds_const_e2143,
        GetDomains: TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::internal_GetDomains_const_ab535,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<__Cr_tuple_39ed7<i32>> {
    #[inline]
    pub unsafe fn internal_dtor_1e78f(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_tuple_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<__Cr_tuple_39ed7<i32>>::dtor::<
            unsafe fn(*mut TypedDomainConcept<__Cr_tuple_39ed7<i32>>, BitGenRef) -> __Cr_tuple_39ed7<i32>,
            unsafe fn(*const TypedDomainConcept<__Cr_tuple_39ed7<i32>>, *const CopyableAny) -> __Cr_tuple_39ed7<i32>,
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32(
        this: *mut Self,
        domain: *mut Domain<__Cr_tuple_39ed7<i32>>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_tuple_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain::<__Cr_tuple_39ed7<i32>>::ctor_Domain_tuple_i32_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_e2143(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_Domain_tuple_i32_e2f4::internal_GetSeedsFromSeedProvider_const_39881(
            ret,
            this as *const FixtureDriver_Domain_tuple_i32_e2f4,
        );
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_ab535(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_i32(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_5064_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<tuple_array_Simd128_4_a123>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<tuple_array_Simd128_4_a123> {
        destroy: TypedFixtureDriver::<tuple_array_Simd128_4_a123>::internal_dtor_259bb,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple_array_Simd128_4_a123>::internal_dtor_259bb(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<tuple_array_Simd128_4_a123>::internal_GetSeeds_const_5d434,
        GetDomains: TypedFixtureDriver::<tuple_array_Simd128_4_a123>::internal_GetDomains_const_27145,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<tuple_array_Simd128_4_a123> {
    #[inline]
    pub unsafe fn internal_dtor_259bb(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_5064_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_array_Simd128_4_a123>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_array_Simd128_4_a123>, BitGenRef) -> tuple_array_Simd128_4_a123,
            unsafe fn(
                *const TypedDomainConcept<tuple_array_Simd128_4_a123>,
                *const CopyableAny,
            ) -> tuple_array_Simd128_4_a123,
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_7d8e(
        this: *mut Self,
        domain: *mut Domain<tuple_array_Simd128_4_a123>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_5064_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_array_Simd128_4_a123>::ctor_Domain_7d8e_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_5d434(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>::internal_GetSeedsFromSeedProvider_const_1cbf4(ret, this as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_27145(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_6dae(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<tuple_set_i32_set_i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<tuple_set_i32_set_i32> {
        destroy: TypedFixtureDriver::<tuple_set_i32_set_i32>::internal_dtor_b811b,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple_set_i32_set_i32>::internal_dtor_b811b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<tuple_set_i32_set_i32>::internal_GetSeeds_const_85ab5,
        GetDomains: TypedFixtureDriver::<tuple_set_i32_set_i32>::internal_GetDomains_const_921ae,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<tuple_set_i32_set_i32> {
    #[inline]
    pub unsafe fn internal_dtor_b811b(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_set_i32_set_i32>::dtor::<
            unsafe fn(*mut tuple_set_i32_set_i32, *mut TypedDomainConcept<tuple_set_i32_set_i32>, BitGenRef),
            unsafe fn(*mut tuple_set_i32_set_i32, *const TypedDomainConcept<tuple_set_i32_set_i32>, *const CopyableAny),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_set_i32_set_i32(
        this: *mut Self,
        domain: *mut Domain<tuple_set_i32_set_i32>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_set_i32_set_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_set_i32_set_i32>::ctor_Domain_tuple_set_i32_set_i32_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_85ab5(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_GetSeedsFromSeedProvider_const_ed2f2(ret, this as *const internal_FixtureDriver_24c93<SafepointTableFuzzTest, tuple_set_i32_set_i32>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_921ae(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_set_i32_set_i32(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_tuple_string_string_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<tuple_string_string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<tuple_string_string> {
        destroy: TypedFixtureDriver::<tuple_string_string>::internal_dtor_79c79,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple_string_string>::internal_dtor_79c79(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<tuple_string_string>::internal_GetSeeds_const_ea9b0,
        GetDomains: TypedFixtureDriver::<tuple_string_string>::internal_GetDomains_const_7ba17,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<tuple_string_string> {
    #[inline]
    pub unsafe fn internal_dtor_79c79(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_string_string_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_string_string>::dtor::<
            unsafe fn(*mut tuple_string_string, *mut TypedDomainConcept<tuple_string_string>, BitGenRef),
            unsafe fn(*mut tuple_string_string, *const TypedDomainConcept<tuple_string_string>, *const CopyableAny),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_string(
        this: *mut Self,
        domain: *mut Domain<tuple_string_string>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_string_string_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_string_string>::ctor_Domain_tuple_string_string_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_ea9b0(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_fb50::internal_GetSeedsFromSeedProvider_const_0ffa4(ret, this as *const FixtureDriver_fb50);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_7ba17(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_string_string(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_a40c_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<tuple_string_Flags_vector_u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<tuple_string_Flags_vector_u8> {
        destroy: TypedFixtureDriver::<tuple_string_Flags_vector_u8>::internal_dtor_df5a5,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple_string_Flags_vector_u8>::internal_dtor_df5a5(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<tuple_string_Flags_vector_u8>::internal_GetSeeds_const_be13d,
        GetDomains: TypedFixtureDriver::<tuple_string_Flags_vector_u8>::internal_GetDomains_const_b9eb3,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<tuple_string_Flags_vector_u8> {
    #[inline]
    pub unsafe fn internal_dtor_df5a5(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_a40c_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_string_Flags_vector_u8>::dtor::<
            unsafe fn(
                *mut tuple_string_Flags_vector_u8,
                *mut TypedDomainConcept<tuple_string_Flags_vector_u8>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_string_Flags_vector_u8,
                *const TypedDomainConcept<tuple_string_Flags_vector_u8>,
                *const CopyableAny,
            ),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_Flags_vector_u8(
        this: *mut Self,
        domain: *mut Domain<tuple_string_Flags_vector_u8>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_a40c_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_string_Flags_vector_u8>::ctor_Domain_tuple_string_Flags_vector_u8_ref(
            &raw mut (*this).domain_,
            domain,
        );
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_be13d(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_GetSeedsFromSeedProvider_const_2adbe(ret, this as *const internal_FixtureDriver_24c93<RegExpOneByteTest, tuple_string_Flags_vector_u8>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_b9eb3(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_string_Flags_vector_u8(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_3fd3_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<tuple_string_Flags_vector_u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<tuple_string_Flags_vector_u16> {
        destroy: TypedFixtureDriver::<tuple_string_Flags_vector_u16>::internal_dtor_9f7e5,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple_string_Flags_vector_u16>::internal_dtor_9f7e5(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<tuple_string_Flags_vector_u16>::internal_GetSeeds_const_932f8,
        GetDomains: TypedFixtureDriver::<tuple_string_Flags_vector_u16>::internal_GetDomains_const_b0382,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<tuple_string_Flags_vector_u16> {
    #[inline]
    pub unsafe fn internal_dtor_9f7e5(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_3fd3_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_string_Flags_vector_u16>::dtor::<
            unsafe fn(
                *mut tuple_string_Flags_vector_u16,
                *mut TypedDomainConcept<tuple_string_Flags_vector_u16>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_string_Flags_vector_u16,
                *const TypedDomainConcept<tuple_string_Flags_vector_u16>,
                *const CopyableAny,
            ),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_Flags_vector_u16(
        this: *mut Self,
        domain: *mut Domain<tuple_string_Flags_vector_u16>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_3fd3_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_string_Flags_vector_u16>::ctor_Domain_tuple_string_Flags_vector_u16_ref(
            &raw mut (*this).domain_,
            domain,
        );
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_932f8(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_GetSeedsFromSeedProvider_const_bb5aa(ret, this as *const internal_FixtureDriver_24c93<RegExpTwoByteTest, tuple_string_Flags_vector_u16>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_b0382(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_string_Flags_vector_u16(&raw const (*this).domain_);
    }
}

pub type TypedFixtureDriver_tuple_string_void_ptr = TypedFixtureDriver<__Cr_tuple_39ed7<basic_string<i8>>>;

pub type TypedFixtureDriver_tuple_string_void_ptr_vtable =
    TypedFixtureDriver_vtable<__Cr_tuple_39ed7<basic_string<i8>>>;

pub static TypedFixtureDriver_tuple_string_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_tuple_string_void_ptr_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_tuple_string_void_ptr_vtable {
        destroy: TypedFixtureDriver_tuple_string_void_ptr::internal_dtor_04b62,
        delete: |p0| unsafe {
            TypedFixtureDriver_tuple_string_void_ptr::internal_dtor_04b62(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver_tuple_string_void_ptr::internal_GetSeeds_const_6e32f,
        GetDomains: TypedFixtureDriver_tuple_string_void_ptr::internal_GetDomains_const_cb538,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver_tuple_string_void_ptr {
    #[inline]
    pub unsafe fn internal_dtor_04b62(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_tuple_string_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain_tuple_string::dtor::<
            unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
            unsafe fn(
                *mut __Cr_tuple_39ed7<basic_string<i8>>,
                *const TypedDomainConcept_tuple_string,
                *const CopyableAny,
            ),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string(
        this: *mut Self,
        domain: *mut Domain_tuple_string,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_tuple_string_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain_tuple_string::ctor::<
            unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
            unsafe fn(
                *mut __Cr_tuple_39ed7<basic_string<i8>>,
                *const TypedDomainConcept_tuple_string,
                *const CopyableAny,
            ),
        >(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_6e32f(ret: *mut vector_CopyableAny, this: *const Self) {
        ((**(this as *const *const TypedFixtureDriver_tuple_string_void_ptr_vtable)).GetSeedsFromSeedProvider)(
            ret, this,
        );
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_cb538(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_string(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_tuple_vector_i32_i32_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<tuple_vector_i32_i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<tuple_vector_i32_i32> {
        destroy: TypedFixtureDriver::<tuple_vector_i32_i32>::internal_dtor_9e4ce,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple_vector_i32_i32>::internal_dtor_9e4ce(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<tuple_vector_i32_i32>::internal_GetSeeds_const_9365b,
        GetDomains: TypedFixtureDriver::<tuple_vector_i32_i32>::internal_GetDomains_const_97567,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<tuple_vector_i32_i32> {
    #[inline]
    pub unsafe fn internal_dtor_9e4ce(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_vector_i32_i32>::dtor::<
            unsafe fn(*mut tuple_vector_i32_i32, *mut TypedDomainConcept<tuple_vector_i32_i32>, BitGenRef),
            unsafe fn(*mut tuple_vector_i32_i32, *const TypedDomainConcept<tuple_vector_i32_i32>, *const CopyableAny),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_vector_i32_i32(
        this: *mut Self,
        domain: *mut Domain<tuple_vector_i32_i32>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_vector_i32_i32_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_vector_i32_i32>::ctor_Domain_tuple_vector_i32_i32_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_9365b(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_1bca::internal_GetSeedsFromSeedProvider_const_3726f(ret, this as *const FixtureDriver_1bca);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_97567(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_vector_i32_i32(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_tuple_vector_Module_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<__Cr_tuple_39ed7<vector_Module>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<__Cr_tuple_39ed7<vector_Module>> {
        destroy: TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::internal_dtor_deb1f,
        delete: |p0| unsafe {
            TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::internal_dtor_deb1f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::internal_GetSeeds_const_27aae,
        GetDomains: TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::internal_GetDomains_const_e91ce,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<__Cr_tuple_39ed7<vector_Module>> {
    #[inline]
    pub unsafe fn internal_dtor_deb1f(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_vector_Module_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<__Cr_tuple_39ed7<vector_Module>>::dtor::<
            unsafe fn(
                *mut __Cr_tuple_39ed7<vector_Module>,
                *mut TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut __Cr_tuple_39ed7<vector_Module>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>,
                *const CopyableAny,
            ),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_vector_Module(
        this: *mut Self,
        domain: *mut Domain<__Cr_tuple_39ed7<vector_Module>>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_vector_Module_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain::<__Cr_tuple_39ed7<vector_Module>>::ctor_Domain_tuple_vector_Module_ref(
            &raw mut (*this).domain_,
            domain,
        );
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_27aae(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_4df8::internal_GetSeedsFromSeedProvider_const_8b20d(ret, this as *const FixtureDriver_4df8);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_e91ce(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_vector_Module(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<__Cr_tuple_39ed7<ModuleGraphSpec>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<__Cr_tuple_39ed7<ModuleGraphSpec>> {
        destroy: TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::internal_dtor_c1e4d,
        delete: |p0| unsafe {
            TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::internal_dtor_c1e4d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::internal_GetSeeds_const_f9c35,
        GetDomains: TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::internal_GetDomains_const_0e3e3,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<__Cr_tuple_39ed7<ModuleGraphSpec>> {
    #[inline]
    pub unsafe fn internal_dtor_c1e4d(this: *mut Self) {
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<__Cr_tuple_39ed7<ModuleGraphSpec>>::dtor::<
            unsafe fn(
                *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                *mut TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                *const CopyableAny,
            ),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_ModuleGraphSpec(
        this: *mut Self,
        domain: *mut Domain<__Cr_tuple_39ed7<ModuleGraphSpec>>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr =
            &raw const TypedFixtureDriver_tuple_ModuleGraphSpec_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        Domain::<__Cr_tuple_39ed7<ModuleGraphSpec>>::ctor_Domain_tuple_ModuleGraphSpec_ref(
            &raw mut (*this).domain_,
            domain,
        );
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_f9c35(ret: *mut vector_CopyableAny, this: *const Self) {
        FixtureDriver_1281::internal_GetSeedsFromSeedProvider_const_2600d(ret, this as *const FixtureDriver_1281);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_0e3e3(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_ModuleGraphSpec(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_8994_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_vtable<tuple_WasmOpcode_7741>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_vtable::<tuple_WasmOpcode_7741> {
            destroy: TypedFixtureDriver::<tuple_WasmOpcode_7741>::internal_dtor_cae78,
            delete: |p0| unsafe {
                TypedFixtureDriver::<tuple_WasmOpcode_7741>::internal_dtor_cae78(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver::<tuple_WasmOpcode_7741>::internal_GetSeeds_const_21e36,
            GetDomains: TypedFixtureDriver::<tuple_WasmOpcode_7741>::internal_GetDomains_const_daaa3,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl TypedFixtureDriver<tuple_WasmOpcode_7741> {
    #[inline]
    pub unsafe fn internal_dtor_cae78(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_8994_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_WasmOpcode_7741>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_7741>, BitGenRef) -> tuple_WasmOpcode_7741,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_7741>, *const CopyableAny) -> tuple_WasmOpcode_7741,
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_e303(
        this: *mut Self,
        domain: *mut Domain<tuple_WasmOpcode_7741>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_8994_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_WasmOpcode_7741>::ctor_Domain_e303_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_21e36(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>::internal_GetSeedsFromSeedProvider_const_00ff8(ret, this as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_daaa3(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_cd6f(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_f2e4_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<tuple_WasmOpcode_Float32_Float32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<tuple_WasmOpcode_Float32_Float32> {
        destroy: TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::internal_dtor_7d419,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::internal_dtor_7d419(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::internal_GetSeeds_const_09d4d,
        GetDomains: TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::internal_GetDomains_const_271c7,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<tuple_WasmOpcode_Float32_Float32> {
    #[inline]
    pub unsafe fn internal_dtor_7d419(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_f2e4_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_WasmOpcode_Float32_Float32>::dtor::<
            unsafe fn(
                *mut TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                BitGenRef,
            ) -> tuple_WasmOpcode_Float32_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32_Float32,
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_WasmOpcode_Float32_Float32(
        this: *mut Self,
        domain: *mut Domain<tuple_WasmOpcode_Float32_Float32>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_f2e4_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_WasmOpcode_Float32_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_Float32_ref(
            &raw mut (*this).domain_,
            domain,
        );
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_09d4d(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>::internal_GetSeedsFromSeedProvider_const_aa637(ret, this as *const internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_271c7(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_WasmOpcode_Float32_Float32(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_0cf1_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriver_vtable<tuple_WasmOpcode_Float32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriver_vtable::<tuple_WasmOpcode_Float32> {
        destroy: TypedFixtureDriver::<tuple_WasmOpcode_Float32>::internal_dtor_c1607,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple_WasmOpcode_Float32>::internal_dtor_c1607(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| rt::pure_virtual(),
        GetSeeds: TypedFixtureDriver::<tuple_WasmOpcode_Float32>::internal_GetSeeds_const_c5b6c,
        GetDomains: TypedFixtureDriver::<tuple_WasmOpcode_Float32>::internal_GetDomains_const_01e3a,
        GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl TypedFixtureDriver<tuple_WasmOpcode_Float32> {
    #[inline]
    pub unsafe fn internal_dtor_c1607(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_0cf1_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_WasmOpcode_Float32>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_Float32>, BitGenRef) -> tuple_WasmOpcode_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32,
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_WasmOpcode_Float32(
        this: *mut Self,
        domain: *mut Domain<tuple_WasmOpcode_Float32>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_0cf1_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_WasmOpcode_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_c5b6c(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>::internal_GetSeedsFromSeedProvider_const_125df(ret, this as *const internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_01e3a(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_tuple_WasmOpcode_Float32(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_abb0_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_vtable<tuple_WasmOpcode_ca5a>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_vtable::<tuple_WasmOpcode_ca5a> {
            destroy: TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::internal_dtor_c385f,
            delete: |p0| unsafe {
                TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::internal_dtor_c385f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::internal_GetSeeds_const_1537c,
            GetDomains: TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::internal_GetDomains_const_25533,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl TypedFixtureDriver<tuple_WasmOpcode_ca5a> {
    #[inline]
    pub unsafe fn internal_dtor_c385f(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_abb0_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_WasmOpcode_ca5a>::dtor::<
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *mut TypedDomainConcept<tuple_WasmOpcode_ca5a>, BitGenRef),
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *const TypedDomainConcept<tuple_WasmOpcode_ca5a>, *const CopyableAny),
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_5b9d(
        this: *mut Self,
        domain: *mut Domain<tuple_WasmOpcode_ca5a>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_abb0_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_WasmOpcode_ca5a>::ctor_Domain_5b9d_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_1537c(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::internal_GetSeedsFromSeedProvider_const_b3e18(ret, this as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_25533(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_8a59(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_2e7d_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_vtable<tuple_WasmOpcode_913c>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_vtable::<tuple_WasmOpcode_913c> {
            destroy: TypedFixtureDriver::<tuple_WasmOpcode_913c>::internal_dtor_b5139,
            delete: |p0| unsafe {
                TypedFixtureDriver::<tuple_WasmOpcode_913c>::internal_dtor_b5139(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver::<tuple_WasmOpcode_913c>::internal_GetSeeds_const_4ec01,
            GetDomains: TypedFixtureDriver::<tuple_WasmOpcode_913c>::internal_GetDomains_const_60a6d,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl TypedFixtureDriver<tuple_WasmOpcode_913c> {
    #[inline]
    pub unsafe fn internal_dtor_b5139(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_2e7d_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_WasmOpcode_913c>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_913c>, BitGenRef) -> tuple_WasmOpcode_913c,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_913c>, *const CopyableAny) -> tuple_WasmOpcode_913c,
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor_Domain_e5c6(
        this: *mut Self,
        domain: *mut Domain<tuple_WasmOpcode_913c>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_2e7d_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_WasmOpcode_913c>::ctor_Domain_e5c6_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_4ec01(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::internal_GetSeedsFromSeedProvider_const_81c45(ret, this as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_60a6d(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_e405(&raw const (*this).domain_);
    }
}

pub static TypedFixtureDriver_c752_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriver_vtable<tuple_WasmOpcode_25df>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriver_vtable::<tuple_WasmOpcode_25df> {
            destroy: TypedFixtureDriver::<tuple_WasmOpcode_25df>::internal_dtor_7ceef,
            delete: |p0| unsafe {
                TypedFixtureDriver::<tuple_WasmOpcode_25df>::internal_dtor_7ceef(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| rt::pure_virtual(),
            GetSeeds: TypedFixtureDriver::<tuple_WasmOpcode_25df>::internal_GetSeeds_const_a53f2,
            GetDomains: TypedFixtureDriver::<tuple_WasmOpcode_25df>::internal_GetDomains_const_f2477,
            GetSeedsFromSeedProvider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

impl TypedFixtureDriver<tuple_WasmOpcode_25df> {
    #[inline]
    pub unsafe fn internal_dtor_7ceef(this: *mut Self) {
        (*this).base.vptr = &raw const TypedFixtureDriver_c752_VTABLE.0.0.slots as *const rt::Table;
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        Domain::<tuple_WasmOpcode_25df>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_25df>, BitGenRef) -> tuple_WasmOpcode_25df,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_25df>, *const CopyableAny) -> tuple_WasmOpcode_25df,
        >(&raw mut (*this).domain_);
        UntypedFixtureDriver::dtor(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        domain: *mut Domain<tuple_WasmOpcode_25df>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TypedFixtureDriver_c752_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple_WasmOpcode_25df>::ctor_Domain_38bd_ref(&raw mut (*this).domain_, domain);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(seeds);
        (*this).seed_provider_ = seed_provider;
    }

    #[inline]
    pub unsafe fn internal_GetSeeds_const_a53f2(ret: *mut vector_CopyableAny, this: *const Self) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::internal_GetSeedsFromSeedProvider_const_af0ed(ret, this as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>);
        let _seeds = rt::guard(ret);
        vector_CopyableAny::__Cr_reserve_usize_318f2(
            ret,
            vector_CopyableAny::size(ret).wrapping_add(vector_CopyableAny::size(&raw const (*this).seeds_)),
        );
        vector_CopyableAny::insert_5ae3(
            ret,
            __wrap_iter::<*const CopyableAny>::new_T_56(vector_CopyableAny::end(ret)),
            vector_CopyableAny::begin_const(&raw const (*this).seeds_),
            vector_CopyableAny::end_const(&raw const (*this).seeds_),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn internal_GetDomains_const_f2477(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new_8815(&raw const (*this).domain_);
    }
}

impl<ValueType: Copy> TypedFixtureDriver<ValueType> {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider_ }
}

pub unsafe fn ForceVectorForStringView<Src: Copy>(src: *mut Src) -> *mut Src {
    // We only do this when Src is a std::string. If it's a string view it is
    // handled by the string view domain itself.
    src
}

/// Specialization for `TargetFunction = void(BaseFixture::*)(Args...)`
///
/// The new type parameters are:
///   - `BaseFixture` -- the class from which `Fixture` is derived and which has
///                      the target function.
///   - `Args...` -- the types of the target function's parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FixtureDriver_24c93<Fixture, T> {
    pub base: TypedFixtureDriver<T>,
    /// The fixture managed by the fixture driver.
    pub fixture_: __Cr_unique_ptr_3dab3<Fixture, __Cr_default_delete_b7b17<Fixture>>,
    pub target_function_: rt::MemberFn,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FixtureDriver_vtable_d9e8b<Fixture, T> {
    pub destroy: unsafe fn(*mut internal_FixtureDriver_24c93<Fixture, T>),
    pub delete: unsafe fn(*mut internal_FixtureDriver_24c93<Fixture, T>),
    pub RunFuzzTest: unsafe fn(*mut internal_FixtureDriver_24c93<Fixture, T>, *mut AnyInvocable<Impl_fn>),
    pub RunFuzzTestIteration: unsafe fn(*mut internal_FixtureDriver_24c93<Fixture, T>, *mut AnyInvocable<Impl_fn>),
    pub Test: unsafe fn(*const internal_FixtureDriver_24c93<Fixture, T>, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const internal_FixtureDriver_24c93<Fixture, T>),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const internal_FixtureDriver_24c93<Fixture, T>),
    pub GetSeedsFromSeedProvider: unsafe fn(*mut vector_CopyableAny, *const internal_FixtureDriver_24c93<Fixture, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub static FixtureDriver_92dc_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriver_vtable_d9e8b<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriver_vtable_d9e8b::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool> { destroy: internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_dtor_ed889, delete: |p0| unsafe {
        internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_dtor_ed889(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) }, RunFuzzTestIteration: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1) }, Test: internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_Test_MoveOnlyAny_ref_const_16ba7, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::internal_GetSeeds_const_704ea(p0, p1 as *const TypedFixtureDriver<tuple_i32_i32_vector_u8_bool>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::internal_GetDomains_const_605d6(p0, p1 as *const TypedFixtureDriver<tuple_i32_i32_vector_u8_bool>) }, GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_GetSeedsFromSeedProvider_const_9e565, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool> {
    #[inline]
    pub unsafe fn internal_dtor_ed889(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_92dc_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ModuleGenerationTest::__Cr_dtor_163d1(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::internal_dtor_6db9c(
            this as *mut TypedFixtureDriver<tuple_i32_i32_vector_u8_bool>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_i32_i32_vector_u8_bool>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_i32_i32_vector_u8_bool>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_i32_i32_vector_u8_bool>::ctor_Domain_tuple_i32_i32_vector_u8_bool_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::ctor_Domain_tuple_i32_i32_vector_u8_bool(
                this as *mut TypedFixtureDriver<tuple_i32_i32_vector_u8_bool>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_92dc_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_ModuleGenerationTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_16ba7(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<ModuleGenerationTest, __Cr_default_delete_b7b17<ModuleGenerationTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_6a23(
            &mut FixtureDriver_Test_Lambda_267::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_tuple_i32_i32_vector_u8_bool(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_9e565(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::seed_provider(
            this as *const TypedFixtureDriver<tuple_i32_i32_vector_u8_bool>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_e5b8_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriver_vtable_d9e8b<ModuleGenerationTest, tuple_i32_i32_vector_u8>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriver_vtable_d9e8b::<ModuleGenerationTest, tuple_i32_i32_vector_u8> { destroy: internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_dtor_17a38, delete: |p0| unsafe {
        internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_dtor_17a38(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) }, RunFuzzTestIteration: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1) }, Test: internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_Test_MoveOnlyAny_ref_const_96990, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_i32_i32_vector_u8>::internal_GetSeeds_const_2f83c(p0, p1 as *const TypedFixtureDriver<tuple_i32_i32_vector_u8>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_i32_i32_vector_u8>::internal_GetDomains_const_0fe9a(p0, p1 as *const TypedFixtureDriver<tuple_i32_i32_vector_u8>) }, GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_GetSeedsFromSeedProvider_const_ab4a0, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8> {
    #[inline]
    pub unsafe fn internal_dtor_17a38(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_e5b8_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ModuleGenerationTest::__Cr_dtor_163d1(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_i32_i32_vector_u8>::internal_dtor_0702f(
            this as *mut TypedFixtureDriver<tuple_i32_i32_vector_u8>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32_i32_vector_u8(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_i32_i32_vector_u8>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_i32_i32_vector_u8>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_i32_i32_vector_u8>::ctor_Domain_tuple_i32_i32_vector_u8_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_i32_i32_vector_u8>::ctor_Domain_tuple_i32_i32_vector_u8(
                this as *mut TypedFixtureDriver<tuple_i32_i32_vector_u8>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_e5b8_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_ModuleGenerationTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_96990(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<ModuleGenerationTest, __Cr_default_delete_b7b17<ModuleGenerationTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_6977(
            &mut FixtureDriver_Test_Lambda_267::<ModuleGenerationTest, tuple_i32_i32_vector_u8> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_tuple_i32_i32_vector_u8(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_ab4a0(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_i32_i32_vector_u8>::seed_provider(
            this as *const TypedFixtureDriver<tuple_i32_i32_vector_u8>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub type FixtureDriver_Domain_tuple_i32_e2f4 =
    internal_FixtureDriver_24c93<SimplifiedLoweringFuzzTest, __Cr_tuple_39ed7<i32>>;

pub type FixtureDriver_Domain_tuple_i32_e2f4_vtable =
    internal_FixtureDriver_vtable_d9e8b<SimplifiedLoweringFuzzTest, __Cr_tuple_39ed7<i32>>;

pub static FixtureDriver_Domain_tuple_i32_e2f4_VTABLE: rt::Const<(
    rt::VTable<FixtureDriver_Domain_tuple_i32_e2f4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriver_Domain_tuple_i32_e2f4_vtable {
        destroy: FixtureDriver_Domain_tuple_i32_e2f4::internal_dtor_8d786,
        delete: |p0| unsafe {
            FixtureDriver_Domain_tuple_i32_e2f4::internal_dtor_8d786(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: FixtureDriver_Domain_tuple_i32_e2f4::internal_Test_MoveOnlyAny_ref_const_b87a1,
        GetSeeds: |p0, p1| unsafe {
            TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::internal_GetSeeds_const_e2143(
                p0,
                p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<i32>>,
            )
        },
        GetDomains: |p0, p1| unsafe {
            TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::internal_GetDomains_const_ab535(
                p0,
                p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<i32>>,
            )
        },
        GetSeedsFromSeedProvider: FixtureDriver_Domain_tuple_i32_e2f4::internal_GetSeedsFromSeedProvider_const_39881,
        _of: std::marker::PhantomData,
    },
},));

impl FixtureDriver_Domain_tuple_i32_e2f4 {
    #[inline]
    pub unsafe fn internal_dtor_8d786(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_Domain_tuple_i32_e2f4_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimplifiedLoweringFuzzTest::__Cr_dtor_5730d(&raw mut (*this).fixture_);
        TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::internal_dtor_1e78f(
            this as *mut TypedFixtureDriver<__Cr_tuple_39ed7<i32>>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<__Cr_tuple_39ed7<i32>>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<__Cr_tuple_39ed7<i32>>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<__Cr_tuple_39ed7<i32>>::ctor_Domain_tuple_i32_ref(t_1.p(), domain);
            TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::ctor_Domain_tuple_i32(
                this as *mut TypedFixtureDriver<__Cr_tuple_39ed7<i32>>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_Domain_tuple_i32_e2f4_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimplifiedLoweringFuzzTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_b87a1(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<SimplifiedLoweringFuzzTest, __Cr_default_delete_b7b17<SimplifiedLoweringFuzzTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        __Cr_apply_Lambda_tuple_i32_ref_Lambda_ref_tuple_i32_ref_1370_3f19a(
            &mut FixtureDriver_Domain_tuple_i32_e2f4_Test_Lambda { this_: this, _of: std::marker::PhantomData },
            AnyBase::GetAs_tuple_i32(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_39881(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::seed_provider(
            this as *const TypedFixtureDriver<__Cr_tuple_39ed7<i32>>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_cd50_VTABLE: rt::Const<(
    rt::VTable<internal_FixtureDriver_vtable_d9e8b<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    internal_FixtureDriver_vtable_d9e8b::<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123> {
                        destroy: internal_FixtureDriver_24c93::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_array_Simd128_4_a123,
                        >::internal_dtor_44a19,
                        delete: |p0| unsafe {
                            internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>::internal_dtor_44a19(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        RunFuzzTest: |p0, p1| unsafe {
                            UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1)
                        },
                        RunFuzzTestIteration: |p0, p1| unsafe {
                            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
                        },
                        Test: internal_FixtureDriver_24c93::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_array_Simd128_4_a123,
                        >::internal_Test_MoveOnlyAny_ref_const_ea69d,
                        GetSeeds: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_array_Simd128_4_a123>::internal_GetSeeds_const_5d434(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_array_Simd128_4_a123>,
                            )
                        },
                        GetDomains: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_array_Simd128_4_a123>::internal_GetDomains_const_27145(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_array_Simd128_4_a123>,
                            )
                        },
                        GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_array_Simd128_4_a123,
                        >::internal_GetSeedsFromSeedProvider_const_1cbf4,
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

impl internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123> {
    #[inline]
    pub unsafe fn internal_dtor_44a19(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_cd50_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimdCrossCompilerDeterminismTest::__Cr_dtor_54f98(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_array_Simd128_4_a123>::internal_dtor_259bb(
            this as *mut TypedFixtureDriver<tuple_array_Simd128_4_a123>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_7d8e(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_array_Simd128_4_a123>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_array_Simd128_4_a123>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_array_Simd128_4_a123>::ctor_Domain_7d8e_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_array_Simd128_4_a123>::ctor_Domain_7d8e(
                this as *mut TypedFixtureDriver<tuple_array_Simd128_4_a123>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_cd50_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimdCrossCompilerDeterminismTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_ea69d(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<SimdCrossCompilerDeterminismTest, __Cr_default_delete_b7b17<SimdCrossCompilerDeterminismTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_5da3(
            &mut FixtureDriver_Test_Lambda_267::<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_74e0(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_1cbf4(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_array_Simd128_4_a123>::seed_provider(
            this as *const TypedFixtureDriver<tuple_array_Simd128_4_a123>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_aed5_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriver_vtable_d9e8b<SafepointTableFuzzTest, tuple_set_i32_set_i32>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriver_vtable_d9e8b::<SafepointTableFuzzTest, tuple_set_i32_set_i32> { destroy: internal_FixtureDriver_24c93::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_dtor_8ff03, delete: |p0| unsafe {
        internal_FixtureDriver_24c93::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_dtor_8ff03(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) }, RunFuzzTestIteration: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1) }, Test: internal_FixtureDriver_24c93::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_Test_MoveOnlyAny_ref_const_2137d, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_set_i32_set_i32>::internal_GetSeeds_const_85ab5(p0, p1 as *const TypedFixtureDriver<tuple_set_i32_set_i32>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_set_i32_set_i32>::internal_GetDomains_const_921ae(p0, p1 as *const TypedFixtureDriver<tuple_set_i32_set_i32>) }, GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_GetSeedsFromSeedProvider_const_ed2f2, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriver_24c93<SafepointTableFuzzTest, tuple_set_i32_set_i32> {
    #[inline]
    pub unsafe fn internal_dtor_8ff03(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_aed5_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SafepointTableFuzzTest::__Cr_dtor_6bfdc(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_set_i32_set_i32>::internal_dtor_b811b(
            this as *mut TypedFixtureDriver<tuple_set_i32_set_i32>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_set_i32_set_i32(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_set_i32_set_i32>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_set_i32_set_i32>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_set_i32_set_i32>::ctor_Domain_tuple_set_i32_set_i32_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_set_i32_set_i32>::ctor_Domain_tuple_set_i32_set_i32(
                this as *mut TypedFixtureDriver<tuple_set_i32_set_i32>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_aed5_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SafepointTableFuzzTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_2137d(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<SafepointTableFuzzTest, __Cr_default_delete_b7b17<SafepointTableFuzzTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_tuple_set_i32_set_i32_ref(
            &mut FixtureDriver_Test_Lambda_267::<SafepointTableFuzzTest, tuple_set_i32_set_i32> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_tuple_set_i32_set_i32(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_ed2f2(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_set_i32_set_i32>::seed_provider(
            this as *const TypedFixtureDriver<tuple_set_i32_set_i32>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_6485_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriver_vtable_d9e8b<RegExpOneByteTest, tuple_string_Flags_vector_u8>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriver_vtable_d9e8b::<RegExpOneByteTest, tuple_string_Flags_vector_u8> { destroy: internal_FixtureDriver_24c93::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_dtor_e5d53, delete: |p0| unsafe {
        internal_FixtureDriver_24c93::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_dtor_e5d53(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) }, RunFuzzTestIteration: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1) }, Test: internal_FixtureDriver_24c93::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_Test_MoveOnlyAny_ref_const_a9348, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_string_Flags_vector_u8>::internal_GetSeeds_const_be13d(p0, p1 as *const TypedFixtureDriver<tuple_string_Flags_vector_u8>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_string_Flags_vector_u8>::internal_GetDomains_const_b9eb3(p0, p1 as *const TypedFixtureDriver<tuple_string_Flags_vector_u8>) }, GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_GetSeedsFromSeedProvider_const_2adbe, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriver_24c93<RegExpOneByteTest, tuple_string_Flags_vector_u8> {
    #[inline]
    pub unsafe fn internal_dtor_e5d53(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_6485_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_RegExpOneByteTest::__Cr_dtor_55b0e(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_string_Flags_vector_u8>::internal_dtor_df5a5(
            this as *mut TypedFixtureDriver<tuple_string_Flags_vector_u8>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_Flags_vector_u8(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_string_Flags_vector_u8>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_string_Flags_vector_u8>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_string_Flags_vector_u8>::ctor_Domain_tuple_string_Flags_vector_u8_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_string_Flags_vector_u8>::ctor_Domain_tuple_string_Flags_vector_u8(
                this as *mut TypedFixtureDriver<tuple_string_Flags_vector_u8>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_6485_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_RegExpOneByteTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_a9348(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<RegExpOneByteTest, __Cr_default_delete_b7b17<RegExpOneByteTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_1b93(
            &mut FixtureDriver_Test_Lambda_267::<RegExpOneByteTest, tuple_string_Flags_vector_u8> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_tuple_string_Flags_vector_u8(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_2adbe(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_string_Flags_vector_u8>::seed_provider(
            this as *const TypedFixtureDriver<tuple_string_Flags_vector_u8>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_a77e_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriver_vtable_d9e8b<RegExpTwoByteTest, tuple_string_Flags_vector_u16>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriver_vtable_d9e8b::<RegExpTwoByteTest, tuple_string_Flags_vector_u16> { destroy: internal_FixtureDriver_24c93::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_dtor_94552, delete: |p0| unsafe {
        internal_FixtureDriver_24c93::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_dtor_94552(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) }, RunFuzzTestIteration: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1) }, Test: internal_FixtureDriver_24c93::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_Test_MoveOnlyAny_ref_const_0edcf, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_string_Flags_vector_u16>::internal_GetSeeds_const_932f8(p0, p1 as *const TypedFixtureDriver<tuple_string_Flags_vector_u16>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_string_Flags_vector_u16>::internal_GetDomains_const_b0382(p0, p1 as *const TypedFixtureDriver<tuple_string_Flags_vector_u16>) }, GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_GetSeedsFromSeedProvider_const_bb5aa, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriver_24c93<RegExpTwoByteTest, tuple_string_Flags_vector_u16> {
    #[inline]
    pub unsafe fn internal_dtor_94552(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_a77e_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_RegExpTwoByteTest::__Cr_dtor_d9b15(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_string_Flags_vector_u16>::internal_dtor_9f7e5(
            this as *mut TypedFixtureDriver<tuple_string_Flags_vector_u16>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_Flags_vector_u16(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_string_Flags_vector_u16>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_string_Flags_vector_u16>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_string_Flags_vector_u16>::ctor_Domain_tuple_string_Flags_vector_u16_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_string_Flags_vector_u16>::ctor_Domain_tuple_string_Flags_vector_u16(
                this as *mut TypedFixtureDriver<tuple_string_Flags_vector_u16>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_a77e_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_RegExpTwoByteTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_0edcf(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<RegExpTwoByteTest, __Cr_default_delete_b7b17<RegExpTwoByteTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_61c1(
            &mut FixtureDriver_Test_Lambda_267::<RegExpTwoByteTest, tuple_string_Flags_vector_u16> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_tuple_string_Flags_vector_u16(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_bb5aa(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_string_Flags_vector_u16>::seed_provider(
            this as *const TypedFixtureDriver<tuple_string_Flags_vector_u16>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub type FixtureDriver_7925 = internal_FixtureDriver_24c93<JSONTest, __Cr_tuple_39ed7<basic_string<i8>>>;

pub type FixtureDriver_7925_vtable = internal_FixtureDriver_vtable_d9e8b<JSONTest, __Cr_tuple_39ed7<basic_string<i8>>>;

pub static FixtureDriver_7925_VTABLE: rt::Const<(rt::VTable<FixtureDriver_7925_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_7925_vtable {
            destroy: FixtureDriver_7925::internal_dtor_a0789,
            delete: |p0| unsafe {
                FixtureDriver_7925::internal_dtor_a0789(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_7925::internal_Test_MoveOnlyAny_ref_const_24237,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::internal_GetSeeds_const_6e32f(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::internal_GetDomains_const_cb538(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_7925::internal_GetSeedsFromSeedProvider_const_a7b31,
            _of: std::marker::PhantomData,
        },
    },));

impl FixtureDriver_7925 {
    #[inline]
    pub unsafe fn internal_dtor_a0789(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_7925_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_JSONTest::__Cr_dtor_85307(&raw mut (*this).fixture_);
        TypedFixtureDriver_tuple_string_void_ptr::internal_dtor_04b62(
            this as *mut TypedFixtureDriver_tuple_string_void_ptr,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain_tuple_string,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_string);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_string::ctor::<
                unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
                unsafe fn(
                    *mut __Cr_tuple_39ed7<basic_string<i8>>,
                    *const TypedDomainConcept_tuple_string,
                    *const CopyableAny,
                ),
            >(t_1.p(), domain);
            TypedFixtureDriver_tuple_string_void_ptr::ctor_Domain_tuple_string(
                this as *mut TypedFixtureDriver_tuple_string_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_7925_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_JSONTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_24237(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<JSONTest, __Cr_default_delete_b7b17<JSONTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        __Cr_apply_Lambda_ref_T_1370_d2f71::<JSONTest, basic_string<i8>>(
            &mut FixtureDriver_7925_Test_Lambda { this_: this, _of: std::marker::PhantomData },
            AnyBase::GetAs_tuple_string(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_a7b31(ret: *mut vector_CopyableAny, this: *const Self) {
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

pub type FixtureDriver_4df8 = internal_FixtureDriver_24c93<TypeCanonicalizerTest, __Cr_tuple_39ed7<vector_Module>>;

pub type FixtureDriver_4df8_vtable =
    internal_FixtureDriver_vtable_d9e8b<TypeCanonicalizerTest, __Cr_tuple_39ed7<vector_Module>>;

pub static FixtureDriver_4df8_VTABLE: rt::Const<(rt::VTable<FixtureDriver_4df8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_4df8_vtable {
            destroy: FixtureDriver_4df8::internal_dtor_9b35e,
            delete: |p0| unsafe {
                FixtureDriver_4df8::internal_dtor_9b35e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_4df8::internal_Test_MoveOnlyAny_ref_const_80370,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::internal_GetSeeds_const_27aae(
                    p0,
                    p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<vector_Module>>,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::internal_GetDomains_const_e91ce(
                    p0,
                    p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<vector_Module>>,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_4df8::internal_GetSeedsFromSeedProvider_const_8b20d,
            _of: std::marker::PhantomData,
        },
    },));

impl FixtureDriver_4df8 {
    #[inline]
    pub unsafe fn internal_dtor_9b35e(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_4df8_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_TypeCanonicalizerTest::__Cr_dtor_c4aa9(&raw mut (*this).fixture_);
        TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::internal_dtor_deb1f(
            this as *mut TypedFixtureDriver<__Cr_tuple_39ed7<vector_Module>>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_vector_Module(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<__Cr_tuple_39ed7<vector_Module>>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<__Cr_tuple_39ed7<vector_Module>>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<__Cr_tuple_39ed7<vector_Module>>::ctor_Domain_tuple_vector_Module_ref(t_1.p(), domain);
            TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::ctor_Domain_tuple_vector_Module(
                this as *mut TypedFixtureDriver<__Cr_tuple_39ed7<vector_Module>>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_4df8_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_TypeCanonicalizerTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_80370(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<TypeCanonicalizerTest, __Cr_default_delete_b7b17<TypeCanonicalizerTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        __Cr_apply_Lambda_ref_T_1370_d2f71::<TypeCanonicalizerTest, vector_Module>(
            &mut FixtureDriver_4df8_Test_Lambda { this_: this, _of: std::marker::PhantomData },
            AnyBase::GetAs_tuple_vector_Module(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_8b20d(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::seed_provider(
            this as *const TypedFixtureDriver<__Cr_tuple_39ed7<vector_Module>>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub type FixtureDriver_1281 = internal_FixtureDriver_24c93<ModuleGraphFuzzTest, __Cr_tuple_39ed7<ModuleGraphSpec>>;

pub type FixtureDriver_1281_vtable =
    internal_FixtureDriver_vtable_d9e8b<ModuleGraphFuzzTest, __Cr_tuple_39ed7<ModuleGraphSpec>>;

pub static FixtureDriver_1281_VTABLE: rt::Const<(rt::VTable<FixtureDriver_1281_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_1281_vtable {
            destroy: FixtureDriver_1281::internal_dtor_0ae76,
            delete: |p0| unsafe {
                FixtureDriver_1281::internal_dtor_0ae76(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_1281::internal_Test_MoveOnlyAny_ref_const_bd718,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::internal_GetSeeds_const_f9c35(
                    p0,
                    p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::internal_GetDomains_const_0e3e3(
                    p0,
                    p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_1281::internal_GetSeedsFromSeedProvider_const_2600d,
            _of: std::marker::PhantomData,
        },
    },));

impl FixtureDriver_1281 {
    #[inline]
    pub unsafe fn internal_dtor_0ae76(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_1281_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ModuleGraphFuzzTest::__Cr_dtor_44ee3(&raw mut (*this).fixture_);
        TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::internal_dtor_c1e4d(
            this as *mut TypedFixtureDriver<__Cr_tuple_39ed7<ModuleGraphSpec>>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_ModuleGraphSpec(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<__Cr_tuple_39ed7<ModuleGraphSpec>>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<__Cr_tuple_39ed7<ModuleGraphSpec>>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<__Cr_tuple_39ed7<ModuleGraphSpec>>::ctor_Domain_tuple_ModuleGraphSpec_ref(t_1.p(), domain);
            TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::ctor_Domain_tuple_ModuleGraphSpec(
                this as *mut TypedFixtureDriver<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_1281_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_ModuleGraphFuzzTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_bd718(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<ModuleGraphFuzzTest, __Cr_default_delete_b7b17<ModuleGraphFuzzTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_tuple_ModuleGraphSpec_ref(
            &mut FixtureDriver_1281_Test_Lambda { this_: this, _of: std::marker::PhantomData },
            AnyBase::GetAs_tuple_ModuleGraphSpec(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_2600d(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::seed_provider(
            this as *const TypedFixtureDriver<__Cr_tuple_39ed7<ModuleGraphSpec>>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_116e_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriver_vtable_d9e8b<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriver_vtable_d9e8b::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741> { destroy: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>::internal_dtor_af09b, delete: |p0| unsafe {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>::internal_dtor_af09b(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) }, RunFuzzTestIteration: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1) }, Test: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>::internal_Test_MoveOnlyAny_ref_const_b93e4, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_WasmOpcode_7741>::internal_GetSeeds_const_21e36(p0, p1 as *const TypedFixtureDriver<tuple_WasmOpcode_7741>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_WasmOpcode_7741>::internal_GetDomains_const_daaa3(p0, p1 as *const TypedFixtureDriver<tuple_WasmOpcode_7741>) }, GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>::internal_GetSeedsFromSeedProvider_const_00ff8, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741> {
    #[inline]
    pub unsafe fn internal_dtor_af09b(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_116e_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimdCrossCompilerDeterminismTest::__Cr_dtor_54f98(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_WasmOpcode_7741>::internal_dtor_cae78(
            this as *mut TypedFixtureDriver<tuple_WasmOpcode_7741>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_e303(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_WasmOpcode_7741>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_WasmOpcode_7741>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_WasmOpcode_7741>::ctor_Domain_e303_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_WasmOpcode_7741>::ctor_Domain_e303(
                this as *mut TypedFixtureDriver<tuple_WasmOpcode_7741>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_116e_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimdCrossCompilerDeterminismTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_b93e4(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<SimdCrossCompilerDeterminismTest, __Cr_default_delete_b7b17<SimdCrossCompilerDeterminismTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_bf9c(
            &mut FixtureDriver_Test_Lambda_267::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_4a69(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_00ff8(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_WasmOpcode_7741>::seed_provider(
            this as *const TypedFixtureDriver<tuple_WasmOpcode_7741>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_475f_VTABLE: rt::Const<(
    rt::VTable<
        internal_FixtureDriver_vtable_d9e8b<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>,
    >,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            internal_FixtureDriver_vtable_d9e8b::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32> {
                destroy: internal_FixtureDriver_24c93::<
                    Float32CrossCompilerDeterminismTest,
                    tuple_WasmOpcode_Float32_Float32,
                >::internal_dtor_13ad7,
                delete: |p0| unsafe {
                    internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>::internal_dtor_13ad7(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
                RunFuzzTestIteration: |p0, p1| unsafe {
                    UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
                },
                Test: internal_FixtureDriver_24c93::<
                    Float32CrossCompilerDeterminismTest,
                    tuple_WasmOpcode_Float32_Float32,
                >::internal_Test_MoveOnlyAny_ref_const_afc3a,
                GetSeeds: |p0, p1| unsafe {
                    TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::internal_GetSeeds_const_09d4d(
                        p0,
                        p1 as *const TypedFixtureDriver<tuple_WasmOpcode_Float32_Float32>,
                    )
                },
                GetDomains: |p0, p1| unsafe {
                    TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::internal_GetDomains_const_271c7(
                        p0,
                        p1 as *const TypedFixtureDriver<tuple_WasmOpcode_Float32_Float32>,
                    )
                },
                GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<
                    Float32CrossCompilerDeterminismTest,
                    tuple_WasmOpcode_Float32_Float32,
                >::internal_GetSeedsFromSeedProvider_const_aa637,
                _of: std::marker::PhantomData,
            },
    },
));

impl internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32> {
    #[inline]
    pub unsafe fn internal_dtor_13ad7(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_475f_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_aab0::__Cr_dtor_7750d(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::internal_dtor_7d419(
            this as *mut TypedFixtureDriver<tuple_WasmOpcode_Float32_Float32>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_WasmOpcode_Float32_Float32(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_WasmOpcode_Float32_Float32>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_WasmOpcode_Float32_Float32>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_WasmOpcode_Float32_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_Float32_ref(
                t_1.p(),
                domain,
            );
            TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_Float32(
                this as *mut TypedFixtureDriver<tuple_WasmOpcode_Float32_Float32>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_475f_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_aab0::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_afc3a(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<
                Float32CrossCompilerDeterminismTest,
                __Cr_default_delete_b7b17<Float32CrossCompilerDeterminismTest>,
            >((*this).fixture_, std::ptr::null_mut::<rt::c_void>())
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_e907(
            &mut FixtureDriver_Test_Lambda_267::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_tuple_WasmOpcode_Float32_Float32(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_aa637(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::seed_provider(
            this as *const TypedFixtureDriver<tuple_WasmOpcode_Float32_Float32>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_78cc_VTABLE: rt::Const<(
    rt::VTable<internal_FixtureDriver_vtable_d9e8b<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    internal_FixtureDriver_vtable_d9e8b::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32> {
                        destroy: internal_FixtureDriver_24c93::<
                            Float32CrossCompilerDeterminismTest,
                            tuple_WasmOpcode_Float32,
                        >::internal_dtor_d81e1,
                        delete: |p0| unsafe {
                            internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>::internal_dtor_d81e1(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        RunFuzzTest: |p0, p1| unsafe {
                            UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1)
                        },
                        RunFuzzTestIteration: |p0, p1| unsafe {
                            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
                        },
                        Test: internal_FixtureDriver_24c93::<
                            Float32CrossCompilerDeterminismTest,
                            tuple_WasmOpcode_Float32,
                        >::internal_Test_MoveOnlyAny_ref_const_cb26a,
                        GetSeeds: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_WasmOpcode_Float32>::internal_GetSeeds_const_c5b6c(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_Float32>,
                            )
                        },
                        GetDomains: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_WasmOpcode_Float32>::internal_GetDomains_const_01e3a(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_Float32>,
                            )
                        },
                        GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<
                            Float32CrossCompilerDeterminismTest,
                            tuple_WasmOpcode_Float32,
                        >::internal_GetSeedsFromSeedProvider_const_125df,
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

impl internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32> {
    #[inline]
    pub unsafe fn internal_dtor_d81e1(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_78cc_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_aab0::__Cr_dtor_7750d(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_WasmOpcode_Float32>::internal_dtor_c1607(
            this as *mut TypedFixtureDriver<tuple_WasmOpcode_Float32>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_WasmOpcode_Float32(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_WasmOpcode_Float32>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_WasmOpcode_Float32>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_WasmOpcode_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_WasmOpcode_Float32>::ctor_Domain_tuple_WasmOpcode_Float32(
                this as *mut TypedFixtureDriver<tuple_WasmOpcode_Float32>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_78cc_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_aab0::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_cb26a(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<
                Float32CrossCompilerDeterminismTest,
                __Cr_default_delete_b7b17<Float32CrossCompilerDeterminismTest>,
            >((*this).fixture_, std::ptr::null_mut::<rt::c_void>())
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_cb39(
            &mut FixtureDriver_Test_Lambda_267::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_tuple_WasmOpcode_Float32(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_125df(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_WasmOpcode_Float32>::seed_provider(
            this as *const TypedFixtureDriver<tuple_WasmOpcode_Float32>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_dfd3_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriver_vtable_d9e8b<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriver_vtable_d9e8b::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a> { destroy: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::internal_dtor_7e7a2, delete: |p0| unsafe {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::internal_dtor_7e7a2(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) }, RunFuzzTestIteration: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1) }, Test: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::internal_Test_MoveOnlyAny_ref_const_7fedb, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::internal_GetSeeds_const_1537c(p0, p1 as *const TypedFixtureDriver<tuple_WasmOpcode_ca5a>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::internal_GetDomains_const_25533(p0, p1 as *const TypedFixtureDriver<tuple_WasmOpcode_ca5a>) }, GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::internal_GetSeedsFromSeedProvider_const_b3e18, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a> {
    #[inline]
    pub unsafe fn internal_dtor_7e7a2(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_dfd3_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimdCrossCompilerDeterminismTest::__Cr_dtor_54f98(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::internal_dtor_c385f(
            this as *mut TypedFixtureDriver<tuple_WasmOpcode_ca5a>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_5b9d(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_WasmOpcode_ca5a>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_WasmOpcode_ca5a>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_WasmOpcode_ca5a>::ctor_Domain_5b9d_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::ctor_Domain_5b9d(
                this as *mut TypedFixtureDriver<tuple_WasmOpcode_ca5a>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_dfd3_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimdCrossCompilerDeterminismTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_7fedb(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<SimdCrossCompilerDeterminismTest, __Cr_default_delete_b7b17<SimdCrossCompilerDeterminismTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_ce48(
            &mut FixtureDriver_Test_Lambda_267::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_8c82(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_b3e18(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::seed_provider(
            this as *const TypedFixtureDriver<tuple_WasmOpcode_ca5a>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_e88d_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriver_vtable_d9e8b<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriver_vtable_d9e8b::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c> { destroy: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::internal_dtor_e1243, delete: |p0| unsafe {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::internal_dtor_e1243(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) }, RunFuzzTestIteration: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1) }, Test: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::internal_Test_MoveOnlyAny_ref_const_532ec, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_WasmOpcode_913c>::internal_GetSeeds_const_4ec01(p0, p1 as *const TypedFixtureDriver<tuple_WasmOpcode_913c>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_WasmOpcode_913c>::internal_GetDomains_const_60a6d(p0, p1 as *const TypedFixtureDriver<tuple_WasmOpcode_913c>) }, GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::internal_GetSeedsFromSeedProvider_const_81c45, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c> {
    #[inline]
    pub unsafe fn internal_dtor_e1243(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_e88d_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimdCrossCompilerDeterminismTest::__Cr_dtor_54f98(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_WasmOpcode_913c>::internal_dtor_b5139(
            this as *mut TypedFixtureDriver<tuple_WasmOpcode_913c>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_e5c6(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_WasmOpcode_913c>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_WasmOpcode_913c>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_WasmOpcode_913c>::ctor_Domain_e5c6_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_WasmOpcode_913c>::ctor_Domain_e5c6(
                this as *mut TypedFixtureDriver<tuple_WasmOpcode_913c>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_e88d_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimdCrossCompilerDeterminismTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_532ec(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<SimdCrossCompilerDeterminismTest, __Cr_default_delete_b7b17<SimdCrossCompilerDeterminismTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_ba63(
            &mut FixtureDriver_Test_Lambda_267::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_7d21(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_81c45(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_WasmOpcode_913c>::seed_provider(
            this as *const TypedFixtureDriver<tuple_WasmOpcode_913c>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_d8bb_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriver_vtable_d9e8b<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriver_vtable_d9e8b::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df> { destroy: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::internal_dtor_ab50f, delete: |p0| unsafe {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::internal_dtor_ab50f(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) }, RunFuzzTestIteration: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1) }, Test: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::internal_Test_MoveOnlyAny_ref_const_76077, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_WasmOpcode_25df>::internal_GetSeeds_const_a53f2(p0, p1 as *const TypedFixtureDriver<tuple_WasmOpcode_25df>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_WasmOpcode_25df>::internal_GetDomains_const_f2477(p0, p1 as *const TypedFixtureDriver<tuple_WasmOpcode_25df>) }, GetSeedsFromSeedProvider: internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::internal_GetSeedsFromSeedProvider_const_af0ed, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df> {
    #[inline]
    pub unsafe fn internal_dtor_ab50f(this: *mut Self) {
        (*this).base.base.vptr = &raw const FixtureDriver_d8bb_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_SimdCrossCompilerDeterminismTest::__Cr_dtor_54f98(&raw mut (*this).fixture_);
        TypedFixtureDriver::<tuple_WasmOpcode_25df>::internal_dtor_7ceef(
            this as *mut TypedFixtureDriver<tuple_WasmOpcode_25df>,
        );
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_WasmOpcode_25df>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_WasmOpcode_25df>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_WasmOpcode_25df>::ctor_Domain_38bd_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_WasmOpcode_25df>::ctor(
                this as *mut TypedFixtureDriver<tuple_WasmOpcode_25df>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_d8bb_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture_ = unique_ptr_SimdCrossCompilerDeterminismTest::new_157();
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_76077(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq::<SimdCrossCompilerDeterminismTest, __Cr_default_delete_b7b17<SimdCrossCompilerDeterminismTest>>(
                (*this).fixture_,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<82>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?".as_ptr()
                        as *const [i8; 82],
                ));
            }
        }
        apply_Lambda_fd58(
            &mut FixtureDriver_Test_Lambda_267::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_c35f(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_af0ed(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_WasmOpcode_25df>::seed_provider(
            this as *const TypedFixtureDriver<tuple_WasmOpcode_25df>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_Test_Lambda_267<Fixture, T> {
    pub this_: *const internal_FixtureDriver_24c93<Fixture, T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type FixtureDriver_1281_Test_Lambda =
    FixtureDriver_Test_Lambda_267<ModuleGraphFuzzTest, __Cr_tuple_39ed7<ModuleGraphSpec>>;

pub type FixtureDriver_7925_Test_Lambda = FixtureDriver_Test_Lambda_267<JSONTest, __Cr_tuple_39ed7<basic_string<i8>>>;

pub type FixtureDriver_Domain_tuple_i32_e2f4_Test_Lambda =
    FixtureDriver_Test_Lambda_267<SimplifiedLoweringFuzzTest, __Cr_tuple_39ed7<i32>>;

pub type FixtureDriver_4df8_Test_Lambda =
    FixtureDriver_Test_Lambda_267<TypeCanonicalizerTest, __Cr_tuple_39ed7<vector_Module>>;

impl FixtureDriver_Test_Lambda_267<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool> {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref_7b82(
        this: *const Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut vector_JsType,
        args_4: *mut bool,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector_JsType, bool), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView::<i32>(args),
            *ForceVectorForStringView::<i32>(args_2),
            ForceVectorForStringView::<vector_JsType>(args_3),
            *ForceVectorForStringView::<bool>(args_4),
        );
    }
}

impl FixtureDriver_Test_Lambda_267<ModuleGenerationTest, tuple_i32_i32_vector_u8> {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref_vector_u8_ref(
        this: *const Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut vector_JsType,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector_JsType), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView::<i32>(args),
            *ForceVectorForStringView::<i32>(args_2),
            ForceVectorForStringView::<vector_JsType>(args_3),
        );
    }
}

impl FixtureDriver_Domain_tuple_i32_e2f4_Test_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref(this: *const Self, args: *mut i32) {
        let this_1 = (*(*this).this_).fixture_.get() as *mut SimplifiedLoweringTest;
        (*(*this).this_).target_function_.get::<unsafe fn(*mut SimplifiedLoweringTest, i32), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView::<i32>(args),
        );
    }
}

impl<T: Copy, U: Copy, V: Copy>
    FixtureDriver_Test_Lambda_267<SimdCrossCompilerDeterminismTest, __Cr_tuple_78ba7<T, U, i32, bool, V>>
{
    #[inline]
    pub unsafe fn call_T(this: *const Self, args: *mut T, args_2: *mut U, args_3: *mut i32, args_4: *mut bool) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut SimdCrossCompilerDeterminismTest, T, U, i32, bool), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView::<T>(args),
            *ForceVectorForStringView::<U>(args_2),
            *ForceVectorForStringView::<i32>(args_3),
            *ForceVectorForStringView::<bool>(args_4),
        );
    }
}

impl FixtureDriver_Test_Lambda_267<SafepointTableFuzzTest, tuple_set_i32_set_i32> {
    #[inline]
    pub unsafe fn call_set_i32_ref_set_i32_ref(this: *const Self, args: *mut set_i32, args_2: *mut set_i32) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut SafepointTableFuzzTest, *const set_i32, *const set_i32), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            ForceVectorForStringView::<set_i32>(args),
            ForceVectorForStringView::<set_i32>(args_2),
        );
    }
}

impl<Fixture: Copy, T: Copy, U: Copy>
    FixtureDriver_Test_Lambda_267<
        Fixture,
        __Cr_tuple_5e5fd<basic_string<i8>, Flags<i32>, __Cr_vector_a38e9<T, allocator<T>>, U>,
    >
{
    #[inline]
    pub unsafe fn call_string_ref(
        this: *const Self,
        args: *mut basic_string<i8>,
        args_2: *mut Flags<i32>,
        args_3: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        let this_1 = (*(*this).this_).fixture_.get() as *mut RegExpTest<T>;
        (*(*this).this_).target_function_.get::<unsafe fn(
            *mut RegExpTest<T>,
            *const basic_string<i8>,
            *const Flags<i32>,
            *const __Cr_vector_a38e9<T, allocator<T>>,
        ), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            ForceVectorForStringView::<basic_string<i8>>(args),
            ForceVectorForStringView::<Flags<i32>>(args_2),
            ForceVectorForStringView::<__Cr_vector_a38e9<T, allocator<T>>>(args_3),
        );
    }
}

impl<Fixture: Copy, T: Copy> FixtureDriver_Test_Lambda_267<Fixture, __Cr_tuple_39ed7<T>> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut T) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_).target_function_.get::<unsafe fn(*mut Fixture, *const T), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            ForceVectorForStringView::<T>(args),
        );
    }
}

impl FixtureDriver_1281_Test_Lambda {
    #[inline]
    pub unsafe fn call_ModuleGraphSpec_ref(this: *const Self, args: *mut ModuleGraphSpec) {
        let this_1 = (*(*this).this_).fixture_.get() as *mut ModuleGraphTest;
        (*(*this).this_).target_function_.get::<unsafe fn(*mut ModuleGraphTest, *const ModuleGraphSpec), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            ForceVectorForStringView::<ModuleGraphSpec>(args),
        );
    }
}

impl FixtureDriver_Test_Lambda_267<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32> {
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
            *ForceVectorForStringView::<WasmOpcode>(args),
            rt::same_bytes(*ForceVectorForStringView::<Float32>(args_2)),
            rt::same_bytes(*ForceVectorForStringView::<Float32>(args_3)),
        );
    }
}

impl FixtureDriver_Test_Lambda_267<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32> {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref_Float32_ref(this: *const Self, args: *mut WasmOpcode, args_2: *mut Float32) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_)
            .target_function_
            .get::<unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView::<WasmOpcode>(args),
            rt::same_bytes(*ForceVectorForStringView::<Float32>(args_2)),
        );
    }
}

impl FixtureDriver_Test_Lambda_267<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a> {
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
            *ForceVectorForStringView::<WasmOpcode>(args),
            *ForceVectorForStringView::<WasmOpcode>(args_2),
            *ForceVectorForStringView::<Simd128>(args_3),
            &mut rt::scoped(vector_FuzzBinopOp::__Cr_new_T_8c437(ForceVectorForStringView::<vector_FuzzBinopOp>(
                args_4,
            )))
            .0,
        );
    }
}

impl FixtureDriver_Test_Lambda_267<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c> {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref_7644(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut WasmOpcode,
        args_3: *mut WasmOpcode,
        args_4: *mut __Cr_array_b7f31<Simd128, 4>,
        args_5: *mut __Cr_array_b7f31<u8, 16>,
        args_6: *mut __Cr_array_b7f31<u8, 16>,
        args_7: *mut __Cr_array_b7f31<u8, 16>,
        args_8: *mut __Cr_array_b7f31<u8, 16>,
        args_9: *mut __Cr_array_b7f31<u8, 16>,
        args_10: *mut __Cr_array_b7f31<u8, 16>,
        args_11: *mut i32,
        args_12: *mut bool,
    ) {
        let this_1 = (*(*this).this_).fixture_.get();
        (*(*this).this_).target_function_.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            WasmOpcode,
            WasmOpcode,
            WasmOpcode,
            __Cr_array_b7f31<Simd128, 4>,
            __Cr_array_b7f31<u8, 16>,
            __Cr_array_b7f31<u8, 16>,
            __Cr_array_b7f31<u8, 16>,
            __Cr_array_b7f31<u8, 16>,
            __Cr_array_b7f31<u8, 16>,
            __Cr_array_b7f31<u8, 16>,
            i32,
            bool,
        ), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView::<WasmOpcode>(args),
            *ForceVectorForStringView::<WasmOpcode>(args_2),
            *ForceVectorForStringView::<WasmOpcode>(args_3),
            *ForceVectorForStringView::<__Cr_array_b7f31<Simd128, 4>>(args_4),
            *ForceVectorForStringView::<__Cr_array_b7f31<u8, 16>>(args_5),
            *ForceVectorForStringView::<__Cr_array_b7f31<u8, 16>>(args_6),
            *ForceVectorForStringView::<__Cr_array_b7f31<u8, 16>>(args_7),
            *ForceVectorForStringView::<__Cr_array_b7f31<u8, 16>>(args_8),
            *ForceVectorForStringView::<__Cr_array_b7f31<u8, 16>>(args_9),
            *ForceVectorForStringView::<__Cr_array_b7f31<u8, 16>>(args_10),
            *ForceVectorForStringView::<i32>(args_11),
            *ForceVectorForStringView::<bool>(args_12),
        );
    }
}

impl FixtureDriver_Test_Lambda_267<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df> {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref_31d2(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut WasmOpcode,
        args_3: *mut WasmOpcode,
        args_4: *mut WasmOpcode,
        args_5: *mut __Cr_array_b7f31<Simd128, 2>,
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
            __Cr_array_b7f31<Simd128, 2>,
            i32,
            u8,
            i32,
            bool,
        ), _>(this_1)(
            (*(*this).this_).target_function_.adjust(this_1),
            *ForceVectorForStringView::<WasmOpcode>(args),
            *ForceVectorForStringView::<WasmOpcode>(args_2),
            *ForceVectorForStringView::<WasmOpcode>(args_3),
            *ForceVectorForStringView::<WasmOpcode>(args_4),
            *ForceVectorForStringView::<__Cr_array_b7f31<Simd128, 2>>(args_5),
            *ForceVectorForStringView::<i32>(args_6),
            *ForceVectorForStringView::<u8>(args_7),
            *ForceVectorForStringView::<i32>(args_8),
            *ForceVectorForStringView::<bool>(args_9),
        );
    }
}

/// Specialization for `Fixture = NoFixture`.
/// This is used for FUZZ_TEST invocations that do not require a fixture.
/// TargetFunction must be `void(*)(Args...)`
///
/// The new type parameters are:
///   - `Args...` -- the types of the target function's parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FixtureDriver_9bf09<
    TargetFunction,
    T = __Cr_tuple_39ed7<basic_string<i8, char_traits_i8, string___short>>,
> {
    pub base: TypedFixtureDriver<T>,
    pub target_function_: TargetFunction,
    pub _of: std::marker::PhantomData<T>,
}

pub type FixtureDriver_fb50 = internal_FixtureDriver_9bf09<
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    tuple_string_string,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FixtureDriver_vtable_b3c23<
    TargetFunction,
    T = __Cr_tuple_39ed7<basic_string<i8, char_traits_i8, string___short>>,
> {
    pub destroy: unsafe fn(*mut internal_FixtureDriver_9bf09<TargetFunction, T>),
    pub delete: unsafe fn(*mut internal_FixtureDriver_9bf09<TargetFunction, T>),
    pub RunFuzzTest: unsafe fn(*mut internal_FixtureDriver_9bf09<TargetFunction, T>, *mut AnyInvocable<Impl_fn>),
    pub RunFuzzTestIteration:
        unsafe fn(*mut internal_FixtureDriver_9bf09<TargetFunction, T>, *mut AnyInvocable<Impl_fn>),
    pub Test: unsafe fn(*const internal_FixtureDriver_9bf09<TargetFunction, T>, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const internal_FixtureDriver_9bf09<TargetFunction, T>),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const internal_FixtureDriver_9bf09<TargetFunction, T>),
    pub GetSeedsFromSeedProvider:
        unsafe fn(*mut vector_CopyableAny, *const internal_FixtureDriver_9bf09<TargetFunction, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub type FixtureDriver_fb50_vtable = internal_FixtureDriver_vtable_b3c23<
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    tuple_string_string,
>;

pub static FixtureDriver_fb50_VTABLE: rt::Const<(rt::VTable<FixtureDriver_fb50_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_fb50_vtable {
            destroy: FixtureDriver_fb50::internal_dtor_60e40,
            delete: |p0| unsafe {
                FixtureDriver_fb50::internal_dtor_60e40(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_fb50::internal_Test_MoveOnlyAny_ref_const_f7431,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple_string_string>::internal_GetSeeds_const_ea9b0(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple_string_string>,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple_string_string>::internal_GetDomains_const_7ba17(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple_string_string>,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_fb50::internal_GetSeedsFromSeedProvider_const_0ffa4,
            _of: std::marker::PhantomData,
        },
    },));

impl FixtureDriver_fb50 {
    #[inline]
    pub unsafe fn internal_dtor_60e40(this: *mut Self) {
        TypedFixtureDriver::<tuple_string_string>::internal_dtor_79c79(
            this as *mut TypedFixtureDriver<tuple_string_string>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_string(
        this: *mut Self,
        target_function: Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
        domain: *mut Domain<tuple_string_string>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_string_string>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_string_string>::ctor_Domain_tuple_string_string_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_string_string>::ctor_Domain_tuple_string_string(
                this as *mut TypedFixtureDriver<tuple_string_string>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_fb50_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_f7431(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        __Cr_apply_Lambda_tuple_string_string_ref_Lambda_ref_tuple_string_string_ref_1370_36ae7(
            &mut FixtureDriver_fb50_Test_Lambda { this_: this, _of: std::marker::PhantomData },
            AnyBase::GetAs_tuple_string_string(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_0ffa4(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_string_string>::seed_provider(
            this as *const TypedFixtureDriver<tuple_string_string>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

pub static FixtureDriver_7529_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriver_vtable_b3c23<Option<unsafe fn(*mut basic_string<i8>)>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriver_vtable_b3c23::<Option<unsafe fn(*mut basic_string<i8>)>, __Cr_tuple_39ed7<basic_string<i8>>> { destroy: <internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>>::internal_dtor_7b5b4, delete: |p0| unsafe {
        <internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>>::internal_dtor_7b5b4(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) }, RunFuzzTestIteration: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1) }, Test: <internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>>::internal_Test_MoveOnlyAny_ref_const_662f4, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver_tuple_string_void_ptr::internal_GetSeeds_const_6e32f(p0, p1 as *const TypedFixtureDriver_tuple_string_void_ptr) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver_tuple_string_void_ptr::internal_GetDomains_const_cb538(p0, p1 as *const TypedFixtureDriver_tuple_string_void_ptr) }, GetSeedsFromSeedProvider: <internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>>::internal_GetSeedsFromSeedProvider_const_0993b, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>> {
    #[inline]
    pub unsafe fn internal_dtor_7b5b4(this: *mut Self) {
        TypedFixtureDriver_tuple_string_void_ptr::internal_dtor_04b62(
            this as *mut TypedFixtureDriver_tuple_string_void_ptr,
        );
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        target_function: Option<unsafe fn(*mut basic_string<i8>)>,
        domain: *mut Domain_tuple_string,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain_tuple_string);
            rt::temp!(t_2, vector_CopyableAny);
            Domain_tuple_string::ctor::<
                unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
                unsafe fn(
                    *mut __Cr_tuple_39ed7<basic_string<i8>>,
                    *const TypedDomainConcept_tuple_string,
                    *const CopyableAny,
                ),
            >(t_1.p(), domain);
            TypedFixtureDriver_tuple_string_void_ptr::ctor_Domain_tuple_string(
                this as *mut TypedFixtureDriver_tuple_string_void_ptr,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_7529_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_662f4(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        __Cr_apply_Lambda_tuple_string_ref_Lambda_ref_tuple_string_ref_1370_9ae59(
            &mut FixtureDriver_Test_Lambda_323::<
                Option<unsafe fn(*mut basic_string<i8>)>,
                __Cr_tuple_39ed7<basic_string<i8>>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::GetAs_tuple_string(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_0993b(ret: *mut vector_CopyableAny, this: *const Self) {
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

pub type FixtureDriver_1bca =
    internal_FixtureDriver_9bf09<Option<unsafe fn(*mut vector_i32, i32)>, tuple_vector_i32_i32>;

pub type FixtureDriver_1bca_vtable =
    internal_FixtureDriver_vtable_b3c23<Option<unsafe fn(*mut vector_i32, i32)>, tuple_vector_i32_i32>;

pub static FixtureDriver_1bca_VTABLE: rt::Const<(rt::VTable<FixtureDriver_1bca_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriver_1bca_vtable {
            destroy: FixtureDriver_1bca::internal_dtor_474b6,
            delete: |p0| unsafe {
                FixtureDriver_1bca::internal_dtor_474b6(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: FixtureDriver_1bca::internal_Test_MoveOnlyAny_ref_const_0cfc7,
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple_vector_i32_i32>::internal_GetSeeds_const_9365b(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple_vector_i32_i32>,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple_vector_i32_i32>::internal_GetDomains_const_97567(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple_vector_i32_i32>,
                )
            },
            GetSeedsFromSeedProvider: FixtureDriver_1bca::internal_GetSeedsFromSeedProvider_const_3726f,
            _of: std::marker::PhantomData,
        },
    },));

impl FixtureDriver_1bca {
    #[inline]
    pub unsafe fn internal_dtor_474b6(this: *mut Self) {
        TypedFixtureDriver::<tuple_vector_i32_i32>::internal_dtor_9e4ce(
            this as *mut TypedFixtureDriver<tuple_vector_i32_i32>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_tuple_vector_i32_i32(
        this: *mut Self,
        target_function: Option<unsafe fn(*mut vector_i32, i32)>,
        domain: *mut Domain<tuple_vector_i32_i32>,
        seeds: *mut vector_CopyableAny,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t_1, Domain<tuple_vector_i32_i32>);
            rt::temp!(t_2, vector_CopyableAny);
            Domain::<tuple_vector_i32_i32>::ctor_Domain_tuple_vector_i32_i32_ref(t_1.p(), domain);
            TypedFixtureDriver::<tuple_vector_i32_i32>::ctor_Domain_tuple_vector_i32_i32(
                this as *mut TypedFixtureDriver<tuple_vector_i32_i32>,
                t_1.live(),
                {
                    *t_2.p() = vector_CopyableAny::__Cr_new_T_8c437(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FixtureDriver_1bca_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_function_ = target_function;
    }

    #[inline]
    pub unsafe fn internal_Test_MoveOnlyAny_ref_const_0cfc7(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        __Cr_apply_Lambda_tuple_vector_i32_i32_ref_Lambda_ref_tuple_vector_i32_i32_ref_1370_fad30(
            &mut FixtureDriver_1bca_Test_Lambda { this_: this, _of: std::marker::PhantomData },
            AnyBase::GetAs_tuple_vector_i32_i32(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn internal_GetSeedsFromSeedProvider_const_3726f(ret: *mut vector_CopyableAny, this: *const Self) {
        if (*TypedFixtureDriver::<tuple_vector_i32_i32>::seed_provider(
            this as *const TypedFixtureDriver<tuple_vector_i32_i32>,
        ))
        .is_null()
        {
            *ret = vector_CopyableAny::new();
            return;
        }
        *ret = vector_CopyableAny::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriver_Test_Lambda_323<
    TargetFunction,
    T = __Cr_tuple_39ed7<basic_string<i8, char_traits_i8, string___short>>,
> {
    pub this_: *const internal_FixtureDriver_9bf09<TargetFunction, T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type FixtureDriver_fb50_Test_Lambda = FixtureDriver_Test_Lambda_323<
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    tuple_string_string,
>;

pub type FixtureDriver_1bca_Test_Lambda =
    FixtureDriver_Test_Lambda_323<Option<unsafe fn(*mut vector_i32, i32)>, tuple_vector_i32_i32>;

impl FixtureDriver_fb50_Test_Lambda {
    #[inline]
    pub unsafe fn call_string_ref_string_ref(
        this: *const Self,
        args: *mut basic_string<i8>,
        args_2: *mut basic_string<i8>,
    ) {
        rt::known((*(*this).this_).target_function_)(
            ForceVectorForStringView::<basic_string<i8>>(args),
            ForceVectorForStringView::<basic_string<i8>>(args_2),
        );
    }
}

impl FixtureDriver_Test_Lambda_323<Option<unsafe fn(*mut basic_string<i8>)>> {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, args: *mut basic_string<i8>) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::known((*(*this).this_).target_function_)({
                <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
                    t_1.p(),
                    ForceVectorForStringView::<basic_string<i8>>(args),
                );
                t_1.live()
            });
        }
    }
}

impl FixtureDriver_1bca_Test_Lambda {
    #[inline]
    pub unsafe fn call_vector_i32_ref_i32_ref(this: *const Self, args: *mut vector_i32, args_2: *mut i32) {
        rt::known((*(*this).this_).target_function_)(
            &mut rt::scoped(vector_i32::__Cr_new_T_8c437(ForceVectorForStringView::<vector_i32>(args))).0,
            *ForceVectorForStringView::<i32>(args_2),
        );
    }
}

/// The fixture driver for "NoFixture", which is the tag used for the FUZZ_TEST
/// macro that uses no fixtures. No fixture is created.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FixtureDriverImpl_62b41<
    TargetFunction,
    T = __Cr_tuple_39ed7<basic_string<i8, char_traits_i8, string___short>>,
> {
    pub base: internal_FixtureDriver_9bf09<TargetFunction, T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type FixtureDriverImpl_15de = internal_FixtureDriverImpl_62b41<
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    tuple_string_string,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FixtureDriverImpl_vtable_42f97<
    TargetFunction,
    T = __Cr_tuple_39ed7<basic_string<i8, char_traits_i8, string___short>>,
> {
    pub destroy: unsafe fn(*mut internal_FixtureDriverImpl_62b41<TargetFunction, T>),
    pub delete: unsafe fn(*mut internal_FixtureDriverImpl_62b41<TargetFunction, T>),
    pub RunFuzzTest: unsafe fn(*mut internal_FixtureDriverImpl_62b41<TargetFunction, T>, *mut AnyInvocable<Impl_fn>),
    pub RunFuzzTestIteration:
        unsafe fn(*mut internal_FixtureDriverImpl_62b41<TargetFunction, T>, *mut AnyInvocable<Impl_fn>),
    pub Test: unsafe fn(*const internal_FixtureDriverImpl_62b41<TargetFunction, T>, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const internal_FixtureDriverImpl_62b41<TargetFunction, T>),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const internal_FixtureDriverImpl_62b41<TargetFunction, T>),
    pub GetSeedsFromSeedProvider:
        unsafe fn(*mut vector_CopyableAny, *const internal_FixtureDriverImpl_62b41<TargetFunction, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub type FixtureDriverImpl_15de_vtable = internal_FixtureDriverImpl_vtable_42f97<
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    tuple_string_string,
>;

pub static FixtureDriverImpl_15de_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_15de_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_15de_vtable {
            destroy: FixtureDriverImpl_15de::internal_dtor_06a7a,
            delete: |p0| unsafe {
                FixtureDriverImpl_15de::internal_dtor_06a7a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| unsafe {
                FixtureDriver_fb50::internal_Test_MoveOnlyAny_ref_const_f7431(p0 as *const FixtureDriver_fb50, p1)
            },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple_string_string>::internal_GetSeeds_const_ea9b0(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple_string_string>,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple_string_string>::internal_GetDomains_const_7ba17(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple_string_string>,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_fb50::internal_GetSeedsFromSeedProvider_const_0ffa4(p0, p1 as *const FixtureDriver_fb50)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl FixtureDriverImpl_15de {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_string(
        this: *mut Self,
        p1: Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
        p2: *mut Domain<tuple_string_string>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_fb50::ctor_Domain_tuple_string_string(this as *mut FixtureDriver_fb50, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_15de_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_06a7a(this: *mut Self) {
        FixtureDriver_fb50::internal_dtor_60e40(this as *mut FixtureDriver_fb50);
    }
}

pub static FixtureDriverImpl_ae27_VTABLE: rt::Const<(
    rt::VTable<internal_FixtureDriverImpl_vtable_42f97<Option<unsafe fn(*mut basic_string<i8>)>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_FixtureDriverImpl_vtable_42f97::<
        Option<unsafe fn(*mut basic_string<i8>)>,
        __Cr_tuple_39ed7<basic_string<i8>>,
    > {
        destroy: <internal_FixtureDriverImpl_62b41<Option<unsafe fn(*mut basic_string<i8>)>>>::internal_dtor_e992b,
        delete: |p0| unsafe {
            <internal_FixtureDriverImpl_62b41<Option<unsafe fn(*mut basic_string<i8>)>>>::internal_dtor_e992b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
        RunFuzzTestIteration: |p0, p1| unsafe {
            UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        Test: |p0, p1| unsafe {
            <internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>>::internal_Test_MoveOnlyAny_ref_const_662f4(p0 as *const internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>, p1)
        },
        GetSeeds: |p0, p1| unsafe {
            TypedFixtureDriver_tuple_string_void_ptr::internal_GetSeeds_const_6e32f(
                p0,
                p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
            )
        },
        GetDomains: |p0, p1| unsafe {
            TypedFixtureDriver_tuple_string_void_ptr::internal_GetDomains_const_cb538(
                p0,
                p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
            )
        },
        GetSeedsFromSeedProvider: |p0, p1| unsafe {
            <internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>>::internal_GetSeedsFromSeedProvider_const_0993b(p0, p1 as *const internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>)
        },
        _of: std::marker::PhantomData,
    },
},));

impl internal_FixtureDriverImpl_62b41<Option<unsafe fn(*mut basic_string<i8>)>> {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: Option<unsafe fn(*mut basic_string<i8>)>,
        p2: *mut Domain_tuple_string,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        <internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>>::ctor(
            this as *mut internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_ae27_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_e992b(this: *mut Self) {
        <internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>>::internal_dtor_7b5b4(
            this as *mut internal_FixtureDriver_9bf09<Option<unsafe fn(*mut basic_string<i8>)>>,
        );
    }
}

pub type FixtureDriverImpl_095c =
    internal_FixtureDriverImpl_62b41<Option<unsafe fn(*mut vector_i32, i32)>, tuple_vector_i32_i32>;

pub type FixtureDriverImpl_095c_vtable =
    internal_FixtureDriverImpl_vtable_42f97<Option<unsafe fn(*mut vector_i32, i32)>, tuple_vector_i32_i32>;

pub static FixtureDriverImpl_095c_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_095c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_095c_vtable {
            destroy: FixtureDriverImpl_095c::internal_dtor_9bbe4,
            delete: |p0| unsafe {
                FixtureDriverImpl_095c::internal_dtor_9bbe4(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: |p0, p1| unsafe { UntypedFixtureDriver::RunFuzzTest(p0 as *mut UntypedFixtureDriver, p1) },
            RunFuzzTestIteration: |p0, p1| unsafe {
                UntypedFixtureDriver::RunFuzzTestIteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            Test: |p0, p1| unsafe {
                FixtureDriver_1bca::internal_Test_MoveOnlyAny_ref_const_0cfc7(p0 as *const FixtureDriver_1bca, p1)
            },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple_vector_i32_i32>::internal_GetSeeds_const_9365b(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple_vector_i32_i32>,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple_vector_i32_i32>::internal_GetDomains_const_97567(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple_vector_i32_i32>,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_1bca::internal_GetSeedsFromSeedProvider_const_3726f(p0, p1 as *const FixtureDriver_1bca)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl FixtureDriverImpl_095c {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_vector_i32_i32(
        this: *mut Self,
        p1: Option<unsafe fn(*mut vector_i32, i32)>,
        p2: *mut Domain<tuple_vector_i32_i32>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_1bca::ctor_Domain_tuple_vector_i32_i32(this as *mut FixtureDriver_1bca, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_095c_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_9bbe4(this: *mut Self) {
        FixtureDriver_1bca::internal_dtor_474b6(this as *mut FixtureDriver_1bca);
    }
}

/// The fixture driver for test fixtures with explicit setup that assume the
/// "per-fuzz-test" semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FixtureDriverImpl_8bc2b<Fixture, T> {
    pub base: internal_FixtureDriver_24c93<Fixture, T>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FixtureDriverImpl_vtable_fcd1f<Fixture, T> {
    pub destroy: unsafe fn(*mut internal_FixtureDriverImpl_8bc2b<Fixture, T>),
    pub delete: unsafe fn(*mut internal_FixtureDriverImpl_8bc2b<Fixture, T>),
    pub RunFuzzTest: unsafe fn(*mut internal_FixtureDriverImpl_8bc2b<Fixture, T>, *mut AnyInvocable<Impl_fn>),
    pub RunFuzzTestIteration: unsafe fn(*mut internal_FixtureDriverImpl_8bc2b<Fixture, T>, *mut AnyInvocable<Impl_fn>),
    pub Test: unsafe fn(*const internal_FixtureDriverImpl_8bc2b<Fixture, T>, *mut MoveOnlyAny),
    pub GetSeeds: unsafe fn(*mut vector_CopyableAny, *const internal_FixtureDriverImpl_8bc2b<Fixture, T>),
    pub GetDomains: unsafe fn(*mut UntypedDomain, *const internal_FixtureDriverImpl_8bc2b<Fixture, T>),
    pub GetSeedsFromSeedProvider:
        unsafe fn(*mut vector_CopyableAny, *const internal_FixtureDriverImpl_8bc2b<Fixture, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub static FixtureDriverImpl_3024_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriverImpl_vtable_fcd1f::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool> { destroy: internal_FixtureDriverImpl_8bc2b::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_dtor_bbbfe, delete: |p0| unsafe {
        internal_FixtureDriverImpl_8bc2b::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_dtor_bbbfe(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_RunFuzzTest_AnyInvocable_fn_5d445, RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_RunFuzzTestIteration_AnyInvocable_fn_053b8, Test: |p0, p1| unsafe { internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_Test_MoveOnlyAny_ref_const_16ba7(p0 as *const internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>, p1) }, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::internal_GetSeeds_const_704ea(p0, p1 as *const TypedFixtureDriver<tuple_i32_i32_vector_u8_bool>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_i32_i32_vector_u8_bool>::internal_GetDomains_const_605d6(p0, p1 as *const TypedFixtureDriver<tuple_i32_i32_vector_u8_bool>) }, GetSeedsFromSeedProvider: |p0, p1| unsafe { internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_GetSeedsFromSeedProvider_const_9e565(p0, p1 as *const internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>) }, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriverImpl_8bc2b<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool> {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_i32_i32_vector_u8_bool>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::ctor_Domain_tuple_i32_i32_vector_u8_bool(this as *mut internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_3024_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_bbbfe(this: *mut Self) {
        internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::internal_dtor_ed889(
            this as *mut internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>,
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_5d445(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_ModuleGenerationTest::op_assign_unique_ptr_ModuleGenerationTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_ModuleGenerationTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(this_2);
        unique_ptr_ModuleGenerationTest::__Cr_op_assign_mutrtcvoid_2d0d0(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_053b8(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_0433_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<ModuleGenerationTest, tuple_i32_i32_vector_u8>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriverImpl_vtable_fcd1f::<ModuleGenerationTest, tuple_i32_i32_vector_u8> { destroy: internal_FixtureDriverImpl_8bc2b::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_dtor_fba9d, delete: |p0| unsafe {
        internal_FixtureDriverImpl_8bc2b::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_dtor_fba9d(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_RunFuzzTest_AnyInvocable_fn_aa8ff, RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_RunFuzzTestIteration_AnyInvocable_fn_066e1, Test: |p0, p1| unsafe { internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_Test_MoveOnlyAny_ref_const_96990(p0 as *const internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8>, p1) }, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_i32_i32_vector_u8>::internal_GetSeeds_const_2f83c(p0, p1 as *const TypedFixtureDriver<tuple_i32_i32_vector_u8>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_i32_i32_vector_u8>::internal_GetDomains_const_0fe9a(p0, p1 as *const TypedFixtureDriver<tuple_i32_i32_vector_u8>) }, GetSeedsFromSeedProvider: |p0, p1| unsafe { internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_GetSeedsFromSeedProvider_const_ab4a0(p0, p1 as *const internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8>) }, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriverImpl_8bc2b<ModuleGenerationTest, tuple_i32_i32_vector_u8> {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32_i32_vector_u8(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_i32_i32_vector_u8>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::ctor_Domain_tuple_i32_i32_vector_u8(this as *mut internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8>, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_0433_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_fba9d(this: *mut Self) {
        internal_FixtureDriver_24c93::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::internal_dtor_17a38(
            this as *mut internal_FixtureDriver_24c93<ModuleGenerationTest, tuple_i32_i32_vector_u8>,
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_aa8ff(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_ModuleGenerationTest::op_assign_unique_ptr_ModuleGenerationTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_ModuleGenerationTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(this_2);
        unique_ptr_ModuleGenerationTest::__Cr_op_assign_mutrtcvoid_2d0d0(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_066e1(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub type FixtureDriverImpl_Domain_tuple_i32_2a76 =
    internal_FixtureDriverImpl_8bc2b<SimplifiedLoweringFuzzTest, __Cr_tuple_39ed7<i32>>;

pub type FixtureDriverImpl_Domain_tuple_i32_2a76_vtable =
    internal_FixtureDriverImpl_vtable_fcd1f<SimplifiedLoweringFuzzTest, __Cr_tuple_39ed7<i32>>;

pub static FixtureDriverImpl_Domain_tuple_i32_2a76_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImpl_Domain_tuple_i32_2a76_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImpl_Domain_tuple_i32_2a76_vtable {
        destroy: FixtureDriverImpl_Domain_tuple_i32_2a76::internal_dtor_a3ece,
        delete: |p0| unsafe {
            FixtureDriverImpl_Domain_tuple_i32_2a76::internal_dtor_a3ece(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: FixtureDriverImpl_Domain_tuple_i32_2a76::internal_RunFuzzTest_AnyInvocable_fn_a65da,
        RunFuzzTestIteration:
            FixtureDriverImpl_Domain_tuple_i32_2a76::internal_RunFuzzTestIteration_AnyInvocable_fn_17c70,
        Test: |p0, p1| unsafe {
            FixtureDriver_Domain_tuple_i32_e2f4::internal_Test_MoveOnlyAny_ref_const_b87a1(
                p0 as *const FixtureDriver_Domain_tuple_i32_e2f4,
                p1,
            )
        },
        GetSeeds: |p0, p1| unsafe {
            TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::internal_GetSeeds_const_e2143(
                p0,
                p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<i32>>,
            )
        },
        GetDomains: |p0, p1| unsafe {
            TypedFixtureDriver::<__Cr_tuple_39ed7<i32>>::internal_GetDomains_const_ab535(
                p0,
                p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<i32>>,
            )
        },
        GetSeedsFromSeedProvider: |p0, p1| unsafe {
            FixtureDriver_Domain_tuple_i32_e2f4::internal_GetSeedsFromSeedProvider_const_39881(
                p0,
                p1 as *const FixtureDriver_Domain_tuple_i32_e2f4,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl FixtureDriverImpl_Domain_tuple_i32_2a76 {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_i32(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<__Cr_tuple_39ed7<i32>>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_Domain_tuple_i32_e2f4::ctor_Domain_tuple_i32(
            this as *mut FixtureDriver_Domain_tuple_i32_e2f4,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            &raw const FixtureDriverImpl_Domain_tuple_i32_2a76_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_a3ece(this: *mut Self) {
        FixtureDriver_Domain_tuple_i32_e2f4::internal_dtor_8d786(this as *mut FixtureDriver_Domain_tuple_i32_e2f4);
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_a65da(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_SimplifiedLoweringFuzzTest::op_assign_unique_ptr_SimplifiedLoweringFuzzTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_SimplifiedLoweringFuzzTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_4459;
        GoogleTestFixtureAdapter_4459::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_4459;
        GoogleTestFixtureAdapter_4459::TearDown(this_2);
        unique_ptr_SimplifiedLoweringFuzzTest::__Cr_op_assign_mutrtcvoid_537e7(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_17c70(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_ff54_VTABLE: rt::Const<(
    rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                internal_FixtureDriverImpl_vtable_fcd1f::<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123> {
                    destroy: internal_FixtureDriverImpl_8bc2b::<
                        SimdCrossCompilerDeterminismTest,
                        tuple_array_Simd128_4_a123,
                    >::internal_dtor_2b451,
                    delete: |p0| unsafe {
                        internal_FixtureDriverImpl_8bc2b::<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>::internal_dtor_2b451(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<
                        SimdCrossCompilerDeterminismTest,
                        tuple_array_Simd128_4_a123,
                    >::internal_RunFuzzTest_AnyInvocable_fn_6bf41,
                    RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<
                        SimdCrossCompilerDeterminismTest,
                        tuple_array_Simd128_4_a123,
                    >::internal_RunFuzzTestIteration_AnyInvocable_fn_84d64,
                    Test: |p0, p1| unsafe {
                        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>::internal_Test_MoveOnlyAny_ref_const_ea69d(p0 as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>, p1)
                    },
                    GetSeeds: |p0, p1| unsafe {
                        TypedFixtureDriver::<tuple_array_Simd128_4_a123>::internal_GetSeeds_const_5d434(
                            p0,
                            p1 as *const TypedFixtureDriver<tuple_array_Simd128_4_a123>,
                        )
                    },
                    GetDomains: |p0, p1| unsafe {
                        TypedFixtureDriver::<tuple_array_Simd128_4_a123>::internal_GetDomains_const_27145(
                            p0,
                            p1 as *const TypedFixtureDriver<tuple_array_Simd128_4_a123>,
                        )
                    },
                    GetSeedsFromSeedProvider: |p0, p1| unsafe {
                        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>::internal_GetSeedsFromSeedProvider_const_1cbf4(p0, p1 as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>)
                    },
                    _of: std::marker::PhantomData,
                },
        },
    ),
);

impl internal_FixtureDriverImpl_8bc2b<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123> {
    #[inline]
    pub unsafe fn ctor_Domain_7d8e(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_array_Simd128_4_a123>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>::ctor_Domain_7d8e(
            this as *mut internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_ff54_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_2b451(this: *mut Self) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>::internal_dtor_44a19(this as *mut internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_array_Simd128_4_a123>);
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_6bf41(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign_unique_ptr_SimdCrossCompilerDeterminismTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_2443()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_SimdCrossCompilerDeterminismTest::__Cr_op_assign_mutrtcvoid_18813(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_84d64(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_d387_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<SafepointTableFuzzTest, tuple_set_i32_set_i32>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriverImpl_vtable_fcd1f::<SafepointTableFuzzTest, tuple_set_i32_set_i32> { destroy: internal_FixtureDriverImpl_8bc2b::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_dtor_65f75, delete: |p0| unsafe {
        internal_FixtureDriverImpl_8bc2b::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_dtor_65f75(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_RunFuzzTest_AnyInvocable_fn_0d1d3, RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_RunFuzzTestIteration_AnyInvocable_fn_5a3e7, Test: |p0, p1| unsafe { internal_FixtureDriver_24c93::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_Test_MoveOnlyAny_ref_const_2137d(p0 as *const internal_FixtureDriver_24c93<SafepointTableFuzzTest, tuple_set_i32_set_i32>, p1) }, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_set_i32_set_i32>::internal_GetSeeds_const_85ab5(p0, p1 as *const TypedFixtureDriver<tuple_set_i32_set_i32>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_set_i32_set_i32>::internal_GetDomains_const_921ae(p0, p1 as *const TypedFixtureDriver<tuple_set_i32_set_i32>) }, GetSeedsFromSeedProvider: |p0, p1| unsafe { internal_FixtureDriver_24c93::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_GetSeedsFromSeedProvider_const_ed2f2(p0, p1 as *const internal_FixtureDriver_24c93<SafepointTableFuzzTest, tuple_set_i32_set_i32>) }, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriverImpl_8bc2b<SafepointTableFuzzTest, tuple_set_i32_set_i32> {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_set_i32_set_i32(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_set_i32_set_i32>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::ctor_Domain_tuple_set_i32_set_i32(this as *mut internal_FixtureDriver_24c93<SafepointTableFuzzTest, tuple_set_i32_set_i32>, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_d387_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_65f75(this: *mut Self) {
        internal_FixtureDriver_24c93::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::internal_dtor_8ff03(
            this as *mut internal_FixtureDriver_24c93<SafepointTableFuzzTest, tuple_set_i32_set_i32>,
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_0d1d3(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_SafepointTableFuzzTest::op_assign_unique_ptr_SafepointTableFuzzTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_SafepointTableFuzzTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture;
        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture;
        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDown(this_2);
        unique_ptr_SafepointTableFuzzTest::__Cr_op_assign_mutrtcvoid_97280(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_5a3e7(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_9c25_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<RegExpOneByteTest, tuple_string_Flags_vector_u8>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriverImpl_vtable_fcd1f::<RegExpOneByteTest, tuple_string_Flags_vector_u8> { destroy: internal_FixtureDriverImpl_8bc2b::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_dtor_0ff94, delete: |p0| unsafe {
        internal_FixtureDriverImpl_8bc2b::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_dtor_0ff94(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_RunFuzzTest_AnyInvocable_fn_b878a, RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_RunFuzzTestIteration_AnyInvocable_fn_c425e, Test: |p0, p1| unsafe { internal_FixtureDriver_24c93::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_Test_MoveOnlyAny_ref_const_a9348(p0 as *const internal_FixtureDriver_24c93<RegExpOneByteTest, tuple_string_Flags_vector_u8>, p1) }, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_string_Flags_vector_u8>::internal_GetSeeds_const_be13d(p0, p1 as *const TypedFixtureDriver<tuple_string_Flags_vector_u8>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_string_Flags_vector_u8>::internal_GetDomains_const_b9eb3(p0, p1 as *const TypedFixtureDriver<tuple_string_Flags_vector_u8>) }, GetSeedsFromSeedProvider: |p0, p1| unsafe { internal_FixtureDriver_24c93::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_GetSeedsFromSeedProvider_const_2adbe(p0, p1 as *const internal_FixtureDriver_24c93<RegExpOneByteTest, tuple_string_Flags_vector_u8>) }, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriverImpl_8bc2b<RegExpOneByteTest, tuple_string_Flags_vector_u8> {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_Flags_vector_u8(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_string_Flags_vector_u8>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::ctor_Domain_tuple_string_Flags_vector_u8(this as *mut internal_FixtureDriver_24c93<RegExpOneByteTest, tuple_string_Flags_vector_u8>, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_9c25_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_0ff94(this: *mut Self) {
        internal_FixtureDriver_24c93::<RegExpOneByteTest, tuple_string_Flags_vector_u8>::internal_dtor_e5d53(
            this as *mut internal_FixtureDriver_24c93<RegExpOneByteTest, tuple_string_Flags_vector_u8>,
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_b878a(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_RegExpOneByteTest::op_assign_unique_ptr_RegExpOneByteTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_RegExpOneByteTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(this_2);
        unique_ptr_RegExpOneByteTest::__Cr_op_assign_mutrtcvoid_c9a42(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_c425e(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_a6e7_VTABLE: rt::Const<(rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<RegExpTwoByteTest, tuple_string_Flags_vector_u16>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: internal_FixtureDriverImpl_vtable_fcd1f::<RegExpTwoByteTest, tuple_string_Flags_vector_u16> { destroy: internal_FixtureDriverImpl_8bc2b::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_dtor_24b8d, delete: |p0| unsafe {
        internal_FixtureDriverImpl_8bc2b::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_dtor_24b8d(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_RunFuzzTest_AnyInvocable_fn_c9c25, RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_RunFuzzTestIteration_AnyInvocable_fn_751cb, Test: |p0, p1| unsafe { internal_FixtureDriver_24c93::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_Test_MoveOnlyAny_ref_const_0edcf(p0 as *const internal_FixtureDriver_24c93<RegExpTwoByteTest, tuple_string_Flags_vector_u16>, p1) }, GetSeeds: |p0, p1| unsafe { TypedFixtureDriver::<tuple_string_Flags_vector_u16>::internal_GetSeeds_const_932f8(p0, p1 as *const TypedFixtureDriver<tuple_string_Flags_vector_u16>) }, GetDomains: |p0, p1| unsafe { TypedFixtureDriver::<tuple_string_Flags_vector_u16>::internal_GetDomains_const_b0382(p0, p1 as *const TypedFixtureDriver<tuple_string_Flags_vector_u16>) }, GetSeedsFromSeedProvider: |p0, p1| unsafe { internal_FixtureDriver_24c93::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_GetSeedsFromSeedProvider_const_bb5aa(p0, p1 as *const internal_FixtureDriver_24c93<RegExpTwoByteTest, tuple_string_Flags_vector_u16>) }, _of: std::marker::PhantomData } },
));

impl internal_FixtureDriverImpl_8bc2b<RegExpTwoByteTest, tuple_string_Flags_vector_u16> {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_string_Flags_vector_u16(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_string_Flags_vector_u16>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::ctor_Domain_tuple_string_Flags_vector_u16(this as *mut internal_FixtureDriver_24c93<RegExpTwoByteTest, tuple_string_Flags_vector_u16>, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_a6e7_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_24b8d(this: *mut Self) {
        internal_FixtureDriver_24c93::<RegExpTwoByteTest, tuple_string_Flags_vector_u16>::internal_dtor_94552(
            this as *mut internal_FixtureDriver_24c93<RegExpTwoByteTest, tuple_string_Flags_vector_u16>,
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_c9c25(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_RegExpTwoByteTest::op_assign_unique_ptr_RegExpTwoByteTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_RegExpTwoByteTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(this_2);
        unique_ptr_RegExpTwoByteTest::__Cr_op_assign_mutrtcvoid_d664d(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_751cb(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub type FixtureDriverImpl_8556 = internal_FixtureDriverImpl_8bc2b<JSONTest, __Cr_tuple_39ed7<basic_string<i8>>>;

pub type FixtureDriverImpl_8556_vtable =
    internal_FixtureDriverImpl_vtable_fcd1f<JSONTest, __Cr_tuple_39ed7<basic_string<i8>>>;

pub static FixtureDriverImpl_8556_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_8556_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_8556_vtable {
            destroy: FixtureDriverImpl_8556::internal_dtor_62ff4,
            delete: |p0| unsafe {
                FixtureDriverImpl_8556::internal_dtor_62ff4(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_8556::internal_RunFuzzTest_AnyInvocable_fn_516ba,
            RunFuzzTestIteration: FixtureDriverImpl_8556::internal_RunFuzzTestIteration_AnyInvocable_fn_8264b,
            Test: |p0, p1| unsafe {
                FixtureDriver_7925::internal_Test_MoveOnlyAny_ref_const_24237(p0 as *const FixtureDriver_7925, p1)
            },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::internal_GetSeeds_const_6e32f(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver_tuple_string_void_ptr::internal_GetDomains_const_cb538(
                    p0,
                    p1 as *const TypedFixtureDriver_tuple_string_void_ptr,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_7925::internal_GetSeedsFromSeedProvider_const_a7b31(p0, p1 as *const FixtureDriver_7925)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl FixtureDriverImpl_8556 {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_string(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain_tuple_string,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_7925::ctor_Domain_tuple_string(this as *mut FixtureDriver_7925, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_8556_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_62ff4(this: *mut Self) {
        FixtureDriver_7925::internal_dtor_a0789(this as *mut FixtureDriver_7925);
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_516ba(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_JSONTest::op_assign_unique_ptr_JSONTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_JSONTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithContext_c75b;
        GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(this_2);
        unique_ptr_JSONTest::__Cr_op_assign_mutrtcvoid_f91a6(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_8264b(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub type FixtureDriverImpl_b29e =
    internal_FixtureDriverImpl_8bc2b<TypeCanonicalizerTest, __Cr_tuple_39ed7<vector_Module>>;

pub type FixtureDriverImpl_b29e_vtable =
    internal_FixtureDriverImpl_vtable_fcd1f<TypeCanonicalizerTest, __Cr_tuple_39ed7<vector_Module>>;

pub static FixtureDriverImpl_b29e_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_b29e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_b29e_vtable {
            destroy: FixtureDriverImpl_b29e::internal_dtor_50b63,
            delete: |p0| unsafe {
                FixtureDriverImpl_b29e::internal_dtor_50b63(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_b29e::internal_RunFuzzTest_AnyInvocable_fn_a799a,
            RunFuzzTestIteration: FixtureDriverImpl_b29e::internal_RunFuzzTestIteration_AnyInvocable_fn_2a6ad,
            Test: |p0, p1| unsafe {
                FixtureDriver_4df8::internal_Test_MoveOnlyAny_ref_const_80370(p0 as *const FixtureDriver_4df8, p1)
            },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::internal_GetSeeds_const_27aae(
                    p0,
                    p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<vector_Module>>,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver::<__Cr_tuple_39ed7<vector_Module>>::internal_GetDomains_const_e91ce(
                    p0,
                    p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<vector_Module>>,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_4df8::internal_GetSeedsFromSeedProvider_const_8b20d(p0, p1 as *const FixtureDriver_4df8)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl FixtureDriverImpl_b29e {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_vector_Module(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<__Cr_tuple_39ed7<vector_Module>>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_4df8::ctor_Domain_tuple_vector_Module(this as *mut FixtureDriver_4df8, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_b29e_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_50b63(this: *mut Self) {
        FixtureDriver_4df8::internal_dtor_9b35e(this as *mut FixtureDriver_4df8);
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_a799a(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_TypeCanonicalizerTest::op_assign_unique_ptr_TypeCanonicalizerTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_TypeCanonicalizerTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b;
        GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b;
        GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDown(this_2);
        unique_ptr_TypeCanonicalizerTest::__Cr_op_assign_mutrtcvoid_1a0e8(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_2a6ad(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub type FixtureDriverImpl_72ec =
    internal_FixtureDriverImpl_8bc2b<ModuleGraphFuzzTest, __Cr_tuple_39ed7<ModuleGraphSpec>>;

pub type FixtureDriverImpl_72ec_vtable =
    internal_FixtureDriverImpl_vtable_fcd1f<ModuleGraphFuzzTest, __Cr_tuple_39ed7<ModuleGraphSpec>>;

pub static FixtureDriverImpl_72ec_VTABLE: rt::Const<(rt::VTable<FixtureDriverImpl_72ec_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImpl_72ec_vtable {
            destroy: FixtureDriverImpl_72ec::internal_dtor_554c0,
            delete: |p0| unsafe {
                FixtureDriverImpl_72ec::internal_dtor_554c0(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunFuzzTest: FixtureDriverImpl_72ec::internal_RunFuzzTest_AnyInvocable_fn_95cba,
            RunFuzzTestIteration: FixtureDriverImpl_72ec::internal_RunFuzzTestIteration_AnyInvocable_fn_f8fb9,
            Test: |p0, p1| unsafe {
                FixtureDriver_1281::internal_Test_MoveOnlyAny_ref_const_bd718(p0 as *const FixtureDriver_1281, p1)
            },
            GetSeeds: |p0, p1| unsafe {
                TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::internal_GetSeeds_const_f9c35(
                    p0,
                    p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                )
            },
            GetDomains: |p0, p1| unsafe {
                TypedFixtureDriver::<__Cr_tuple_39ed7<ModuleGraphSpec>>::internal_GetDomains_const_0e3e3(
                    p0,
                    p1 as *const TypedFixtureDriver<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                )
            },
            GetSeedsFromSeedProvider: |p0, p1| unsafe {
                FixtureDriver_1281::internal_GetSeedsFromSeedProvider_const_2600d(p0, p1 as *const FixtureDriver_1281)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl FixtureDriverImpl_72ec {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_ModuleGraphSpec(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<__Cr_tuple_39ed7<ModuleGraphSpec>>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriver_1281::ctor_Domain_tuple_ModuleGraphSpec(this as *mut FixtureDriver_1281, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_72ec_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_554c0(this: *mut Self) {
        FixtureDriver_1281::internal_dtor_0ae76(this as *mut FixtureDriver_1281);
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_95cba(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_ModuleGraphFuzzTest::op_assign_unique_ptr_ModuleGraphFuzzTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_ModuleGraphFuzzTest_0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649;
        GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649;
        GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDown(this_2);
        unique_ptr_ModuleGraphFuzzTest::__Cr_op_assign_mutrtcvoid_90d37(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_f8fb9(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_636c_VTABLE: rt::Const<(
    rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    internal_FixtureDriverImpl_vtable_fcd1f::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741> {
                        destroy: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_7741,
                        >::internal_dtor_e4160,
                        delete: |p0| unsafe {
                            internal_FixtureDriverImpl_8bc2b::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>::internal_dtor_e4160(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_7741,
                        >::internal_RunFuzzTest_AnyInvocable_fn_698a1,
                        RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_7741,
                        >::internal_RunFuzzTestIteration_AnyInvocable_fn_1d7f9,
                        Test: |p0, p1| unsafe {
                            internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>::internal_Test_MoveOnlyAny_ref_const_b93e4(p0 as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>, p1)
                        },
                        GetSeeds: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_WasmOpcode_7741>::internal_GetSeeds_const_21e36(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_7741>,
                            )
                        },
                        GetDomains: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_WasmOpcode_7741>::internal_GetDomains_const_daaa3(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_7741>,
                            )
                        },
                        GetSeedsFromSeedProvider: |p0, p1| unsafe {
                            internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>::internal_GetSeedsFromSeedProvider_const_00ff8(p0, p1 as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>)
                        },
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

impl internal_FixtureDriverImpl_8bc2b<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741> {
    #[inline]
    pub unsafe fn ctor_Domain_e303(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_WasmOpcode_7741>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>::ctor_Domain_e303(
            this as *mut internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_636c_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_e4160(this: *mut Self) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>::internal_dtor_af09b(
            this as *mut internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_7741>,
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_698a1(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign_unique_ptr_SimdCrossCompilerDeterminismTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_2443()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_SimdCrossCompilerDeterminismTest::__Cr_op_assign_mutrtcvoid_18813(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_1d7f9(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_281c_VTABLE: rt::Const<(
    rt::VTable<
        internal_FixtureDriverImpl_vtable_fcd1f<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_FixtureDriverImpl_vtable_fcd1f::<
        Float32CrossCompilerDeterminismTest,
        tuple_WasmOpcode_Float32_Float32,
    > {
        destroy: internal_FixtureDriverImpl_8bc2b::<
            Float32CrossCompilerDeterminismTest,
            tuple_WasmOpcode_Float32_Float32,
        >::internal_dtor_1efe2,
        delete: |p0| unsafe {
            internal_FixtureDriverImpl_8bc2b::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>::internal_dtor_1efe2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<
            Float32CrossCompilerDeterminismTest,
            tuple_WasmOpcode_Float32_Float32,
        >::internal_RunFuzzTest_AnyInvocable_fn_9fad5,
        RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<
            Float32CrossCompilerDeterminismTest,
            tuple_WasmOpcode_Float32_Float32,
        >::internal_RunFuzzTestIteration_AnyInvocable_fn_c0c25,
        Test: |p0, p1| unsafe {
            internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>::internal_Test_MoveOnlyAny_ref_const_afc3a(p0 as *const internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>, p1)
        },
        GetSeeds: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::internal_GetSeeds_const_09d4d(
                p0,
                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_Float32_Float32>,
            )
        },
        GetDomains: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple_WasmOpcode_Float32_Float32>::internal_GetDomains_const_271c7(
                p0,
                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_Float32_Float32>,
            )
        },
        GetSeedsFromSeedProvider: |p0, p1| unsafe {
            internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>::internal_GetSeedsFromSeedProvider_const_aa637(p0, p1 as *const internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>)
        },
        _of: std::marker::PhantomData,
    },
},));

impl internal_FixtureDriverImpl_8bc2b<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32> {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_WasmOpcode_Float32_Float32(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_WasmOpcode_Float32_Float32>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_Float32(this as *mut internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_281c_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_1efe2(this: *mut Self) {
        internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>::internal_dtor_13ad7(this as *mut internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>);
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_9fad5(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_aab0::op_assign_unique_ptr_aab0_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_bcb0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_aab0::__Cr_op_assign_mutrtcvoid_72b34(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_c0c25(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_94cb_VTABLE: rt::Const<(
    rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            internal_FixtureDriverImpl_vtable_fcd1f::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32> {
                destroy: internal_FixtureDriverImpl_8bc2b::<
                    Float32CrossCompilerDeterminismTest,
                    tuple_WasmOpcode_Float32,
                >::internal_dtor_c7e6e,
                delete: |p0| unsafe {
                    internal_FixtureDriverImpl_8bc2b::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>::internal_dtor_c7e6e(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<
                    Float32CrossCompilerDeterminismTest,
                    tuple_WasmOpcode_Float32,
                >::internal_RunFuzzTest_AnyInvocable_fn_9eb5a,
                RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<
                    Float32CrossCompilerDeterminismTest,
                    tuple_WasmOpcode_Float32,
                >::internal_RunFuzzTestIteration_AnyInvocable_fn_ed3e4,
                Test: |p0, p1| unsafe {
                    internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>::internal_Test_MoveOnlyAny_ref_const_cb26a(p0 as *const internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>, p1)
                },
                GetSeeds: |p0, p1| unsafe {
                    TypedFixtureDriver::<tuple_WasmOpcode_Float32>::internal_GetSeeds_const_c5b6c(
                        p0,
                        p1 as *const TypedFixtureDriver<tuple_WasmOpcode_Float32>,
                    )
                },
                GetDomains: |p0, p1| unsafe {
                    TypedFixtureDriver::<tuple_WasmOpcode_Float32>::internal_GetDomains_const_01e3a(
                        p0,
                        p1 as *const TypedFixtureDriver<tuple_WasmOpcode_Float32>,
                    )
                },
                GetSeedsFromSeedProvider: |p0, p1| unsafe {
                    internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>::internal_GetSeedsFromSeedProvider_const_125df(p0, p1 as *const internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>)
                },
                _of: std::marker::PhantomData,
            },
    },
));

impl internal_FixtureDriverImpl_8bc2b<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32> {
    #[inline]
    pub unsafe fn ctor_Domain_tuple_WasmOpcode_Float32(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_WasmOpcode_Float32>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>::ctor_Domain_tuple_WasmOpcode_Float32(this as *mut internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_94cb_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_c7e6e(this: *mut Self) {
        internal_FixtureDriver_24c93::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>::internal_dtor_d81e1(this as *mut internal_FixtureDriver_24c93<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>);
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_9eb5a(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_aab0::op_assign_unique_ptr_aab0_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_bcb0()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_aab0::__Cr_op_assign_mutrtcvoid_72b34(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_ed3e4(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_5dd9_VTABLE: rt::Const<(
    rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    internal_FixtureDriverImpl_vtable_fcd1f::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a> {
                        destroy: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_ca5a,
                        >::internal_dtor_73a3e,
                        delete: |p0| unsafe {
                            internal_FixtureDriverImpl_8bc2b::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::internal_dtor_73a3e(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_ca5a,
                        >::internal_RunFuzzTest_AnyInvocable_fn_554ad,
                        RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_ca5a,
                        >::internal_RunFuzzTestIteration_AnyInvocable_fn_b0809,
                        Test: |p0, p1| unsafe {
                            internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::internal_Test_MoveOnlyAny_ref_const_7fedb(p0 as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>, p1)
                        },
                        GetSeeds: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::internal_GetSeeds_const_1537c(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_ca5a>,
                            )
                        },
                        GetDomains: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_WasmOpcode_ca5a>::internal_GetDomains_const_25533(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_ca5a>,
                            )
                        },
                        GetSeedsFromSeedProvider: |p0, p1| unsafe {
                            internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::internal_GetSeedsFromSeedProvider_const_b3e18(p0, p1 as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>)
                        },
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

impl internal_FixtureDriverImpl_8bc2b<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a> {
    #[inline]
    pub unsafe fn ctor_Domain_5b9d(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_WasmOpcode_ca5a>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::ctor_Domain_5b9d(
            this as *mut internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_5dd9_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_73a3e(this: *mut Self) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::internal_dtor_7e7a2(
            this as *mut internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>,
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_554ad(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign_unique_ptr_SimdCrossCompilerDeterminismTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_2443()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_SimdCrossCompilerDeterminismTest::__Cr_op_assign_mutrtcvoid_18813(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_b0809(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_9880_VTABLE: rt::Const<(
    rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    internal_FixtureDriverImpl_vtable_fcd1f::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c> {
                        destroy: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_913c,
                        >::internal_dtor_a4659,
                        delete: |p0| unsafe {
                            internal_FixtureDriverImpl_8bc2b::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::internal_dtor_a4659(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_913c,
                        >::internal_RunFuzzTest_AnyInvocable_fn_4ae25,
                        RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_913c,
                        >::internal_RunFuzzTestIteration_AnyInvocable_fn_2d990,
                        Test: |p0, p1| unsafe {
                            internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::internal_Test_MoveOnlyAny_ref_const_532ec(p0 as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>, p1)
                        },
                        GetSeeds: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_WasmOpcode_913c>::internal_GetSeeds_const_4ec01(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_913c>,
                            )
                        },
                        GetDomains: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_WasmOpcode_913c>::internal_GetDomains_const_60a6d(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_913c>,
                            )
                        },
                        GetSeedsFromSeedProvider: |p0, p1| unsafe {
                            internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::internal_GetSeedsFromSeedProvider_const_81c45(p0, p1 as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>)
                        },
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

impl internal_FixtureDriverImpl_8bc2b<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c> {
    #[inline]
    pub unsafe fn ctor_Domain_e5c6(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_WasmOpcode_913c>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::ctor_Domain_e5c6(
            this as *mut internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_9880_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_a4659(this: *mut Self) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::internal_dtor_e1243(
            this as *mut internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>,
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_4ae25(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign_unique_ptr_SimdCrossCompilerDeterminismTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_2443()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_SimdCrossCompilerDeterminismTest::__Cr_op_assign_mutrtcvoid_18813(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_2d990(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}

pub static FixtureDriverImpl_4abb_VTABLE: rt::Const<(
    rt::VTable<internal_FixtureDriverImpl_vtable_fcd1f<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    internal_FixtureDriverImpl_vtable_fcd1f::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df> {
                        destroy: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_25df,
                        >::internal_dtor_b2a6d,
                        delete: |p0| unsafe {
                            internal_FixtureDriverImpl_8bc2b::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::internal_dtor_b2a6d(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        RunFuzzTest: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_25df,
                        >::internal_RunFuzzTest_AnyInvocable_fn_6db1f,
                        RunFuzzTestIteration: internal_FixtureDriverImpl_8bc2b::<
                            SimdCrossCompilerDeterminismTest,
                            tuple_WasmOpcode_25df,
                        >::internal_RunFuzzTestIteration_AnyInvocable_fn_1115a,
                        Test: |p0, p1| unsafe {
                            internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::internal_Test_MoveOnlyAny_ref_const_76077(p0 as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>, p1)
                        },
                        GetSeeds: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_WasmOpcode_25df>::internal_GetSeeds_const_a53f2(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_25df>,
                            )
                        },
                        GetDomains: |p0, p1| unsafe {
                            TypedFixtureDriver::<tuple_WasmOpcode_25df>::internal_GetDomains_const_f2477(
                                p0,
                                p1 as *const TypedFixtureDriver<tuple_WasmOpcode_25df>,
                            )
                        },
                        GetSeedsFromSeedProvider: |p0, p1| unsafe {
                            internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::internal_GetSeedsFromSeedProvider_const_af0ed(p0, p1 as *const internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>)
                        },
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

impl internal_FixtureDriverImpl_8bc2b<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df> {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_WasmOpcode_25df>,
        p3: *mut vector_CopyableAny,
        p4: *const *mut rt::c_void,
    ) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::ctor(
            this as *mut internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FixtureDriverImpl_4abb_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_dtor_b2a6d(this: *mut Self) {
        internal_FixtureDriver_24c93::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::internal_dtor_ab50f(
            this as *mut internal_FixtureDriver_24c93<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>,
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTest_AnyInvocable_fn_6db1f(this: *mut Self, run_test: *mut AnyInvocable<Impl_fn>) {
        unique_ptr_SimdCrossCompilerDeterminismTest::op_assign_unique_ptr_SimdCrossCompilerDeterminismTest_ref(
            &raw mut (*this).base.fixture_,
            &mut rt::scoped(make_unique_2443()).0,
        );
        let this_1 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::SetUp(this_1);
        Impl_fn::call(run_test as *mut Impl_fn);
        let this_2 = (*this).base.fixture_.op_arrow() as *mut GoogleTestFixtureAdapter_14c1;
        GoogleTestFixtureAdapter_14c1::TearDown(this_2);
        unique_ptr_SimdCrossCompilerDeterminismTest::__Cr_op_assign_mutrtcvoid_18813(
            &raw mut (*this).base.fixture_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFuzzTestIteration_AnyInvocable_fn_1115a(
        this: *mut Self,
        run_iteration: *mut AnyInvocable<Impl_fn>,
    ) {
        Impl_fn::call(run_iteration as *mut Impl_fn);
    }
}
