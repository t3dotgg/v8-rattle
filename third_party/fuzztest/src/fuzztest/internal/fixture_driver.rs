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
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::internal::any_invocable::Impl;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrFloat32CrossCompilerDeterminismTest, UniquePtrJSONTest, UniquePtrModuleGenerationTest,
    UniquePtrModuleGraphFuzzTest, UniquePtrRegExpOneByteTest, UniquePtrRegExpTwoByteTest,
    UniquePtrSafepointTableFuzzTest, UniquePtrSimdCrossCompilerDeterminismTest, UniquePtrSimplifiedLoweringFuzzTest,
    UniquePtrTypeCanonicalizerTest, allocator, default_delete, eq_unique_ptr, make_unique_2, make_unique_3, unique_ptr,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, basic_string};
use crate::lib::tuple::{
    TupleFlagsFlagsU16, TupleFlagsFlagsU8, TupleFloat32_2, TupleFuzzExtMulPairwiseTreeSimd128, TupleI32U8U8,
    TupleI32U8U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringString,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, apply_2,
    apply_3, apply_4, apply_move_5, apply_test_closure, tuple, tuple_2, tuple_3, tuple_4,
};
use crate::lib::vector::{
    VectorCopyableAnyAllocator, VectorFuzzBinopOpAllocator, VectorI32Allocator, VectorModuleAllocator, VectorWasmType,
    vector,
};
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::iterator::Call;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::js_operator;
use crate::src::regexp::regexp_bytecodes::{Call_5, Call_6, Call_7};
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::{SimplifiedLoweringFuzzTest, SimplifiedLoweringTest};
use crate::test_::unittests::copies::lib::tuple::{
    apply_i32_tuple_ref, apply_module_graph_spec, apply_wasm_opcode_tuple_ref,
};
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTestVtable, RegExpTwoByteTest};
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithInternalIsolateMixinTestWithContext};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::SimdCrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::TypeCanonicalizerTest;
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapterTestWithContext, GoogleTestFixtureAdapterTestWithZone, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::{AnyBase, CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32ArbitraryImplBool, AggregateOfImplI32InRangeImpl,
    AggregateOfImplI32SetAssociativeContainerOfImpl, AggregateOfImplI32VectorSequenceContainerOfImpl,
    AggregateOfImplModule, AggregateOfImplModuleGraphSpec, AggregateOfImplPatternNodeU16, AggregateOfImplPatternNodeU8,
    AggregateOfImplSimd128ArrayAggregateOfImpl, AggregateOfImplStringSequenceContainerOfImpl,
    AggregateOfImplWasmOpcode, AggregateOfImplWasmOpcodeBool, AggregateOfImplWasmOpcodeFuzzBinopOp,
    AggregateOfImplWasmOpcodeSimd128, AggregateOfImplWasmOpcodeWasmOpcode,
    AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain, DomainI32SetTuple, DomainI32VectorTuple, DomainString, DomainWasmOpcode, UntypedDomain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    TypedDomainConceptFloat32, TypedDomainConceptI32, TypedDomainConceptI32Set, TypedDomainConceptVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;

/// The interface for test fixtures with setup and teardown methods that need to
/// be explicitly called by the testing framework.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureWithExplicitSetUp {
    pub vptr: *const rt::Table,
}

impl FixtureWithExplicitSetUp {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const FIXTURE_WITH_EXPLICIT_SET_UP_VTABLE.0.0.slots as *const rt::Table }
    }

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
        this.base.vptr = &raw const PER_FUZZ_TEST_FIXTURE_VTABLE.0.0.slots as *const rt::Table;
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
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const UNTYPED_FIXTURE_DRIVER_VTABLE.0.0.slots as *const rt::Table }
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
    pub get_seeds: unsafe fn(*mut VectorCopyableAnyAllocator, *const UntypedFixtureDriver),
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

/// Typed subinterface with functionality that depends on knowing `ValueType`.
/// `SeedProvider` is the type of the function returning dynamically initialized
/// seeds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriver<ValueType> {
    pub base: UntypedFixtureDriver,
    pub domain: Domain<ValueType>,
    pub seeds: VectorCopyableAnyAllocator,
    pub seed_provider: *const *mut rt::c_void,
    pub _of: std::marker::PhantomData<ValueType>,
}

impl TypedFixtureDriver<TupleI32U8U8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_U8_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleI32U8U8>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleI32U8U8>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_U8_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleI32U8U8>::construct_copy::<
            unsafe fn(*mut TupleI32U8U8, *mut TypedDomainConceptVtable<TupleI32U8U8>, BitGenRef),
            unsafe fn(*mut TupleI32U8U8, *const TypedDomainConceptVtable<TupleI32U8U8>, *const CopyableAny),
            AggregateOfImplI32ArbitraryImplBool,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8>::get_seeds_from_seed_provider(
            ret,
            this as *const FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8>,
        );
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleI32U8U8>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_U8_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleI32U8U8Allocator>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleI32U8U8Allocator>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_U8_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleI32U8U8Allocator>::construct_copy::<
            unsafe fn(*mut TupleI32U8U8Allocator, *mut TypedDomainConceptVtable<TupleI32U8U8Allocator>, BitGenRef),
            unsafe fn(
                *mut TupleI32U8U8Allocator,
                *const TypedDomainConceptVtable<TupleI32U8U8Allocator>,
                *const CopyableAny,
            ),
            AggregateOfImplI32ArbitraryImpl,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8Allocator>::get_seeds_from_seed_provider(
            ret,
            this as *const FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8Allocator>,
        );
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleI32U8U8Allocator>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<tuple<i32>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I32_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<tuple<i32>>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<tuple<i32>>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I32_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple<i32>>::construct_copy::<
            unsafe fn(*mut TypedDomainConceptVtable<tuple<i32>>, BitGenRef) -> tuple<i32>,
            unsafe fn(*const TypedDomainConceptVtable<tuple<i32>>, *const CopyableAny) -> tuple<i32>,
            AggregateOfImplI32InRangeImpl,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverI32TupleDomain::get_seeds_from_seed_provider(ret, this as *const FixtureDriverI32TupleDomain);
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<tuple<i32>>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleFuzzExtMulPairwiseTreeSimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_4_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleFuzzExtMulPairwiseTreeSimd128>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleFuzzExtMulPairwiseTreeSimd128>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_4_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleFuzzExtMulPairwiseTreeSimd128>::construct_copy::<
            unsafe fn(
                *mut TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
                BitGenRef,
            ) -> TupleFuzzExtMulPairwiseTreeSimd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
                *const CopyableAny,
            ) -> TupleFuzzExtMulPairwiseTreeSimd128,
            AggregateOfImplSimd128ArrayAggregateOfImpl,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::get_seeds_from_seed_provider(ret, this as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>);
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleFuzzExtMulPairwiseTreeSimd128>(&raw const (*this).domain);
    }
}

pub type TypedFixtureDriverI32SetTuple = TypedFixtureDriver<tuple_2<SetI32Allocator, SetI32Allocator>>;

impl TypedFixtureDriverI32SetTuple {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I32_SET_TUPLE_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        DomainI32SetTuple::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut DomainI32SetTuple,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I32_SET_TUPLE_VTABLE.0.0.slots as *const rt::Table;
        DomainI32SetTuple::construct_copy::<
            unsafe fn(*mut tuple_2<SetI32Allocator, SetI32Allocator>, *mut TypedDomainConceptI32Set, BitGenRef),
            unsafe fn(
                *mut tuple_2<SetI32Allocator, SetI32Allocator>,
                *const TypedDomainConceptI32Set,
                *const CopyableAny,
            ),
            AggregateOfImplI32SetAssociativeContainerOfImpl,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverI32SetTupleDomain::get_seeds_from_seed_provider(
            ret,
            this as *const FixtureDriverI32SetTupleDomain,
        );
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<tuple_2<SetI32Allocator, SetI32Allocator>>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I8_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleStringBasicStringString>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleStringBasicStringString>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I8_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleStringBasicStringString>::construct_copy::<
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
            AggregateOfImplStringSequenceContainerOfImpl,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverStringNoFixture::get_seeds_from_seed_provider(ret, this as *const FixtureDriverStringNoFixture);
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleStringBasicStringString>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleFlagsFlagsU8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_U8_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleFlagsFlagsU8>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleFlagsFlagsU8>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_U8_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleFlagsFlagsU8>::construct_copy::<
            unsafe fn(*mut TupleFlagsFlagsU8, *mut TypedDomainConceptVtable<TupleFlagsFlagsU8>, BitGenRef),
            unsafe fn(*mut TupleFlagsFlagsU8, *const TypedDomainConceptVtable<TupleFlagsFlagsU8>, *const CopyableAny),
            AggregateOfImplPatternNodeU8,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverVtable::<RegExpOneByteTest, TupleFlagsFlagsU8>::get_seeds_from_seed_provider(
            ret,
            this as *const FixtureDriverVtable<RegExpOneByteTest, TupleFlagsFlagsU8>,
        );
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleFlagsFlagsU8>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleFlagsFlagsU16> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_U16_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleFlagsFlagsU16>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleFlagsFlagsU16>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_U16_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleFlagsFlagsU16>::construct_copy::<
            unsafe fn(*mut TupleFlagsFlagsU16, *mut TypedDomainConceptVtable<TupleFlagsFlagsU16>, BitGenRef),
            unsafe fn(*mut TupleFlagsFlagsU16, *const TypedDomainConceptVtable<TupleFlagsFlagsU16>, *const CopyableAny),
            AggregateOfImplPatternNodeU16,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverVtable::<RegExpTwoByteTest, TupleFlagsFlagsU16>::get_seeds_from_seed_provider(
            ret,
            this as *const FixtureDriverVtable<RegExpTwoByteTest, TupleFlagsFlagsU16>,
        );
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleFlagsFlagsU16>(&raw const (*this).domain);
    }
}

pub type TypedFixtureDriverString = TypedFixtureDriver<tuple<basic_string<i8>>>;

impl TypedFixtureDriverString {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_STRING_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        DomainString::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut DomainString,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_STRING_VTABLE.0.0.slots as *const rt::Table;
        DomainString::construct_copy_2(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        ((**(this as *const *const TypedFixtureDriverVtableString)).get_seeds_from_seed_provider)(ret, this);
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<tuple<basic_string<i8>>>(&raw const (*this).domain);
    }
}

pub type TypedFixtureDriverI32VectorTuple = TypedFixtureDriver<tuple_2<VectorI32Allocator, i32>>;

impl TypedFixtureDriverI32VectorTuple {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I32_VECTOR_TUPLE_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        DomainI32VectorTuple::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut DomainI32VectorTuple,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I32_VECTOR_TUPLE_VTABLE.0.0.slots as *const rt::Table;
        DomainI32VectorTuple::construct_copy::<
            unsafe fn(*mut tuple_2<VectorI32Allocator, i32>, *mut TypedDomainConceptI32, BitGenRef),
            unsafe fn(*mut tuple_2<VectorI32Allocator, i32>, *const TypedDomainConceptI32, *const CopyableAny),
            AggregateOfImplI32VectorSequenceContainerOfImpl,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverI32VectorTupleDomain::get_seeds_from_seed_provider(
            ret,
            this as *const FixtureDriverI32VectorTupleDomain,
        );
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<tuple_2<VectorI32Allocator, i32>>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<tuple<VectorModuleAllocator>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_MODULE_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<tuple<VectorModuleAllocator>>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<tuple<VectorModuleAllocator>>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_MODULE_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple<VectorModuleAllocator>>::construct_copy::<
            unsafe fn(
                *mut tuple<VectorModuleAllocator>,
                *mut TypedDomainConceptVtable<tuple<VectorModuleAllocator>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple<VectorModuleAllocator>,
                *const TypedDomainConceptVtable<tuple<VectorModuleAllocator>>,
                *const CopyableAny,
            ),
            AggregateOfImplModule,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverModule::get_seeds_from_seed_provider(ret, this as *const FixtureDriverModule);
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<tuple<VectorModuleAllocator>>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<tuple<ModuleGraphSpec>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<tuple<ModuleGraphSpec>>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<tuple<ModuleGraphSpec>>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE.0.0.slots as *const rt::Table;
        Domain::<tuple<ModuleGraphSpec>>::construct_copy::<
            unsafe fn(*mut tuple<ModuleGraphSpec>, *mut TypedDomainConceptVtable<tuple<ModuleGraphSpec>>, BitGenRef),
            unsafe fn(
                *mut tuple<ModuleGraphSpec>,
                *const TypedDomainConceptVtable<tuple<ModuleGraphSpec>>,
                *const CopyableAny,
            ),
            AggregateOfImplModuleGraphSpec,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverModuleGraphSpec::get_seeds_from_seed_provider(ret, this as *const FixtureDriverModuleGraphSpec);
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<tuple<ModuleGraphSpec>>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleSimd128ArraySimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_3_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleSimd128ArraySimd128>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleSimd128ArraySimd128>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_3_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleSimd128ArraySimd128>::construct_copy::<
            unsafe fn(*mut TypedDomainConceptVtable<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleSimd128ArraySimd128>,
                *const CopyableAny,
            ) -> TupleSimd128ArraySimd128,
            AggregateOfImplWasmOpcodeBool,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::get_seeds_from_seed_provider(
            ret,
            this as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>,
        );
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleSimd128ArraySimd128>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleFloat32_2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_WASM_OPCODE_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleFloat32_2>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleFloat32_2>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_WASM_OPCODE_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleFloat32_2>::construct_copy::<
            unsafe fn(*mut TypedDomainConceptVtable<TupleFloat32_2>, BitGenRef) -> TupleFloat32_2,
            unsafe fn(*const TypedDomainConceptVtable<TupleFloat32_2>, *const CopyableAny) -> TupleFloat32_2,
            AggregateOfImplWasmOpcode,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverVtable::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::get_seeds_from_seed_provider(
            ret,
            this as *const FixtureDriverVtable<Float32CrossCompilerDeterminismTest, TupleFloat32_2>,
        );
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleFloat32_2>(&raw const (*this).domain);
    }
}

pub type TypedFixtureDriverWasmOpcode = TypedFixtureDriver<tuple_2<WasmOpcode, Float32>>;

impl TypedFixtureDriverWasmOpcode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_WASM_OPCODE_2_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        DomainWasmOpcode::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut DomainWasmOpcode,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_WASM_OPCODE_2_VTABLE.0.0.slots as *const rt::Table;
        DomainWasmOpcode::construct_copy::<
            unsafe fn(*mut TypedDomainConceptFloat32, BitGenRef) -> tuple_2<WasmOpcode, Float32>,
            unsafe fn(*const TypedDomainConceptFloat32, *const CopyableAny) -> tuple_2<WasmOpcode, Float32>,
            AggregateOfImplWasmOpcodeWasmOpcode,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverWasmOpcode::get_seeds_from_seed_provider(ret, this as *const FixtureDriverWasmOpcode);
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<tuple_2<WasmOpcode, Float32>>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct_copy::<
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
            AggregateOfImplWasmOpcodeFuzzBinopOp,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_seeds_from_seed_provider(ret, this as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>);
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_U8_ARRAY_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleWasmOpcodeSimd128Simd128>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleWasmOpcodeSimd128Simd128>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_U8_ARRAY_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleWasmOpcodeSimd128Simd128>::construct_copy::<
            unsafe fn(
                *mut TypedDomainConceptVtable<TupleWasmOpcodeSimd128Simd128>,
                BitGenRef,
            ) -> TupleWasmOpcodeSimd128Simd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleWasmOpcodeSimd128Simd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeSimd128Simd128,
            AggregateOfImplWasmOpcodeSimd128,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::get_seeds_from_seed_provider(ret, this as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>);
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleWasmOpcodeSimd128Simd128>(&raw const (*this).domain);
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I32_2_VTABLE.0.0.slots as *const rt::Table;
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy_2(&raw mut (*this).domain);
        UntypedFixtureDriver::destroy(this as *mut UntypedFixtureDriver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domain: *mut Domain<TupleWasmOpcodeWasmOpcodeSimd128>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        *(this as *mut UntypedFixtureDriver) = UntypedFixtureDriver::new();
        (*this).base.vptr = &raw const TYPED_FIXTURE_DRIVER_I32_2_VTABLE.0.0.slots as *const rt::Table;
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::construct_copy::<
            unsafe fn(
                *mut TypedDomainConceptVtable<TupleWasmOpcodeWasmOpcodeSimd128>,
                BitGenRef,
            ) -> TupleWasmOpcodeWasmOpcodeSimd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleWasmOpcodeWasmOpcodeSimd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeWasmOpcodeSimd128,
            AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
        >(&raw mut (*this).domain, domain);
        (*this).seeds = VectorCopyableAnyAllocator::new_move(seeds);
        (*this).seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::get_seeds_from_seed_provider(ret, this as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>);
        let _seeds = rt::guard(ret);
        VectorCopyableAnyAllocator::reserve_5(
            ret,
            VectorCopyableAnyAllocator::size(ret)
                .wrapping_add(VectorCopyableAnyAllocator::size(&raw const (*this).seeds)),
        );
        VectorCopyableAnyAllocator::insert_with_last_copyable_any(
            ret,
            __wrap_iter::<*const CopyableAny>::from_ptr(VectorCopyableAnyAllocator::end(ret)),
            VectorCopyableAnyAllocator::begin_const(&raw const (*this).seeds),
            VectorCopyableAnyAllocator::end_const(&raw const (*this).seeds),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains(ret: *mut UntypedDomain, this: *const Self) {
        *ret = UntypedDomain::new::<TupleWasmOpcodeWasmOpcodeSimd128>(&raw const (*this).domain);
    }
}

impl<ValueType: Copy> TypedFixtureDriver<ValueType> {
    #[inline]
    pub unsafe fn seed_provider(this: *const Self) -> *const *mut rt::c_void { (*this).seed_provider }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFixtureDriverTuple<ValueType> {
    pub destroy: unsafe fn(*mut TypedFixtureDriver<ValueType>),
    pub delete: unsafe fn(*mut TypedFixtureDriver<ValueType>),
    pub run_fuzz_test: unsafe fn(*mut TypedFixtureDriver<ValueType>, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration: unsafe fn(*mut TypedFixtureDriver<ValueType>, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const TypedFixtureDriver<ValueType>, *mut MoveOnlyAny),
    pub get_seeds: unsafe fn(*mut VectorCopyableAnyAllocator, *const TypedFixtureDriver<ValueType>),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const TypedFixtureDriver<ValueType>),
    pub get_seeds_from_seed_provider: unsafe fn(*mut VectorCopyableAnyAllocator, *const TypedFixtureDriver<ValueType>),
    pub _of: std::marker::PhantomData<ValueType>,
}

pub static TYPED_FIXTURE_DRIVER_U8_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverTuple<TupleI32U8U8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverTuple::<TupleI32U8U8> {
            destroy: TypedFixtureDriver::<TupleI32U8U8>::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriver::<TupleI32U8U8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriver::<TupleI32U8U8>::get_seeds,
            get_domains: TypedFixtureDriver::<TupleI32U8U8>::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_U8_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverTuple<TupleI32U8U8Allocator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverTuple::<TupleI32U8U8Allocator> {
            destroy: TypedFixtureDriver::<TupleI32U8U8Allocator>::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriver::<TupleI32U8U8Allocator>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriver::<TupleI32U8U8Allocator>::get_seeds,
            get_domains: TypedFixtureDriver::<TupleI32U8U8Allocator>::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_I32_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverTuple<tuple<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverTuple::<tuple<i32>> {
            destroy: TypedFixtureDriver::<tuple<i32>>::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriver::<tuple<i32>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriver::<tuple<i32>>::get_seeds,
            get_domains: TypedFixtureDriver::<tuple<i32>>::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_4_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverTuple<TupleFuzzExtMulPairwiseTreeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverTuple::<TupleFuzzExtMulPairwiseTreeSimd128> {
        destroy: TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::get_seeds,
        get_domains: TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub type TypedFixtureDriverVtableI32SetTuple = TypedFixtureDriverTuple<tuple_2<SetI32Allocator, SetI32Allocator>>;

pub static TYPED_FIXTURE_DRIVER_I32_SET_TUPLE_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtableI32SetTuple>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverVtableI32SetTuple {
            destroy: TypedFixtureDriverI32SetTuple::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriverI32SetTuple::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriverI32SetTuple::get_seeds,
            get_domains: TypedFixtureDriverI32SetTuple::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_I8_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverTuple<TupleStringBasicStringString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverTuple::<TupleStringBasicStringString> {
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
        get_seeds: TypedFixtureDriver::<TupleStringBasicStringString>::get_seeds,
        get_domains: TypedFixtureDriver::<TupleStringBasicStringString>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_U8_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverTuple<TupleFlagsFlagsU8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverTuple::<TupleFlagsFlagsU8> {
        destroy: TypedFixtureDriver::<TupleFlagsFlagsU8>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleFlagsFlagsU8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleFlagsFlagsU8>::get_seeds,
        get_domains: TypedFixtureDriver::<TupleFlagsFlagsU8>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_U16_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverTuple<TupleFlagsFlagsU16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverTuple::<TupleFlagsFlagsU16> {
        destroy: TypedFixtureDriver::<TupleFlagsFlagsU16>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<TupleFlagsFlagsU16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<TupleFlagsFlagsU16>::get_seeds,
        get_domains: TypedFixtureDriver::<TupleFlagsFlagsU16>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub type TypedFixtureDriverVtableString = TypedFixtureDriverTuple<tuple<basic_string<i8>>>;

pub static TYPED_FIXTURE_DRIVER_STRING_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtableString>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverVtableString {
            destroy: TypedFixtureDriverString::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriverString::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriverString::get_seeds,
            get_domains: TypedFixtureDriverString::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub type TypedFixtureDriverVtableI32VectorTuple = TypedFixtureDriverTuple<tuple_2<VectorI32Allocator, i32>>;

pub static TYPED_FIXTURE_DRIVER_I32_VECTOR_TUPLE_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtableI32VectorTuple>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverVtableI32VectorTuple {
        destroy: TypedFixtureDriverI32VectorTuple::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriverI32VectorTuple::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriverI32VectorTuple::get_seeds,
        get_domains: TypedFixtureDriverI32VectorTuple::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_MODULE_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverTuple<tuple<VectorModuleAllocator>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverTuple::<tuple<VectorModuleAllocator>> {
        destroy: TypedFixtureDriver::<tuple<VectorModuleAllocator>>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple<VectorModuleAllocator>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<tuple<VectorModuleAllocator>>::get_seeds,
        get_domains: TypedFixtureDriver::<tuple<VectorModuleAllocator>>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverTuple<tuple<ModuleGraphSpec>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverTuple::<tuple<ModuleGraphSpec>> {
        destroy: TypedFixtureDriver::<tuple<ModuleGraphSpec>>::destroy,
        delete: |p0| unsafe {
            TypedFixtureDriver::<tuple<ModuleGraphSpec>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: TypedFixtureDriver::<tuple<ModuleGraphSpec>>::get_seeds,
        get_domains: TypedFixtureDriver::<tuple<ModuleGraphSpec>>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_3_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverTuple<TupleSimd128ArraySimd128>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverTuple::<TupleSimd128ArraySimd128> {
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
            get_seeds: TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_seeds,
            get_domains: TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_WASM_OPCODE_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverTuple<TupleFloat32_2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverTuple::<TupleFloat32_2> {
            destroy: TypedFixtureDriver::<TupleFloat32_2>::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriver::<TupleFloat32_2>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriver::<TupleFloat32_2>::get_seeds,
            get_domains: TypedFixtureDriver::<TupleFloat32_2>::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub type TypedFixtureDriverVtableWasmOpcode = TypedFixtureDriverTuple<tuple_2<WasmOpcode, Float32>>;

pub static TYPED_FIXTURE_DRIVER_WASM_OPCODE_2_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtableWasmOpcode>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFixtureDriverVtableWasmOpcode {
            destroy: TypedFixtureDriverWasmOpcode::destroy,
            delete: |p0| unsafe {
                TypedFixtureDriverWasmOpcode::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: TypedFixtureDriverWasmOpcode::get_seeds,
            get_domains: TypedFixtureDriverWasmOpcode::get_domains,
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverTuple<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverTuple::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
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
        get_seeds: TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_seeds,
        get_domains: TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_U8_ARRAY_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverTuple<TupleWasmOpcodeSimd128Simd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverTuple::<TupleWasmOpcodeSimd128Simd128> {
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
        get_seeds: TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_seeds,
        get_domains: TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I32_2_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverTuple<TupleWasmOpcodeWasmOpcodeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFixtureDriverTuple::<TupleWasmOpcodeWasmOpcodeSimd128> {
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
        get_seeds: TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_seeds,
        get_domains: TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_domains,
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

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
pub struct FixtureDriverVtable<Fixture, T> {
    pub base: TypedFixtureDriver<T>,
    /// The fixture managed by the fixture driver.
    pub fixture: unique_ptr<Fixture, default_delete<Fixture>>,
    pub target_function: rt::MemberFn,
    pub _of: std::marker::PhantomData<T>,
}

impl FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_U8_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrModuleGenerationTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleI32U8U8>::destroy(this as *mut TypedFixtureDriver<TupleI32U8U8>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleI32U8U8>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleI32U8U8>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleI32U8U8>::construct_copy::<
                unsafe fn(*mut TupleI32U8U8, *mut TypedDomainConceptVtable<TupleI32U8U8>, BitGenRef),
                unsafe fn(*mut TupleI32U8U8, *const TypedDomainConceptVtable<TupleI32U8U8>, *const CopyableAny),
                AggregateOfImplI32ArbitraryImplBool,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleI32U8U8>::construct(
                this as *mut TypedFixtureDriver<TupleI32U8U8>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_U8_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrModuleGenerationTest::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<ModuleGenerationTest, default_delete<ModuleGenerationTest>>(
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
        apply_4::<
            *mut FixtureDriverTestClosure<ModuleGenerationTest, TupleI32U8U8>,
            *mut TupleI32U8U8,
            FixtureDriverTestClosure<ModuleGenerationTest, TupleI32U8U8>,
            *mut TupleI32U8U8,
        >(
            &mut FixtureDriverTestClosure::<ModuleGenerationTest, TupleI32U8U8> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<TupleI32U8U8>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleI32U8U8>::seed_provider(this as *const TypedFixtureDriver<TupleI32U8U8>))
            .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

impl FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_U8_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrModuleGenerationTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleI32U8U8Allocator>::destroy(this as *mut TypedFixtureDriver<TupleI32U8U8Allocator>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleI32U8U8Allocator>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleI32U8U8Allocator>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleI32U8U8Allocator>::construct_copy::<
                unsafe fn(*mut TupleI32U8U8Allocator, *mut TypedDomainConceptVtable<TupleI32U8U8Allocator>, BitGenRef),
                unsafe fn(
                    *mut TupleI32U8U8Allocator,
                    *const TypedDomainConceptVtable<TupleI32U8U8Allocator>,
                    *const CopyableAny,
                ),
                AggregateOfImplI32ArbitraryImpl,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleI32U8U8Allocator>::construct(
                this as *mut TypedFixtureDriver<TupleI32U8U8Allocator>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_U8_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrModuleGenerationTest::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<ModuleGenerationTest, default_delete<ModuleGenerationTest>>(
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
        apply_3::<
            *mut FixtureDriverTestClosure<ModuleGenerationTest, TupleI32U8U8Allocator>,
            *mut TupleI32U8U8Allocator,
            FixtureDriverTestClosure<ModuleGenerationTest, TupleI32U8U8Allocator>,
            *mut TupleI32U8U8Allocator,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            &mut FixtureDriverTestClosure::<ModuleGenerationTest, TupleI32U8U8Allocator> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<TupleI32U8U8Allocator>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleI32U8U8Allocator>::seed_provider(
            this as *const TypedFixtureDriver<TupleI32U8U8Allocator>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

pub type FixtureDriverI32TupleDomain = FixtureDriverVtable<SimplifiedLoweringFuzzTest, tuple<i32>>;

impl FixtureDriverI32TupleDomain {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I32_TUPLE_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrSimplifiedLoweringFuzzTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<tuple<i32>>::destroy(this as *mut TypedFixtureDriver<tuple<i32>>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple<i32>>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<tuple<i32>>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<tuple<i32>>::construct_copy::<
                unsafe fn(*mut TypedDomainConceptVtable<tuple<i32>>, BitGenRef) -> tuple<i32>,
                unsafe fn(*const TypedDomainConceptVtable<tuple<i32>>, *const CopyableAny) -> tuple<i32>,
                AggregateOfImplI32InRangeImpl,
            >(t.p(), domain);
            TypedFixtureDriver::<tuple<i32>>::construct(
                this as *mut TypedFixtureDriver<tuple<i32>>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I32_TUPLE_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrSimplifiedLoweringFuzzTest::new();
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
        apply_i32_tuple_ref(
            &mut FixtureDriverTestClosureI32TupleDomain { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as::<tuple<i32>>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<tuple<i32>>::seed_provider(this as *const TypedFixtureDriver<tuple<i32>>)).is_null() {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

impl FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_4_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrSimdCrossCompilerDeterminismTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::destroy(
            this as *mut TypedFixtureDriver<TupleFuzzExtMulPairwiseTreeSimd128>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleFuzzExtMulPairwiseTreeSimd128>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleFuzzExtMulPairwiseTreeSimd128>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleFuzzExtMulPairwiseTreeSimd128>::construct_copy::<
                unsafe fn(
                    *mut TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
                    BitGenRef,
                ) -> TupleFuzzExtMulPairwiseTreeSimd128,
                unsafe fn(
                    *const TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
                    *const CopyableAny,
                ) -> TupleFuzzExtMulPairwiseTreeSimd128,
                AggregateOfImplSimd128ArrayAggregateOfImpl,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::construct(
                this as *mut TypedFixtureDriver<TupleFuzzExtMulPairwiseTreeSimd128>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_4_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrSimdCrossCompilerDeterminismTest::new();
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
        apply_4::<
            *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>,
            *mut TupleFuzzExtMulPairwiseTreeSimd128,
            FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>,
            *mut TupleFuzzExtMulPairwiseTreeSimd128,
        >(
            &mut FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<TupleFuzzExtMulPairwiseTreeSimd128>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::seed_provider(
            this as *const TypedFixtureDriver<TupleFuzzExtMulPairwiseTreeSimd128>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

pub type FixtureDriverI32SetTupleDomain =
    FixtureDriverVtable<SafepointTableFuzzTest, tuple_2<SetI32Allocator, SetI32Allocator>>;

impl FixtureDriverI32SetTupleDomain {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I32_SET_TUPLE_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrSafepointTableFuzzTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriverI32SetTuple::destroy(this as *mut TypedFixtureDriverI32SetTuple);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut DomainI32SetTuple,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, DomainI32SetTuple);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            DomainI32SetTuple::construct_copy::<
                unsafe fn(*mut tuple_2<SetI32Allocator, SetI32Allocator>, *mut TypedDomainConceptI32Set, BitGenRef),
                unsafe fn(
                    *mut tuple_2<SetI32Allocator, SetI32Allocator>,
                    *const TypedDomainConceptI32Set,
                    *const CopyableAny,
                ),
                AggregateOfImplI32SetAssociativeContainerOfImpl,
            >(t.p(), domain);
            TypedFixtureDriverI32SetTuple::construct(
                this as *mut TypedFixtureDriverI32SetTuple,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I32_SET_TUPLE_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrSafepointTableFuzzTest::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<SafepointTableFuzzTest, default_delete<SafepointTableFuzzTest>>(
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
        apply_2::<
            *mut FixtureDriverTestClosureI32SetTupleDomain,
            *mut tuple_2<SetI32Allocator, SetI32Allocator>,
            FixtureDriverTestClosureI32SetTupleDomain,
            *mut tuple_2<SetI32Allocator, SetI32Allocator>,
            0,
            0,
            0,
            0,
            *mut SetI32Allocator,
            *mut SetI32Allocator,
        >(
            &mut FixtureDriverTestClosureI32SetTupleDomain { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as::<tuple_2<SetI32Allocator, SetI32Allocator>>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriverI32SetTuple::seed_provider(this as *const TypedFixtureDriverI32SetTuple)).is_null() {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

impl FixtureDriverVtable<RegExpOneByteTest, TupleFlagsFlagsU8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I8_REGEXP_ONE_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrRegExpOneByteTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleFlagsFlagsU8>::destroy(this as *mut TypedFixtureDriver<TupleFlagsFlagsU8>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleFlagsFlagsU8>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleFlagsFlagsU8>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleFlagsFlagsU8>::construct_copy::<
                unsafe fn(*mut TupleFlagsFlagsU8, *mut TypedDomainConceptVtable<TupleFlagsFlagsU8>, BitGenRef),
                unsafe fn(
                    *mut TupleFlagsFlagsU8,
                    *const TypedDomainConceptVtable<TupleFlagsFlagsU8>,
                    *const CopyableAny,
                ),
                AggregateOfImplPatternNodeU8,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleFlagsFlagsU8>::construct(
                this as *mut TypedFixtureDriver<TupleFlagsFlagsU8>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I8_REGEXP_ONE_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrRegExpOneByteTest::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<RegExpOneByteTest, default_delete<RegExpOneByteTest>>(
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
        apply_3::<
            *mut FixtureDriverTestClosure<RegExpOneByteTest, TupleFlagsFlagsU8>,
            *mut TupleFlagsFlagsU8,
            FixtureDriverTestClosure<RegExpOneByteTest, TupleFlagsFlagsU8>,
            *mut TupleFlagsFlagsU8,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            &mut FixtureDriverTestClosure::<RegExpOneByteTest, TupleFlagsFlagsU8> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<TupleFlagsFlagsU8>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleFlagsFlagsU8>::seed_provider(
            this as *const TypedFixtureDriver<TupleFlagsFlagsU8>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

impl FixtureDriverVtable<RegExpTwoByteTest, TupleFlagsFlagsU16> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I8_REGEXP_TWO_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrRegExpTwoByteTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleFlagsFlagsU16>::destroy(this as *mut TypedFixtureDriver<TupleFlagsFlagsU16>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleFlagsFlagsU16>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleFlagsFlagsU16>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleFlagsFlagsU16>::construct_copy::<
                unsafe fn(*mut TupleFlagsFlagsU16, *mut TypedDomainConceptVtable<TupleFlagsFlagsU16>, BitGenRef),
                unsafe fn(
                    *mut TupleFlagsFlagsU16,
                    *const TypedDomainConceptVtable<TupleFlagsFlagsU16>,
                    *const CopyableAny,
                ),
                AggregateOfImplPatternNodeU16,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleFlagsFlagsU16>::construct(
                this as *mut TypedFixtureDriver<TupleFlagsFlagsU16>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I8_REGEXP_TWO_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrRegExpTwoByteTest::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<RegExpTwoByteTest, default_delete<RegExpTwoByteTest>>(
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
        apply_3::<
            *mut FixtureDriverTestClosure<RegExpTwoByteTest, TupleFlagsFlagsU16>,
            *mut TupleFlagsFlagsU16,
            FixtureDriverTestClosure<RegExpTwoByteTest, TupleFlagsFlagsU16>,
            *mut TupleFlagsFlagsU16,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            &mut FixtureDriverTestClosure::<RegExpTwoByteTest, TupleFlagsFlagsU16> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<TupleFlagsFlagsU16>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleFlagsFlagsU16>::seed_provider(
            this as *const TypedFixtureDriver<TupleFlagsFlagsU16>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

pub type FixtureDriverStringJSONTest = FixtureDriverVtable<JSONTest, tuple<basic_string<i8>>>;

impl FixtureDriverStringJSONTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_STRING_JSON_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrJSONTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriverString::destroy(this as *mut TypedFixtureDriverString);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut DomainString,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, DomainString);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            DomainString::construct_copy_2(t.p(), domain);
            TypedFixtureDriverString::construct(
                this as *mut TypedFixtureDriverString,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_STRING_JSON_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrJSONTest::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<JSONTest, default_delete<JSONTest>>(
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
        apply_test_closure::<FixtureDriverTestClosureStringJSONTest, basic_string<i8>>(
            &mut FixtureDriverTestClosureStringJSONTest { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as::<tuple<basic_string<i8>>>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriverString::seed_provider(this as *const TypedFixtureDriverString)).is_null() {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

pub type FixtureDriverModule = FixtureDriverVtable<TypeCanonicalizerTest, tuple<VectorModuleAllocator>>;

impl FixtureDriverModule {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_MODULE_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrTypeCanonicalizerTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<tuple<VectorModuleAllocator>>::destroy(
            this as *mut TypedFixtureDriver<tuple<VectorModuleAllocator>>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple<VectorModuleAllocator>>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<tuple<VectorModuleAllocator>>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<tuple<VectorModuleAllocator>>::construct_copy::<
                unsafe fn(
                    *mut tuple<VectorModuleAllocator>,
                    *mut TypedDomainConceptVtable<tuple<VectorModuleAllocator>>,
                    BitGenRef,
                ),
                unsafe fn(
                    *mut tuple<VectorModuleAllocator>,
                    *const TypedDomainConceptVtable<tuple<VectorModuleAllocator>>,
                    *const CopyableAny,
                ),
                AggregateOfImplModule,
            >(t.p(), domain);
            TypedFixtureDriver::<tuple<VectorModuleAllocator>>::construct(
                this as *mut TypedFixtureDriver<tuple<VectorModuleAllocator>>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_MODULE_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrTypeCanonicalizerTest::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<TypeCanonicalizerTest, default_delete<TypeCanonicalizerTest>>(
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
        apply_test_closure::<FixtureDriverTestClosureModule, VectorModuleAllocator>(
            &mut FixtureDriverTestClosureModule { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as::<tuple<VectorModuleAllocator>>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<tuple<VectorModuleAllocator>>::seed_provider(
            this as *const TypedFixtureDriver<tuple<VectorModuleAllocator>>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

pub type FixtureDriverModuleGraphSpec = FixtureDriverVtable<ModuleGraphFuzzTest, tuple<ModuleGraphSpec>>;

impl FixtureDriverModuleGraphSpec {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrModuleGraphFuzzTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<tuple<ModuleGraphSpec>>::destroy(this as *mut TypedFixtureDriver<tuple<ModuleGraphSpec>>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<tuple<ModuleGraphSpec>>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<tuple<ModuleGraphSpec>>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<tuple<ModuleGraphSpec>>::construct_copy::<
                unsafe fn(
                    *mut tuple<ModuleGraphSpec>,
                    *mut TypedDomainConceptVtable<tuple<ModuleGraphSpec>>,
                    BitGenRef,
                ),
                unsafe fn(
                    *mut tuple<ModuleGraphSpec>,
                    *const TypedDomainConceptVtable<tuple<ModuleGraphSpec>>,
                    *const CopyableAny,
                ),
                AggregateOfImplModuleGraphSpec,
            >(t.p(), domain);
            TypedFixtureDriver::<tuple<ModuleGraphSpec>>::construct(
                this as *mut TypedFixtureDriver<tuple<ModuleGraphSpec>>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrModuleGraphFuzzTest::new();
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
            &mut FixtureDriverTestClosureModuleGraphSpec { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as::<tuple<ModuleGraphSpec>>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<tuple<ModuleGraphSpec>>::seed_provider(
            this as *const TypedFixtureDriver<tuple<ModuleGraphSpec>>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

impl FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_3_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrSimdCrossCompilerDeterminismTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleSimd128ArraySimd128>::destroy(
            this as *mut TypedFixtureDriver<TupleSimd128ArraySimd128>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleSimd128ArraySimd128>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleSimd128ArraySimd128>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleSimd128ArraySimd128>::construct_copy::<
                unsafe fn(
                    *mut TypedDomainConceptVtable<TupleSimd128ArraySimd128>,
                    BitGenRef,
                ) -> TupleSimd128ArraySimd128,
                unsafe fn(
                    *const TypedDomainConceptVtable<TupleSimd128ArraySimd128>,
                    *const CopyableAny,
                ) -> TupleSimd128ArraySimd128,
                AggregateOfImplWasmOpcodeBool,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleSimd128ArraySimd128>::construct(
                this as *mut TypedFixtureDriver<TupleSimd128ArraySimd128>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_3_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrSimdCrossCompilerDeterminismTest::new();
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
        apply_4::<
            *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>,
            *mut TupleSimd128ArraySimd128,
            FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>,
            *mut TupleSimd128ArraySimd128,
        >(
            &mut FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<TupleSimd128ArraySimd128>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleSimd128ArraySimd128>::seed_provider(
            this as *const TypedFixtureDriver<TupleSimd128ArraySimd128>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

impl FixtureDriverVtable<Float32CrossCompilerDeterminismTest, TupleFloat32_2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrFloat32CrossCompilerDeterminismTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleFloat32_2>::destroy(this as *mut TypedFixtureDriver<TupleFloat32_2>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleFloat32_2>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleFloat32_2>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleFloat32_2>::construct_copy::<
                unsafe fn(*mut TypedDomainConceptVtable<TupleFloat32_2>, BitGenRef) -> TupleFloat32_2,
                unsafe fn(*const TypedDomainConceptVtable<TupleFloat32_2>, *const CopyableAny) -> TupleFloat32_2,
                AggregateOfImplWasmOpcode,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleFloat32_2>::construct(
                this as *mut TypedFixtureDriver<TupleFloat32_2>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrFloat32CrossCompilerDeterminismTest::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<Float32CrossCompilerDeterminismTest, default_delete<Float32CrossCompilerDeterminismTest>>(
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
        apply_3::<
            *mut FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, TupleFloat32_2>,
            *mut TupleFloat32_2,
            FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, TupleFloat32_2>,
            *mut TupleFloat32_2,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            &mut FixtureDriverTestClosure::<Float32CrossCompilerDeterminismTest, TupleFloat32_2> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<TupleFloat32_2>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleFloat32_2>::seed_provider(this as *const TypedFixtureDriver<TupleFloat32_2>))
            .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

pub type FixtureDriverWasmOpcode =
    FixtureDriverVtable<Float32CrossCompilerDeterminismTest, tuple_2<WasmOpcode, Float32>>;

impl FixtureDriverWasmOpcode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_WASM_OPCODE_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrFloat32CrossCompilerDeterminismTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriverWasmOpcode::destroy(this as *mut TypedFixtureDriverWasmOpcode);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut DomainWasmOpcode,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, DomainWasmOpcode);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            DomainWasmOpcode::construct_copy::<
                unsafe fn(*mut TypedDomainConceptFloat32, BitGenRef) -> tuple_2<WasmOpcode, Float32>,
                unsafe fn(*const TypedDomainConceptFloat32, *const CopyableAny) -> tuple_2<WasmOpcode, Float32>,
                AggregateOfImplWasmOpcodeWasmOpcode,
            >(t.p(), domain);
            TypedFixtureDriverWasmOpcode::construct(
                this as *mut TypedFixtureDriverWasmOpcode,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_WASM_OPCODE_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrFloat32CrossCompilerDeterminismTest::new();
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!eq_unique_ptr::<Float32CrossCompilerDeterminismTest, default_delete<Float32CrossCompilerDeterminismTest>>(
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
        apply_2::<
            *mut FixtureDriverTestClosureWasmOpcode,
            *mut tuple_2<WasmOpcode, Float32>,
            FixtureDriverTestClosureWasmOpcode,
            *mut tuple_2<WasmOpcode, Float32>,
            0,
            0,
            0,
            0,
            *mut WasmOpcode,
            *mut Float32,
        >(
            &mut FixtureDriverTestClosureWasmOpcode { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as::<tuple_2<WasmOpcode, Float32>>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriverWasmOpcode::seed_provider(this as *const TypedFixtureDriverWasmOpcode)).is_null() {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

impl FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrSimdCrossCompilerDeterminismTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(
            this as *mut TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct_copy::<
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
                AggregateOfImplWasmOpcodeFuzzBinopOp,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct(
                this as *mut TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrSimdCrossCompilerDeterminismTest::new();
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
        apply_4::<
            *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        >(
            &mut FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::seed_provider(
            this as *const TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

impl FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_U8_ARRAY_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrSimdCrossCompilerDeterminismTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::destroy(
            this as *mut TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleWasmOpcodeSimd128Simd128>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleWasmOpcodeSimd128Simd128>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleWasmOpcodeSimd128Simd128>::construct_copy::<
                unsafe fn(
                    *mut TypedDomainConceptVtable<TupleWasmOpcodeSimd128Simd128>,
                    BitGenRef,
                ) -> TupleWasmOpcodeSimd128Simd128,
                unsafe fn(
                    *const TypedDomainConceptVtable<TupleWasmOpcodeSimd128Simd128>,
                    *const CopyableAny,
                ) -> TupleWasmOpcodeSimd128Simd128,
                AggregateOfImplWasmOpcodeSimd128,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::construct(
                this as *mut TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_U8_ARRAY_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrSimdCrossCompilerDeterminismTest::new();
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
        apply_move_5::<
            FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
            *mut TupleWasmOpcodeSimd128Simd128,
        >(
            &mut FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<TupleWasmOpcodeSimd128Simd128>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::seed_provider(
            this as *const TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

impl FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I32_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrSimdCrossCompilerDeterminismTest::destroy::<(), (), ()>(&raw mut (*this).fixture);
        TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy(
            this as *mut TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: rt::MemberFn,
        domain: *mut Domain<TupleWasmOpcodeWasmOpcodeSimd128>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleWasmOpcodeWasmOpcodeSimd128>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::construct_copy::<
                unsafe fn(
                    *mut TypedDomainConceptVtable<TupleWasmOpcodeWasmOpcodeSimd128>,
                    BitGenRef,
                ) -> TupleWasmOpcodeWasmOpcodeSimd128,
                unsafe fn(
                    *const TypedDomainConceptVtable<TupleWasmOpcodeWasmOpcodeSimd128>,
                    *const CopyableAny,
                ) -> TupleWasmOpcodeWasmOpcodeSimd128,
                AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::construct(
                this as *mut TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).fixture = UniquePtrSimdCrossCompilerDeterminismTest::new();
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
        apply_wasm_opcode_tuple_ref(
            &mut FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<TupleWasmOpcodeWasmOpcodeSimd128>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::seed_provider(
            this as *const TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverTestClosure<Fixture, T> {
    pub this_: *const FixtureDriverVtable<Fixture, T>,
    pub _of: std::marker::PhantomData<T>,
}

impl FixtureDriverTestClosure<ModuleGenerationTest, TupleI32U8U8> {
    #[inline]
    pub unsafe fn call_u8(
        this: *const Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut VectorWasmType,
        args_4: *mut bool,
    ) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_)
            .target_function
            .get::<unsafe fn(*mut ModuleGenerationTest, i32, i32, *const VectorWasmType, bool), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<i32>(args),
            *force_vector_for_string_view::<i32>(args_2),
            force_vector_for_string_view::<VectorWasmType>(args_3),
            *force_vector_for_string_view::<bool>(args_4),
        );
    }
}

impl FixtureDriverTestClosure<ModuleGenerationTest, TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, args: *mut i32, args_2: *mut i32, args_3: *mut VectorWasmType) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_)
            .target_function
            .get::<unsafe fn(*mut ModuleGenerationTest, i32, i32, *const VectorWasmType), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<i32>(args),
            *force_vector_for_string_view::<i32>(args_2),
            force_vector_for_string_view::<VectorWasmType>(args_3),
        );
    }
}

impl FixtureDriverTestClosureI32TupleDomain {
    #[inline]
    pub unsafe fn call_simplified_lowering_fuzz_test(this: *const Self, args: *mut i32) {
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

impl FixtureDriverTestClosureI32SetTupleDomain {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, args: *mut SetI32Allocator, args_2: *mut SetI32Allocator) {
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
    FixtureDriverTestClosure<Fixture, tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>>
{
    #[inline]
    pub unsafe fn call_vector_ref(
        this: *const Self,
        args: *mut basic_string<i8>,
        args_2: *mut FlagsPropertyHandlerFlags,
        args_3: *mut vector<T, allocator<T>>,
    ) {
        let object = (*(*this).this_).fixture.get() as *mut RegExpTestVtable<T>;
        (*(*this).this_).target_function.get::<unsafe fn(
            *mut RegExpTestVtable<T>,
            *const basic_string<i8>,
            *const FlagsPropertyHandlerFlags,
            *const vector<T, allocator<T>>,
        ), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            force_vector_for_string_view::<basic_string<i8>>(args),
            force_vector_for_string_view::<FlagsPropertyHandlerFlags>(args_2),
            force_vector_for_string_view::<vector<T, allocator<T>>>(args_3),
        );
    }
}

impl<Fixture: Copy, T: Copy> FixtureDriverTestClosure<Fixture, tuple<T>> {
    #[inline]
    pub unsafe fn call_2(this: *const Self, args: *mut T) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_).target_function.get::<unsafe fn(*mut Fixture, *const T), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            force_vector_for_string_view::<T>(args),
        );
    }
}

impl FixtureDriverTestClosureModuleGraphSpec {
    #[inline]
    pub unsafe fn call_module_graph_fuzz_test(this: *const Self, args: *mut ModuleGraphSpec) {
        let object = (*(*this).this_).fixture.get() as *mut ModuleGraphTest;
        (*(*this).this_).target_function.get::<unsafe fn(*mut ModuleGraphTest, *const ModuleGraphSpec), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            force_vector_for_string_view::<ModuleGraphSpec>(args),
        );
    }
}

impl FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, TupleFloat32_2> {
    #[inline]
    pub unsafe fn call_float32(this: *const Self, args: *mut WasmOpcode, args_2: *mut Float32, args_3: *mut Float32) {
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

impl FixtureDriverTestClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_wasm_opcode_tuple_domain(this: *const Self, args: *mut WasmOpcode, args_2: *mut Float32) {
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
    pub unsafe fn call_simd128(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut WasmOpcode,
        args_3: *mut Simd128,
        args_4: *mut VectorFuzzBinopOpAllocator,
    ) {
        let object = (*(*this).this_).fixture.get();
        (*(*this).this_).target_function.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            WasmOpcode,
            WasmOpcode,
            Simd128,
            *mut VectorFuzzBinopOpAllocator,
        ), _>(object)(
            (*(*this).this_).target_function.adjust(object),
            *force_vector_for_string_view::<WasmOpcode>(args),
            *force_vector_for_string_view::<WasmOpcode>(args_2),
            *force_vector_for_string_view::<Simd128>(args_3),
            &mut rt::scoped(VectorFuzzBinopOpAllocator::new_move(force_vector_for_string_view::<
                VectorFuzzBinopOpAllocator,
            >(args_4)))
            .0,
        );
    }
}

impl FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn call_wasm_opcode_ref(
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
    pub unsafe fn call_wasm_opcode_ref(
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
pub struct FixtureDriverVtableTupleDomain<Fixture, T> {
    pub destroy: unsafe fn(*mut FixtureDriverVtable<Fixture, T>),
    pub delete: unsafe fn(*mut FixtureDriverVtable<Fixture, T>),
    pub run_fuzz_test: unsafe fn(*mut FixtureDriverVtable<Fixture, T>, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration: unsafe fn(*mut FixtureDriverVtable<Fixture, T>, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const FixtureDriverVtable<Fixture, T>, *mut MoveOnlyAny),
    pub get_seeds: unsafe fn(*mut VectorCopyableAnyAllocator, *const FixtureDriverVtable<Fixture, T>),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const FixtureDriverVtable<Fixture, T>),
    pub get_seeds_from_seed_provider:
        unsafe fn(*mut VectorCopyableAnyAllocator, *const FixtureDriverVtable<Fixture, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub static FIXTURE_DRIVER_U8_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomain<ModuleGenerationTest, TupleI32U8U8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableTupleDomain::<ModuleGenerationTest, TupleI32U8U8> {
        destroy: FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8>::destroy,
        delete: |p0| unsafe {
            FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32U8U8>::get_seeds(p0, p1 as *const TypedFixtureDriver<TupleI32U8U8>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32U8U8>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleI32U8U8>)
        },
        get_seeds_from_seed_provider:
            FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8>::get_seeds_from_seed_provider,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_U8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomain<ModuleGenerationTest, TupleI32U8U8Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableTupleDomain::<ModuleGenerationTest, TupleI32U8U8Allocator> {
        destroy: FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8Allocator>::destroy,
        delete: |p0| unsafe {
            FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8Allocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8Allocator>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32U8U8Allocator>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<TupleI32U8U8Allocator>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32U8U8Allocator>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleI32U8U8Allocator>,
            )
        },
        get_seeds_from_seed_provider:
            FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8Allocator>::get_seeds_from_seed_provider,
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverVtableI32TupleDomain = FixtureDriverVtableTupleDomain<SimplifiedLoweringFuzzTest, tuple<i32>>;

pub static FIXTURE_DRIVER_I32_TUPLE_DOMAIN_VTABLE: rt::Const<(rt::VTable<FixtureDriverVtableI32TupleDomain>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverVtableI32TupleDomain {
            destroy: FixtureDriverI32TupleDomain::destroy,
            delete: |p0| unsafe {
                FixtureDriverI32TupleDomain::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverI32TupleDomain::test,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple<i32>>::get_seeds(p0, p1 as *const TypedFixtureDriver<tuple<i32>>)
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple<i32>>::get_domains(p0, p1 as *const TypedFixtureDriver<tuple<i32>>)
            },
            get_seeds_from_seed_provider: FixtureDriverI32TupleDomain::get_seeds_from_seed_provider,
            _of: std::marker::PhantomData,
        },
    },));

pub static FIXTURE_DRIVER_4_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomain<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableTupleDomain::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128> {
        destroy: FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::destroy,
        delete: |p0| unsafe {
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<TupleFuzzExtMulPairwiseTreeSimd128>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleFuzzExtMulPairwiseTreeSimd128>,
            )
        },
        get_seeds_from_seed_provider: FixtureDriverVtable::<
            SimdCrossCompilerDeterminismTest,
            TupleFuzzExtMulPairwiseTreeSimd128,
        >::get_seeds_from_seed_provider,
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverVtableI32SetTupleDomain =
    FixtureDriverVtableTupleDomain<SafepointTableFuzzTest, tuple_2<SetI32Allocator, SetI32Allocator>>;

pub static FIXTURE_DRIVER_I32_SET_TUPLE_DOMAIN_VTABLE: rt::Const<(rt::VTable<FixtureDriverVtableI32SetTupleDomain>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverVtableI32SetTupleDomain {
            destroy: FixtureDriverI32SetTupleDomain::destroy,
            delete: |p0| unsafe {
                FixtureDriverI32SetTupleDomain::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverI32SetTupleDomain::test,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriverI32SetTuple::get_seeds(p0, p1 as *const TypedFixtureDriverI32SetTuple)
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriverI32SetTuple::get_domains(p0, p1 as *const TypedFixtureDriverI32SetTuple)
            },
            get_seeds_from_seed_provider: FixtureDriverI32SetTupleDomain::get_seeds_from_seed_provider,
            _of: std::marker::PhantomData,
        },
    },));

pub static FIXTURE_DRIVER_I8_REGEXP_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomain<RegExpOneByteTest, TupleFlagsFlagsU8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableTupleDomain::<RegExpOneByteTest, TupleFlagsFlagsU8> {
        destroy: FixtureDriverVtable::<RegExpOneByteTest, TupleFlagsFlagsU8>::destroy,
        delete: |p0| unsafe {
            FixtureDriverVtable::<RegExpOneByteTest, TupleFlagsFlagsU8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverVtable::<RegExpOneByteTest, TupleFlagsFlagsU8>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFlagsFlagsU8>::get_seeds(p0, p1 as *const TypedFixtureDriver<TupleFlagsFlagsU8>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFlagsFlagsU8>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleFlagsFlagsU8>)
        },
        get_seeds_from_seed_provider:
            FixtureDriverVtable::<RegExpOneByteTest, TupleFlagsFlagsU8>::get_seeds_from_seed_provider,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_I8_REGEXP_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomain<RegExpTwoByteTest, TupleFlagsFlagsU16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableTupleDomain::<RegExpTwoByteTest, TupleFlagsFlagsU16> {
        destroy: FixtureDriverVtable::<RegExpTwoByteTest, TupleFlagsFlagsU16>::destroy,
        delete: |p0| unsafe {
            FixtureDriverVtable::<RegExpTwoByteTest, TupleFlagsFlagsU16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverVtable::<RegExpTwoByteTest, TupleFlagsFlagsU16>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFlagsFlagsU16>::get_seeds(p0, p1 as *const TypedFixtureDriver<TupleFlagsFlagsU16>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFlagsFlagsU16>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleFlagsFlagsU16>,
            )
        },
        get_seeds_from_seed_provider:
            FixtureDriverVtable::<RegExpTwoByteTest, TupleFlagsFlagsU16>::get_seeds_from_seed_provider,
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverVtableStringJSONTest = FixtureDriverVtableTupleDomain<JSONTest, tuple<basic_string<i8>>>;

pub static FIXTURE_DRIVER_STRING_JSON_TEST_VTABLE: rt::Const<(rt::VTable<FixtureDriverVtableStringJSONTest>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverVtableStringJSONTest {
            destroy: FixtureDriverStringJSONTest::destroy,
            delete: |p0| unsafe {
                FixtureDriverStringJSONTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverStringJSONTest::test,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriverString::get_seeds(p0, p1 as *const TypedFixtureDriverString)
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriverString::get_domains(p0, p1 as *const TypedFixtureDriverString)
            },
            get_seeds_from_seed_provider: FixtureDriverStringJSONTest::get_seeds_from_seed_provider,
            _of: std::marker::PhantomData,
        },
    },));

pub type FixtureDriverVtableModule =
    FixtureDriverVtableTupleDomain<TypeCanonicalizerTest, tuple<VectorModuleAllocator>>;

pub static FIXTURE_DRIVER_MODULE_VTABLE: rt::Const<(rt::VTable<FixtureDriverVtableModule>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverVtableModule {
            destroy: FixtureDriverModule::destroy,
            delete: |p0| unsafe {
                FixtureDriverModule::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverModule::test,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple<VectorModuleAllocator>>::get_seeds(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple<VectorModuleAllocator>>,
                )
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple<VectorModuleAllocator>>::get_domains(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple<VectorModuleAllocator>>,
                )
            },
            get_seeds_from_seed_provider: FixtureDriverModule::get_seeds_from_seed_provider,
            _of: std::marker::PhantomData,
        },
    },));

pub type FixtureDriverVtableModuleGraphSpec =
    FixtureDriverVtableTupleDomain<ModuleGraphFuzzTest, tuple<ModuleGraphSpec>>;

pub static FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE: rt::Const<(rt::VTable<FixtureDriverVtableModuleGraphSpec>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverVtableModuleGraphSpec {
            destroy: FixtureDriverModuleGraphSpec::destroy,
            delete: |p0| unsafe {
                FixtureDriverModuleGraphSpec::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverModuleGraphSpec::test,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple<ModuleGraphSpec>>::get_seeds(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple<ModuleGraphSpec>>,
                )
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple<ModuleGraphSpec>>::get_domains(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple<ModuleGraphSpec>>,
                )
            },
            get_seeds_from_seed_provider: FixtureDriverModuleGraphSpec::get_seeds_from_seed_provider,
            _of: std::marker::PhantomData,
        },
    },));

pub static FIXTURE_DRIVER_3_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomain<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        FixtureDriverVtableTupleDomain::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
            destroy: FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::destroy,
            delete: |p0| unsafe {
                FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::test,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_seeds(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleSimd128ArraySimd128>,
                )
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_domains(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleSimd128ArraySimd128>,
                )
            },
            get_seeds_from_seed_provider: FixtureDriverVtable::<
                SimdCrossCompilerDeterminismTest,
                TupleSimd128ArraySimd128,
            >::get_seeds_from_seed_provider,
            _of: std::marker::PhantomData,
        },
},));

pub static FIXTURE_DRIVER_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomain<Float32CrossCompilerDeterminismTest, TupleFloat32_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableTupleDomain::<Float32CrossCompilerDeterminismTest, TupleFloat32_2> {
        destroy: FixtureDriverVtable::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::destroy,
        delete: |p0| unsafe {
            FixtureDriverVtable::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverVtable::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFloat32_2>::get_seeds(p0, p1 as *const TypedFixtureDriver<TupleFloat32_2>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFloat32_2>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleFloat32_2>)
        },
        get_seeds_from_seed_provider:
            FixtureDriverVtable::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::get_seeds_from_seed_provider,
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverVtableWasmOpcode =
    FixtureDriverVtableTupleDomain<Float32CrossCompilerDeterminismTest, tuple_2<WasmOpcode, Float32>>;

pub static FIXTURE_DRIVER_WASM_OPCODE_VTABLE: rt::Const<(rt::VTable<FixtureDriverVtableWasmOpcode>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverVtableWasmOpcode {
            destroy: FixtureDriverWasmOpcode::destroy,
            delete: |p0| unsafe {
                FixtureDriverWasmOpcode::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverWasmOpcode::test,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriverWasmOpcode::get_seeds(p0, p1 as *const TypedFixtureDriverWasmOpcode)
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriverWasmOpcode::get_domains(p0, p1 as *const TypedFixtureDriverWasmOpcode)
            },
            get_seeds_from_seed_provider: FixtureDriverWasmOpcode::get_seeds_from_seed_provider,
            _of: std::marker::PhantomData,
        },
    },));

pub static FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomain<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableTupleDomain::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
        destroy:
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy,
        delete: |p0| unsafe {
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            )
        },
        get_seeds_from_seed_provider: FixtureDriverVtable::<
            SimdCrossCompilerDeterminismTest,
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        >::get_seeds_from_seed_provider,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_U8_ARRAY_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomain<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableTupleDomain::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
        destroy: FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::destroy,
        delete: |p0| unsafe {
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
            )
        },
        get_seeds_from_seed_provider: FixtureDriverVtable::<
            SimdCrossCompilerDeterminismTest,
            TupleWasmOpcodeSimd128Simd128,
        >::get_seeds_from_seed_provider,
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_I32_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomain<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableTupleDomain::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
        destroy: FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::destroy,
        delete: |p0| unsafe {
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
            )
        },
        get_seeds_from_seed_provider: FixtureDriverVtable::<
            SimdCrossCompilerDeterminismTest,
            TupleWasmOpcodeWasmOpcodeSimd128,
        >::get_seeds_from_seed_provider,
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverTestClosureModuleGraphSpec =
    FixtureDriverTestClosure<ModuleGraphFuzzTest, tuple<ModuleGraphSpec>>;

pub type FixtureDriverTestClosureStringJSONTest = FixtureDriverTestClosure<JSONTest, tuple<basic_string<i8>>>;

pub type FixtureDriverTestClosureI32TupleDomain = FixtureDriverTestClosure<SimplifiedLoweringFuzzTest, tuple<i32>>;

pub type FixtureDriverTestClosureModule = FixtureDriverTestClosure<TypeCanonicalizerTest, tuple<VectorModuleAllocator>>;

pub type FixtureDriverTestClosureWasmOpcode =
    FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, tuple_2<WasmOpcode, Float32>>;

pub type FixtureDriverTestClosureI32SetTupleDomain =
    FixtureDriverTestClosure<SafepointTableFuzzTest, tuple_2<SetI32Allocator, SetI32Allocator>>;

impl Call_5<*mut i32, *mut i32, *mut VectorWasmType, *mut bool>
    for FixtureDriverTestClosure<ModuleGenerationTest, TupleI32U8U8>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut VectorWasmType,
        args_4: *mut bool,
    ) {
        FixtureDriverTestClosure::<ModuleGenerationTest, TupleI32U8U8>::call_u8(this, args, args_2, args_3, args_4)
    }
}

impl Call_6<*mut i32, *mut i32, *mut VectorWasmType, 0, 0, 0, 0, 0, 0>
    for FixtureDriverTestClosure<ModuleGenerationTest, TupleI32U8U8Allocator>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut i32, args_2: *mut i32, args_3: *mut VectorWasmType) {
        FixtureDriverTestClosure::<ModuleGenerationTest, TupleI32U8U8Allocator>::call_u8(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy> Call_5<*mut T, *mut U, *mut i32, *mut bool>
    for FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, tuple_4<T, U, i32, bool>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut T, args_2: *mut U, args_3: *mut i32, args_4: *mut bool) {
        FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, tuple_4<T, U, i32, bool>>::call(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl Call<*mut SetI32Allocator, *mut SetI32Allocator, *mut SetI32Allocator, *mut SetI32Allocator, 0, 0, 0, 0>
    for FixtureDriverTestClosureI32SetTupleDomain
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut SetI32Allocator, args_2: *mut SetI32Allocator) {
        FixtureDriverTestClosureI32SetTupleDomain::call_i32(this, args, args_2)
    }
}

impl<T: Copy, Fixture: Copy>
    Call_6<*mut basic_string<i8>, *mut FlagsPropertyHandlerFlags, *mut vector<T, allocator<T>>, 0, 0, 0, 0, 0, 0>
    for FixtureDriverTestClosure<Fixture, tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: *mut basic_string<i8>,
        args_2: *mut FlagsPropertyHandlerFlags,
        args_3: *mut vector<T, allocator<T>>,
    ) {
        FixtureDriverTestClosure::<Fixture, tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>>::call_vector_ref(this, args, args_2, args_3)
    }
}

impl<T: Copy, Fixture: Copy> js_operator::Call<*mut T, *mut T, 0, 0, ()>
    for FixtureDriverTestClosure<Fixture, tuple<T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut T) {
        FixtureDriverTestClosure::<Fixture, tuple<T>>::call_2(this, args)
    }
}

impl Call_6<*mut WasmOpcode, *mut Float32, *mut Float32, 0, 0, 0, 0, 0, 0>
    for FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, TupleFloat32_2>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut WasmOpcode, args_2: *mut Float32, args_3: *mut Float32) {
        FixtureDriverTestClosure::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::call_float32(
            this, args, args_2, args_3,
        )
    }
}

impl Call<*mut WasmOpcode, *mut Float32, *mut WasmOpcode, *mut Float32, 0, 0, 0, 0>
    for FixtureDriverTestClosureWasmOpcode
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut WasmOpcode, args_2: *mut Float32) {
        FixtureDriverTestClosureWasmOpcode::call_wasm_opcode_tuple_domain(this, args, args_2)
    }
}

impl Call_5<*mut WasmOpcode, *mut WasmOpcode, *mut Simd128, *mut VectorFuzzBinopOpAllocator>
    for FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: *mut WasmOpcode,
        args_2: *mut WasmOpcode,
        args_3: *mut Simd128,
        args_4: *mut VectorFuzzBinopOpAllocator,
    ) {
        FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::call_simd128(this, args, args_2, args_3, args_4)
    }
}

impl Call_7<*mut WasmOpcode, *mut array<Simd128, 4>, *mut array<u8, 16>, *mut i32, *mut bool>
    for FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>
{
    #[inline(always)]
    unsafe fn call(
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
        FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::call_wasm_opcode_ref(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12)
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
pub struct FixtureDriverVtableTupleDomainNoFixture<
    TargetFunction,
    T = tuple<basic_string<i8, CharTraitsI8, BasicStringShortI8>>,
> {
    pub base: TypedFixtureDriver<T>,
    pub target_function: TargetFunction,
    pub _of: std::marker::PhantomData<T>,
}

pub type FixtureDriverStringNoFixture = FixtureDriverVtableTupleDomainNoFixture<
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    TupleStringBasicStringString,
>;

impl FixtureDriverStringNoFixture {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TypedFixtureDriver::<TupleStringBasicStringString>::destroy(
            this as *mut TypedFixtureDriver<TupleStringBasicStringString>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
        domain: *mut Domain<TupleStringBasicStringString>,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, Domain<TupleStringBasicStringString>);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            Domain::<TupleStringBasicStringString>::construct_copy::<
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
                AggregateOfImplStringSequenceContainerOfImpl,
            >(t.p(), domain);
            TypedFixtureDriver::<TupleStringBasicStringString>::construct(
                this as *mut TypedFixtureDriver<TupleStringBasicStringString>,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_STRING_NO_FIXTURE_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        apply_2::<
            *mut FixtureDriverTestClosureStringNoFixture,
            *mut TupleStringBasicStringString,
            FixtureDriverTestClosureStringNoFixture,
            *mut TupleStringBasicStringString,
            0,
            0,
            0,
            0,
            *mut basic_string<i8>,
            *mut basic_string<i8>,
        >(
            &mut FixtureDriverTestClosureStringNoFixture { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as::<TupleStringBasicStringString>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriver::<TupleStringBasicStringString>::seed_provider(
            this as *const TypedFixtureDriver<TupleStringBasicStringString>,
        ))
        .is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

impl FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedFixtureDriverString::destroy(this as *mut TypedFixtureDriverString); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: Option<unsafe fn(*mut basic_string<i8>)>,
        domain: *mut DomainString,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, DomainString);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            DomainString::construct_copy_2(t.p(), domain);
            TypedFixtureDriverString::construct(
                this as *mut TypedFixtureDriverString,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        apply_test_closure::<
            FixtureDriverTestClosureTupleDomain<Option<unsafe fn(*mut basic_string<i8>)>>,
            basic_string<i8>,
        >(
            &mut FixtureDriverTestClosureTupleDomain::<
                Option<unsafe fn(*mut basic_string<i8>)>,
                tuple<basic_string<i8>>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            AnyBase::get_as::<tuple<basic_string<i8>>>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriverString::seed_provider(this as *const TypedFixtureDriverString)).is_null() {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

pub type FixtureDriverI32VectorTupleDomain = FixtureDriverVtableTupleDomainNoFixture<
    Option<unsafe fn(*mut VectorI32Allocator, i32)>,
    tuple_2<VectorI32Allocator, i32>,
>;

impl FixtureDriverI32VectorTupleDomain {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TypedFixtureDriverI32VectorTuple::destroy(this as *mut TypedFixtureDriverI32VectorTuple);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        target_function: Option<unsafe fn(*mut VectorI32Allocator, i32)>,
        domain: *mut DomainI32VectorTuple,
        seeds: *mut VectorCopyableAnyAllocator,
        seed_provider: *const *mut rt::c_void,
    ) {
        {
            rt::temp!(t, DomainI32VectorTuple);
            rt::temp!(t_2, VectorCopyableAnyAllocator);
            DomainI32VectorTuple::construct_copy::<
                unsafe fn(*mut tuple_2<VectorI32Allocator, i32>, *mut TypedDomainConceptI32, BitGenRef),
                unsafe fn(*mut tuple_2<VectorI32Allocator, i32>, *const TypedDomainConceptI32, *const CopyableAny),
                AggregateOfImplI32VectorSequenceContainerOfImpl,
            >(t.p(), domain);
            TypedFixtureDriverI32VectorTuple::construct(
                this as *mut TypedFixtureDriverI32VectorTuple,
                t.live(),
                {
                    *t_2.p() = VectorCopyableAnyAllocator::new_move(seeds);
                    t_2.live()
                },
                seed_provider,
            );
        }
        (*this).base.base.vptr = &raw const FIXTURE_DRIVER_I32_VECTOR_TUPLE_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
        (*this).target_function = target_function;
    }

    #[inline]
    pub unsafe fn test(this: *const Self, args_untyped: *mut MoveOnlyAny) {
        apply_2::<
            *mut FixtureDriverTestClosureI32VectorTupleDomain,
            *mut tuple_2<VectorI32Allocator, i32>,
            FixtureDriverTestClosureI32VectorTupleDomain,
            *mut tuple_2<VectorI32Allocator, i32>,
            0,
            0,
            0,
            0,
            *mut VectorI32Allocator,
            *mut i32,
        >(
            &mut FixtureDriverTestClosureI32VectorTupleDomain { this_: this, _of: std::marker::PhantomData },
            AnyBase::get_as::<tuple_2<VectorI32Allocator, i32>>(args_untyped as *mut AnyBase),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        if (*TypedFixtureDriverI32VectorTuple::seed_provider(this as *const TypedFixtureDriverI32VectorTuple)).is_null()
        {
            *ret = VectorCopyableAnyAllocator::new();
            return;
        }
        *ret = VectorCopyableAnyAllocator::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverTestClosureTupleDomain<
    TargetFunction,
    T = tuple<basic_string<i8, CharTraitsI8, BasicStringShortI8>>,
> {
    pub this_: *const FixtureDriverVtableTupleDomainNoFixture<TargetFunction, T>,
    pub _of: std::marker::PhantomData<T>,
}

impl FixtureDriverTestClosureStringNoFixture {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut basic_string<i8>, args_2: *mut basic_string<i8>) {
        rt::known((*(*this).this_).target_function)(
            force_vector_for_string_view::<basic_string<i8>>(args),
            force_vector_for_string_view::<basic_string<i8>>(args_2),
        );
    }
}

impl FixtureDriverTestClosureTupleDomain<Option<unsafe fn(*mut basic_string<i8>)>> {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::known((*(*this).this_).target_function)({
                <basic_string<i8>>::construct_move(t.p(), force_vector_for_string_view::<basic_string<i8>>(args));
                t.live()
            });
        }
    }
}

impl FixtureDriverTestClosureI32VectorTupleDomain {
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut VectorI32Allocator, args_2: *mut i32) {
        rt::known((*(*this).this_).target_function)(
            &mut rt::scoped(VectorI32Allocator::new_move(force_vector_for_string_view::<VectorI32Allocator>(args))).0,
            *force_vector_for_string_view::<i32>(args_2),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverVtableTupleDomainNoFixture_2<
    TargetFunction,
    T = tuple<basic_string<i8, CharTraitsI8, BasicStringShortI8>>,
> {
    pub destroy: unsafe fn(*mut FixtureDriverVtableTupleDomainNoFixture<TargetFunction, T>),
    pub delete: unsafe fn(*mut FixtureDriverVtableTupleDomainNoFixture<TargetFunction, T>),
    pub run_fuzz_test:
        unsafe fn(*mut FixtureDriverVtableTupleDomainNoFixture<TargetFunction, T>, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration:
        unsafe fn(*mut FixtureDriverVtableTupleDomainNoFixture<TargetFunction, T>, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const FixtureDriverVtableTupleDomainNoFixture<TargetFunction, T>, *mut MoveOnlyAny),
    pub get_seeds:
        unsafe fn(*mut VectorCopyableAnyAllocator, *const FixtureDriverVtableTupleDomainNoFixture<TargetFunction, T>),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const FixtureDriverVtableTupleDomainNoFixture<TargetFunction, T>),
    pub get_seeds_from_seed_provider:
        unsafe fn(*mut VectorCopyableAnyAllocator, *const FixtureDriverVtableTupleDomainNoFixture<TargetFunction, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub type FixtureDriverVtableStringNoFixture = FixtureDriverVtableTupleDomainNoFixture_2<
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    TupleStringBasicStringString,
>;

pub static FIXTURE_DRIVER_STRING_NO_FIXTURE_VTABLE: rt::Const<(rt::VTable<FixtureDriverVtableStringNoFixture>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverVtableStringNoFixture {
            destroy: FixtureDriverStringNoFixture::destroy,
            delete: |p0| unsafe {
                FixtureDriverStringNoFixture::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: FixtureDriverStringNoFixture::test,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleStringBasicStringString>::get_seeds(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleStringBasicStringString>,
                )
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleStringBasicStringString>::get_domains(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleStringBasicStringString>,
                )
            },
            get_seeds_from_seed_provider: FixtureDriverStringNoFixture::get_seeds_from_seed_provider,
            _of: std::marker::PhantomData,
        },
    },));

pub static FIXTURE_DRIVER_2_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableTupleDomainNoFixture_2<Option<unsafe fn(*mut basic_string<i8>)>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        FixtureDriverVtableTupleDomainNoFixture_2::<Option<unsafe fn(*mut basic_string<i8>)>, tuple<basic_string<i8>>> {
            destroy: <FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>>::destroy,
            delete: |p0| unsafe {
                <FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
            },
            test: <FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>>::test,
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriverString::get_seeds(p0, p1 as *const TypedFixtureDriverString)
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriverString::get_domains(p0, p1 as *const TypedFixtureDriverString)
            },
            get_seeds_from_seed_provider: <FixtureDriverVtableTupleDomainNoFixture<
                Option<unsafe fn(*mut basic_string<i8>)>,
            >>::get_seeds_from_seed_provider,
            _of: std::marker::PhantomData,
        },
},));

pub type FixtureDriverVtableI32VectorTupleDomain = FixtureDriverVtableTupleDomainNoFixture_2<
    Option<unsafe fn(*mut VectorI32Allocator, i32)>,
    tuple_2<VectorI32Allocator, i32>,
>;

pub static FIXTURE_DRIVER_I32_VECTOR_TUPLE_DOMAIN_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableI32VectorTupleDomain>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverVtableI32VectorTupleDomain {
        destroy: FixtureDriverI32VectorTupleDomain::destroy,
        delete: |p0| unsafe {
            FixtureDriverI32VectorTupleDomain::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: FixtureDriverI32VectorTupleDomain::test,
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriverI32VectorTuple::get_seeds(p0, p1 as *const TypedFixtureDriverI32VectorTuple)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriverI32VectorTuple::get_domains(p0, p1 as *const TypedFixtureDriverI32VectorTuple)
        },
        get_seeds_from_seed_provider: FixtureDriverI32VectorTupleDomain::get_seeds_from_seed_provider,
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverTestClosureStringNoFixture = FixtureDriverTestClosureTupleDomain<
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    TupleStringBasicStringString,
>;

pub type FixtureDriverTestClosureI32VectorTupleDomain = FixtureDriverTestClosureTupleDomain<
    Option<unsafe fn(*mut VectorI32Allocator, i32)>,
    tuple_2<VectorI32Allocator, i32>,
>;

impl Call<*mut basic_string<i8>, *mut basic_string<i8>, *mut basic_string<i8>, *mut basic_string<i8>, 0, 0, 0, 0>
    for FixtureDriverTestClosureStringNoFixture
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut basic_string<i8>, args_2: *mut basic_string<i8>) {
        FixtureDriverTestClosureStringNoFixture::call(this, args, args_2)
    }
}

impl js_operator::Call<*mut basic_string<i8>, *mut basic_string<i8>, 0, 0, ()>
    for FixtureDriverTestClosureTupleDomain<Option<unsafe fn(*mut basic_string<i8>)>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut basic_string<i8>) {
        <FixtureDriverTestClosureTupleDomain<Option<unsafe fn(*mut basic_string<i8>)>>>::call(this, args)
    }
}

impl Call<*mut VectorI32Allocator, *mut i32, *mut VectorI32Allocator, *mut i32, 0, 0, 0, 0>
    for FixtureDriverTestClosureI32VectorTupleDomain
{
    #[inline(always)]
    unsafe fn call(this: *const Self, args: *mut VectorI32Allocator, args_2: *mut i32) {
        FixtureDriverTestClosureI32VectorTupleDomain::call(this, args, args_2)
    }
}

/// The fixture driver for "NoFixture", which is the tag used for the FUZZ_TEST
/// macro that uses no fixtures. No fixture is created.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImplTupleDomainNoFixture<
    TargetFunction,
    T = tuple<basic_string<i8, CharTraitsI8, BasicStringShortI8>>,
> {
    pub base: FixtureDriverVtableTupleDomainNoFixture<TargetFunction, T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type FixtureDriverImplStringNoFixture = FixtureDriverImplTupleDomainNoFixture<
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    TupleStringBasicStringString,
>;

pub trait Construct_2<T, U>: Sized {
    unsafe fn construct(
        this: *mut Self,
        p1: Option<T>,
        p2: *mut Domain<U>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    );
}

impl FixtureDriverImplStringNoFixture {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
        p2: *mut Domain<TupleStringBasicStringString>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverStringNoFixture::construct(this as *mut FixtureDriverStringNoFixture, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_STRING_NO_FIXTURE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverStringNoFixture::destroy(this as *mut FixtureDriverStringNoFixture);
    }
}

impl FixtureDriverImplTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: Option<unsafe fn(*mut basic_string<i8>)>,
        p2: *mut DomainString,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        <FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>>::construct(
            this as *mut FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FIXTURE_DRIVER_IMPL_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>>::destroy(
            this as *mut FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>,
        );
    }
}

pub type FixtureDriverImplI32VectorTupleDomain = FixtureDriverImplTupleDomainNoFixture<
    Option<unsafe fn(*mut VectorI32Allocator, i32)>,
    tuple_2<VectorI32Allocator, i32>,
>;

impl FixtureDriverImplI32VectorTupleDomain {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: Option<unsafe fn(*mut VectorI32Allocator, i32)>,
        p2: *mut DomainI32VectorTuple,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverI32VectorTupleDomain::construct(this as *mut FixtureDriverI32VectorTupleDomain, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_I32_VECTOR_TUPLE_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverI32VectorTupleDomain::destroy(this as *mut FixtureDriverI32VectorTupleDomain);
    }
}

impl Construct_2<unsafe fn(*const basic_string<i8>, *const basic_string<i8>), TupleStringBasicStringString>
    for FixtureDriverImplStringNoFixture
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
        p2: *mut Domain<TupleStringBasicStringString>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImplStringNoFixture::construct(this, p1, p2, p3, p4)
    }
}

impl Construct_2<unsafe fn(*mut basic_string<i8>), tuple<basic_string<i8>>>
    for FixtureDriverImplTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: Option<unsafe fn(*mut basic_string<i8>)>,
        p2: *mut DomainString,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        <FixtureDriverImplTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>>::construct(
            this, p1, p2, p3, p4,
        )
    }
}

impl Construct_2<unsafe fn(*mut VectorI32Allocator, i32), tuple_2<VectorI32Allocator, i32>>
    for FixtureDriverImplI32VectorTupleDomain
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: Option<unsafe fn(*mut VectorI32Allocator, i32)>,
        p2: *mut DomainI32VectorTuple,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImplI32VectorTupleDomain::construct(this, p1, p2, p3, p4)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImplTupleDomainNoFixture_2<
    TargetFunction,
    T = tuple<basic_string<i8, CharTraitsI8, BasicStringShortI8>>,
> {
    pub destroy: unsafe fn(*mut FixtureDriverImplTupleDomainNoFixture<TargetFunction, T>),
    pub delete: unsafe fn(*mut FixtureDriverImplTupleDomainNoFixture<TargetFunction, T>),
    pub run_fuzz_test:
        unsafe fn(*mut FixtureDriverImplTupleDomainNoFixture<TargetFunction, T>, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration:
        unsafe fn(*mut FixtureDriverImplTupleDomainNoFixture<TargetFunction, T>, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const FixtureDriverImplTupleDomainNoFixture<TargetFunction, T>, *mut MoveOnlyAny),
    pub get_seeds:
        unsafe fn(*mut VectorCopyableAnyAllocator, *const FixtureDriverImplTupleDomainNoFixture<TargetFunction, T>),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImplTupleDomainNoFixture<TargetFunction, T>),
    pub get_seeds_from_seed_provider:
        unsafe fn(*mut VectorCopyableAnyAllocator, *const FixtureDriverImplTupleDomainNoFixture<TargetFunction, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub type FixtureDriverImplVtableStringNoFixture = FixtureDriverImplTupleDomainNoFixture_2<
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    TupleStringBasicStringString,
>;

pub static FIXTURE_DRIVER_IMPL_STRING_NO_FIXTURE_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplVtableStringNoFixture>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplVtableStringNoFixture {
        destroy: FixtureDriverImplStringNoFixture::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplStringNoFixture::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| unsafe { FixtureDriverStringNoFixture::test(p0 as *const FixtureDriverStringNoFixture, p1) },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringString>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<TupleStringBasicStringString>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleStringBasicStringString>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleStringBasicStringString>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverStringNoFixture::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverStringNoFixture)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomainNoFixture_2<Option<unsafe fn(*mut basic_string<i8>)>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplTupleDomainNoFixture_2::<Option<unsafe fn(*mut basic_string<i8>)>, tuple<basic_string<i8>>> {
        destroy: <FixtureDriverImplTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>>::destroy,
        delete: |p0| unsafe {
            <FixtureDriverImplTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| unsafe {
            <FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>>::test(
                p0 as *const FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe { TypedFixtureDriverString::get_seeds(p0, p1 as *const TypedFixtureDriverString) },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriverString::get_domains(p0, p1 as *const TypedFixtureDriverString)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            <FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverVtableTupleDomainNoFixture<Option<unsafe fn(*mut basic_string<i8>)>>)
        },
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverImplVtableI32VectorTupleDomain = FixtureDriverImplTupleDomainNoFixture_2<
    Option<unsafe fn(*mut VectorI32Allocator, i32)>,
    tuple_2<VectorI32Allocator, i32>,
>;

pub static FIXTURE_DRIVER_IMPL_I32_VECTOR_TUPLE_DOMAIN_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplVtableI32VectorTupleDomain>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplVtableI32VectorTupleDomain {
        destroy: FixtureDriverImplI32VectorTupleDomain::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplI32VectorTupleDomain::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: |p0, p1| unsafe { UntypedFixtureDriver::run_fuzz_test(p0 as *mut UntypedFixtureDriver, p1) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            UntypedFixtureDriver::run_fuzz_test_iteration(p0 as *mut UntypedFixtureDriver, p1)
        },
        test: |p0, p1| unsafe {
            FixtureDriverI32VectorTupleDomain::test(p0 as *const FixtureDriverI32VectorTupleDomain, p1)
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriverI32VectorTuple::get_seeds(p0, p1 as *const TypedFixtureDriverI32VectorTuple)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriverI32VectorTuple::get_domains(p0, p1 as *const TypedFixtureDriverI32VectorTuple)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverI32VectorTupleDomain::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverI32VectorTupleDomain,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

/// The fixture driver for test fixtures with explicit setup that assume the
/// "per-fuzz-test" semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl<Fixture, T> {
    pub base: FixtureDriverVtable<Fixture, T>,
    pub _of: std::marker::PhantomData<T>,
}

pub trait Construct<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<T>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    );
}

impl FixtureDriverImpl<ModuleGenerationTest, TupleI32U8U8> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleI32U8U8>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8>::construct(
            this as *mut FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_U8_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8>::destroy(
            this as *mut FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8>,
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrModuleGenerationTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_2::<ModuleGenerationTest>()).0,
        );
        let object = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithContext;
        GoogleTestFixtureAdapterTestWithContext::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithContext;
        GoogleTestFixtureAdapterTestWithContext::tear_down(object_2);
        UniquePtrModuleGenerationTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImpl<ModuleGenerationTest, TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleI32U8U8Allocator>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8Allocator>::construct(
            this as *mut FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8Allocator>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FIXTURE_DRIVER_IMPL_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8Allocator>::destroy(
            this as *mut FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8Allocator>,
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrModuleGenerationTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_2::<ModuleGenerationTest>()).0,
        );
        let object = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithContext;
        GoogleTestFixtureAdapterTestWithContext::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithContext;
        GoogleTestFixtureAdapterTestWithContext::tear_down(object_2);
        UniquePtrModuleGenerationTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

pub type FixtureDriverImplI32TupleDomain = FixtureDriverImpl<SimplifiedLoweringFuzzTest, tuple<i32>>;

impl FixtureDriverImplI32TupleDomain {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple<i32>>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverI32TupleDomain::construct(this as *mut FixtureDriverI32TupleDomain, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_I32_TUPLE_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverI32TupleDomain::destroy(this as *mut FixtureDriverI32TupleDomain);
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrSimplifiedLoweringFuzzTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<SimplifiedLoweringFuzzTest>()).0,
        );
        let object = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>;
        GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterVtable<SimplifiedLoweringTest>;
        GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::tear_down(object_2);
        UniquePtrSimplifiedLoweringFuzzTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImpl<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleFuzzExtMulPairwiseTreeSimd128>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::construct(
            this as *mut FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FIXTURE_DRIVER_IMPL_4_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::destroy(
            this as *mut FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>,
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrSimdCrossCompilerDeterminismTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<SimdCrossCompilerDeterminismTest>()).0,
        );
        let object = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(object_2);
        UniquePtrSimdCrossCompilerDeterminismTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

pub type FixtureDriverImplI32SetTupleDomain =
    FixtureDriverImpl<SafepointTableFuzzTest, tuple_2<SetI32Allocator, SetI32Allocator>>;

impl FixtureDriverImplI32SetTupleDomain {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut DomainI32SetTuple,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverI32SetTupleDomain::construct(this as *mut FixtureDriverI32SetTupleDomain, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_I32_SET_TUPLE_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverI32SetTupleDomain::destroy(this as *mut FixtureDriverI32SetTupleDomain);
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrSafepointTableFuzzTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<SafepointTableFuzzTest>()).0,
        );
        let object = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithZone;
        GoogleTestFixtureAdapterTestWithZone::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithZone;
        GoogleTestFixtureAdapterTestWithZone::tear_down(object_2);
        UniquePtrSafepointTableFuzzTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImpl<RegExpOneByteTest, TupleFlagsFlagsU8> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleFlagsFlagsU8>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverVtable::<RegExpOneByteTest, TupleFlagsFlagsU8>::construct(
            this as *mut FixtureDriverVtable<RegExpOneByteTest, TupleFlagsFlagsU8>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_I8_REGEXP_ONE_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverVtable::<RegExpOneByteTest, TupleFlagsFlagsU8>::destroy(
            this as *mut FixtureDriverVtable<RegExpOneByteTest, TupleFlagsFlagsU8>,
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrRegExpOneByteTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<RegExpOneByteTest>()).0,
        );
        let object = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithContext;
        GoogleTestFixtureAdapterTestWithContext::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithContext;
        GoogleTestFixtureAdapterTestWithContext::tear_down(object_2);
        UniquePtrRegExpOneByteTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImpl<RegExpTwoByteTest, TupleFlagsFlagsU16> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleFlagsFlagsU16>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverVtable::<RegExpTwoByteTest, TupleFlagsFlagsU16>::construct(
            this as *mut FixtureDriverVtable<RegExpTwoByteTest, TupleFlagsFlagsU16>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_I8_REGEXP_TWO_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverVtable::<RegExpTwoByteTest, TupleFlagsFlagsU16>::destroy(
            this as *mut FixtureDriverVtable<RegExpTwoByteTest, TupleFlagsFlagsU16>,
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrRegExpTwoByteTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<RegExpTwoByteTest>()).0,
        );
        let object = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithContext;
        GoogleTestFixtureAdapterTestWithContext::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithContext;
        GoogleTestFixtureAdapterTestWithContext::tear_down(object_2);
        UniquePtrRegExpTwoByteTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

pub type FixtureDriverImplStringJSONTest = FixtureDriverImpl<JSONTest, tuple<basic_string<i8>>>;

impl FixtureDriverImplStringJSONTest {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut DomainString,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverStringJSONTest::construct(this as *mut FixtureDriverStringJSONTest, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_STRING_JSON_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverStringJSONTest::destroy(this as *mut FixtureDriverStringJSONTest);
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrJSONTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_2::<JSONTest>()).0,
        );
        let object = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithContext;
        GoogleTestFixtureAdapterTestWithContext::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterTestWithContext;
        GoogleTestFixtureAdapterTestWithContext::tear_down(object_2);
        UniquePtrJSONTest::assign_mutrtcvoid(&raw mut (*this).base.fixture, std::ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

pub type FixtureDriverImplModule = FixtureDriverImpl<TypeCanonicalizerTest, tuple<VectorModuleAllocator>>;

impl FixtureDriverImplModule {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple<VectorModuleAllocator>>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverModule::construct(this as *mut FixtureDriverModule, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) = &raw const FIXTURE_DRIVER_IMPL_MODULE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FixtureDriverModule::destroy(this as *mut FixtureDriverModule); }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrTypeCanonicalizerTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_2::<TypeCanonicalizerTest>()).0,
        );
        let object =
            (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>;
        GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 =
            (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>;
        GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::tear_down(object_2);
        UniquePtrTypeCanonicalizerTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

pub type FixtureDriverImplModuleGraphSpec = FixtureDriverImpl<ModuleGraphFuzzTest, tuple<ModuleGraphSpec>>;

impl FixtureDriverImplModuleGraphSpec {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple<ModuleGraphSpec>>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverModuleGraphSpec::construct(this as *mut FixtureDriverModuleGraphSpec, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_MODULE_GRAPH_SPEC_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverModuleGraphSpec::destroy(this as *mut FixtureDriverModuleGraphSpec);
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrModuleGraphFuzzTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<ModuleGraphFuzzTest>()).0,
        );
        let object = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>;
        GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow() as *mut GoogleTestFixtureAdapterVtable<ModuleGraphTest>;
        GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::tear_down(object_2);
        UniquePtrModuleGraphFuzzTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImpl<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleSimd128ArraySimd128>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::construct(
            this as *mut FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FIXTURE_DRIVER_IMPL_3_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::destroy(
            this as *mut FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>,
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrSimdCrossCompilerDeterminismTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<SimdCrossCompilerDeterminismTest>()).0,
        );
        let object = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(object_2);
        UniquePtrSimdCrossCompilerDeterminismTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImpl<Float32CrossCompilerDeterminismTest, TupleFloat32_2> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleFloat32_2>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverVtable::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::construct(
            this as *mut FixtureDriverVtable<Float32CrossCompilerDeterminismTest, TupleFloat32_2>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FIXTURE_DRIVER_IMPL_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverVtable::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::destroy(
            this as *mut FixtureDriverVtable<Float32CrossCompilerDeterminismTest, TupleFloat32_2>,
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrFloat32CrossCompilerDeterminismTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<Float32CrossCompilerDeterminismTest>()).0,
        );
        let object = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(object_2);
        UniquePtrFloat32CrossCompilerDeterminismTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

pub type FixtureDriverImplWasmOpcode =
    FixtureDriverImpl<Float32CrossCompilerDeterminismTest, tuple_2<WasmOpcode, Float32>>;

impl FixtureDriverImplWasmOpcode {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut DomainWasmOpcode,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverWasmOpcode::construct(this as *mut FixtureDriverWasmOpcode, p1, p2, p3, p4);
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_WASM_OPCODE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FixtureDriverWasmOpcode::destroy(this as *mut FixtureDriverWasmOpcode); }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrFloat32CrossCompilerDeterminismTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<Float32CrossCompilerDeterminismTest>()).0,
        );
        let object = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(object_2);
        UniquePtrFloat32CrossCompilerDeterminismTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImpl<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct(
            this as *mut FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) =
            &raw const FIXTURE_DRIVER_IMPL_FUZZ_BINOP_OP_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(
            this as *mut FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrSimdCrossCompilerDeterminismTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<SimdCrossCompilerDeterminismTest>()).0,
        );
        let object = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(object_2);
        UniquePtrSimdCrossCompilerDeterminismTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImpl<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcodeSimd128Simd128>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::construct(
            this as *mut FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FIXTURE_DRIVER_IMPL_U8_ARRAY_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::destroy(
            this as *mut FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrSimdCrossCompilerDeterminismTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<SimdCrossCompilerDeterminismTest>()).0,
        );
        let object = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(object_2);
        UniquePtrSimdCrossCompilerDeterminismTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl FixtureDriverImpl<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcodeWasmOpcodeSimd128>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::construct(
            this as *mut FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
            p1,
            p2,
            p3,
            p4,
        );
        *(this as *mut *const rt::Table) = &raw const FIXTURE_DRIVER_IMPL_I32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::destroy(
            this as *mut FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test(this: *mut Self, run_test: *mut AnyInvocable<Impl>) {
        UniquePtrSimdCrossCompilerDeterminismTest::assign_move::<(), ()>(
            &raw mut (*this).base.fixture,
            &mut rt::scoped(make_unique_3::<SimdCrossCompilerDeterminismTest>()).0,
        );
        let object = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up(object);
        Impl::call(run_test as *mut Impl);
        let object_2 = (*this).base.fixture.arrow()
            as *mut GoogleTestFixtureAdapterVtable<WithInternalIsolateMixinTestWithContext>;
        GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down(object_2);
        UniquePtrSimdCrossCompilerDeterminismTest::assign_mutrtcvoid(
            &raw mut (*this).base.fixture,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(this: *mut Self, run_iteration: *mut AnyInvocable<Impl>) {
        Impl::call(run_iteration as *mut Impl);
    }
}

impl Construct<TupleI32U8U8> for FixtureDriverImpl<ModuleGenerationTest, TupleI32U8U8> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleI32U8U8>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImpl::<ModuleGenerationTest, TupleI32U8U8>::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<TupleI32U8U8Allocator> for FixtureDriverImpl<ModuleGenerationTest, TupleI32U8U8Allocator> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleI32U8U8Allocator>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImpl::<ModuleGenerationTest, TupleI32U8U8Allocator>::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<tuple<i32>> for FixtureDriverImplI32TupleDomain {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple<i32>>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImplI32TupleDomain::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<TupleFuzzExtMulPairwiseTreeSimd128>
    for FixtureDriverImpl<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleFuzzExtMulPairwiseTreeSimd128>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::construct(
            this, p1, p2, p3, p4,
        )
    }
}

impl Construct<tuple_2<SetI32Allocator, SetI32Allocator>> for FixtureDriverImplI32SetTupleDomain {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut DomainI32SetTuple,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImplI32SetTupleDomain::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<TupleFlagsFlagsU8> for FixtureDriverImpl<RegExpOneByteTest, TupleFlagsFlagsU8> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleFlagsFlagsU8>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImpl::<RegExpOneByteTest, TupleFlagsFlagsU8>::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<TupleFlagsFlagsU16> for FixtureDriverImpl<RegExpTwoByteTest, TupleFlagsFlagsU16> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleFlagsFlagsU16>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImpl::<RegExpTwoByteTest, TupleFlagsFlagsU16>::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<tuple<basic_string<i8>>> for FixtureDriverImplStringJSONTest {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut DomainString,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImplStringJSONTest::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<tuple<VectorModuleAllocator>> for FixtureDriverImplModule {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple<VectorModuleAllocator>>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImplModule::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<tuple<ModuleGraphSpec>> for FixtureDriverImplModuleGraphSpec {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<tuple<ModuleGraphSpec>>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImplModuleGraphSpec::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<TupleSimd128ArraySimd128>
    for FixtureDriverImpl<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleSimd128ArraySimd128>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<TupleFloat32_2> for FixtureDriverImpl<Float32CrossCompilerDeterminismTest, TupleFloat32_2> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleFloat32_2>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImpl::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<tuple_2<WasmOpcode, Float32>> for FixtureDriverImplWasmOpcode {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut DomainWasmOpcode,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImplWasmOpcode::construct(this, p1, p2, p3, p4)
    }
}

impl Construct<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>
    for FixtureDriverImpl<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct(
            this, p1, p2, p3, p4,
        )
    }
}

impl Construct<TupleWasmOpcodeSimd128Simd128>
    for FixtureDriverImpl<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcodeSimd128Simd128>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::construct(
            this, p1, p2, p3, p4,
        )
    }
}

impl Construct<TupleWasmOpcodeWasmOpcodeSimd128>
    for FixtureDriverImpl<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: rt::MemberFn,
        p2: *mut Domain<TupleWasmOpcodeWasmOpcodeSimd128>,
        p3: *mut VectorCopyableAnyAllocator,
        p4: *const *mut rt::c_void,
    ) {
        FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::construct(
            this, p1, p2, p3, p4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImplTupleDomain<Fixture, T> {
    pub destroy: unsafe fn(*mut FixtureDriverImpl<Fixture, T>),
    pub delete: unsafe fn(*mut FixtureDriverImpl<Fixture, T>),
    pub run_fuzz_test: unsafe fn(*mut FixtureDriverImpl<Fixture, T>, *mut AnyInvocable<Impl>),
    pub run_fuzz_test_iteration: unsafe fn(*mut FixtureDriverImpl<Fixture, T>, *mut AnyInvocable<Impl>),
    pub test: unsafe fn(*const FixtureDriverImpl<Fixture, T>, *mut MoveOnlyAny),
    pub get_seeds: unsafe fn(*mut VectorCopyableAnyAllocator, *const FixtureDriverImpl<Fixture, T>),
    pub get_domains: unsafe fn(*mut UntypedDomain, *const FixtureDriverImpl<Fixture, T>),
    pub get_seeds_from_seed_provider: unsafe fn(*mut VectorCopyableAnyAllocator, *const FixtureDriverImpl<Fixture, T>),
    pub _of: std::marker::PhantomData<T>,
}

pub static FIXTURE_DRIVER_IMPL_U8_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomain<ModuleGenerationTest, TupleI32U8U8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplTupleDomain::<ModuleGenerationTest, TupleI32U8U8> {
        destroy: FixtureDriverImpl::<ModuleGenerationTest, TupleI32U8U8>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImpl::<ModuleGenerationTest, TupleI32U8U8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImpl::<ModuleGenerationTest, TupleI32U8U8>::run_fuzz_test,
        run_fuzz_test_iteration: FixtureDriverImpl::<ModuleGenerationTest, TupleI32U8U8>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8>::test(
                p0 as *const FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32U8U8>::get_seeds(p0, p1 as *const TypedFixtureDriver<TupleI32U8U8>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32U8U8>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleI32U8U8>)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_U8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomain<ModuleGenerationTest, TupleI32U8U8Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplTupleDomain::<ModuleGenerationTest, TupleI32U8U8Allocator> {
        destroy: FixtureDriverImpl::<ModuleGenerationTest, TupleI32U8U8Allocator>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImpl::<ModuleGenerationTest, TupleI32U8U8Allocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImpl::<ModuleGenerationTest, TupleI32U8U8Allocator>::run_fuzz_test,
        run_fuzz_test_iteration:
            FixtureDriverImpl::<ModuleGenerationTest, TupleI32U8U8Allocator>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8Allocator>::test(
                p0 as *const FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8Allocator>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32U8U8Allocator>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<TupleI32U8U8Allocator>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleI32U8U8Allocator>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleI32U8U8Allocator>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverVtable::<ModuleGenerationTest, TupleI32U8U8Allocator>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverVtable<ModuleGenerationTest, TupleI32U8U8Allocator>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverImplVtableI32TupleDomain = FixtureDriverImplTupleDomain<SimplifiedLoweringFuzzTest, tuple<i32>>;

pub static FIXTURE_DRIVER_IMPL_I32_TUPLE_DOMAIN_VTABLE: rt::Const<
    (rt::VTable<FixtureDriverImplVtableI32TupleDomain>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplVtableI32TupleDomain {
        destroy: FixtureDriverImplI32TupleDomain::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplI32TupleDomain::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplI32TupleDomain::run_fuzz_test,
        run_fuzz_test_iteration: FixtureDriverImplI32TupleDomain::run_fuzz_test_iteration,
        test: |p0, p1| unsafe { FixtureDriverI32TupleDomain::test(p0 as *const FixtureDriverI32TupleDomain, p1) },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple<i32>>::get_seeds(p0, p1 as *const TypedFixtureDriver<tuple<i32>>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple<i32>>::get_domains(p0, p1 as *const TypedFixtureDriver<tuple<i32>>)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverI32TupleDomain::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverI32TupleDomain)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_4_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomain<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplTupleDomain::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128> {
        destroy: FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test:
            FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::run_fuzz_test,
        run_fuzz_test_iteration: FixtureDriverImpl::<
            SimdCrossCompilerDeterminismTest,
            TupleFuzzExtMulPairwiseTreeSimd128,
        >::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::test(
                p0 as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<TupleFuzzExtMulPairwiseTreeSimd128>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFuzzExtMulPairwiseTreeSimd128>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleFuzzExtMulPairwiseTreeSimd128>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleFuzzExtMulPairwiseTreeSimd128>)
        },
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverImplVtableI32SetTupleDomain =
    FixtureDriverImplTupleDomain<SafepointTableFuzzTest, tuple_2<SetI32Allocator, SetI32Allocator>>;

pub static FIXTURE_DRIVER_IMPL_I32_SET_TUPLE_DOMAIN_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplVtableI32SetTupleDomain>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplVtableI32SetTupleDomain {
        destroy: FixtureDriverImplI32SetTupleDomain::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplI32SetTupleDomain::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplI32SetTupleDomain::run_fuzz_test,
        run_fuzz_test_iteration: FixtureDriverImplI32SetTupleDomain::run_fuzz_test_iteration,
        test: |p0, p1| unsafe { FixtureDriverI32SetTupleDomain::test(p0 as *const FixtureDriverI32SetTupleDomain, p1) },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriverI32SetTuple::get_seeds(p0, p1 as *const TypedFixtureDriverI32SetTuple)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriverI32SetTuple::get_domains(p0, p1 as *const TypedFixtureDriverI32SetTuple)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverI32SetTupleDomain::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverI32SetTupleDomain,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_I8_REGEXP_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomain<RegExpOneByteTest, TupleFlagsFlagsU8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplTupleDomain::<RegExpOneByteTest, TupleFlagsFlagsU8> {
        destroy: FixtureDriverImpl::<RegExpOneByteTest, TupleFlagsFlagsU8>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImpl::<RegExpOneByteTest, TupleFlagsFlagsU8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImpl::<RegExpOneByteTest, TupleFlagsFlagsU8>::run_fuzz_test,
        run_fuzz_test_iteration: FixtureDriverImpl::<RegExpOneByteTest, TupleFlagsFlagsU8>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverVtable::<RegExpOneByteTest, TupleFlagsFlagsU8>::test(
                p0 as *const FixtureDriverVtable<RegExpOneByteTest, TupleFlagsFlagsU8>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFlagsFlagsU8>::get_seeds(p0, p1 as *const TypedFixtureDriver<TupleFlagsFlagsU8>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFlagsFlagsU8>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleFlagsFlagsU8>)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverVtable::<RegExpOneByteTest, TupleFlagsFlagsU8>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverVtable<RegExpOneByteTest, TupleFlagsFlagsU8>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_I8_REGEXP_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomain<RegExpTwoByteTest, TupleFlagsFlagsU16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplTupleDomain::<RegExpTwoByteTest, TupleFlagsFlagsU16> {
        destroy: FixtureDriverImpl::<RegExpTwoByteTest, TupleFlagsFlagsU16>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImpl::<RegExpTwoByteTest, TupleFlagsFlagsU16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImpl::<RegExpTwoByteTest, TupleFlagsFlagsU16>::run_fuzz_test,
        run_fuzz_test_iteration: FixtureDriverImpl::<RegExpTwoByteTest, TupleFlagsFlagsU16>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverVtable::<RegExpTwoByteTest, TupleFlagsFlagsU16>::test(
                p0 as *const FixtureDriverVtable<RegExpTwoByteTest, TupleFlagsFlagsU16>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFlagsFlagsU16>::get_seeds(p0, p1 as *const TypedFixtureDriver<TupleFlagsFlagsU16>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFlagsFlagsU16>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleFlagsFlagsU16>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverVtable::<RegExpTwoByteTest, TupleFlagsFlagsU16>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverVtable<RegExpTwoByteTest, TupleFlagsFlagsU16>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverImplVtableStringJSONTest = FixtureDriverImplTupleDomain<JSONTest, tuple<basic_string<i8>>>;

pub static FIXTURE_DRIVER_IMPL_STRING_JSON_TEST_VTABLE: rt::Const<
    (rt::VTable<FixtureDriverImplVtableStringJSONTest>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplVtableStringJSONTest {
        destroy: FixtureDriverImplStringJSONTest::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplStringJSONTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplStringJSONTest::run_fuzz_test,
        run_fuzz_test_iteration: FixtureDriverImplStringJSONTest::run_fuzz_test_iteration,
        test: |p0, p1| unsafe { FixtureDriverStringJSONTest::test(p0 as *const FixtureDriverStringJSONTest, p1) },
        get_seeds: |p0, p1| unsafe { TypedFixtureDriverString::get_seeds(p0, p1 as *const TypedFixtureDriverString) },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriverString::get_domains(p0, p1 as *const TypedFixtureDriverString)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverStringJSONTest::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverStringJSONTest)
        },
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverImplVtableModule =
    FixtureDriverImplTupleDomain<TypeCanonicalizerTest, tuple<VectorModuleAllocator>>;

pub static FIXTURE_DRIVER_IMPL_MODULE_VTABLE: rt::Const<(rt::VTable<FixtureDriverImplVtableModule>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImplVtableModule {
            destroy: FixtureDriverImplModule::destroy,
            delete: |p0| unsafe {
                FixtureDriverImplModule::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: FixtureDriverImplModule::run_fuzz_test,
            run_fuzz_test_iteration: FixtureDriverImplModule::run_fuzz_test_iteration,
            test: |p0, p1| unsafe { FixtureDriverModule::test(p0 as *const FixtureDriverModule, p1) },
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple<VectorModuleAllocator>>::get_seeds(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple<VectorModuleAllocator>>,
                )
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<tuple<VectorModuleAllocator>>::get_domains(
                    p0,
                    p1 as *const TypedFixtureDriver<tuple<VectorModuleAllocator>>,
                )
            },
            get_seeds_from_seed_provider: |p0, p1| unsafe {
                FixtureDriverModule::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverModule)
            },
            _of: std::marker::PhantomData,
        },
    },));

pub type FixtureDriverImplVtableModuleGraphSpec =
    FixtureDriverImplTupleDomain<ModuleGraphFuzzTest, tuple<ModuleGraphSpec>>;

pub static FIXTURE_DRIVER_IMPL_MODULE_GRAPH_SPEC_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplVtableModuleGraphSpec>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplVtableModuleGraphSpec {
        destroy: FixtureDriverImplModuleGraphSpec::destroy,
        delete: |p0| unsafe {
            FixtureDriverImplModuleGraphSpec::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImplModuleGraphSpec::run_fuzz_test,
        run_fuzz_test_iteration: FixtureDriverImplModuleGraphSpec::run_fuzz_test_iteration,
        test: |p0, p1| unsafe { FixtureDriverModuleGraphSpec::test(p0 as *const FixtureDriverModuleGraphSpec, p1) },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple<ModuleGraphSpec>>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<tuple<ModuleGraphSpec>>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<tuple<ModuleGraphSpec>>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<tuple<ModuleGraphSpec>>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverModuleGraphSpec::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverModuleGraphSpec)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_3_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomain<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplTupleDomain::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
        destroy: FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::run_fuzz_test,
        run_fuzz_test_iteration:
            FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::test(
                p0 as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<TupleSimd128ArraySimd128>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleSimd128ArraySimd128>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleSimd128ArraySimd128>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_2_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomain<Float32CrossCompilerDeterminismTest, TupleFloat32_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplTupleDomain::<Float32CrossCompilerDeterminismTest, TupleFloat32_2> {
        destroy: FixtureDriverImpl::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImpl::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test: FixtureDriverImpl::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::run_fuzz_test,
        run_fuzz_test_iteration:
            FixtureDriverImpl::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverVtable::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::test(
                p0 as *const FixtureDriverVtable<Float32CrossCompilerDeterminismTest, TupleFloat32_2>,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFloat32_2>::get_seeds(p0, p1 as *const TypedFixtureDriver<TupleFloat32_2>)
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleFloat32_2>::get_domains(p0, p1 as *const TypedFixtureDriver<TupleFloat32_2>)
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverVtable::<Float32CrossCompilerDeterminismTest, TupleFloat32_2>::get_seeds_from_seed_provider(
                p0,
                p1 as *const FixtureDriverVtable<Float32CrossCompilerDeterminismTest, TupleFloat32_2>,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub type FixtureDriverImplVtableWasmOpcode =
    FixtureDriverImplTupleDomain<Float32CrossCompilerDeterminismTest, tuple_2<WasmOpcode, Float32>>;

pub static FIXTURE_DRIVER_IMPL_WASM_OPCODE_VTABLE: rt::Const<(rt::VTable<FixtureDriverImplVtableWasmOpcode>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixtureDriverImplVtableWasmOpcode {
            destroy: FixtureDriverImplWasmOpcode::destroy,
            delete: |p0| unsafe {
                FixtureDriverImplWasmOpcode::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test: FixtureDriverImplWasmOpcode::run_fuzz_test,
            run_fuzz_test_iteration: FixtureDriverImplWasmOpcode::run_fuzz_test_iteration,
            test: |p0, p1| unsafe { FixtureDriverWasmOpcode::test(p0 as *const FixtureDriverWasmOpcode, p1) },
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriverWasmOpcode::get_seeds(p0, p1 as *const TypedFixtureDriverWasmOpcode)
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriverWasmOpcode::get_domains(p0, p1 as *const TypedFixtureDriverWasmOpcode)
            },
            get_seeds_from_seed_provider: |p0, p1| unsafe {
                FixtureDriverWasmOpcode::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverWasmOpcode)
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static FIXTURE_DRIVER_IMPL_FUZZ_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomain<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixtureDriverImplTupleDomain::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
        destroy: FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy,
        delete: |p0| unsafe {
            FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run_fuzz_test:
            FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::run_fuzz_test,
        run_fuzz_test_iteration: FixtureDriverImpl::<
            SimdCrossCompilerDeterminismTest,
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        >::run_fuzz_test_iteration,
        test: |p0, p1| unsafe {
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::test(
                p0 as *const FixtureDriverVtable<
                    SimdCrossCompilerDeterminismTest,
                    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                >,
                p1,
            )
        },
        get_seeds: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_seeds(
                p0,
                p1 as *const TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            )
        },
        get_domains: |p0, p1| unsafe {
            TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_domains(
                p0,
                p1 as *const TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            )
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_U8_ARRAY_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomain<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            FixtureDriverImplTupleDomain::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
                destroy: FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::destroy,
                delete: |p0| unsafe {
                    FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run_fuzz_test:
                    FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::run_fuzz_test,
                run_fuzz_test_iteration: FixtureDriverImpl::<
                    SimdCrossCompilerDeterminismTest,
                    TupleWasmOpcodeSimd128Simd128,
                >::run_fuzz_test_iteration,
                test: |p0, p1| unsafe {
                    FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::test(
                        p0 as *const FixtureDriverVtable<
                            SimdCrossCompilerDeterminismTest,
                            TupleWasmOpcodeSimd128Simd128,
                        >,
                        p1,
                    )
                },
                get_seeds: |p0, p1| unsafe {
                    TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_seeds(
                        p0,
                        p1 as *const TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
                    )
                },
                get_domains: |p0, p1| unsafe {
                    TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::get_domains(
                        p0,
                        p1 as *const TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>,
                    )
                },
                get_seeds_from_seed_provider: |p0, p1| unsafe {
                    FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>)
                },
                _of: std::marker::PhantomData,
            },
    },
));

pub static FIXTURE_DRIVER_IMPL_I32_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplTupleDomain<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        FixtureDriverImplTupleDomain::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
            destroy: FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::destroy,
            delete: |p0| unsafe {
                FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_fuzz_test:
                FixtureDriverImpl::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::run_fuzz_test,
            run_fuzz_test_iteration: FixtureDriverImpl::<
                SimdCrossCompilerDeterminismTest,
                TupleWasmOpcodeWasmOpcodeSimd128,
            >::run_fuzz_test_iteration,
            test: |p0, p1| unsafe {
                FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::test(
                    p0 as *const FixtureDriverVtable<
                        SimdCrossCompilerDeterminismTest,
                        TupleWasmOpcodeWasmOpcodeSimd128,
                    >,
                    p1,
                )
            },
            get_seeds: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_seeds(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
                )
            },
            get_domains: |p0, p1| unsafe {
                TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::get_domains(
                    p0,
                    p1 as *const TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>,
                )
            },
            get_seeds_from_seed_provider: |p0, p1| unsafe {
                FixtureDriverVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::get_seeds_from_seed_provider(p0, p1 as *const FixtureDriverVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>)
            },
            _of: std::marker::PhantomData,
        },
},));

impl UntypedFixtureDriver {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const UNTYPED_FIXTURE_DRIVER_VTABLE.0.0.slots as *const rt::Table;
    }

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
