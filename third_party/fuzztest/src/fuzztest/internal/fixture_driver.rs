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
use crate::imports::construct_with_file_and_failure_msg;
use crate::lib::memory;
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::internal::any_invocable::Impl;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    ConstructWithFn, ConstructWithMember, Delete, allocator, default_delete, eq_unique_ptr, make_unique_2,
    make_unique_3, unique_ptr,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::tuple::{
    GetBlock, GetBlock_2, TupleI32I32U8, TupleI32I32U8Allocator, TupleSimd128ArraySimd128,
    TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, apply_2,
    apply_3, apply_6, apply_move_10, apply_test_closure, tuple, tuple_1_3, tuple_4,
};
use crate::lib::type_traits::{CallWith12Ops, CallWith2Ops_2, CallWith3Ops, CallWith4Args, CallWithAlt};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::template_utils::Get;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::{SimplifiedLoweringFuzzTest, SimplifiedLoweringTest};
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleWasmOpcode, apply_i32_tuple, apply_module_graph_spec, apply_wasm_opcode_tuple,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTest, RegExpTwoByteTest};
use crate::test_::unittests::test_utils::{TestWithContext, TestWithNativeContext, TestWithPlatform, TestWithZone};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzBinopOp, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, TypeCanonicalizerTest};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::GoogleTestFixtureAdapter;
use crate::third_party::fuzztest::src::fuzztest::internal::any::{AnyBase, CopyableAny, MoveOnlyAny, TypeId};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplFloat32, AggregateOfImplI32, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplI32Set, AggregateOfImplI32Vector, AggregateOfImplModule,
    AggregateOfImplModuleGraphSpec, AggregateOfImplSimd128DomainFuzzBinopOp,
    AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplU16, AggregateOfImplU8Domain,
    AggregateOfImplU8SequenceContainerOfImplBool, AggregateOfImplU8SequenceContainerOfImplI32,
    AggregateOfImplWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, UntypedDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;

/// The interface for test fixtures with setup and teardown methods that need to
/// be explicitly called by the testing framework.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureWithExplicitSetUp {
    pub vptr: *const rt::Table,
}

impl FixtureWithExplicitSetUp {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(FIXTURE_WITH_EXPLICIT_SET_UP_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureWithExplicitSetUpVtable {
    pub destroy: unsafe fn(*mut FixtureWithExplicitSetUp),
    pub delete: unsafe fn(*mut FixtureWithExplicitSetUp),
    pub set_up: unsafe fn(*mut FixtureWithExplicitSetUp),
    pub tear_down: unsafe fn(*mut FixtureWithExplicitSetUp),
}

pub static FIXTURE_WITH_EXPLICIT_SET_UP_VTABLE: rt::Const<(rt::VTable<FixtureWithExplicitSetUpVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureWithExplicitSetUpVtable {
            destroy: FixtureWithExplicitSetUp::destroy,
            delete: |p0| unsafe {
                FixtureWithExplicitSetUp::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| rt::pure_virtual(),
            tear_down: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerFuzzTestFixture {
    pub base: FixtureWithExplicitSetUp,
}

impl PerFuzzTestFixture {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FixtureWithExplicitSetUp::new() };
        this.base.vptr = rt::table!(PER_FUZZ_TEST_FIXTURE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FixtureWithExplicitSetUp::destroy(this as *mut FixtureWithExplicitSetUp); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerFuzzTestFixtureVtable {
    pub destroy: unsafe fn(*mut PerFuzzTestFixture),
    pub delete: unsafe fn(*mut PerFuzzTestFixture),
    pub set_up: unsafe fn(*mut PerFuzzTestFixture),
    pub tear_down: unsafe fn(*mut PerFuzzTestFixture),
}

pub static PER_FUZZ_TEST_FIXTURE_VTABLE: rt::Const<(rt::VTable<PerFuzzTestFixtureVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: PerFuzzTestFixture::destroy,
            delete: |p0| unsafe {
                PerFuzzTestFixture::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| rt::pure_virtual(),
            tear_down: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFixtureDriver {
    pub vptr: *const rt::Table,
}

impl UntypedFixtureDriver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(UNTYPED_FIXTURE_DRIVER_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const UntypedFixtureDriverVtable)).delete)(this) }

    #[inline(always)]
    pub unsafe fn dyn_run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        ((**(this as *const *const UntypedFixtureDriverVtable)).run_fuzz_test)(this, run_test)
    }

    #[inline(always)]
    pub unsafe fn dyn_run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        ((**(this as *const *const UntypedFixtureDriverVtable)).run_fuzz_test_iteration)(this, run_iteration)
    }

    /// We take by rvalue ref to allow moving from it if necessary, but we want to
    /// delay destroying the value until after instrumentation is turned off in the
    /// caller.
    #[inline(always)]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        ((**(this as *const *const UntypedFixtureDriverVtable)).test)(this, args_untyped)
    }

    #[inline(always)]
    pub unsafe fn get_seeds(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        ((**(this as *const *const UntypedFixtureDriverVtable)).get_seeds)(ret, this)
    }

    #[inline(always)]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        ((**(this as *const *const UntypedFixtureDriverVtable)).get_domains)(ret, this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFixtureDriverVtable {
    pub destroy: unsafe fn(*mut UntypedFixtureDriver),
    pub delete: unsafe fn(*mut UntypedFixtureDriver),
    pub run_fuzz_test: unsafe fn(*mut UntypedFixtureDriver, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration: unsafe fn(*mut UntypedFixtureDriver, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const UntypedFixtureDriver, *mut MoveOnlyAny),
    pub get_seeds: unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const UntypedFixtureDriver),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const UntypedFixtureDriver),
}

pub static UNTYPED_FIXTURE_DRIVER_VTABLE: rt::Const<(rt::VTable<UntypedFixtureDriverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UntypedFixtureDriverVtable {
            destroy: |p0| rt::pure_virtual(),
            delete: |p0| rt::pure_virtual(),
            run_fuzz_test: UntypedFixtureDriver::run_fuzz_test,
            run_fuzz_test_iteration: UntypedFixtureDriver::run_fuzz_test_iteration,
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: |p0, p1| rt::pure_virtual(),
            get_domains: |p0, p1| rt::pure_virtual(),
        },
    },));

rt::forward!(UntypedFixtureDriver as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Typed subinterface with functionality that depends on knowing `ValueType`.
/// `SeedProvider` is the type of the function returning dynamically initialized
/// seeds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver<ValueType> {
    pub base: UntypedFixtureDriver,
    pub domain: Domain<ValueType>,
    pub seeds: vector<CopyableAny, allocator<CopyableAny>>,
    pub seed_provider: *const *mut rt::c_void,
    pub _of: std::marker::PhantomData<ValueType>,
}

impl TypedFixtureDriver<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_BOOL_I32_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleI32I32U8Allocator>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleI32I32U8Allocator>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_BOOL_I32_VTABLE);
        Domain::<TupleI32I32U8Allocator>::construct_copy::<
            unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef),
            unsafe fn(
                *mut TupleI32I32U8Allocator,
                *const TypedDomainConcept<TupleI32I32U8Allocator>,
                *const CopyableAny,
            ),
            AggregateOfImplU8SequenceContainerOfImplBool,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleI32I32U8Allocator>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleI32I32U8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_U8_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleI32I32U8>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleI32I32U8>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_U8_VTABLE);
        Domain::<TupleI32I32U8>::construct_copy::<
            unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
            unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
            AggregateOfImplU8SequenceContainerOfImplI32,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleI32I32U8>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<tuple_1_3> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I32_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<tuple_1_3>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<tuple_1_3>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I32_VTABLE);
        Domain::<tuple_1_3>::construct_copy::<
            unsafe fn(*mut TypedDomainConcept<tuple_1_3>, BitGenRef) -> tuple_1_3,
            unsafe fn(*const TypedDomainConcept<tuple_1_3>, *const CopyableAny) -> tuple_1_3,
            AggregateOfImplI32,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_3>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<tuple_1_3>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleSimd128ArraySimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_BOOL_SIMD128_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleSimd128ArraySimd128>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleSimd128ArraySimd128>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_BOOL_SIMD128_VTABLE);
        Domain::<TupleSimd128ArraySimd128>::construct_copy::<
            unsafe fn(*mut TypedDomainConcept<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128,
            unsafe fn(
                *const TypedDomainConcept<TupleSimd128ArraySimd128>,
                *const CopyableAny,
            ) -> TupleSimd128ArraySimd128,
            AggregateOfImplI32InRangeImplSimd128,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleSimd128ArraySimd128>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleI32Set> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I32_LESS_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleI32Set>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleI32Set>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I32_LESS_VTABLE);
        Domain::<TupleI32Set>::construct_copy::<
            unsafe fn(*mut TupleI32Set, *mut TypedDomainConcept<TupleI32Set>, BitGenRef),
            unsafe fn(*mut TupleI32Set, *const TypedDomainConcept<TupleI32Set>, *const CopyableAny),
            AggregateOfImplI32Set,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleI32Set>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I8_CHAR_TRAITS_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleStringBasicStringString>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleStringBasicStringString>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I8_CHAR_TRAITS_VTABLE);
        Domain::<TupleStringBasicStringString>::construct_copy::<
            unsafe fn(
                *mut TupleStringBasicStringString,
                *mut TypedDomainConcept<TupleStringBasicStringString>,
                BitGenRef,
            ),
            unsafe fn(
                *mut TupleStringBasicStringString,
                *const TypedDomainConcept<TupleStringBasicStringString>,
                *const CopyableAny,
            ),
            AggregateOfImplStringStringSequenceContainerOfImpl,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>>(
            ret, this,
        )
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleStringBasicStringString>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleStringBasicStringFlagsU8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I8_U8_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleStringBasicStringFlagsU8>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleStringBasicStringFlagsU8>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I8_U8_VTABLE);
        Domain::<TupleStringBasicStringFlagsU8>::construct_copy::<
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
            AggregateOfImplU8Domain,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleStringBasicStringFlagsU8>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleStringBasicStringFlagsU16> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I8_U16_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleStringBasicStringFlagsU16>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleStringBasicStringFlagsU16>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I8_U16_VTABLE);
        Domain::<TupleStringBasicStringFlagsU16>::construct_copy::<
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
            AggregateOfImplU16,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleStringBasicStringFlagsU16>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleStringBasicStringI8>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleStringBasicStringI8>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_VTABLE);
        Domain::<TupleStringBasicStringI8>::construct_copy_2(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds_string(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds_from_seed_provider(ret, this);
        let _seeds = rt::guard(ret);
        vector::<CopyableAny, allocator<CopyableAny>>::reserve_2(
            ret,
            vector::<CopyableAny, allocator<CopyableAny>>::size(ret).wrapping_add(vector::<
                CopyableAny,
                allocator<CopyableAny>,
            >::size(
                &raw const (*this).seeds
            )),
        );
        vector::<CopyableAny, allocator<CopyableAny>>::insert_copy_with_last_wrap_iter_ptr_2(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(vector::<CopyableAny, allocator<CopyableAny>>::end_mut(ret)),
            vector::<CopyableAny, allocator<CopyableAny>>::begin(&raw const (*this).seeds),
            vector::<CopyableAny, allocator<CopyableAny>>::end(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleStringBasicStringI8>(&raw const (*this).domain);
    }

    #[inline(always)]
    pub unsafe fn get_seeds_from_seed_provider(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        ((**(this as *const *const TypedFixtureDriverVtable<TupleStringBasicStringI8>)).get_seeds_from_seed_provider)(
            ret, this,
        )
    }
}

impl TypedFixtureDriver<TupleI32VectorI32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I32_ALLOCATOR_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleI32VectorI32>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleI32VectorI32>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_I32_ALLOCATOR_VTABLE);
        Domain::<TupleI32VectorI32>::construct_copy::<
            unsafe fn(*mut TupleI32VectorI32, *mut TypedDomainConcept<TupleI32VectorI32>, BitGenRef),
            unsafe fn(*mut TupleI32VectorI32, *const TypedDomainConcept<TupleI32VectorI32>, *const CopyableAny),
            AggregateOfImplI32Vector,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverFnI32>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleI32VectorI32>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleModule> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_MODULE_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleModule>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleModule>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_MODULE_VTABLE);
        Domain::<TupleModule>::construct_copy::<
            unsafe fn(*mut TupleModule, *mut TypedDomainConcept<TupleModule>, BitGenRef),
            unsafe fn(*mut TupleModule, *const TypedDomainConcept<TupleModule>, *const CopyableAny),
            AggregateOfImplModule,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<TypeCanonicalizerTest, TupleModule>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleModule>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleModuleGraphSpec> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleModuleGraphSpec>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleModuleGraphSpec>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE);
        Domain::<TupleModuleGraphSpec>::construct_copy::<
            unsafe fn(*mut TupleModuleGraphSpec, *mut TypedDomainConcept<TupleModuleGraphSpec>, BitGenRef),
            unsafe fn(*mut TupleModuleGraphSpec, *const TypedDomainConcept<TupleModuleGraphSpec>, *const CopyableAny),
            AggregateOfImplModuleGraphSpec,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleModuleGraphSpec>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeBoolSimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_BOOL_WASM_OPCODE_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleWasmOpcodeBoolSimd128>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleWasmOpcodeBoolSimd128>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_BOOL_WASM_OPCODE_VTABLE);
        Domain::<TupleWasmOpcodeBoolSimd128>::construct_copy::<
            unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128,
            unsafe fn(
                *const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeBoolSimd128,
            AggregateOfImplI32InRangeImplWasmOpcode,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleWasmOpcodeBoolSimd128>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_FLOAT32_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<tuple<WasmOpcode, Float32, Float32>>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<tuple<WasmOpcode, Float32, Float32>>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_FLOAT32_VTABLE);
        Domain::<tuple<WasmOpcode, Float32, Float32>>::construct_copy::<
            unsafe fn(
                *mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
                BitGenRef,
            ) -> tuple<WasmOpcode, Float32, Float32>,
            unsafe fn(
                *const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
                *const CopyableAny,
            ) -> tuple<WasmOpcode, Float32, Float32>,
            AggregateOfImplFloat32,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMemberWasmOpcode>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<tuple<WasmOpcode, Float32, Float32>>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleWasmOpcode> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleWasmOpcode>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleWasmOpcode>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_VTABLE);
        Domain::<TupleWasmOpcode>::construct_copy::<
            unsafe fn(*mut TypedDomainConcept<TupleWasmOpcode>, BitGenRef) -> TupleWasmOpcode,
            unsafe fn(*const TypedDomainConcept<TupleWasmOpcode>, *const CopyableAny) -> TupleWasmOpcode,
            AggregateOfImplWasmOpcode,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>>(ret, this)
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleWasmOpcode>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE);
        Domain::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct_copy::<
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
            AggregateOfImplSimd128DomainFuzzBinopOp,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>(
            ret, this,
        )
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_SIMD128_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleWasmOpcodeSimd128Simd128>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleWasmOpcodeSimd128Simd128>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_SIMD128_VTABLE);
        Domain::<TupleWasmOpcodeSimd128Simd128>::construct_copy::<
            unsafe fn(
                *mut TypedDomainConcept<TupleWasmOpcodeSimd128Simd128>,
                BitGenRef,
            ) -> TupleWasmOpcodeSimd128Simd128,
            unsafe fn(
                *const TypedDomainConcept<TupleWasmOpcodeSimd128Simd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeSimd128Simd128,
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>(
            ret, this,
        )
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleWasmOpcodeSimd128Simd128>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_2_VTABLE);
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleWasmOpcodeWasmOpcodeSimd128>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_2_VTABLE);
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::construct_copy::<
            unsafe fn(
                *mut TypedDomainConcept<TupleWasmOpcodeWasmOpcodeSimd128>,
                BitGenRef,
            ) -> TupleWasmOpcodeWasmOpcodeSimd128,
            unsafe fn(
                *const TypedDomainConcept<TupleWasmOpcodeWasmOpcodeSimd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeWasmOpcodeSimd128,
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    pub unsafe fn get_seeds_by_pointer(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Self::get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>(
            ret, this,
        )
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleWasmOpcodeWasmOpcodeSimd128>(&raw const (*this).domain);
    }
}

impl<ValueType: Copy> TypedFixtureDriver<ValueType> {
    #[inline]
    pub unsafe fn get_seeds<T: Copy>(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self)
    where
        T: GetSeedsFromSeedProvider,
    {
        <T as GetSeedsFromSeedProvider>::get_seeds_from_seed_provider(ret, this as *const T);
        let _seeds = rt::guard(ret);
        vector::<CopyableAny, allocator<CopyableAny>>::reserve_2(
            ret,
            vector::<CopyableAny, allocator<CopyableAny>>::size(ret).wrapping_add(vector::<
                CopyableAny,
                allocator<CopyableAny>,
            >::size(
                &raw const (*this).seeds
            )),
        );
        vector::<CopyableAny, allocator<CopyableAny>>::insert_copy_with_last_wrap_iter_ptr_2(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(vector::<CopyableAny, allocator<CopyableAny>>::end_mut(ret)),
            vector::<CopyableAny, allocator<CopyableAny>>::begin(&raw const (*this).seeds),
            vector::<CopyableAny, allocator<CopyableAny>>::end(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriverVtable<ValueType> {
    pub destroy: unsafe fn(*mut TypedFixtureDriver<ValueType>),
    pub delete: unsafe fn(*mut TypedFixtureDriver<ValueType>),
    pub run_fuzz_test: unsafe fn(*mut TypedFixtureDriver<ValueType>, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration: unsafe fn(*mut TypedFixtureDriver<ValueType>, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const TypedFixtureDriver<ValueType>, *mut MoveOnlyAny),
    pub get_seeds: unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const TypedFixtureDriver<ValueType>),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver<ValueType>),
    pub get_seeds_from_seed_provider:
        unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const TypedFixtureDriver<ValueType>),
    pub _of: std::marker::PhantomData<ValueType>,
}

pub static TYPED_FIXTURE_DRIVER_BOOL_I32_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleI32I32U8Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleI32I32U8Allocator> {
        destroy: TypedFixtureDriver::<TupleI32I32U8Allocator>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleI32I32U8Allocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleI32I32U8Allocator>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleI32I32U8Allocator>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_U8_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtable<TupleI32I32U8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverVtable::<TupleI32I32U8> {
            destroy: TypedFixtureDriver::<TupleI32I32U8>::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriver::<TupleI32I32U8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriver::<TupleI32I32U8>::get_seeds_by_pointer,
            get_domains: TypedFixtureDriver::<TupleI32I32U8>::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_I32_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtable<tuple_1_3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverVtable::<tuple_1_3> {
            destroy: TypedFixtureDriver::<tuple_1_3>::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriver::<tuple_1_3>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriver::<tuple_1_3>::get_seeds_by_pointer,
            get_domains: TypedFixtureDriver::<tuple_1_3>::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_BOOL_SIMD128_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleSimd128ArraySimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleSimd128ArraySimd128> {
        destroy: TypedFixtureDriver::<TupleSimd128ArraySimd128>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleSimd128ArraySimd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I32_LESS_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtable<TupleI32Set>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverVtable::<TupleI32Set> {
            destroy: TypedFixtureDriver::<TupleI32Set>::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriver::<TupleI32Set>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriver::<TupleI32Set>::get_seeds_by_pointer,
            get_domains: TypedFixtureDriver::<TupleI32Set>::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_I8_CHAR_TRAITS_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleStringBasicStringString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleStringBasicStringString> {
        destroy: TypedFixtureDriver::<TupleStringBasicStringString>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringString>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleStringBasicStringString>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleStringBasicStringString>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I8_U8_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleStringBasicStringFlagsU8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleStringBasicStringFlagsU8> {
        destroy: TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I8_U16_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleStringBasicStringFlagsU16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleStringBasicStringFlagsU16> {
        destroy: TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleStringBasicStringI8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleStringBasicStringI8> {
        destroy: TypedFixtureDriver::<TupleStringBasicStringI8>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringI8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleStringBasicStringI8>::get_seeds_string,
        get_domains: TypedFixtureDriver::<TupleStringBasicStringI8>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I32_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleI32VectorI32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleI32VectorI32> {
        destroy: TypedFixtureDriver::<TupleI32VectorI32>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleI32VectorI32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleI32VectorI32>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleI32VectorI32>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_MODULE_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtable<TupleModule>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverVtable::<TupleModule> {
            destroy: TypedFixtureDriver::<TupleModule>::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriver::<TupleModule>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriver::<TupleModule>::get_seeds_by_pointer,
            get_domains: TypedFixtureDriver::<TupleModule>::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleModuleGraphSpec>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleModuleGraphSpec> {
        destroy: TypedFixtureDriver::<TupleModuleGraphSpec>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleModuleGraphSpec>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleModuleGraphSpec>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleModuleGraphSpec>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_BOOL_WASM_OPCODE_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleWasmOpcodeBoolSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleWasmOpcodeBoolSimd128> {
        destroy: TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_WASM_OPCODE_FLOAT32_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<tuple<WasmOpcode, Float32, Float32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<tuple<WasmOpcode, Float32, Float32>> {
        destroy: TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_WASM_OPCODE_VTABLE: rt::Const<
    (rt::VTable<TypedFixtureDriverVtable<TupleWasmOpcode>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleWasmOpcode> {
        destroy: TypedFixtureDriver::<TupleWasmOpcode>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleWasmOpcode>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleWasmOpcode>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleWasmOpcode>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
        destroy: TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_SIMD128_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleWasmOpcodeSimd128Simd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleWasmOpcodeSimd128Simd128> {
        destroy: TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_WASM_OPCODE_2_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleWasmOpcodeWasmOpcodeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleWasmOpcodeWasmOpcodeSimd128> {
        destroy: TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_seeds_by_pointer,
        get_domains: TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub trait GetSeedsFromSeedProvider: Sized {
    unsafe fn get_seeds_from_seed_provider(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self);
}

pub unsafe fn force_vector_for_string_view<Src: Copy>(src: *mut Src) -> *mut Src {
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
pub struct FixtureDriverMember<Fixture, T> {
    pub base: TypedFixtureDriver<T>,
    /// The fixture managed by the fixture driver.
    pub fixture: unique_ptr<Fixture, default_delete<Fixture>>,
    pub target_function: rt::MemberFn,
    pub _of: std::marker::PhantomData<T>,
}

impl FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_BOOL_VTABLE);
        unique_ptr::<ModuleGenerationTest, default_delete<ModuleGenerationTest>>::destroy::<(), (), ()>(
            &raw mut (*this).fixture,
        );
        TypedFixtureDriver::<TupleI32I32U8Allocator>::destroy(this as *mut TypedFixtureDriver<TupleI32I32U8Allocator>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleI32I32U8Allocator>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleI32I32U8Allocator>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleI32I32U8Allocator>::construct_copy::<
                unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef),
                unsafe fn(
                    *mut TupleI32I32U8Allocator,
                    *const TypedDomainConcept<TupleI32I32U8Allocator>,
                    *const CopyableAny,
                ),
                AggregateOfImplU8SequenceContainerOfImplBool,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleI32I32U8Allocator>::construct(
                this as *mut TypedFixtureDriver<TupleI32I32U8Allocator>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_BOOL_VTABLE);
        (*this).fixture = unique_ptr::<ModuleGenerationTest, default_delete<ModuleGenerationTest>>::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) { Self::test(this, args_untyped) }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_U8_VTABLE);
        unique_ptr::<ModuleGenerationTest, default_delete<ModuleGenerationTest>>::destroy::<(), (), ()>(
            &raw mut (*this).fixture,
        );
        TypedFixtureDriver::<TupleI32I32U8>::destroy(this as *mut TypedFixtureDriver<TupleI32I32U8>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleI32I32U8>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleI32I32U8>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleI32I32U8>::construct_copy::<
                unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
                unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
                AggregateOfImplU8SequenceContainerOfImplI32,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleI32I32U8>::construct(
                this as *mut TypedFixtureDriver<TupleI32I32U8>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_U8_VTABLE);
        (*this).fixture = unique_ptr::<ModuleGenerationTest, default_delete<ModuleGenerationTest>>::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) { Self::test(this, args_untyped) }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_3> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE);
        unique_ptr::<SimplifiedLoweringFuzzTest, default_delete<SimplifiedLoweringFuzzTest>>::destroy::<(), (), ()>(
            &raw mut (*this).fixture,
        );
        TypedFixtureDriver::<tuple_1_3>::destroy(this as *mut TypedFixtureDriver<tuple_1_3>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple_1_3>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<tuple_1_3>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<tuple_1_3>::construct_copy::<
                unsafe fn(*mut TypedDomainConcept<tuple_1_3>, BitGenRef) -> tuple_1_3,
                unsafe fn(*const TypedDomainConcept<tuple_1_3>, *const CopyableAny) -> tuple_1_3,
                AggregateOfImplI32,
            >(t.p(), domain);
            TypedFixtureDriver::<tuple_1_3>::construct(
                this as *mut TypedFixtureDriver<tuple_1_3>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE);
        (*this).fixture = unique_ptr::<SimplifiedLoweringFuzzTest, default_delete<SimplifiedLoweringFuzzTest>>::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<SimplifiedLoweringFuzzTest, default_delete<SimplifiedLoweringFuzzTest>>(
                (*this).fixture,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<82>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?\0"),
                ));
            }
        }
        apply_i32_tuple(
            &mut FixtureDriverTestClosure::<SimplifiedLoweringFuzzTest, tuple_1_3> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as_mut::<tuple_1_3>(args_untyped as *mut AnyBase),
        );
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_4_VTABLE);
        unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::destroy::<
            (),
            (),
            (),
        >(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleSimd128ArraySimd128>::destroy(
            this as *mut TypedFixtureDriver<TupleSimd128ArraySimd128>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleSimd128ArraySimd128>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleSimd128ArraySimd128>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleSimd128ArraySimd128>::construct_copy::<
                unsafe fn(*mut TypedDomainConcept<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128,
                unsafe fn(
                    *const TypedDomainConcept<TupleSimd128ArraySimd128>,
                    *const CopyableAny,
                ) -> TupleSimd128ArraySimd128,
                AggregateOfImplI32InRangeImplSimd128,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleSimd128ArraySimd128>::construct(
                this as *mut TypedFixtureDriver<TupleSimd128ArraySimd128>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_4_VTABLE);
        (*this).fixture =
            unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) { Self::test(this, args_untyped) }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SAFEPOINT_TABLE_FUZZ_TEST_VTABLE);
        unique_ptr::<SafepointTableFuzzTest, default_delete<SafepointTableFuzzTest>>::destroy::<(), (), ()>(
            &raw mut (*this).fixture,
        );
        TypedFixtureDriver::<TupleI32Set>::destroy(this as *mut TypedFixtureDriver<TupleI32Set>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleI32Set>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleI32Set>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleI32Set>::construct_copy::<
                unsafe fn(*mut TupleI32Set, *mut TypedDomainConcept<TupleI32Set>, BitGenRef),
                unsafe fn(*mut TupleI32Set, *const TypedDomainConcept<TupleI32Set>, *const CopyableAny),
                AggregateOfImplI32Set,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleI32Set>::construct(
                this as *mut TypedFixtureDriver<TupleI32Set>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SAFEPOINT_TABLE_FUZZ_TEST_VTABLE);
        (*this).fixture = unique_ptr::<SafepointTableFuzzTest, default_delete<SafepointTableFuzzTest>>::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        Self::test_2::<SetI32Allocator, SetI32Allocator>(this, args_untyped)
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_REGEXP_ONE_BYTE_TEST_VTABLE);
        unique_ptr::<RegExpOneByteTest, default_delete<RegExpOneByteTest>>::destroy::<(), (), ()>(
            &raw mut (*this).fixture,
        );
        TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::destroy(
            this as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU8>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleStringBasicStringFlagsU8>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleStringBasicStringFlagsU8>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleStringBasicStringFlagsU8>::construct_copy::<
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
                AggregateOfImplU8Domain,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::construct(
                this as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU8>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_REGEXP_ONE_BYTE_TEST_VTABLE);
        (*this).fixture = unique_ptr::<RegExpOneByteTest, default_delete<RegExpOneByteTest>>::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) { Self::test(this, args_untyped) }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_REGEXP_TWO_BYTE_TEST_VTABLE);
        unique_ptr::<RegExpTwoByteTest, default_delete<RegExpTwoByteTest>>::destroy::<(), (), ()>(
            &raw mut (*this).fixture,
        );
        TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::destroy(
            this as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU16>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleStringBasicStringFlagsU16>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleStringBasicStringFlagsU16>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleStringBasicStringFlagsU16>::construct_copy::<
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
                AggregateOfImplU16,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::construct(
                this as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU16>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_REGEXP_TWO_BYTE_TEST_VTABLE);
        (*this).fixture = unique_ptr::<RegExpTwoByteTest, default_delete<RegExpTwoByteTest>>::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) { Self::test(this, args_untyped) }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<JSONTest, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_JSON_TEST_VTABLE);
        unique_ptr::<JSONTest, default_delete<JSONTest>>::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleStringBasicStringI8>::destroy(
            this as *mut TypedFixtureDriver<TupleStringBasicStringI8>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleStringBasicStringI8>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleStringBasicStringI8>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleStringBasicStringI8>::construct_copy_2(t.p(), domain);
            TypedFixtureDriver::<TupleStringBasicStringI8>::construct(
                this as *mut TypedFixtureDriver<TupleStringBasicStringI8>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_JSON_TEST_VTABLE);
        (*this).fixture = unique_ptr::<JSONTest, default_delete<JSONTest>>::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        Self::test_3::<string>(this, args_untyped)
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<TypeCanonicalizerTest, TupleModule> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_TYPE_CANONICALIZER_TEST_VTABLE);
        unique_ptr::<TypeCanonicalizerTest, default_delete<TypeCanonicalizerTest>>::destroy::<(), (), ()>(
            &raw mut (*this).fixture,
        );
        TypedFixtureDriver::<TupleModule>::destroy(this as *mut TypedFixtureDriver<TupleModule>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleModule>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleModule>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleModule>::construct_copy::<
                unsafe fn(*mut TupleModule, *mut TypedDomainConcept<TupleModule>, BitGenRef),
                unsafe fn(*mut TupleModule, *const TypedDomainConcept<TupleModule>, *const CopyableAny),
                AggregateOfImplModule,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleModule>::construct(
                this as *mut TypedFixtureDriver<TupleModule>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_TYPE_CANONICALIZER_TEST_VTABLE);
        (*this).fixture = unique_ptr::<TypeCanonicalizerTest, default_delete<TypeCanonicalizerTest>>::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        Self::test_3::<vector<Module, allocator<Module>>>(this, args_untyped)
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GRAPH_FUZZ_TEST_VTABLE);
        unique_ptr::<ModuleGraphFuzzTest, default_delete<ModuleGraphFuzzTest>>::destroy::<(), (), ()>(
            &raw mut (*this).fixture,
        );
        TypedFixtureDriver::<TupleModuleGraphSpec>::destroy(this as *mut TypedFixtureDriver<TupleModuleGraphSpec>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleModuleGraphSpec>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleModuleGraphSpec>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleModuleGraphSpec>::construct_copy::<
                unsafe fn(*mut TupleModuleGraphSpec, *mut TypedDomainConcept<TupleModuleGraphSpec>, BitGenRef),
                unsafe fn(
                    *mut TupleModuleGraphSpec,
                    *const TypedDomainConcept<TupleModuleGraphSpec>,
                    *const CopyableAny,
                ),
                AggregateOfImplModuleGraphSpec,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleModuleGraphSpec>::construct(
                this as *mut TypedFixtureDriver<TupleModuleGraphSpec>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GRAPH_FUZZ_TEST_VTABLE);
        (*this).fixture = unique_ptr::<ModuleGraphFuzzTest, default_delete<ModuleGraphFuzzTest>>::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<ModuleGraphFuzzTest, default_delete<ModuleGraphFuzzTest>>(
                (*this).fixture,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<82>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?\0"),
                ));
            }
        }
        apply_module_graph_spec(
            &mut FixtureDriverTestClosure::<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as_mut::<TupleModuleGraphSpec>(args_untyped as *mut AnyBase),
        );
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_3_VTABLE);
        unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::destroy::<
            (),
            (),
            (),
        >(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::destroy(
            this as *mut TypedFixtureDriver<TupleWasmOpcodeBoolSimd128>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleWasmOpcodeBoolSimd128>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleWasmOpcodeBoolSimd128>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleWasmOpcodeBoolSimd128>::construct_copy::<
                unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128,
                unsafe fn(
                    *const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>,
                    *const CopyableAny,
                ) -> TupleWasmOpcodeBoolSimd128,
                AggregateOfImplI32InRangeImplWasmOpcode,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::construct(
                this as *mut TypedFixtureDriver<TupleWasmOpcodeBoolSimd128>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_3_VTABLE);
        (*this).fixture =
            unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) { Self::test(this, args_untyped) }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

pub type FixtureDriverMemberWasmOpcode =
    FixtureDriverMember<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

impl FixtureDriverMemberWasmOpcode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            rt::table!(FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_FLOAT32_VTABLE);
        unique_ptr::<Float32CrossCompilerDeterminismTest, default_delete<Float32CrossCompilerDeterminismTest>>::destroy::<
            (),
            (),
            (),
        >(&raw mut (*this).fixture);
        TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::destroy(
            this as *mut TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple<WasmOpcode, Float32, Float32>>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<tuple<WasmOpcode, Float32, Float32>>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<tuple<WasmOpcode, Float32, Float32>>::construct_copy::<
                unsafe fn(
                    *mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
                    BitGenRef,
                ) -> tuple<WasmOpcode, Float32, Float32>,
                unsafe fn(
                    *const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>,
                    *const CopyableAny,
                ) -> tuple<WasmOpcode, Float32, Float32>,
                AggregateOfImplFloat32,
            >(t.p(), domain);
            TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::construct(
                this as *mut TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr =
            rt::table!(FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_FLOAT32_VTABLE);
        (*this).fixture = unique_ptr::<
            Float32CrossCompilerDeterminismTest,
            default_delete<Float32CrossCompilerDeterminismTest>,
        >::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) { Self::test(this, args_untyped) }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE);
        unique_ptr::<Float32CrossCompilerDeterminismTest, default_delete<Float32CrossCompilerDeterminismTest>>::destroy::<
            (),
            (),
            (),
        >(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleWasmOpcode>::destroy(this as *mut TypedFixtureDriver<TupleWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleWasmOpcode>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleWasmOpcode>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleWasmOpcode>::construct_copy::<
                unsafe fn(*mut TypedDomainConcept<TupleWasmOpcode>, BitGenRef) -> TupleWasmOpcode,
                unsafe fn(*const TypedDomainConcept<TupleWasmOpcode>, *const CopyableAny) -> TupleWasmOpcode,
                AggregateOfImplWasmOpcode,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleWasmOpcode>::construct(
                this as *mut TypedFixtureDriver<TupleWasmOpcode>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE);
        (*this).fixture = unique_ptr::<
            Float32CrossCompilerDeterminismTest,
            default_delete<Float32CrossCompilerDeterminismTest>,
        >::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        Self::test_2::<WasmOpcode, Float32>(this, args_untyped)
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_FUZZ_BINOP_OP_VTABLE);
        unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::destroy::<
            (),
            (),
            (),
        >(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(
            this as *mut TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct_copy::<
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
                AggregateOfImplSimd128DomainFuzzBinopOp,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct(
                this as *mut TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr =
            rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_FUZZ_BINOP_OP_VTABLE);
        (*this).fixture =
            unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::new();
        (*this).target_function = target_function;
    }

    pub unsafe fn test_by_pointer(this: *const Self, args_untyped: *mut MoveOnlyAny) { Self::test(this, args_untyped) }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_U8_VTABLE);
        unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::destroy::<
            (),
            (),
            (),
        >(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::destroy(
            this as *mut TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleWasmOpcodeSimd128Simd128>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleWasmOpcodeSimd128Simd128>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleWasmOpcodeSimd128Simd128>::construct_copy::<
                unsafe fn(
                    *mut TypedDomainConcept<TupleWasmOpcodeSimd128Simd128>,
                    BitGenRef,
                ) -> TupleWasmOpcodeSimd128Simd128,
                unsafe fn(
                    *const TypedDomainConcept<TupleWasmOpcodeSimd128Simd128>,
                    *const CopyableAny,
                ) -> TupleWasmOpcodeSimd128Simd128,
                AggregateOfImplWasmOpcodeElementOfImplSimd128,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::construct(
                this as *mut TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_U8_VTABLE);
        (*this).fixture =
            unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>(
                (*this).fixture,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<82>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?\0"),
                ));
            }
        }
        apply_move_10::<
            FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
            *mut TupleWasmOpcodeSimd128Simd128,
        >(
            &mut FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as_mut::<TupleWasmOpcodeSimd128Simd128>(args_untyped as *mut AnyBase),
        );
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_I32_VTABLE);
        unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::destroy::<
            (),
            (),
            (),
        >(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy(
            this as *mut TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleWasmOpcodeWasmOpcodeSimd128>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleWasmOpcodeWasmOpcodeSimd128>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::construct_copy::<
                unsafe fn(
                    *mut TypedDomainConcept<TupleWasmOpcodeWasmOpcodeSimd128>,
                    BitGenRef,
                ) -> TupleWasmOpcodeWasmOpcodeSimd128,
                unsafe fn(
                    *const TypedDomainConcept<TupleWasmOpcodeWasmOpcodeSimd128>,
                    *const CopyableAny,
                ) -> TupleWasmOpcodeWasmOpcodeSimd128,
                AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::construct(
                this as *mut TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_I32_VTABLE);
        (*this).fixture =
            unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>(
                (*this).fixture,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<82>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?\0"),
                ));
            }
        }
        apply_wasm_opcode_tuple(
            &mut FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as_mut::<TupleWasmOpcodeWasmOpcodeSimd128>(args_untyped as *mut AnyBase),
        );
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy, W: Copy> FixtureDriverMember<Fixture, tuple_4<T, U, V, W>> {
    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny)
    where
        FixtureDriverTestClosure<Fixture, tuple_4<T, U, V, W>>: CallWith4Args<*mut T, *mut U, *mut V, *mut W>,
        *mut tuple_4<T, U, V, W>: Get<*mut T, 0, T, U, V, W, 0>
            + Get<*mut U, 1, T, U, V, W, 0>
            + Get<*mut V, 2, T, U, V, W, 0>
            + Get<*mut W, 3, T, U, V, W, 0>,
        tuple_4<T, U, V, W>: TypeId,
    {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<Fixture, default_delete<Fixture>>((*this).fixture, std::ptr::null_mut::<rt::c_void>())
            {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<82>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?\0"),
                ));
            }
        }
        apply_3::<
            *mut FixtureDriverTestClosure<Fixture, tuple_4<T, U, V, W>>,
            *mut tuple_4<T, U, V, W>,
            FixtureDriverTestClosure<Fixture, tuple_4<T, U, V, W>>,
            *mut tuple_4<T, U, V, W>,
        >(
            &mut FixtureDriverTestClosure::<Fixture, tuple_4<T, U, V, W>> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as_mut::<tuple_4<T, U, V, W>>(args_untyped as *mut AnyBase),
        );
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy> FixtureDriverMember<Fixture, tuple<T, U, V>> {
    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny)
    where
        FixtureDriverTestClosure<Fixture, tuple<T, U, V>>: CallWith3Ops<*mut T, *mut U, *mut V, 0, 0, 0, 0, 0, 0, 0, 0>,
        tuple<T, U, V>: TypeId,
    {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<Fixture, default_delete<Fixture>>((*this).fixture, std::ptr::null_mut::<rt::c_void>())
            {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<82>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?\0"),
                ));
            }
        }
        apply_6::<
            *mut FixtureDriverTestClosure<Fixture, tuple<T, U, V>>,
            *mut tuple<T, U, V>,
            FixtureDriverTestClosure<Fixture, tuple<T, U, V>>,
            *mut tuple<T, U, V>,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            &mut FixtureDriverTestClosure::<Fixture, tuple<T, U, V>> { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as_mut::<tuple<T, U, V>>(args_untyped as *mut AnyBase),
        );
    }
}

impl<Fixture: Copy, T: Copy> FixtureDriverMember<Fixture, T> {
    #[inline]
    pub unsafe fn test_2<U: Copy, V: Copy>(this: *const Self, args_untyped: *mut MoveOnlyAny)
    where
        FixtureDriverTestClosure<Fixture, T>: CallWith2Ops_2<*mut U, *mut V, *mut U, *mut V, 0, 0, 0, 0, 0, 0, ()>,
        *mut T: GetBlock<U, V> + GetBlock_2<V, U>,
        T: TypeId,
    {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<Fixture, default_delete<Fixture>>((*this).fixture, std::ptr::null_mut::<rt::c_void>())
            {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<82>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?\0"),
                ));
            }
        }
        apply_2::<
            *mut FixtureDriverTestClosure<Fixture, T>,
            *mut T,
            FixtureDriverTestClosure<Fixture, T>,
            *mut T,
            0,
            0,
            0,
            0,
            0,
            0,
            U,
            V,
            *mut U,
            *mut V,
        >(
            &mut FixtureDriverTestClosure::<Fixture, T> { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as_mut::<T>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn test_3<U: Copy>(this: *const Self, args_untyped: *mut MoveOnlyAny)
    where
        *mut T: map_impl::Get<U>,
        T: TypeId,
    {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<Fixture, default_delete<Fixture>>((*this).fixture, std::ptr::null_mut::<rt::c_void>())
            {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                    263,
                    c"fixture_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<82>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?\0"),
                ));
            }
        }
        apply_test_closure::<FixtureDriverTestClosure<Fixture, T>, T, U>(
            &mut FixtureDriverTestClosure::<Fixture, T> { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as_mut::<T>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        if (*TypedFixtureDriver::<T>::seed_provider(this as *const TypedFixtureDriver<T>)).is_null() {
            *ret = vector::<CopyableAny, allocator<CopyableAny>>::new();
            return;
        }
        *ret = vector::<CopyableAny, allocator<CopyableAny>>::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverTestClosure<Fixture, T> {
    pub this_: *const FixtureDriverMember<Fixture, T>,
    pub _of: std::marker::PhantomData<T>,
}

impl FixtureDriverTestClosure<ModuleGenerationTest, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut vector<u8, allocator<u8>>,
        args_4: *mut bool,
    ) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_).target_function.get::<unsafe fn(
            *mut ModuleGenerationTest,
            i32,
            i32,
            *const vector<u8, allocator<u8>>,
            bool,
        ), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<i32>(args),
            *force_vector_for_string_view::<i32>(args_2),
            force_vector_for_string_view::<vector<u8, allocator<u8>>>(args_3),
            *force_vector_for_string_view::<bool>(args_4),
        );
    }
}

impl FixtureDriverTestClosure<ModuleGenerationTest, TupleI32I32U8> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut i32, args_2: *mut i32, args_3: *mut vector<u8, allocator<u8>>) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_).target_function.get::<unsafe fn(
            *mut ModuleGenerationTest,
            i32,
            i32,
            *const vector<u8, allocator<u8>>,
        ), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<i32>(args),
            *force_vector_for_string_view::<i32>(args_2),
            force_vector_for_string_view::<vector<u8, allocator<u8>>>(args_3),
        );
    }
}

impl FixtureDriverTestClosure<SimplifiedLoweringFuzzTest, tuple_1_3> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut i32) {
        let object = (*(*this).this_).fixture.get() as *mut SimplifiedLoweringTest;
        (*(*this).this_).target_function.get::<unsafe fn(*mut SimplifiedLoweringTest, i32), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<i32>(args),
        );
    }
}

impl<T: Copy, U: Copy> FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, tuple_4<T, U, i32, bool>> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut T, args_2: *mut U, args_3: *mut i32, args_4: *mut bool) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_)
            .target_function
            .get::<unsafe fn(*mut SimdCrossCompilerDeterminismTest, T, U, i32, bool), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<T>(args),
            *force_vector_for_string_view::<U>(args_2),
            *force_vector_for_string_view::<i32>(args_3),
            *force_vector_for_string_view::<bool>(args_4),
        );
    }
}

impl FixtureDriverTestClosure<SafepointTableFuzzTest, TupleI32Set> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut SetI32Allocator, args_2: *mut SetI32Allocator) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_).target_function.get::<unsafe fn(
            *mut SafepointTableFuzzTest,
            *const SetI32Allocator,
            *const SetI32Allocator,
        ), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            force_vector_for_string_view::<SetI32Allocator>(args),
            force_vector_for_string_view::<SetI32Allocator>(args_2),
        );
    }
}

impl<Fixture: Copy, T: Copy>
    FixtureDriverTestClosure<Fixture, tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: *mut string,
        args_2: *mut Flags<i32, i32, i32>,
        args_3: *mut vector<T, allocator<T>>,
    ) {
        let object = (*(*this).this_).fixture.get() as *mut RegExpTest<T>;
        (*(*this).this_).target_function.get::<unsafe fn(
            *mut RegExpTest<T>,
            *const string,
            *const Flags<i32, i32, i32>,
            *const vector<T, allocator<T>>,
        ), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            force_vector_for_string_view::<string>(args),
            force_vector_for_string_view::<Flags<i32, i32, i32>>(args_2),
            force_vector_for_string_view::<vector<T, allocator<T>>>(args_3),
        );
    }
}

impl<Fixture: Copy, T: Copy> FixtureDriverTestClosure<Fixture, T> {
    #[inline]
    pub unsafe fn call_2<U: Copy>(this: *const Self, args: *mut U) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_).target_function.get::<unsafe fn(*mut Fixture, *const U), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            force_vector_for_string_view::<U>(args),
        );
    }
}

impl FixtureDriverTestClosure<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut ModuleGraphSpec) {
        let object = (*(*this).this_).fixture.get() as *mut ModuleGraphTest;
        (*(*this).this_).target_function.get::<unsafe fn(*mut ModuleGraphTest, *const ModuleGraphSpec), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            force_vector_for_string_view::<ModuleGraphSpec>(args),
        );
    }
}

impl FixtureDriverTestClosureFloat32 {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut WasmOpcode, args_2: *mut Float32, args_3: *mut Float32) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_)
            .target_function
            .get::<unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32, u32), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<WasmOpcode>(args),
            rt::same_bytes(*force_vector_for_string_view::<Float32>(args_2)),
            rt::same_bytes(*force_vector_for_string_view::<Float32>(args_3)),
        );
    }
}

impl FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut WasmOpcode, args_2: *mut Float32) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_)
            .target_function
            .get::<unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<WasmOpcode>(args),
            rt::same_bytes(*force_vector_for_string_view::<Float32>(args_2)),
        );
    }
}

impl FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut WasmOpcode,
        args_3: *mut Simd128,
        args_4: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    ) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_).target_function.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            WasmOpcode,
            WasmOpcode,
            Simd128,
            *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
        ), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<WasmOpcode>(args),
            *force_vector_for_string_view::<WasmOpcode>(args_2),
            *force_vector_for_string_view::<Simd128>(args_3),
            &mut rt::scoped(vector::<FuzzBinopOp, allocator<FuzzBinopOp>>::new_move(force_vector_for_string_view::<
                vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
            >(args_4)))
            .0,
        );
    }
}

impl FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut WasmOpcode,
        args_3: *mut WasmOpcode,
        args_4: *mut array<Simd128, 4>,
        args_5: *mut array<u8, 16>,
        args_6: *mut array<u8, 16>,
        args_7: *mut array<u8, 16>,
        args_8: *mut array<u8, 16>,
        args_9: *mut array<u8, 16>,
        args_10: *mut array<u8, 16>,
        args_11: *mut i32,
        args_12: *mut bool,
    ) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_).target_function.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            WasmOpcode,
            WasmOpcode,
            WasmOpcode,
            array<Simd128, 4>,
            array<u8, 16>,
            array<u8, 16>,
            array<u8, 16>,
            array<u8, 16>,
            array<u8, 16>,
            array<u8, 16>,
            i32,
            bool,
        ), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<WasmOpcode>(args),
            *force_vector_for_string_view::<WasmOpcode>(args_2),
            *force_vector_for_string_view::<WasmOpcode>(args_3),
            *force_vector_for_string_view::<array<Simd128, 4>>(args_4),
            *force_vector_for_string_view::<array<u8, 16>>(args_5),
            *force_vector_for_string_view::<array<u8, 16>>(args_6),
            *force_vector_for_string_view::<array<u8, 16>>(args_7),
            *force_vector_for_string_view::<array<u8, 16>>(args_8),
            *force_vector_for_string_view::<array<u8, 16>>(args_9),
            *force_vector_for_string_view::<array<u8, 16>>(args_10),
            *force_vector_for_string_view::<i32>(args_11),
            *force_vector_for_string_view::<bool>(args_12),
        );
    }
}

impl FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut WasmOpcode,
        args_3: *mut WasmOpcode,
        args_4: *mut WasmOpcode,
        args_5: *mut array<Simd128, 2>,
        args_6: *mut i32,
        args_7: *mut u8,
        args_8: *mut i32,
        args_9: *mut bool,
    ) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_).target_function.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            WasmOpcode,
            WasmOpcode,
            WasmOpcode,
            WasmOpcode,
            array<Simd128, 2>,
            i32,
            u8,
            i32,
            bool,
        ), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<WasmOpcode>(args),
            *force_vector_for_string_view::<WasmOpcode>(args_2),
            *force_vector_for_string_view::<WasmOpcode>(args_3),
            *force_vector_for_string_view::<WasmOpcode>(args_4),
            *force_vector_for_string_view::<array<Simd128, 2>>(args_5),
            *force_vector_for_string_view::<i32>(args_6),
            *force_vector_for_string_view::<u8>(args_7),
            *force_vector_for_string_view::<i32>(args_8),
            *force_vector_for_string_view::<bool>(args_9),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverMemberVtable<Fixture, T> {
    pub destroy: unsafe fn(*mut FixtureDriverMember<Fixture, T>),
    pub delete: unsafe fn(*mut FixtureDriverMember<Fixture, T>),
    pub run_fuzz_test: unsafe fn(*mut FixtureDriverMember<Fixture, T>, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration: unsafe fn(*mut FixtureDriverMember<Fixture, T>, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const FixtureDriverMember<Fixture, T>, *mut MoveOnlyAny),
    pub get_seeds: unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const FixtureDriverMember<Fixture, T>),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const FixtureDriverMember<Fixture, T>),
    pub get_seeds_from_seed_provider:
        unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const FixtureDriverMember<Fixture, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub static FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_BOOL_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<ModuleGenerationTest, TupleI32I32U8Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverMemberVtable::<ModuleGenerationTest, TupleI32I32U8Allocator> {
        destroy: FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::destroy,
        delete: |p0| unsafe {
            FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::test_by_pointer,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32I32U8Allocator>::get_seeds::<
                FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>,
            >(p0, p1 as *const TypedFixtureDriver<TupleI32I32U8Allocator>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32I32U8Allocator>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleI32I32U8Allocator>,
            )
        },
        get_seeds_from_seed_provider:
            FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::get_seeds_from_seed_provider_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<ModuleGenerationTest, TupleI32I32U8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverMemberVtable::<ModuleGenerationTest, TupleI32I32U8> {
        destroy: FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8>::destroy,
        delete: |p0| unsafe {
            FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8>::test_by_pointer,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32I32U8>::get_seeds::<FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>>(
                p0,
                p1 as *const TypedFixtureDriver<TupleI32I32U8>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32I32U8>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleI32I32U8>)
        },
        get_seeds_from_seed_provider:
            FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8>::get_seeds_from_seed_provider_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimplifiedLoweringFuzzTest, tuple_1_3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverMemberVtable::<SimplifiedLoweringFuzzTest, tuple_1_3> {
        destroy: FixtureDriverMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::destroy,
        delete: |p0| unsafe {
            FixtureDriverMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple_1_3>::get_seeds::<FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_3>>(
                p0,
                p1 as *const TypedFixtureDriver<tuple_1_3>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple_1_3>::get_domains(p0, p1 as *const TypedFixtureDriver<tuple_1_3>)
        },
        get_seeds_from_seed_provider:
            FixtureDriverMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::get_seeds_from_seed_provider_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_4_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        FixtureDriverMemberVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
            destroy: FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::destroy,
            delete: |p0| unsafe {
                FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::test_by_pointer,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_seeds::<
                    FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>,
                >(p0, p1 as *const TypedFixtureDriver<TupleSimd128ArraySimd128>)
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_domains(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleSimd128ArraySimd128>,
                )
            },
            get_seeds_from_seed_provider: FixtureDriverMember::<
                SimdCrossCompilerDeterminismTest,
                TupleSimd128ArraySimd128,
            >::get_seeds_from_seed_provider_by_pointer,
            _of: std::marker::PhantomData,
        },
},));

pub static FIXTURE_DRIVER_MEMBER_SAFEPOINT_TABLE_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SafepointTableFuzzTest, TupleI32Set>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverMemberVtable::<SafepointTableFuzzTest, TupleI32Set> {
        destroy: FixtureDriverMember::<SafepointTableFuzzTest, TupleI32Set>::destroy,
        delete: |p0| unsafe {
            FixtureDriverMember::<SafepointTableFuzzTest, TupleI32Set>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverMember::<SafepointTableFuzzTest, TupleI32Set>::test_by_pointer,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32Set>::get_seeds::<FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>>(
                p0,
                p1 as *const TypedFixtureDriver<TupleI32Set>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32Set>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleI32Set>)
        },
        get_seeds_from_seed_provider:
            FixtureDriverMember::<SafepointTableFuzzTest, TupleI32Set>::get_seeds_from_seed_provider_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_REGEXP_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<RegExpOneByteTest, TupleStringBasicStringFlagsU8>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    FixtureDriverMemberVtable::<RegExpOneByteTest, TupleStringBasicStringFlagsU8> {
                        destroy: FixtureDriverMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::destroy,
                        delete: |p0| unsafe {
                            FixtureDriverMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::destroy(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        run_fuzz_test: |p0, p1| unsafe {
                            UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1)
                        },
                        run_fuzz_test_iteration: |p0, p1| unsafe {
                            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
                        },
                        test: FixtureDriverMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::test_by_pointer,
                        get_seeds: |p0, p1| unsafe {
                            TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::get_seeds::<
                                FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>,
                            >(
                                p0, p1 as *const TypedFixtureDriver<TupleStringBasicStringFlagsU8>
                            )
                        },
                        get_domains: |p0, p1| unsafe {
                            TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::get_domains(
                                p0,
                                p1 as *const TypedFixtureDriver<TupleStringBasicStringFlagsU8>,
                            )
                        },
                        get_seeds_from_seed_provider: FixtureDriverMember::<
                            RegExpOneByteTest,
                            TupleStringBasicStringFlagsU8,
                        >::get_seeds_from_seed_provider_by_pointer,
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

pub static FIXTURE_DRIVER_MEMBER_REGEXP_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                FixtureDriverMemberVtable::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> {
                    destroy: FixtureDriverMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::destroy,
                    delete: |p0| unsafe {
                        FixtureDriverMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::destroy(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    run_fuzz_test: |p0, p1| unsafe {
                        UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1)
                    },
                    run_fuzz_test_iteration: |p0, p1| unsafe {
                        UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
                    },
                    test: FixtureDriverMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::test_by_pointer,
                    get_seeds: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::get_seeds::<
                            FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>,
                        >(p0, p1 as *const TypedFixtureDriver<TupleStringBasicStringFlagsU16>)
                    },
                    get_domains: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::get_domains(
                            p0,
                            p1 as *const TypedFixtureDriver<TupleStringBasicStringFlagsU16>,
                        )
                    },
                    get_seeds_from_seed_provider: FixtureDriverMember::<
                        RegExpTwoByteTest,
                        TupleStringBasicStringFlagsU16,
                    >::get_seeds_from_seed_provider_by_pointer,
                    _of: std::marker::PhantomData,
                },
        },
    ));

pub static FIXTURE_DRIVER_MEMBER_JSON_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<JSONTest, TupleStringBasicStringI8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverMemberVtable::<JSONTest, TupleStringBasicStringI8> {
        destroy: FixtureDriverMember::<JSONTest, TupleStringBasicStringI8>::destroy,
        delete: |p0| unsafe {
            FixtureDriverMember::<JSONTest, TupleStringBasicStringI8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverMember::<JSONTest, TupleStringBasicStringI8>::test_by_pointer,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringI8>::get_seeds_string(
                p0,
                p1 as *const TypedFixtureDriver<TupleStringBasicStringI8>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringI8>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleStringBasicStringI8>,
            )
        },
        get_seeds_from_seed_provider:
            FixtureDriverMember::<JSONTest, TupleStringBasicStringI8>::get_seeds_from_seed_provider_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_TYPE_CANONICALIZER_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<TypeCanonicalizerTest, TupleModule>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverMemberVtable::<TypeCanonicalizerTest, TupleModule> {
        destroy: FixtureDriverMember::<TypeCanonicalizerTest, TupleModule>::destroy,
        delete: |p0| unsafe {
            FixtureDriverMember::<TypeCanonicalizerTest, TupleModule>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverMember::<TypeCanonicalizerTest, TupleModule>::test_by_pointer,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleModule>::get_seeds::<FixtureDriverMember<TypeCanonicalizerTest, TupleModule>>(
                p0,
                p1 as *const TypedFixtureDriver<TupleModule>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleModule>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleModule>)
        },
        get_seeds_from_seed_provider:
            FixtureDriverMember::<TypeCanonicalizerTest, TupleModule>::get_seeds_from_seed_provider_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_MODULE_GRAPH_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<ModuleGraphFuzzTest, TupleModuleGraphSpec>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverMemberVtable::<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
        destroy: FixtureDriverMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::destroy,
        delete: |p0| unsafe {
            FixtureDriverMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleModuleGraphSpec>::get_seeds::<
                FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>,
            >(p0, p1 as *const TypedFixtureDriver<TupleModuleGraphSpec>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleModuleGraphSpec>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleModuleGraphSpec>,
            )
        },
        get_seeds_from_seed_provider:
            FixtureDriverMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::get_seeds_from_seed_provider_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_3_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        FixtureDriverMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
            destroy: FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::destroy,
            delete: |p0| unsafe {
                FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::test_by_pointer,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::get_seeds::<
                    FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>,
                >(p0, p1 as *const TypedFixtureDriver<TupleWasmOpcodeBoolSimd128>)
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::get_domains(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleWasmOpcodeBoolSimd128>,
                )
            },
            get_seeds_from_seed_provider: FixtureDriverMember::<
                SimdCrossCompilerDeterminismTest,
                TupleWasmOpcodeBoolSimd128,
            >::get_seeds_from_seed_provider_by_pointer,
            _of: std::marker::PhantomData,
        },
},));

pub type FixtureDriverVtableMember =
    FixtureDriverMemberVtable<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

pub static FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_FLOAT32_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableMember>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableMember {
        destroy: FixtureDriverMemberWasmOpcode::destroy,
        delete: |p0| unsafe {
            FixtureDriverMemberWasmOpcode::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverMemberWasmOpcode::test_by_pointer,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::get_seeds::<FixtureDriverMemberWasmOpcode>(
                p0,
                p1 as *const TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>>,
            )
        },
        get_seeds_from_seed_provider: FixtureDriverMemberWasmOpcode::get_seeds_from_seed_provider_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                FixtureDriverMemberVtable::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
                    destroy: FixtureDriverMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::destroy,
                    delete: |p0| unsafe {
                        FixtureDriverMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::destroy(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    run_fuzz_test: |p0, p1| unsafe {
                        UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1)
                    },
                    run_fuzz_test_iteration: |p0, p1| unsafe {
                        UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
                    },
                    test: FixtureDriverMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::test_by_pointer,
                    get_seeds: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleWasmOpcode>::get_seeds::<
                            FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>,
                        >(p0, p1 as *const TypedFixtureDriver<TupleWasmOpcode>)
                    },
                    get_domains: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleWasmOpcode>::get_domains(
                            p0,
                            p1 as *const TypedFixtureDriver<TupleWasmOpcode>,
                        )
                    },
                    get_seeds_from_seed_provider: FixtureDriverMember::<
                        Float32CrossCompilerDeterminismTest,
                        TupleWasmOpcode,
                    >::get_seeds_from_seed_provider_by_pointer,
                    _of: std::marker::PhantomData,
                },
        },
    ));

pub static FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_FUZZ_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    FixtureDriverMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
                        destroy: FixtureDriverMember::<
                            SimdCrossCompilerDeterminismTest,
                            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                        >::destroy,
                        delete: |p0| unsafe {
                            FixtureDriverMember::<
                                SimdCrossCompilerDeterminismTest,
                                TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                            >::destroy(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        run_fuzz_test: |p0, p1| unsafe {
                            UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1)
                        },
                        run_fuzz_test_iteration: |p0, p1| unsafe {
                            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
                        },
                        test: FixtureDriverMember::<
                            SimdCrossCompilerDeterminismTest,
                            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                        >::test_by_pointer,
                        get_seeds: |p0, p1| unsafe {
                            TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_seeds::<
                                FixtureDriverMember<
                                    SimdCrossCompilerDeterminismTest,
                                    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                                >,
                            >(
                                p0, p1 as *const TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>
                            )
                        },
                        get_domains: |p0, p1| unsafe {
                            TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_domains(
                                p0,
                                p1 as *const TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                            )
                        },
                        get_seeds_from_seed_provider: FixtureDriverMember::<
                            SimdCrossCompilerDeterminismTest,
                            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                        >::get_seeds_from_seed_provider_by_pointer,
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

pub static FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
        destroy: FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::destroy,
        delete: |p0| unsafe {
            FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_seeds::<
                FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
            >(p0, p1 as *const TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
            )
        },
        get_seeds_from_seed_provider: FixtureDriverMember::<
            SimdCrossCompilerDeterminismTest,
            TupleWasmOpcodeSimd128Simd128,
        >::get_seeds_from_seed_provider_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
        destroy: FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::destroy,
        delete: |p0| unsafe {
            FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_seeds::<
                FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
            >(p0, p1 as *const TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
            )
        },
        get_seeds_from_seed_provider: FixtureDriverMember::<
            SimdCrossCompilerDeterminismTest,
            TupleWasmOpcodeWasmOpcodeSimd128,
        >::get_seeds_from_seed_provider_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverTestClosureFloat32 =
    FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

rt::forward!(FixtureDriverTestClosure<ModuleGenerationTest, TupleI32I32U8Allocator> as CallWith4Args<*mut i32, *mut i32, *mut vector<u8, allocator<u8>>, *mut bool>: call(this: *const Self, args: *mut i32, args_2: *mut i32, args_3: *mut vector<u8, allocator<u8>>, args_4: *mut bool) = FixtureDriverTestClosure::<ModuleGenerationTest, TupleI32I32U8Allocator>::call);
rt::forward!(FixtureDriverTestClosure<ModuleGenerationTest, TupleI32I32U8> as CallWith3Ops<*mut i32, *mut i32, *mut vector<u8, allocator<u8>>, 0, 0, 0, 0, 0, 0, 0, 0>: call(this: *const Self, args: *mut i32, args_2: *mut i32, args_3: *mut vector<u8, allocator<u8>>) = FixtureDriverTestClosure::<ModuleGenerationTest, TupleI32I32U8>::call);

impl<T: Copy, U: Copy> CallWith4Args<*mut T, *mut U, *mut i32, *mut bool>
    for FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, tuple_4<T, U, i32, bool>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut T, args_2: *mut U, args_3: *mut i32, args_4: *mut bool) {
        FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, tuple_4<T, U, i32, bool>>::call(
            this, args, args_2, args_3, args_4,
        )
    }
}

rt::forward!(FixtureDriverTestClosure<SafepointTableFuzzTest, TupleI32Set> as CallWith2Ops_2<*mut SetI32Allocator, *mut SetI32Allocator, *mut SetI32Allocator, *mut SetI32Allocator, 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, args: *mut SetI32Allocator, args_2: *mut SetI32Allocator) = FixtureDriverTestClosure::<SafepointTableFuzzTest, TupleI32Set>::call);

impl<T: Copy, Fixture: Copy>
    CallWith3Ops<*mut string, *mut Flags<i32, i32, i32>, *mut vector<T, allocator<T>>, 0, 0, 0, 0, 0, 0, 0, 0>
    for FixtureDriverTestClosure<Fixture, tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: *mut string,
        args_2: *mut Flags<i32, i32, i32>,
        args_3: *mut vector<T, allocator<T>>,
    ) {
        FixtureDriverTestClosure::<Fixture, tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>::call(
            this, args, args_2, args_3,
        )
    }
}

impl<U: Copy, Fixture: Copy, T: Copy> CallWithAlt<*mut U, *mut U, 0, (), 0, 0>
    for FixtureDriverTestClosure<Fixture, T>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut U) { FixtureDriverTestClosure::<Fixture, T>::call_2::<U>(this, args) }
}

rt::forward!(FixtureDriverTestClosureFloat32 as CallWith3Ops<*mut WasmOpcode, *mut Float32, *mut Float32, 0, 0, 0, 0, 0, 0, 0, 0>: call(this: *const Self, args: *mut WasmOpcode, args_2: *mut Float32, args_3: *mut Float32) = Self::call);
rt::forward!(FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> as CallWith2Ops_2<*mut WasmOpcode, *mut Float32, *mut WasmOpcode, *mut Float32, 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, args: *mut WasmOpcode, args_2: *mut Float32) = FixtureDriverTestClosure::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::call);
rt::forward!(FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> as CallWith4Args<*mut WasmOpcode, *mut WasmOpcode, *mut Simd128, *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>>: call(this: *const Self, args: *mut WasmOpcode, args_2: *mut WasmOpcode, args_3: *mut Simd128, args_4: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>) = FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::call);
rt::forward!(FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> as CallWith12Ops<*mut WasmOpcode, *mut array<Simd128, 4>, *mut array<u8, 16>, *mut i32, *mut bool>: call(this: *const Self, args: *mut WasmOpcode, args_2: *mut WasmOpcode, args_3: *mut WasmOpcode, args_4: *mut array<Simd128, 4>, args_5: *mut array<u8, 16>, args_6: *mut array<u8, 16>, args_7: *mut array<u8, 16>, args_8: *mut array<u8, 16>, args_9: *mut array<u8, 16>, args_10: *mut array<u8, 16>, args_11: *mut i32, args_12: *mut bool) = FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::call);

impl<Fixture: Copy, T: Copy> GetSeedsFromSeedProvider for FixtureDriverMember<Fixture, T> {
    #[inline(always)]
    unsafe fn get_seeds_from_seed_provider(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        FixtureDriverMember::<Fixture, T>::get_seeds_from_seed_provider(ret, this)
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
pub struct FixtureDriverFn<TargetFunction, T = TupleI32VectorI32> {
    pub base: TypedFixtureDriver<T>,
    pub target_function: TargetFunction,
    pub _of: std::marker::PhantomData<T>,
}

impl FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        TypedFixtureDriver::<TupleStringBasicStringString>::destroy(
            this as *mut TypedFixtureDriver<TupleStringBasicStringString>,
        );
    }

    #[inline]
    pub unsafe fn construct_string(
        this: *mut Self,
        target_function: Option<unsafe fn(*const string, *const string)>,
        domain: *mut Domain<TupleStringBasicStringString>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleStringBasicStringString>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleStringBasicStringString>::construct_copy::<
                unsafe fn(
                    *mut TupleStringBasicStringString,
                    *mut TypedDomainConcept<TupleStringBasicStringString>,
                    BitGenRef,
                ),
                unsafe fn(
                    *mut TupleStringBasicStringString,
                    *const TypedDomainConcept<TupleStringBasicStringString>,
                    *const CopyableAny,
                ),
                AggregateOfImplStringStringSequenceContainerOfImpl,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleStringBasicStringString>::construct(
                this as *mut TypedFixtureDriver<TupleStringBasicStringString>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_FN_STRING_VTABLE);
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test_string(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        apply_2::<
            *mut FixtureDriverTestClosure_2<
                Option<unsafe fn(*const string, *const string)>,
                TupleStringBasicStringString,
            >,
            *mut TupleStringBasicStringString,
            FixtureDriverTestClosure_2<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>,
            *mut TupleStringBasicStringString,
            0,
            0,
            0,
            0,
            0,
            0,
            string,
            string,
            *mut string,
            *mut string,
        >(
            &mut FixtureDriverTestClosure_2::<
                Option<unsafe fn(*const string, *const string)>,
                TupleStringBasicStringString,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as_mut::<TupleStringBasicStringString>(args_untyped as *mut AnyBase),
        );
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

impl FixtureDriverFn<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn destroy_i8(this: *mut Self) {
        TypedFixtureDriver::<TupleStringBasicStringI8>::destroy(
            this as *mut TypedFixtureDriver<TupleStringBasicStringI8>,
        );
    }

    #[inline]
    pub unsafe fn construct_i8(
        this: *mut Self,
        target_function: Option<unsafe fn(*mut string)>,
        domain: *mut Domain<TupleStringBasicStringI8>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleStringBasicStringI8>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleStringBasicStringI8>::construct_copy_2(t.p(), domain);
            TypedFixtureDriver::<TupleStringBasicStringI8>::construct(
                this as *mut TypedFixtureDriver<TupleStringBasicStringI8>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_FN_I8_VTABLE);
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test_i8(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        apply_test_closure::<
            FixtureDriverTestClosure_2<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>,
            TupleStringBasicStringI8,
            string,
        >(
            &mut FixtureDriverTestClosure_2::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as_mut::<TupleStringBasicStringI8>(args_untyped as *mut AnyBase),
        );
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

pub type FixtureDriverFnI32 = FixtureDriverFn<Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>>;

impl FixtureDriverFnI32 {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        TypedFixtureDriver::<TupleI32VectorI32>::destroy(this as *mut TypedFixtureDriver<TupleI32VectorI32>);
    }

    #[inline]
    pub unsafe fn construct_i32(
        this: *mut Self,
        target_function: Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
        domain: *mut Domain<TupleI32VectorI32>,
        seeds: *mut vector<CopyableAny, allocator<CopyableAny>>,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleI32VectorI32>);
            rt::temp!(t_2, vector<CopyableAny, allocator<CopyableAny>>);
            Domain::<TupleI32VectorI32>::construct_copy::<
                unsafe fn(*mut TupleI32VectorI32, *mut TypedDomainConcept<TupleI32VectorI32>, BitGenRef),
                unsafe fn(*mut TupleI32VectorI32, *const TypedDomainConcept<TupleI32VectorI32>, *const CopyableAny),
                AggregateOfImplI32Vector,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleI32VectorI32>::construct(
                this as *mut TypedFixtureDriver<TupleI32VectorI32>,
                t.live(),
                {
                    *t_2.p() = vector::<CopyableAny, allocator<CopyableAny>>::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = rt::table!(FIXTURE_DRIVER_FN_I32_VTABLE);
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test_i32(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        apply_2::<
            *mut FixtureDriverTestClosureI32,
            *mut TupleI32VectorI32,
            FixtureDriverTestClosureI32,
            *mut TupleI32VectorI32,
            0,
            0,
            0,
            0,
            0,
            0,
            vector<i32, allocator<i32>>,
            i32,
            *mut vector<i32, allocator<i32>>,
            *mut i32,
        >(
            &mut FixtureDriverTestClosureI32 { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as_mut::<TupleI32VectorI32>(args_untyped as *mut AnyBase),
        );
    }

    pub unsafe fn get_seeds_from_seed_provider_by_pointer_2(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        Self::get_seeds_from_seed_provider(ret, this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverTestClosure_2<TargetFunction, T = TupleI32VectorI32> {
    pub this_: *const FixtureDriverFn<TargetFunction, T>,
    pub _of: std::marker::PhantomData<T>,
}

impl FixtureDriverTestClosure_2<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, args: *mut string, args_2: *mut string) {
        rt::known((*(*this).this_).target_function)(
            force_vector_for_string_view::<string>(args),
            force_vector_for_string_view::<string>(args_2),
        );
    }
}

impl FixtureDriverTestClosure_2<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn call_string_tuple(this: *const Self, args: *mut string) {
        rt::known((*(*this).this_).target_function)(
            &mut rt::scoped(string::new_move(force_vector_for_string_view::<string>(args))).0,
        );
    }
}

impl FixtureDriverTestClosureI32 {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, args: *mut vector<i32, allocator<i32>>, args_2: *mut i32) {
        rt::known((*(*this).this_).target_function)(
            &mut rt::scoped(vector::<i32, allocator<i32>>::new_move(force_vector_for_string_view::<
                vector<i32, allocator<i32>>,
            >(args)))
            .0,
            *force_vector_for_string_view::<i32>(args_2),
        );
    }
}

impl<T: Copy, U: Copy> FixtureDriverFn<Option<T>, U> {
    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(
        ret: *mut vector<CopyableAny, allocator<CopyableAny>>,
        this: *const Self,
    ) {
        if (*TypedFixtureDriver::<U>::seed_provider(this as *const TypedFixtureDriver<U>)).is_null() {
            *ret = vector::<CopyableAny, allocator<CopyableAny>>::new();
            return;
        }
        *ret = vector::<CopyableAny, allocator<CopyableAny>>::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverFnVtable<TargetFunction, T = TupleI32VectorI32> {
    pub destroy: unsafe fn(*mut FixtureDriverFn<TargetFunction, T>),
    pub delete: unsafe fn(*mut FixtureDriverFn<TargetFunction, T>),
    pub run_fuzz_test: unsafe fn(*mut FixtureDriverFn<TargetFunction, T>, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration: unsafe fn(*mut FixtureDriverFn<TargetFunction, T>, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const FixtureDriverFn<TargetFunction, T>, *mut MoveOnlyAny),
    pub get_seeds:
        unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const FixtureDriverFn<TargetFunction, T>),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const FixtureDriverFn<TargetFunction, T>),
    pub get_seeds_from_seed_provider:
        unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const FixtureDriverFn<TargetFunction, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub static FIXTURE_DRIVER_FN_STRING_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverFnVtable<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                FixtureDriverFnVtable::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> {
                    destroy: FixtureDriverFn::<
                        Option<unsafe fn(*const string, *const string)>,
                        TupleStringBasicStringString,
                    >::destroy_string,
                    delete: |p0| unsafe {
                        FixtureDriverFn::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>::destroy_string(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    run_fuzz_test: |p0, p1| unsafe {
                        UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1)
                    },
                    run_fuzz_test_iteration: |p0, p1| unsafe {
                        UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
                    },
                    test: FixtureDriverFn::<
                        Option<unsafe fn(*const string, *const string)>,
                        TupleStringBasicStringString,
                    >::test_string,
                    get_seeds: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleStringBasicStringString>::get_seeds::<
                            FixtureDriverFn<
                                Option<unsafe fn(*const string, *const string)>,
                                TupleStringBasicStringString,
                            >,
                        >(p0, p1 as *const TypedFixtureDriver<TupleStringBasicStringString>)
                    },
                    get_domains: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleStringBasicStringString>::get_domains(
                            p0,
                            p1 as *const TypedFixtureDriver<TupleStringBasicStringString>,
                        )
                    },
                    get_seeds_from_seed_provider: FixtureDriverFn::<
                        Option<unsafe fn(*const string, *const string)>,
                        TupleStringBasicStringString,
                    >::get_seeds_from_seed_provider_by_pointer,
                    _of: std::marker::PhantomData,
                },
        },
    ),
);

pub static FIXTURE_DRIVER_FN_I8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverFnVtable<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                FixtureDriverFnVtable::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
                    destroy: FixtureDriverFn::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::destroy_i8,
                    delete: |p0| unsafe {
                        FixtureDriverFn::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::destroy_i8(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    run_fuzz_test: |p0, p1| unsafe {
                        UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1)
                    },
                    run_fuzz_test_iteration: |p0, p1| unsafe {
                        UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
                    },
                    test: FixtureDriverFn::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::test_i8,
                    get_seeds: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleStringBasicStringI8>::get_seeds_string(
                            p0,
                            p1 as *const TypedFixtureDriver<TupleStringBasicStringI8>,
                        )
                    },
                    get_domains: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleStringBasicStringI8>::get_domains(
                            p0,
                            p1 as *const TypedFixtureDriver<TupleStringBasicStringI8>,
                        )
                    },
                    get_seeds_from_seed_provider: FixtureDriverFn::<
                        Option<unsafe fn(*mut string)>,
                        TupleStringBasicStringI8,
                    >::get_seeds_from_seed_provider_by_pointer,
                    _of: std::marker::PhantomData,
                },
        },
    ));

pub type FixtureDriverVtableFn = FixtureDriverFnVtable<Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>>;

pub static FIXTURE_DRIVER_FN_I32_VTABLE: rt::Const<(rt::VTable<FixtureDriverVtableFn>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverVtableFn {
            destroy: FixtureDriverFnI32::destroy_i32,
            delete: |p0| unsafe {
                FixtureDriverFnI32::destroy_i32(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverFnI32::test_i32,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleI32VectorI32>::get_seeds::<FixtureDriverFnI32>(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleI32VectorI32>,
                )
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleI32VectorI32>::get_domains(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleI32VectorI32>,
                )
            },
            get_seeds_from_seed_provider: FixtureDriverFnI32::get_seeds_from_seed_provider_by_pointer_2,
            _of: std::marker::PhantomData,
        },
    },));

pub type FixtureDriverTestClosureI32 =
    FixtureDriverTestClosure_2<Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>>;

rt::forward!(FixtureDriverTestClosure_2<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> as CallWith2Ops_2<*mut string, *mut string, *mut string, *mut string, 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, args: *mut string, args_2: *mut string) = FixtureDriverTestClosure_2::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>::call_string_ref);
rt::forward!(FixtureDriverTestClosure_2<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> as CallWithAlt<*mut string, *mut string, 0, (), 0, 0>: call(this: *const Self, args: *mut string) = FixtureDriverTestClosure_2::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::call_string_tuple);
rt::forward!(FixtureDriverTestClosureI32 as CallWith2Ops_2<*mut vector<i32, allocator<i32>>, *mut i32, *mut vector<i32, allocator<i32>>, *mut i32, 0, 0, 0, 0, 0, 0, ()>: call(this: *const Self, args: *mut vector<i32, allocator<i32>>, args_2: *mut i32) = Self::call_i32);

impl<T: Copy, U: Copy> GetSeedsFromSeedProvider for FixtureDriverFn<Option<T>, U> {
    #[inline(always)]
    unsafe fn get_seeds_from_seed_provider(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        FixtureDriverFn::<Option<T>, U>::get_seeds_from_seed_provider(ret, this)
    }
}

/// The fixture driver for "NoFixture", which is the tag used for the FUZZ_TEST
/// macro that uses no fixtures. No fixture is created.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl<TargetFunction, T = TupleI32VectorI32> {
    pub base: FixtureDriverFn<TargetFunction, T>,
    pub _of: std::marker::PhantomData<T>,
}

impl FixtureDriverImpl<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn construct_string(
        this: *mut Self,
        p1: Option<unsafe fn(*const string, *const string)>,
        p2: *mut Domain<TupleStringBasicStringString>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverFn::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>::construct_string(this as *mut FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_STRING_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        FixtureDriverFn::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>::destroy_string(this as *mut FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>);
    }
}

impl<T: Copy, U: Copy> FixtureDriverImpl<Option<T>, U> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FixtureDriverImplVtable<Option<T>, U>)).delete)(this)
    }
}

impl FixtureDriverImpl<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn construct_i8(
        this: *mut Self,
        p1: Option<unsafe fn(*mut string)>,
        p2: *mut Domain<TupleStringBasicStringI8>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverFn::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::construct_i8(
            this as *mut FixtureDriverFn<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_I8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_i8(this: *mut Self) {
        FixtureDriverFn::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::destroy_i8(
            this as *mut FixtureDriverFn<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>,
        );
    }
}

pub type FixtureDriverImplI32 = FixtureDriverImpl<Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>>;

impl FixtureDriverImplI32 {
    #[inline]
    pub unsafe fn construct_i32(
        this: *mut Self,
        p1: Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
        p2: *mut Domain<TupleI32VectorI32>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverFnI32::construct_i32(this as *mut FixtureDriverFnI32, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_I32_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) { FixtureDriverFnI32::destroy_i32(this as *mut FixtureDriverFnI32); }
}

rt::forward!(FixtureDriverImpl<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> as ConstructWithFn<unsafe fn(*const string, *const string), TupleStringBasicStringString>: construct(this: *mut Self, p1: Option<unsafe fn(*const string, *const string)>, p2: *mut Domain<TupleStringBasicStringString>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImpl::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>::construct_string);

impl<T: Copy, U: Copy> Delete<(), (), ()> for FixtureDriverImpl<Option<T>, U> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { FixtureDriverImpl::<Option<T>, U>::delete(this) }
}

rt::forward!(FixtureDriverImpl<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> as ConstructWithFn<unsafe fn(*mut string), TupleStringBasicStringI8>: construct(this: *mut Self, p1: Option<unsafe fn(*mut string)>, p2: *mut Domain<TupleStringBasicStringI8>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImpl::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::construct_i8);
rt::forward!(FixtureDriverImplI32 as ConstructWithFn<unsafe fn(*mut vector<i32, allocator<i32>>, i32), TupleI32VectorI32>: construct(this: *mut Self, p1: Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>, p2: *mut Domain<TupleI32VectorI32>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = Self::construct_i32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImplVtable<TargetFunction, T = TupleI32VectorI32> {
    pub destroy: unsafe fn(*mut FixtureDriverImpl<TargetFunction, T>),
    pub delete: unsafe fn(*mut FixtureDriverImpl<TargetFunction, T>),
    pub run_fuzz_test: unsafe fn(*mut FixtureDriverImpl<TargetFunction, T>, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration: unsafe fn(*mut FixtureDriverImpl<TargetFunction, T>, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const FixtureDriverImpl<TargetFunction, T>, *mut MoveOnlyAny),
    pub get_seeds:
        unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const FixtureDriverImpl<TargetFunction, T>),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl<TargetFunction, T>),
    pub get_seeds_from_seed_provider:
        unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const FixtureDriverImpl<TargetFunction, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub static FIXTURE_DRIVER_IMPL_STRING_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplVtable<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            FixtureDriverImplVtable::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> {
                destroy: FixtureDriverImpl::<
                    Option<unsafe fn(*const string, *const string)>,
                    TupleStringBasicStringString,
                >::destroy_string,
                delete: |p0| unsafe {
                    FixtureDriverImpl::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>::destroy_string(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run_fuzz_test: |p0, p1| unsafe {
                    UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1)
                },
                run_fuzz_test_iteration: |p0, p1| unsafe {
                    UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
                },
                test: |p0, p1| unsafe {
                    FixtureDriverFn::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>::test_string(p0 as *const FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>, p1)
                },
                get_seeds: |p0, p1| unsafe {
                    TypedFixtureDriver::<TupleStringBasicStringString>::get_seeds::<
                        FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>,
                    >(p0, p1 as *const TypedFixtureDriver<TupleStringBasicStringString>)
                },
                get_domains: |p0, p1| unsafe {
                    TypedFixtureDriver::<TupleStringBasicStringString>::get_domains(
                        p0,
                        p1 as *const TypedFixtureDriver<TupleStringBasicStringString>,
                    )
                },
                get_seeds_from_seed_provider: |p0, p1| unsafe {
                    FixtureDriverFn::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>)
                },
                _of: std::marker::PhantomData,
            },
    },
));

pub static FIXTURE_DRIVER_IMPL_I8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplVtable<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplVtable::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
        destroy: FixtureDriverImpl::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::destroy_i8,
        delete: |p0| unsafe {
            FixtureDriverImpl::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::destroy_i8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| unsafe {
            FixtureDriverFn::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::test_i8(
                p0 as *const FixtureDriverFn<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringI8>::get_seeds_string(
                p0,
                p1 as *const TypedFixtureDriver<TupleStringBasicStringI8>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringI8>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleStringBasicStringI8>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverFn::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverFn<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverImplVtable_2 = FixtureDriverImplVtable<Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>>;

pub static FIXTURE_DRIVER_IMPL_I32_VTABLE: rt::Const<(rt::VTable<FixtureDriverImplVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImplVtable_2 {
            destroy: FixtureDriverImplI32::destroy_i32,
            delete: |p0| unsafe {
                FixtureDriverImplI32::destroy_i32(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| unsafe { FixtureDriverFnI32::test_i32(p0 as *const FixtureDriverFnI32, p1) },
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleI32VectorI32>::get_seeds::<FixtureDriverFnI32>(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleI32VectorI32>,
                )
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleI32VectorI32>::get_domains(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleI32VectorI32>,
                )
            },
            get_seeds_from_seed_provider: |p0, p1| unsafe {
                FixtureDriverFnI32::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverFnI32)
            },
            _of: std::marker::PhantomData,
        },
    },));

/// The fixture driver for test fixtures with explicit setup that assume the
/// "per-fuzz-test" semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImplMember<Fixture, T> {
    pub base: FixtureDriverMember<Fixture, T>,
    pub _of: std::marker::PhantomData<T>,
}

impl FixtureDriverImplMember<ModuleGenerationTest, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleI32I32U8Allocator>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::construct(
            this as *mut FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GENERATION_TEST_BOOL_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::destroy(
            this as *mut FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test_2::<TestWithContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl<Fixture: Copy, T: Copy> FixtureDriverImplMember<Fixture, T> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FixtureDriverImplMemberVtable<Fixture, T>)).delete)(this)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_2<U: Copy>(this: *mut Self, run_test: *mut AnyInvocable<Impl>)
    where
        unique_ptr<Fixture, default_delete<Fixture>>: rt::Destroy,
        Fixture: Delete<(), (), ()> + Construct,
        GoogleTestFixtureAdapter<U>: SetUp + TearDown,
    {
        unique_ptr::<Fixture, default_delete<Fixture>>::assign_move::<(), (), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_2::<Fixture>()).0,
        );
        <GoogleTestFixtureAdapter<U> as SetUp>::set_up((*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapter<U>);
        Impl::call(run_test as *mut Impl);
        <GoogleTestFixtureAdapter<U> as TearDown>::tear_down(
            (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapter<U>
        );
        unique_ptr::<Fixture, default_delete<Fixture>>::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test<U: Copy>(this: *mut Self, run_test: *mut AnyInvocable<Impl>)
    where
        unique_ptr<Fixture, default_delete<Fixture>>: rt::Destroy,
        Fixture: Delete<(), (), ()> + memory::Construct,
        GoogleTestFixtureAdapter<U>: SetUp + TearDown,
    {
        unique_ptr::<Fixture, default_delete<Fixture>>::assign_move::<(), (), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<Fixture>()).0,
        );
        <GoogleTestFixtureAdapter<U> as SetUp>::set_up((*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapter<U>);
        Impl::call(run_test as *mut Impl);
        <GoogleTestFixtureAdapter<U> as TearDown>::tear_down(
            (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapter<U>
        );
        unique_ptr::<Fixture, default_delete<Fixture>>::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl FixtureDriverImplMember<ModuleGenerationTest, TupleI32I32U8> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleI32I32U8>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8>::construct(
            this as *mut FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GENERATION_TEST_U8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8>::destroy(
            this as *mut FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test_2::<TestWithContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<SimplifiedLoweringFuzzTest, tuple_1_3> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple_1_3>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::construct(
            this as *mut FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_3>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::destroy(
            this as *mut FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_3>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<SimplifiedLoweringTest>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleSimd128ArraySimd128>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::construct(
            this as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_4_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::destroy(
            this as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<TestWithNativeContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<SafepointTableFuzzTest, TupleI32Set> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleI32Set>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<SafepointTableFuzzTest, TupleI32Set>::construct(
            this as *mut FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SAFEPOINT_TABLE_FUZZ_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<SafepointTableFuzzTest, TupleI32Set>::destroy(
            this as *mut FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<TestWithZone>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleStringBasicStringFlagsU8>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::construct(
            this as *mut FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_REGEXP_ONE_BYTE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::destroy(
            this as *mut FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<TestWithContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleStringBasicStringFlagsU16>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::construct(
            this as *mut FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_REGEXP_TWO_BYTE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::destroy(
            this as *mut FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<TestWithContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<JSONTest, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleStringBasicStringI8>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<JSONTest, TupleStringBasicStringI8>::construct(
            this as *mut FixtureDriverMember<JSONTest, TupleStringBasicStringI8>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_JSON_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<JSONTest, TupleStringBasicStringI8>::destroy(
            this as *mut FixtureDriverMember<JSONTest, TupleStringBasicStringI8>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test_2::<TestWithContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<TypeCanonicalizerTest, TupleModule> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleModule>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<TypeCanonicalizerTest, TupleModule>::construct(
            this as *mut FixtureDriverMember<TypeCanonicalizerTest, TupleModule>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_TYPE_CANONICALIZER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<TypeCanonicalizerTest, TupleModule>::destroy(
            this as *mut FixtureDriverMember<TypeCanonicalizerTest, TupleModule>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test_2::<TestWithPlatform>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleModuleGraphSpec>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::construct(
            this as *mut FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GRAPH_FUZZ_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::destroy(
            this as *mut FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<ModuleGraphTest>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcodeBoolSimd128>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::construct(
            this as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_3_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::destroy(
            this as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<TestWithNativeContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

pub type FixtureDriverImplMemberWasmOpcode =
    FixtureDriverImplMember<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

impl FixtureDriverImplMemberWasmOpcode {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple<WasmOpcode, Float32, Float32>>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMemberWasmOpcode::construct(this as *mut FixtureDriverMemberWasmOpcode, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) =
            rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_FLOAT32_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMemberWasmOpcode::destroy(this as *mut FixtureDriverMemberWasmOpcode);
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<TestWithNativeContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcode>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::construct(
            this as *mut FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::destroy(
            this as *mut FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<TestWithNativeContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct(
            this as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_FUZZ_BINOP_OP_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(
            this as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<TestWithNativeContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcodeSimd128Simd128>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::construct(
            this as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_U8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::destroy(
            this as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<TestWithNativeContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcodeWasmOpcodeSimd128>,
        p3: *mut vector<CopyableAny, allocator<CopyableAny>>,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::construct(
            this as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_I32_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::destroy(
            this as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
        );
    }

    pub unsafe fn run_fuzz_test_by_pointer(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Self::run_fuzz_test::<TestWithNativeContext>(this, run_test)
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

rt::forward!(FixtureDriverImplMember<ModuleGenerationTest, TupleI32I32U8Allocator> as ConstructWithMember<TupleI32I32U8Allocator>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleI32I32U8Allocator>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::construct);

impl<Fixture: Copy, T: Copy> Delete<(), (), ()> for FixtureDriverImplMember<Fixture, T> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { FixtureDriverImplMember::<Fixture, T>::delete(this) }
}

rt::forward!(FixtureDriverImplMember<ModuleGenerationTest, TupleI32I32U8> as ConstructWithMember<TupleI32I32U8>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleI32I32U8>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<ModuleGenerationTest, TupleI32I32U8>::construct);
rt::forward!(FixtureDriverImplMember<SimplifiedLoweringFuzzTest, tuple_1_3> as ConstructWithMember<tuple_1_3>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<tuple_1_3>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::construct);
rt::forward!(FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> as ConstructWithMember<TupleSimd128ArraySimd128>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleSimd128ArraySimd128>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::construct);
rt::forward!(FixtureDriverImplMember<SafepointTableFuzzTest, TupleI32Set> as ConstructWithMember<TupleI32Set>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleI32Set>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<SafepointTableFuzzTest, TupleI32Set>::construct);
rt::forward!(FixtureDriverImplMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8> as ConstructWithMember<TupleStringBasicStringFlagsU8>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleStringBasicStringFlagsU8>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::construct);
rt::forward!(FixtureDriverImplMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> as ConstructWithMember<TupleStringBasicStringFlagsU16>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleStringBasicStringFlagsU16>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::construct);
rt::forward!(FixtureDriverImplMember<JSONTest, TupleStringBasicStringI8> as ConstructWithMember<TupleStringBasicStringI8>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleStringBasicStringI8>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<JSONTest, TupleStringBasicStringI8>::construct);
rt::forward!(FixtureDriverImplMember<TypeCanonicalizerTest, TupleModule> as ConstructWithMember<TupleModule>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleModule>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<TypeCanonicalizerTest, TupleModule>::construct);
rt::forward!(FixtureDriverImplMember<ModuleGraphFuzzTest, TupleModuleGraphSpec> as ConstructWithMember<TupleModuleGraphSpec>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleModuleGraphSpec>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::construct);
rt::forward!(FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> as ConstructWithMember<TupleWasmOpcodeBoolSimd128>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleWasmOpcodeBoolSimd128>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::construct);
rt::forward!(FixtureDriverImplMemberWasmOpcode as ConstructWithMember<tuple<WasmOpcode, Float32, Float32>>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<tuple<WasmOpcode, Float32, Float32>>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = Self::construct);
rt::forward!(FixtureDriverImplMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> as ConstructWithMember<TupleWasmOpcode>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleWasmOpcode>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::construct);
rt::forward!(FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> as ConstructWithMember<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct);
rt::forward!(FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> as ConstructWithMember<TupleWasmOpcodeSimd128Simd128>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleWasmOpcodeSimd128Simd128>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::construct);
rt::forward!(FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> as ConstructWithMember<TupleWasmOpcodeWasmOpcodeSimd128>: construct(this: *mut Self, p1: rt::MemberFn, p2: *mut Domain<TupleWasmOpcodeWasmOpcodeSimd128>, p3: *mut vector<CopyableAny, allocator<CopyableAny>>, p4: *const *mut rt::c_void) = FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImplMemberVtable<Fixture, T> {
    pub destroy: unsafe fn(*mut FixtureDriverImplMember<Fixture, T>),
    pub delete: unsafe fn(*mut FixtureDriverImplMember<Fixture, T>),
    pub run_fuzz_test: unsafe fn(*mut FixtureDriverImplMember<Fixture, T>, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration: unsafe fn(*mut FixtureDriverImplMember<Fixture, T>, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const FixtureDriverImplMember<Fixture, T>, *mut MoveOnlyAny),
    pub get_seeds:
        unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const FixtureDriverImplMember<Fixture, T>),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImplMember<Fixture, T>),
    pub get_seeds_from_seed_provider:
        unsafe fn(*mut vector<CopyableAny, allocator<CopyableAny>>, *const FixtureDriverImplMember<Fixture, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub static FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GENERATION_TEST_BOOL_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<ModuleGenerationTest, TupleI32I32U8Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplMemberVtable::<ModuleGenerationTest, TupleI32I32U8Allocator> {
        destroy: FixtureDriverImplMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test:
            FixtureDriverImplMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration:
            FixtureDriverImplMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::test(
                p0 as *const FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32I32U8Allocator>::get_seeds::<
                FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>,
            >(p0, p1 as *const TypedFixtureDriver<TupleI32I32U8Allocator>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32I32U8Allocator>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleI32I32U8Allocator>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GENERATION_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<ModuleGenerationTest, TupleI32I32U8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplMemberVtable::<ModuleGenerationTest, TupleI32I32U8> {
        destroy: FixtureDriverImplMember::<ModuleGenerationTest, TupleI32I32U8>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMember::<ModuleGenerationTest, TupleI32I32U8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplMember::<ModuleGenerationTest, TupleI32I32U8>::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration:
            FixtureDriverImplMember::<ModuleGenerationTest, TupleI32I32U8>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8>::test(
                p0 as *const FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32I32U8>::get_seeds::<FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>>(
                p0,
                p1 as *const TypedFixtureDriver<TupleI32I32U8>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32I32U8>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleI32I32U8>)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimplifiedLoweringFuzzTest, tuple_1_3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplMemberVtable::<SimplifiedLoweringFuzzTest, tuple_1_3> {
        destroy: FixtureDriverImplMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration:
            FixtureDriverImplMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::test(
                p0 as *const FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_3>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple_1_3>::get_seeds::<FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_3>>(
                p0,
                p1 as *const TypedFixtureDriver<tuple_1_3>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple_1_3>::get_domains(p0, p1 as *const TypedFixtureDriver<tuple_1_3>)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMember::<SimplifiedLoweringFuzzTest, tuple_1_3>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_3>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_4_VTABLE: rt::Const<(rt::VTable<FixtureDriverImplMemberVtable<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FixtureDriverImplMemberVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> { destroy: FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::destroy, delete: |p0| unsafe {
        FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, run_fuzz_test: FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::run_fuzz_test_by_pointer, run_fuzz_test_iteration: FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::run_fuzz_test_iteration, test: |p0, p1| unsafe { FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::test(p0 as *const FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>, p1) }, get_seeds: |p0, p1| unsafe { TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>(p0, p1 as *const TypedFixtureDriver<TupleSimd128ArraySimd128>) }, get_domains: |p0, p1| unsafe { TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleSimd128ArraySimd128>) }, get_seeds_from_seed_provider: |p0, p1| unsafe { FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>) }, _of: std::marker::PhantomData } },
));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SAFEPOINT_TABLE_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SafepointTableFuzzTest, TupleI32Set>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplMemberVtable::<SafepointTableFuzzTest, TupleI32Set> {
        destroy: FixtureDriverImplMember::<SafepointTableFuzzTest, TupleI32Set>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMember::<SafepointTableFuzzTest, TupleI32Set>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplMember::<SafepointTableFuzzTest, TupleI32Set>::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration:
            FixtureDriverImplMember::<SafepointTableFuzzTest, TupleI32Set>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverMember::<SafepointTableFuzzTest, TupleI32Set>::test_2::<SetI32Allocator, SetI32Allocator>(
                p0 as *const FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32Set>::get_seeds::<FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>>(
                p0,
                p1 as *const TypedFixtureDriver<TupleI32Set>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32Set>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleI32Set>)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMember::<SafepointTableFuzzTest, TupleI32Set>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_REGEXP_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<RegExpOneByteTest, TupleStringBasicStringFlagsU8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplMemberVtable::<RegExpOneByteTest, TupleStringBasicStringFlagsU8> {
        destroy: FixtureDriverImplMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test:
            FixtureDriverImplMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration:
            FixtureDriverImplMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::test(
                p0 as *const FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::get_seeds::<
                FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>,
            >(p0, p1 as *const TypedFixtureDriver<TupleStringBasicStringFlagsU8>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleStringBasicStringFlagsU8>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_REGEXP_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplMemberVtable::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> {
        destroy: FixtureDriverImplMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test:
            FixtureDriverImplMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration:
            FixtureDriverImplMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::test(
                p0 as *const FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::get_seeds::<
                FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>,
            >(p0, p1 as *const TypedFixtureDriver<TupleStringBasicStringFlagsU16>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleStringBasicStringFlagsU16>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_JSON_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<JSONTest, TupleStringBasicStringI8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplMemberVtable::<JSONTest, TupleStringBasicStringI8> {
        destroy: FixtureDriverImplMember::<JSONTest, TupleStringBasicStringI8>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMember::<JSONTest, TupleStringBasicStringI8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplMember::<JSONTest, TupleStringBasicStringI8>::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration: FixtureDriverImplMember::<JSONTest, TupleStringBasicStringI8>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverMember::<JSONTest, TupleStringBasicStringI8>::test_3::<string>(
                p0 as *const FixtureDriverMember<JSONTest, TupleStringBasicStringI8>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringI8>::get_seeds_string(
                p0,
                p1 as *const TypedFixtureDriver<TupleStringBasicStringI8>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringI8>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleStringBasicStringI8>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMember::<JSONTest, TupleStringBasicStringI8>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverMember<JSONTest, TupleStringBasicStringI8>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_TYPE_CANONICALIZER_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<TypeCanonicalizerTest, TupleModule>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplMemberVtable::<TypeCanonicalizerTest, TupleModule> {
        destroy: FixtureDriverImplMember::<TypeCanonicalizerTest, TupleModule>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMember::<TypeCanonicalizerTest, TupleModule>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplMember::<TypeCanonicalizerTest, TupleModule>::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration: FixtureDriverImplMember::<TypeCanonicalizerTest, TupleModule>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverMember::<TypeCanonicalizerTest, TupleModule>::test_3::<vector<Module, allocator<Module>>>(
                p0 as *const FixtureDriverMember<TypeCanonicalizerTest, TupleModule>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleModule>::get_seeds::<FixtureDriverMember<TypeCanonicalizerTest, TupleModule>>(
                p0,
                p1 as *const TypedFixtureDriver<TupleModule>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleModule>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleModule>)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMember::<TypeCanonicalizerTest, TupleModule>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverMember<TypeCanonicalizerTest, TupleModule>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GRAPH_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<ModuleGraphFuzzTest, TupleModuleGraphSpec>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplMemberVtable::<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
        destroy: FixtureDriverImplMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration:
            FixtureDriverImplMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::test(
                p0 as *const FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleModuleGraphSpec>::get_seeds::<
                FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>,
            >(p0, p1 as *const TypedFixtureDriver<TupleModuleGraphSpec>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleModuleGraphSpec>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleModuleGraphSpec>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_3_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                FixtureDriverImplMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
                    destroy:
                        FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::destroy,
                    delete: |p0| unsafe {
                        FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::destroy(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    run_fuzz_test: FixtureDriverImplMember::<
                        SimdCrossCompilerDeterminismTest,
                        TupleWasmOpcodeBoolSimd128,
                    >::run_fuzz_test_by_pointer,
                    run_fuzz_test_iteration: FixtureDriverImplMember::<
                        SimdCrossCompilerDeterminismTest,
                        TupleWasmOpcodeBoolSimd128,
                    >::run_fuzz_test_iteration,
                    test: |p0, p1| unsafe {
                        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::test(
                            p0 as *const FixtureDriverMember<
                                SimdCrossCompilerDeterminismTest,
                                TupleWasmOpcodeBoolSimd128,
                            >,
                            p1,
                        )
                    },
                    get_seeds: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::get_seeds::<
                            FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>,
                        >(p0, p1 as *const TypedFixtureDriver<TupleWasmOpcodeBoolSimd128>)
                    },
                    get_domains: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::get_domains(
                            p0,
                            p1 as *const TypedFixtureDriver<TupleWasmOpcodeBoolSimd128>,
                        )
                    },
                    get_seeds_from_seed_provider: |p0, p1| unsafe {
                        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>)
                    },
                    _of: std::marker::PhantomData,
                },
        },
    ),
);

pub type FixtureDriverImplVtableMember =
    FixtureDriverImplMemberVtable<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

pub static FIXTURE_DRIVER_IMPL_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_FLOAT32_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplVtableMember>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplVtableMember {
        destroy: FixtureDriverImplMemberWasmOpcode::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMemberWasmOpcode::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplMemberWasmOpcode::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration: FixtureDriverImplMemberWasmOpcode::run_fuzz_test_iteration,
        test: |p0, p1| unsafe { FixtureDriverMemberWasmOpcode::test(p0 as *const FixtureDriverMemberWasmOpcode, p1) },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::get_seeds::<FixtureDriverMemberWasmOpcode>(
                p0,
                p1 as *const TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMemberWasmOpcode::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverMemberWasmOpcode)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplMemberVtable::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
        destroy: FixtureDriverImplMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test:
            FixtureDriverImplMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::run_fuzz_test_by_pointer,
        run_fuzz_test_iteration:
            FixtureDriverImplMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::test_2::<WasmOpcode, Float32>(
                p0 as *const FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcode>::get_seeds::<
                FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>,
            >(p0, p1 as *const TypedFixtureDriver<TupleWasmOpcode>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcode>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleWasmOpcode>)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_FUZZ_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            FixtureDriverImplMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
                destroy: FixtureDriverImplMember::<
                    SimdCrossCompilerDeterminismTest,
                    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                >::destroy,
                delete: |p0| unsafe {
                    FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run_fuzz_test: FixtureDriverImplMember::<
                    SimdCrossCompilerDeterminismTest,
                    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                >::run_fuzz_test_by_pointer,
                run_fuzz_test_iteration: FixtureDriverImplMember::<
                    SimdCrossCompilerDeterminismTest,
                    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                >::run_fuzz_test_iteration,
                test: |p0, p1| unsafe {
                    FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::test(
                        p0 as *const FixtureDriverMember<
                            SimdCrossCompilerDeterminismTest,
                            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                        >,
                        p1,
                    )
                },
                get_seeds: |p0, p1| unsafe {
                    TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_seeds::<
                        FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                    >(p0, p1 as *const TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>)
                },
                get_domains: |p0, p1| unsafe {
                    TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_domains(
                        p0,
                        p1 as *const TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                    )
                },
                get_seeds_from_seed_provider: |p0, p1| unsafe {
                    FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>)
                },
                _of: std::marker::PhantomData,
            },
    },
));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    FixtureDriverImplMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
                        destroy: FixtureDriverImplMember::<
                            SimdCrossCompilerDeterminismTest,
                            TupleWasmOpcodeSimd128Simd128,
                        >::destroy,
                        delete: |p0| unsafe {
                            FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::destroy(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        run_fuzz_test: FixtureDriverImplMember::<
                            SimdCrossCompilerDeterminismTest,
                            TupleWasmOpcodeSimd128Simd128,
                        >::run_fuzz_test_by_pointer,
                        run_fuzz_test_iteration: FixtureDriverImplMember::<
                            SimdCrossCompilerDeterminismTest,
                            TupleWasmOpcodeSimd128Simd128,
                        >::run_fuzz_test_iteration,
                        test: |p0, p1| unsafe {
                            FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::test(
                                p0 as *const FixtureDriverMember<
                                    SimdCrossCompilerDeterminismTest,
                                    TupleWasmOpcodeSimd128Simd128,
                                >,
                                p1,
                            )
                        },
                        get_seeds: |p0, p1| unsafe {
                            TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_seeds::<
                                FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
                            >(
                                p0, p1 as *const TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>
                            )
                        },
                        get_domains: |p0, p1| unsafe {
                            TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_domains(
                                p0,
                                p1 as *const TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
                            )
                        },
                        get_seeds_from_seed_provider: |p0, p1| unsafe {
                            FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>)
                        },
                        _of: std::marker::PhantomData,
                    },
            },
        ),
    );

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                FixtureDriverImplMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
                    destroy: FixtureDriverImplMember::<
                        SimdCrossCompilerDeterminismTest,
                        TupleWasmOpcodeWasmOpcodeSimd128,
                    >::destroy,
                    delete: |p0| unsafe {
                        FixtureDriverImplMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::destroy(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    run_fuzz_test: FixtureDriverImplMember::<
                        SimdCrossCompilerDeterminismTest,
                        TupleWasmOpcodeWasmOpcodeSimd128,
                    >::run_fuzz_test_by_pointer,
                    run_fuzz_test_iteration: FixtureDriverImplMember::<
                        SimdCrossCompilerDeterminismTest,
                        TupleWasmOpcodeWasmOpcodeSimd128,
                    >::run_fuzz_test_iteration,
                    test: |p0, p1| unsafe {
                        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::test(
                            p0 as *const FixtureDriverMember<
                                SimdCrossCompilerDeterminismTest,
                                TupleWasmOpcodeWasmOpcodeSimd128,
                            >,
                            p1,
                        )
                    },
                    get_seeds: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_seeds::<
                            FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
                        >(p0, p1 as *const TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>)
                    },
                    get_domains: |p0, p1| unsafe {
                        TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_domains(
                            p0,
                            p1 as *const TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
                        )
                    },
                    get_seeds_from_seed_provider: |p0, p1| unsafe {
                        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>)
                    },
                    _of: std::marker::PhantomData,
                },
        },
    ),
);

pub trait SetUp: Sized {
    unsafe fn set_up(this: *mut Self);
}

pub trait TearDown: Sized {
    unsafe fn tear_down(this: *mut Self);
}

impl UntypedFixtureDriver {
    pub unsafe fn destroy(this: *mut Self) { (*this).vptr = rt::table!(UNTYPED_FIXTURE_DRIVER_VTABLE); }

    // DESIGN - FuzzTest runtime and fixture driver should follow the protocol
    // below to run a fuzz test and its iterations:
    //
    // For any fuzz test, runtime calls `run_fuzz_test(run_test)` {
    //   Fixture driver sets up the per-test fixture;
    //   Fixture driver calls `run_test` {
    //     Runtime runs fuzzing loop - for each iteration, runtime calls
    //     `run_fuzz_test_iteration(run_iteration)` {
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
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        Impl::call(run_test as *mut Impl);
    }

    /// SetUp-Run-TearDowns a test iteration using a move-only callback which
    /// should be called once and only once.
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}
