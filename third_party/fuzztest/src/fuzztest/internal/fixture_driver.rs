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

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphFuzzTest, ModuleGraphSpec, ModuleGraphTest};
use crate::imports::construct_with_file_and_failure_msg;
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::internal::any_invocable::Impl;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    ConstructCopy, ConstructFn, ConstructMember, allocator, default_delete, eq_unique_ptr, unique_ptr,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple, tuple_1_2, tuple_4,
};
use crate::lib::type_traits::{
    CallWith2ArgsI32, CallWith2ArgsString, CallWith3Args, CallWith4ArgsAndArgs, CallWithArgsString,
};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::maglev::maglev_assembler::Apply;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::{SimplifiedLoweringFuzzTest, SimplifiedLoweringTest};
use crate::test_::unittests::copies::lib::memory::{
    make_unique_float32_cross_compiler_determinism_test, make_unique_json_test, make_unique_module_generation_test,
    make_unique_module_graph_fuzz_test, make_unique_regexp_one_byte_test, make_unique_regexp_two_byte_test,
    make_unique_safepoint_table_fuzz_test, make_unique_simd_cross_compiler_determinism_test,
    make_unique_simplified_lowering_fuzz_test, make_unique_type_canonicalizer_test,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTest, RegExpTwoByteTest};
use crate::test_::unittests::test_utils::{TestWithContext, TestWithNativeContext, TestWithPlatform, TestWithZone};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzBinopOp, FuzzExtMulPairwiseTree, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, TypeCanonicalizerTest};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::GoogleTestFixtureAdapter;
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny, TypeId};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplFloat32, AggregateOfImplI32, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplI32Set, AggregateOfImplI32Vector, AggregateOfImplModule,
    AggregateOfImplModuleGraphSpec, AggregateOfImplSimd128DomainFuzzBinopOp, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplU16,
    AggregateOfImplU8Domain, AggregateOfImplU8SequenceContainerOfImplBool, AggregateOfImplU8SequenceContainerOfImplI32,
    AggregateOfImplWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImplU8;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, UntypedDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{DomainModel, TypedDomainConcept};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use rt::{Place as _, Ptr, Text as _};

/// The interface for test fixtures with setup and teardown methods that need to
/// be explicitly called by the testing framework.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureWithExplicitSetUp {
    pub vptr: Ptr<rt::Table>,
}

impl FixtureWithExplicitSetUp {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(FIXTURE_WITH_EXPLICIT_SET_UP_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
        type_info: ptr::null(),
        slots: FixtureWithExplicitSetUpVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(PerFuzzTestFixture, base: FixtureWithExplicitSetUp);

impl PerFuzzTestFixture {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FixtureWithExplicitSetUp::new() };
        this.vptr = Ptr::new(rt::table!(PER_FUZZ_TEST_FIXTURE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { FixtureWithExplicitSetUp::destroy(self); }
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
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| rt::pure_virtual(),
            tear_down: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFixtureDriver {
    pub vptr: Ptr<rt::Table>,
}

impl UntypedFixtureDriver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(UNTYPED_FIXTURE_DRIVER_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UntypedFixtureDriverVtable>>()).delete)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn dyn_run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        ((*self.p().cast::<Ptr<UntypedFixtureDriverVtable>>()).run_fuzz_test)(self.p().raw(), run_test.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_run_fuzz_test_iteration(&self, run_iteration: Ptr<AnyInvocable<Impl>>) {
        ((*self.p().cast::<Ptr<UntypedFixtureDriverVtable>>()).run_fuzz_test_iteration)(
            self.p().raw(),
            run_iteration.raw(),
        )
    }

    /// We take by rvalue ref to allow moving from it if necessary, but we want to
    /// delay destroying the value until after instrumentation is turned off in the
    /// caller.
    #[inline(always)]
    pub unsafe fn test(&self, args_untyped: Ptr<MoveOnlyAny>) {
        ((*self.p().cast::<Ptr<UntypedFixtureDriverVtable>>()).test)(self.p().raw(), args_untyped.raw())
    }

    #[inline(always)]
    pub unsafe fn get_seeds(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) {
        ((*self.p().cast::<Ptr<UntypedFixtureDriverVtable>>()).get_seeds)(ret.raw(), self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn get_domains(&self, ret: Ptr<UntypedDomain>) {
        ((*self.p().cast::<Ptr<UntypedFixtureDriverVtable>>()).get_domains)(ret.raw(), self.p().raw())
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
        type_info: ptr::null(),
        slots: UntypedFixtureDriverVtable {
            destroy: |p0| rt::pure_virtual(),
            delete: |p0| rt::pure_virtual(),
            run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
            run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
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
    pub seeds: vector<CopyableAny, allocator<CopyableAny>>,
    pub seed_provider: Ptr<Ptr<rt::c_void>>,
    pub _of: PhantomData<ValueType>,
}

rt::derives!([ValueType: Copy] TypedFixtureDriver<ValueType>, base: UntypedFixtureDriver);

impl TypedFixtureDriver<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_BOOL_I32_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleI32I32U8Allocator>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_BOOL_I32_VTABLE));
        self.domain.construct_copy::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool, i32, i32, vector<u8, allocator<u8>>, bool, vector<u8, allocator<u8>>, bool, unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef), unsafe fn(*mut TupleI32I32U8Allocator, *const TypedDomainConcept<TupleI32I32U8Allocator>, *const CopyableAny)>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleI32I32U8> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_U8_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleI32I32U8>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_U8_VTABLE));
        self.domain.construct_copy::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, i32, i32, vector<u8, allocator<u8>>, (), (), unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef), unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<tuple_1_2> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I32_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy_2();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<tuple_1_2>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I32_VTABLE));
        self.domain.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleSimd128ArraySimd128> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_BOOL_SIMD128_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy_2();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleSimd128ArraySimd128>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_BOOL_SIMD128_VTABLE));
        self.domain.construct_copy::<AggregateOfImplSimd128DomainSimd128Domain, Domain<FuzzExtMulPairwiseTree>, InRangeImpl<i32>, ArbitraryImplBool, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool, i32, bool, unsafe fn(*mut TypedDomainConcept<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128, unsafe fn(*const TypedDomainConcept<TupleSimd128ArraySimd128>, *const CopyableAny) -> TupleSimd128ArraySimd128>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleI32Set> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I32_LESS_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleI32Set>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I32_LESS_VTABLE));
        self.domain.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I8_CHAR_TRAITS_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleStringBasicStringString>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I8_CHAR_TRAITS_VTABLE));
        self.domain.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleStringBasicStringFlagsU8> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I8_U8_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleStringBasicStringFlagsU8>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I8_U8_VTABLE));
        self.domain.construct_copy::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u8, allocator<u8>>>, ASTNode, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TupleStringBasicStringFlagsU8, *mut TypedDomainConcept<TupleStringBasicStringFlagsU8>, BitGenRef), unsafe fn(*mut TupleStringBasicStringFlagsU8, *const TypedDomainConcept<TupleStringBasicStringFlagsU8>, *const CopyableAny), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleStringBasicStringFlagsU16> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I8_U16_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleStringBasicStringFlagsU16>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I8_U16_VTABLE));
        self.domain.construct_copy::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u16, allocator<u16>>>, ASTNode, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TupleStringBasicStringFlagsU16, *mut TypedDomainConcept<TupleStringBasicStringFlagsU16>, BitGenRef), unsafe fn(*mut TupleStringBasicStringFlagsU16, *const TypedDomainConcept<TupleStringBasicStringFlagsU16>, *const CopyableAny), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleStringBasicStringI8>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_VTABLE));
        self.domain.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }

    #[inline]
    pub unsafe fn get_seeds_string(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) {
        self.get_seeds_from_seed_provider(ret);
        let _seeds = rt::guard(ret);
        ret.reserve_2(ret.size().wrapping_add(self.seeds.size()));
        ret.insert_copy_with_last_wrap_iter_ptr(
            __wrap_iter::from_ptr(ret.end_mut()),
            self.seeds.begin(),
            self.seeds.end(),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains_string(&self, ret: Ptr<UntypedDomain>) {
        *ret.m() = UntypedDomain::from_string(self.domain.p());
    }

    #[inline(always)]
    pub unsafe fn get_seeds_from_seed_provider(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) {
        ((*self.p().cast::<Ptr<TypedFixtureDriverVtable<TupleStringBasicStringI8>>>()).get_seeds_from_seed_provider)(
            ret.raw(),
            self.p().raw(),
        )
    }
}

impl TypedFixtureDriver<TupleI32VectorI32> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I32_ALLOCATOR_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleI32VectorI32>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_I32_ALLOCATOR_VTABLE));
        self.domain.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleModule> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_MODULE_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleModule>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_MODULE_VTABLE));
        self.domain.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleModuleGraphSpec> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleModuleGraphSpec>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE));
        self.domain.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeBoolSimd128> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_BOOL_WASM_OPCODE_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy_2();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleWasmOpcodeBoolSimd128>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_BOOL_WASM_OPCODE_VTABLE));
        self.domain.construct_copy::<ElementOfImplWasmOpcode, AggregateOfImplSimd128DomainSimd128, InRangeImpl<i32>, ArbitraryImplBool, ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool, i32, bool, unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128, unsafe fn(*const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, *const CopyableAny) -> TupleWasmOpcodeBoolSimd128>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_FLOAT32_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy_2();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<tuple<WasmOpcode, Float32, Float32>>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_FLOAT32_VTABLE));
        self.domain.construct_copy::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, ElementOfImplCorpusType, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>, BitGenRef) -> tuple<WasmOpcode, Float32, Float32>, unsafe fn(*const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>, *const CopyableAny) -> tuple<WasmOpcode, Float32, Float32>, (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleWasmOpcode> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy_2();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleWasmOpcode>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_VTABLE));
        self.domain.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE));
        self.domain.construct_copy::<ElementOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Simd128>, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny, CopyableAny, CopyableAny, unsafe fn(*mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, *mut TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, BitGenRef), unsafe fn(*mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, *const TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, *const CopyableAny)>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_SIMD128_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy_2();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleWasmOpcodeSimd128Simd128>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_SIMD128_VTABLE));
        self.domain.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

impl TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_2_VTABLE));
        self.seeds.destroy_2();
        self.domain.destroy_2();
        UntypedFixtureDriver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domain: Ptr<Domain<TupleWasmOpcodeWasmOpcodeSimd128>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        *self.p().cast::<UntypedFixtureDriver>().m() = UntypedFixtureDriver::new();
        self.m().vptr = Ptr::new(rt::table!(TYPED_FIXTURE_DRIVER_WASM_OPCODE_2_VTABLE));
        self.domain.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain);
        self.m().seeds = vector::new_move(seeds);
        self.m().seed_provider = seed_provider;
    }
}

rt::forward!(TypedFixtureDriver<TupleStringBasicStringString> as Destroy_2: destroy(&self) = Self::destroy);
rt::forward!(TypedFixtureDriver<TupleStringBasicStringI8> as Destroy_2: destroy(&self) = Self::destroy);
rt::forward!(TypedFixtureDriver<TupleI32VectorI32> as Destroy_2: destroy(&self) = Self::destroy);

impl<ValueType: Copy> TypedFixtureDriver<ValueType> {
    #[inline]
    pub unsafe fn get_seeds<T: Copy>(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>)
    where
        T: GetSeedsFromSeedProvider,
    {
        self.p().cast::<T>().get_seeds_from_seed_provider(ret);
        let _seeds = rt::guard(ret);
        ret.reserve_2(ret.size().wrapping_add(self.seeds.size()));
        ret.insert_copy_with_last_wrap_iter_ptr(
            __wrap_iter::from_ptr(ret.end_mut()),
            self.seeds.begin(),
            self.seeds.end(),
        );
        core::mem::forget(_seeds);
    }

    #[inline]
    pub unsafe fn get_domains<T: Copy>(&self, ret: Ptr<UntypedDomain>)
    where
        unique_ptr<TypedDomainConcept<ValueType>, default_delete<TypedDomainConcept<ValueType>>>: rt::Destroy,
        unique_ptr<DomainModel<T, ValueType>, default_delete<DomainModel<T, ValueType>>>: rt::Destroy,
        DomainModel<T, ValueType>: ConstructCopy,
    {
        *ret.m() = UntypedDomain::new::<_, T>(self.domain.p());
    }

    #[inline]
    pub unsafe fn seed_provider(&self) -> Ptr<Ptr<rt::c_void>> { self.seed_provider }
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
    pub _of: PhantomData<ValueType>,
}

pub static TYPED_FIXTURE_DRIVER_BOOL_I32_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleI32I32U8Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleI32I32U8Allocator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            (*p1).get_domains::<AggregateOfImplU8SequenceContainerOfImplBool>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_U8_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtable<TupleI32I32U8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedFixtureDriverVtable::<TupleI32I32U8> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: |p0, p1| unsafe {
                (*p1).get_seeds::<FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>>(Ptr::new(p0))
            },
            get_domains: |p0, p1| unsafe {
                (*p1).get_domains::<AggregateOfImplU8SequenceContainerOfImplI32>(Ptr::new(p0))
            },
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_I32_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtable<tuple_1_2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedFixtureDriverVtable::<tuple_1_2> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: |p0, p1| unsafe {
                (*p1).get_seeds::<FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_2>>(Ptr::new(p0))
            },
            get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplI32>(Ptr::new(p0)) },
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_BOOL_SIMD128_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleSimd128ArraySimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleSimd128ArraySimd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>(
                Ptr::new(p0),
            )
        },
        get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplI32InRangeImplSimd128>(Ptr::new(p0)) },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I32_LESS_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtable<TupleI32Set>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedFixtureDriverVtable::<TupleI32Set> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: |p0, p1| unsafe {
                (*p1).get_seeds::<FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>>(Ptr::new(p0))
            },
            get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplI32Set>(Ptr::new(p0)) },
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_I8_CHAR_TRAITS_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleStringBasicStringString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleStringBasicStringString> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            (*p1).get_domains::<AggregateOfImplStringStringSequenceContainerOfImpl>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I8_U8_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleStringBasicStringFlagsU8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleStringBasicStringFlagsU8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplU8Domain>(Ptr::new(p0)) },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I8_U16_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleStringBasicStringFlagsU16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleStringBasicStringFlagsU16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplU16>(Ptr::new(p0)) },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I8_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleStringBasicStringI8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleStringBasicStringI8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe { (*p1).get_seeds_string(Ptr::new(p0)) },
        get_domains: |p0, p1| unsafe { (*p1).get_domains_string(Ptr::new(p0)) },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_I32_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleI32VectorI32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleI32VectorI32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe { (*p1).get_seeds::<FixtureDriverFnI32>(Ptr::new(p0)) },
        get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplI32Vector>(Ptr::new(p0)) },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_MODULE_VTABLE: rt::Const<(rt::VTable<TypedFixtureDriverVtable<TupleModule>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedFixtureDriverVtable::<TupleModule> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
            },
            test: |p0, p1| rt::pure_virtual(),
            get_seeds: |p0, p1| unsafe {
                (*p1).get_seeds::<FixtureDriverMember<TypeCanonicalizerTest, TupleModule>>(Ptr::new(p0))
            },
            get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplModule>(Ptr::new(p0)) },
            get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static TYPED_FIXTURE_DRIVER_MODULE_GRAPH_SPEC_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleModuleGraphSpec>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleModuleGraphSpec> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplModuleGraphSpec>(Ptr::new(p0)) },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_BOOL_WASM_OPCODE_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleWasmOpcodeBoolSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleWasmOpcodeBoolSimd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>>(
                Ptr::new(p0),
            )
        },
        get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplI32InRangeImplWasmOpcode>(Ptr::new(p0)) },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_WASM_OPCODE_FLOAT32_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<tuple<WasmOpcode, Float32, Float32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<tuple<WasmOpcode, Float32, Float32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe { (*p1).get_seeds::<FixtureDriverMemberWasmOpcode>(Ptr::new(p0)) },
        get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplFloat32>(Ptr::new(p0)) },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_WASM_OPCODE_VTABLE: rt::Const<
    (rt::VTable<TypedFixtureDriverVtable<TupleWasmOpcode>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleWasmOpcode> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplWasmOpcode>(Ptr::new(p0)) },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_FUZZ_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe { (*p1).get_domains::<AggregateOfImplSimd128DomainFuzzBinopOp>(Ptr::new(p0)) },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_SIMD128_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleWasmOpcodeSimd128Simd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleWasmOpcodeSimd128Simd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>(
                Ptr::new(p0),
            )
        },
        get_domains: |p0, p1| unsafe {
            (*p1).get_domains::<AggregateOfImplWasmOpcodeElementOfImplSimd128>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TYPED_FIXTURE_DRIVER_WASM_OPCODE_2_VTABLE: rt::Const<(
    rt::VTable<TypedFixtureDriverVtable<TupleWasmOpcodeWasmOpcodeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedFixtureDriverVtable::<TupleWasmOpcodeWasmOpcodeSimd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| rt::pure_virtual(),
        get_seeds: |p0, p1| unsafe {
            (*p1).get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>(
                Ptr::new(p0),
            )
        },
        get_domains: |p0, p1| unsafe {
            (*p1).get_domains::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub trait GetSeedsFromSeedProvider: Sized {
    unsafe fn get_seeds_from_seed_provider(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>);
}

pub unsafe fn force_vector_for_string_view<Src: Copy>(src: Ptr<Src>) -> Ptr<Src> {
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
    pub _of: PhantomData<T>,
}

rt::derives!([Fixture: Copy, T: Copy] FixtureDriverMember<Fixture, T>, base: TypedFixtureDriver<T>);

impl FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_BOOL_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleI32I32U8Allocator>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleI32I32U8Allocator>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleI32I32U8Allocator>,
                t = Domain::<TupleI32I32U8Allocator>::construct_copy::<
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
                    unsafe fn(
                        *mut TupleI32I32U8Allocator,
                        *const TypedDomainConcept<TupleI32I32U8Allocator>,
                        *const CopyableAny,
                    ),
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleI32I32U8Allocator>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_BOOL_VTABLE));
        self.m().fixture = unique_ptr::<ModuleGenerationTest, default_delete<ModuleGenerationTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_U8_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleI32I32U8>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleI32I32U8>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleI32I32U8>,
                t = Domain::<TupleI32I32U8>::construct_copy::<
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
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleI32I32U8>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_U8_VTABLE));
        self.m().fixture = unique_ptr::<ModuleGenerationTest, default_delete<ModuleGenerationTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_2> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<tuple_1_2>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<tuple_1_2>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<tuple_1_2>,
                t = Domain::<tuple_1_2>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<tuple_1_2>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE));
        self.m().fixture = unique_ptr::<SimplifiedLoweringFuzzTest, default_delete<SimplifiedLoweringFuzzTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_4_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleSimd128ArraySimd128>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleSimd128ArraySimd128>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleSimd128ArraySimd128>,
                t = Domain::<TupleSimd128ArraySimd128>::construct_copy::<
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
                    unsafe fn(
                        *const TypedDomainConcept<TupleSimd128ArraySimd128>,
                        *const CopyableAny,
                    ) -> TupleSimd128ArraySimd128,
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleSimd128ArraySimd128>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_4_VTABLE));
        self.m().fixture =
            unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SAFEPOINT_TABLE_FUZZ_TEST_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleI32Set>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleI32Set>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleI32Set>,
                t = Domain::<TupleI32Set>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleI32Set>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SAFEPOINT_TABLE_FUZZ_TEST_VTABLE));
        self.m().fixture = unique_ptr::<SafepointTableFuzzTest, default_delete<SafepointTableFuzzTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_REGEXP_ONE_BYTE_TEST_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleStringBasicStringFlagsU8>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleStringBasicStringFlagsU8>,
                t = Domain::<TupleStringBasicStringFlagsU8>::construct_copy::<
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
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleStringBasicStringFlagsU8>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_REGEXP_ONE_BYTE_TEST_VTABLE));
        self.m().fixture = unique_ptr::<RegExpOneByteTest, default_delete<RegExpOneByteTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_REGEXP_TWO_BYTE_TEST_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleStringBasicStringFlagsU16>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleStringBasicStringFlagsU16>,
                t = Domain::<TupleStringBasicStringFlagsU16>::construct_copy::<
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
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleStringBasicStringFlagsU16>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_REGEXP_TWO_BYTE_TEST_VTABLE));
        self.m().fixture = unique_ptr::<RegExpTwoByteTest, default_delete<RegExpTwoByteTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<JSONTest, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_JSON_TEST_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleStringBasicStringI8>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleStringBasicStringI8>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleStringBasicStringI8>,
                t = Domain::<TupleStringBasicStringI8>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(
                    domain
                )
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleStringBasicStringI8>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_JSON_TEST_VTABLE));
        self.m().fixture = unique_ptr::<JSONTest, default_delete<JSONTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<TypeCanonicalizerTest, TupleModule> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_TYPE_CANONICALIZER_TEST_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleModule>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleModule>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleModule>,
                t = Domain::<TupleModule>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleModule>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_TYPE_CANONICALIZER_TEST_VTABLE));
        self.m().fixture = unique_ptr::<TypeCanonicalizerTest, default_delete<TypeCanonicalizerTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GRAPH_FUZZ_TEST_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleModuleGraphSpec>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleModuleGraphSpec>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleModuleGraphSpec>,
                t = Domain::<TupleModuleGraphSpec>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(
                    domain
                )
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleModuleGraphSpec>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_MODULE_GRAPH_FUZZ_TEST_VTABLE));
        self.m().fixture = unique_ptr::<ModuleGraphFuzzTest, default_delete<ModuleGraphFuzzTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_3_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleWasmOpcodeBoolSimd128>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleWasmOpcodeBoolSimd128>,
                t = Domain::<TupleWasmOpcodeBoolSimd128>::construct_copy::<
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
                    unsafe fn(
                        *mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>,
                        BitGenRef,
                    ) -> TupleWasmOpcodeBoolSimd128,
                    unsafe fn(
                        *const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>,
                        *const CopyableAny,
                    ) -> TupleWasmOpcodeBoolSimd128,
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleWasmOpcodeBoolSimd128>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_3_VTABLE));
        self.m().fixture =
            unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::new();
        self.m().target_function = target_function;
    }
}

pub type FixtureDriverMemberWasmOpcode =
    FixtureDriverMember<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

impl FixtureDriverMemberWasmOpcode {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_FLOAT32_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<tuple<WasmOpcode, Float32, Float32>>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<tuple<WasmOpcode, Float32, Float32>>,
                t = Domain::<tuple<WasmOpcode, Float32, Float32>>::construct_copy::<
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
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<tuple<WasmOpcode, Float32, Float32>>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr =
            Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_FLOAT32_VTABLE));
        self.m().fixture = unique_ptr::<
            Float32CrossCompilerDeterminismTest,
            default_delete<Float32CrossCompilerDeterminismTest>,
        >::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleWasmOpcode>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleWasmOpcode>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleWasmOpcode>,
                t = Domain::<TupleWasmOpcode>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleWasmOpcode>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE));
        self.m().fixture = unique_ptr::<
            Float32CrossCompilerDeterminismTest,
            default_delete<Float32CrossCompilerDeterminismTest>,
        >::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_FUZZ_BINOP_OP_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                t = Domain::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct_copy::<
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
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr =
            Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_FUZZ_BINOP_OP_VTABLE));
        self.m().fixture =
            unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_U8_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleWasmOpcodeSimd128Simd128>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleWasmOpcodeSimd128Simd128>,
                t = Domain::<TupleWasmOpcodeSimd128Simd128>::construct_copy::<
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
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleWasmOpcodeSimd128Simd128>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_U8_VTABLE));
        self.m().fixture =
            unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::new();
        self.m().target_function = target_function;
    }
}

impl FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_I32_VTABLE));
        self.fixture.destroy::<(), (), (), ()>();
        TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        target_function: rt::MemberFn,
        domain: Ptr<Domain<TupleWasmOpcodeWasmOpcodeSimd128>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleWasmOpcodeWasmOpcodeSimd128>,
                t = Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::construct_copy::<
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
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleWasmOpcodeWasmOpcodeSimd128>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_I32_VTABLE));
        self.m().fixture =
            unique_ptr::<SimdCrossCompilerDeterminismTest, default_delete<SimdCrossCompilerDeterminismTest>>::new();
        self.m().target_function = target_function;
    }
}

rt::forward!(FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_2> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<JSONTest, TupleStringBasicStringI8> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<TypeCanonicalizerTest, TupleModule> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMemberWasmOpcode as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> as Destroy: destroy(&self) = Self::destroy);

impl<Fixture: Copy, T: Copy> FixtureDriverMember<Fixture, T> {
    #[inline]
    pub unsafe fn test<U: Copy>(&self, args_untyped: Ptr<MoveOnlyAny>)
    where
        Ptr<FixtureDriverTestClosure<Fixture, T>>:
            Apply<T, FixtureDriverTestClosure<Fixture, T>, Ptr<T>, 0, 0, 0, 0, 0, 0, U, 0, 0, 0, 0>,
        T: TypeId,
    {
        if !!eq_unique_ptr(self.fixture, Ptr::null()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/fixture_driver.h".as_ptr(),
                263,
                c"fixture_ != nullptr".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<82>(Ptr::new(rt::literal(
                        b"fixture is nullptr. Did you forget to instantiate it in one of the SetUp methods?\0",
                    ))),
            );
        }
        <Ptr<FixtureDriverTestClosure<Fixture, T>> as Apply<
            T,
            FixtureDriverTestClosure<Fixture, T>,
            Ptr<T>,
            0,
            0,
            0,
            0,
            0,
            0,
            U,
            0,
            0,
            0,
            0,
        >>::apply(
            Ptr::to(&mut FixtureDriverTestClosure::<Fixture, T> { this_: self.p(), _of: PhantomData }),
            args_untyped.get_as_mut::<T>(),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) {
        if (*self.seed_provider()).is_null() {
            *ret.m() = vector::new();
            return;
        }
        *ret.m() = vector::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverTestClosure<Fixture, T> {
    pub this_: Ptr<FixtureDriverMember<Fixture, T>>,
    pub _of: PhantomData<T>,
}

impl FixtureDriverTestClosure<ModuleGenerationTest, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call_u8(
        &self,
        args: Ptr<i32>,
        args_2: Ptr<i32>,
        args_3: Ptr<vector<u8, allocator<u8>>>,
        args_4: Ptr<bool>,
    ) {
        let object = self.this_.fixture.get();
        self.this_.target_function.get::<unsafe fn(
            *mut ModuleGenerationTest,
            i32,
            i32,
            *const vector<u8, allocator<u8>>,
            bool,
        ), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            *force_vector_for_string_view(args),
            *force_vector_for_string_view(args_2),
            force_vector_for_string_view(args_3).raw(),
            *force_vector_for_string_view(args_4),
        );
    }
}

impl FixtureDriverTestClosure<ModuleGenerationTest, TupleI32I32U8> {
    #[inline]
    pub unsafe fn call_u8(&self, args: Ptr<i32>, args_2: Ptr<i32>, args_3: Ptr<vector<u8, allocator<u8>>>) {
        let object = self.this_.fixture.get();
        self.this_
            .target_function
            .get::<unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            *force_vector_for_string_view(args),
            *force_vector_for_string_view(args_2),
            force_vector_for_string_view(args_3).raw(),
        );
    }
}

impl FixtureDriverTestClosure<SimplifiedLoweringFuzzTest, tuple_1_2> {
    #[inline]
    pub unsafe fn call_simplified_lowering_fuzz_test(&self, args: Ptr<i32>) {
        let object = self.this_.fixture.get().cast::<SimplifiedLoweringTest>();
        self.this_.target_function.get::<unsafe fn(*mut SimplifiedLoweringTest, i32), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            *force_vector_for_string_view(args),
        );
    }
}

impl<T: Copy, U: Copy> FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, tuple_4<T, U, i32, bool>> {
    #[inline]
    pub unsafe fn call_i32_ref(&self, args: Ptr<T>, args_2: Ptr<U>, args_3: Ptr<i32>, args_4: Ptr<bool>) {
        let object = self.this_.fixture.get();
        self.this_.target_function.get::<unsafe fn(*mut SimdCrossCompilerDeterminismTest, T, U, i32, bool), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            *force_vector_for_string_view(args),
            *force_vector_for_string_view(args_2),
            *force_vector_for_string_view(args_3),
            *force_vector_for_string_view(args_4),
        );
    }
}

impl FixtureDriverTestClosure<SafepointTableFuzzTest, TupleI32Set> {
    #[inline]
    pub unsafe fn call_i32_set(&self, args: Ptr<SetI32AllocatorI32>, args_2: Ptr<SetI32AllocatorI32>) {
        let object = self.this_.fixture.get();
        self.this_.target_function.get::<unsafe fn(
            *mut SafepointTableFuzzTest,
            *const SetI32AllocatorI32,
            *const SetI32AllocatorI32,
        ), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            force_vector_for_string_view(args).raw(),
            force_vector_for_string_view(args_2).raw(),
        );
    }
}

impl<Fixture: Copy, T: Copy>
    FixtureDriverTestClosure<Fixture, tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>
{
    #[inline]
    pub unsafe fn call_vector_ref(
        &self,
        args: Ptr<string>,
        args_2: Ptr<Flags<i32, i32, i32>>,
        args_3: Ptr<vector<T, allocator<T>>>,
    ) {
        let object = self.this_.fixture.get().cast::<RegExpTest<T>>();
        self.this_.target_function.get::<unsafe fn(
            *mut RegExpTest<T>,
            *const string,
            *const Flags<i32, i32, i32>,
            *const vector<T, allocator<T>>,
        ), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            force_vector_for_string_view(args).raw(),
            force_vector_for_string_view(args_2).raw(),
            force_vector_for_string_view(args_3).raw(),
        );
    }
}

impl<Fixture: Copy, T: Copy> FixtureDriverTestClosure<Fixture, T> {
    #[inline]
    pub unsafe fn call<U: Copy>(&self, args: Ptr<U>) {
        let object = self.this_.fixture.get();
        self.this_.target_function.get::<unsafe fn(*mut Fixture, *const U), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            force_vector_for_string_view(args).raw(),
        );
    }
}

impl FixtureDriverTestClosure<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
    #[inline]
    pub unsafe fn call_module_graph_fuzz_test(&self, args: Ptr<ModuleGraphSpec>) {
        let object = self.this_.fixture.get().cast::<ModuleGraphTest>();
        self.this_.target_function.get::<unsafe fn(*mut ModuleGraphTest, *const ModuleGraphSpec), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            force_vector_for_string_view(args).raw(),
        );
    }
}

impl FixtureDriverTestClosureFloat32 {
    #[inline]
    pub unsafe fn call_float32(&self, args: Ptr<WasmOpcode>, args_2: Ptr<Float32>, args_3: Ptr<Float32>) {
        let object = self.this_.fixture.get();
        self.this_
            .target_function
            .get::<unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32, u32), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            *force_vector_for_string_view(args),
            rt::same_bytes(*force_vector_for_string_view(args_2)),
            rt::same_bytes(*force_vector_for_string_view(args_3)),
        );
    }
}

impl FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
    #[inline]
    pub unsafe fn call_wasm_opcode_tuple(&self, args: Ptr<WasmOpcode>, args_2: Ptr<Float32>) {
        let object = self.this_.fixture.get();
        self.this_
            .target_function
            .get::<unsafe fn(*mut Float32CrossCompilerDeterminismTest, WasmOpcode, u32), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            *force_vector_for_string_view(args),
            rt::same_bytes(*force_vector_for_string_view(args_2)),
        );
    }
}

impl FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn call_simd128(
        &self,
        args: Ptr<WasmOpcode>,
        args_2: Ptr<WasmOpcode>,
        args_3: Ptr<Simd128>,
        args_4: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    ) {
        let object = self.this_.fixture.get();
        self.this_.target_function.get::<unsafe fn(
            *mut SimdCrossCompilerDeterminismTest,
            WasmOpcode,
            WasmOpcode,
            Simd128,
            *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
        ), _>(object)(
            self.this_.target_function.adjust(object).raw(),
            *force_vector_for_string_view(args),
            *force_vector_for_string_view(args_2),
            *force_vector_for_string_view(args_3),
            Ptr::to(&mut rt::scoped(vector::new_move(force_vector_for_string_view(args_4))).0).raw(),
        );
    }
}

impl FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn call_wasm_opcode_ref(
        &self,
        args: Ptr<WasmOpcode>,
        args_2: Ptr<WasmOpcode>,
        args_3: Ptr<WasmOpcode>,
        args_4: Ptr<array<Simd128, 4>>,
        args_5: Ptr<array<u8, 16>>,
        args_6: Ptr<array<u8, 16>>,
        args_7: Ptr<array<u8, 16>>,
        args_8: Ptr<array<u8, 16>>,
        args_9: Ptr<array<u8, 16>>,
        args_10: Ptr<array<u8, 16>>,
        args_11: Ptr<i32>,
        args_12: Ptr<bool>,
    ) {
        let object = self.this_.fixture.get();
        self.this_.target_function.get::<unsafe fn(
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
            self.this_.target_function.adjust(object).raw(),
            *force_vector_for_string_view(args),
            *force_vector_for_string_view(args_2),
            *force_vector_for_string_view(args_3),
            *force_vector_for_string_view(args_4),
            *force_vector_for_string_view(args_5),
            *force_vector_for_string_view(args_6),
            *force_vector_for_string_view(args_7),
            *force_vector_for_string_view(args_8),
            *force_vector_for_string_view(args_9),
            *force_vector_for_string_view(args_10),
            *force_vector_for_string_view(args_11),
            *force_vector_for_string_view(args_12),
        );
    }
}

impl FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call_wasm_opcode_ref(
        &self,
        args: Ptr<WasmOpcode>,
        args_2: Ptr<WasmOpcode>,
        args_3: Ptr<WasmOpcode>,
        args_4: Ptr<WasmOpcode>,
        args_5: Ptr<array<Simd128, 2>>,
        args_6: Ptr<i32>,
        args_7: Ptr<u8>,
        args_8: Ptr<i32>,
        args_9: Ptr<bool>,
    ) {
        let object = self.this_.fixture.get();
        self.this_.target_function.get::<unsafe fn(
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
            self.this_.target_function.adjust(object).raw(),
            *force_vector_for_string_view(args),
            *force_vector_for_string_view(args_2),
            *force_vector_for_string_view(args_3),
            *force_vector_for_string_view(args_4),
            *force_vector_for_string_view(args_5),
            *force_vector_for_string_view(args_6),
            *force_vector_for_string_view(args_7),
            *force_vector_for_string_view(args_8),
            *force_vector_for_string_view(args_9),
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
    pub _of: PhantomData<T>,
}

pub static FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_BOOL_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<ModuleGenerationTest, TupleI32I32U8Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<ModuleGenerationTest, TupleI32I32U8Allocator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32I32U8Allocator>)
                .get_seeds::<FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32I32U8Allocator>)
                .get_domains::<AggregateOfImplU8SequenceContainerOfImplBool>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_MODULE_GENERATION_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<ModuleGenerationTest, TupleI32I32U8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<ModuleGenerationTest, TupleI32I32U8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32I32U8>)
                .get_seeds::<FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32I32U8>)
                .get_domains::<AggregateOfImplU8SequenceContainerOfImplI32>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimplifiedLoweringFuzzTest, tuple_1_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<SimplifiedLoweringFuzzTest, tuple_1_2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<tuple_1_2>)
                .get_seeds::<FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_2>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<tuple_1_2>).get_domains::<AggregateOfImplI32>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_4_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleSimd128ArraySimd128>)
                .get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>(Ptr::new(
                    p0,
                ))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleSimd128ArraySimd128>)
                .get_domains::<AggregateOfImplI32InRangeImplSimd128>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SAFEPOINT_TABLE_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SafepointTableFuzzTest, TupleI32Set>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<SafepointTableFuzzTest, TupleI32Set> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32Set>)
                .get_seeds::<FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32Set>).get_domains::<AggregateOfImplI32Set>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_REGEXP_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<RegExpOneByteTest, TupleStringBasicStringFlagsU8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<RegExpOneByteTest, TupleStringBasicStringFlagsU8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU8>)
                .get_seeds::<FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU8>)
                .get_domains::<AggregateOfImplU8Domain>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_REGEXP_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU16>)
                .get_seeds::<FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU16>)
                .get_domains::<AggregateOfImplU16>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_JSON_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<JSONTest, TupleStringBasicStringI8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<JSONTest, TupleStringBasicStringI8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<string>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringI8>).get_seeds_string(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringI8>).get_domains_string(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_TYPE_CANONICALIZER_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<TypeCanonicalizerTest, TupleModule>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<TypeCanonicalizerTest, TupleModule> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleModule>)
                .get_seeds::<FixtureDriverMember<TypeCanonicalizerTest, TupleModule>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleModule>).get_domains::<AggregateOfImplModule>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_MODULE_GRAPH_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<ModuleGraphFuzzTest, TupleModuleGraphSpec>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleModuleGraphSpec>)
                .get_seeds::<FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleModuleGraphSpec>)
                .get_domains::<AggregateOfImplModuleGraphSpec>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_3_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeBoolSimd128>)
                .get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>>(
                    Ptr::new(p0),
                )
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeBoolSimd128>)
                .get_domains::<AggregateOfImplI32InRangeImplWasmOpcode>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub type FixtureDriverVtableMember =
    FixtureDriverMemberVtable<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

pub static FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_FLOAT32_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverVtableMember>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverVtableMember {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>>)
                .get_seeds::<FixtureDriverMemberWasmOpcode>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>>)
                .get_domains::<AggregateOfImplFloat32>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcode>)
                .get_seeds::<FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcode>)
                .get_domains::<AggregateOfImplWasmOpcode>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_FUZZ_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>).get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>)
                .get_domains::<AggregateOfImplSimd128DomainFuzzBinopOp>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>)
                .get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>(
                    Ptr::new(p0),
                )
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>)
                .get_domains::<AggregateOfImplWasmOpcodeElementOfImplSimd128>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>)
                .get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>(
                    Ptr::new(p0),
                )
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>)
                .get_domains::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub type FixtureDriverTestClosureFloat32 =
    FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

rt::forward!(FixtureDriverTestClosure<ModuleGenerationTest, TupleI32I32U8Allocator> as CallWith4ArgsAndArgs<i32, i32, vector<u8, allocator<u8>>, bool, Ptr<i32>, Ptr<i32>, Ptr<vector<u8, allocator<u8>>>, Ptr<bool>>: call(&self, args: Ptr<i32>, args_2: Ptr<i32>, args_3: Ptr<vector<u8, allocator<u8>>>, args_4: Ptr<bool>) = Self::call_u8);
rt::forward!(FixtureDriverTestClosure<ModuleGenerationTest, TupleI32I32U8> as CallWith3Args<i32, i32, vector<u8, allocator<u8>>, Ptr<i32>, Ptr<i32>, Ptr<vector<u8, allocator<u8>>>>: call(&self, args: Ptr<i32>, args_2: Ptr<i32>, args_3: Ptr<vector<u8, allocator<u8>>>) = Self::call_u8);
rt::forward!(FixtureDriverTestClosure<SimplifiedLoweringFuzzTest, tuple_1_2> as CallWithArgsString<i32, Ptr<i32>>: call(&self, args: Ptr<i32>) = Self::call_simplified_lowering_fuzz_test);

impl<T: Copy, U: Copy> CallWith4ArgsAndArgs<T, U, i32, bool, Ptr<T>, Ptr<U>, Ptr<i32>, Ptr<bool>>
    for FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, tuple_4<T, U, i32, bool>>
{
    #[inline(always)]
    unsafe fn call(&self, args: Ptr<T>, args_2: Ptr<U>, args_3: Ptr<i32>, args_4: Ptr<bool>) {
        FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, tuple_4<T, U, i32, bool>>::call_i32_ref(
            self, args, args_2, args_3, args_4,
        )
    }
}

rt::forward!(FixtureDriverTestClosure<SafepointTableFuzzTest, TupleI32Set> as CallWith2ArgsI32<SetI32AllocatorI32, SetI32AllocatorI32, Ptr<SetI32AllocatorI32>, Ptr<SetI32AllocatorI32>>: call(&self, args: Ptr<SetI32AllocatorI32>, args_2: Ptr<SetI32AllocatorI32>) = Self::call_i32_set);

impl<T: Copy, Fixture: Copy>
    CallWith3Args<
        string,
        Flags<i32, i32, i32>,
        vector<T, allocator<T>>,
        Ptr<string>,
        Ptr<Flags<i32, i32, i32>>,
        Ptr<vector<T, allocator<T>>>,
    > for FixtureDriverTestClosure<Fixture, tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn call(&self, args: Ptr<string>, args_2: Ptr<Flags<i32, i32, i32>>, args_3: Ptr<vector<T, allocator<T>>>) {
        FixtureDriverTestClosure::<Fixture, tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>::call_vector_ref(self, args, args_2, args_3)
    }
}

rt::forward!(FixtureDriverTestClosure<JSONTest, TupleStringBasicStringI8> as CallWithArgsString<string, Ptr<string>>: call(&self, args: Ptr<string>) = Self::call::<string>);
rt::forward!(FixtureDriverTestClosure<TypeCanonicalizerTest, TupleModule> as CallWithArgsString<vector<Module, allocator<Module>>, Ptr<vector<Module, allocator<Module>>>>: call(&self, args: Ptr<vector<Module, allocator<Module>>>) = Self::call::<vector<Module, allocator<Module>>>);
rt::forward!(FixtureDriverTestClosure<ModuleGraphFuzzTest, TupleModuleGraphSpec> as CallWithArgsString<ModuleGraphSpec, Ptr<ModuleGraphSpec>>: call(&self, args: Ptr<ModuleGraphSpec>) = Self::call_module_graph_fuzz_test);
rt::forward!(FixtureDriverTestClosureFloat32 as CallWith3Args<WasmOpcode, Float32, Float32, Ptr<WasmOpcode>, Ptr<Float32>, Ptr<Float32>>: call(&self, args: Ptr<WasmOpcode>, args_2: Ptr<Float32>, args_3: Ptr<Float32>) = Self::call_float32);
rt::forward!(FixtureDriverTestClosure<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> as CallWith2ArgsI32<WasmOpcode, Float32, Ptr<WasmOpcode>, Ptr<Float32>>: call(&self, args: Ptr<WasmOpcode>, args_2: Ptr<Float32>) = Self::call_wasm_opcode_tuple);
rt::forward!(FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> as CallWith4ArgsAndArgs<WasmOpcode, WasmOpcode, Simd128, vector<FuzzBinopOp, allocator<FuzzBinopOp>>, Ptr<WasmOpcode>, Ptr<WasmOpcode>, Ptr<Simd128>, Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>: call(&self, args: Ptr<WasmOpcode>, args_2: Ptr<WasmOpcode>, args_3: Ptr<Simd128>, args_4: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>) = Self::call_simd128);

impl<Fixture: Copy, T: Copy> GetSeedsFromSeedProvider for FixtureDriverMember<Fixture, T> {
    #[inline(always)]
    unsafe fn get_seeds_from_seed_provider(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) {
        FixtureDriverMember::<Fixture, T>::get_seeds_from_seed_provider(self, ret)
    }
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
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
    pub _of: PhantomData<T>,
}

rt::derives!([TargetFunction: Copy, T: Copy] FixtureDriverFn<TargetFunction, T>, base: TypedFixtureDriver<T>);

impl<T: Copy, U: Copy> FixtureDriverFn<Option<T>, U> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        TypedFixtureDriver<U>: Destroy_2,
    {
        <TypedFixtureDriver<U> as Destroy_2>::destroy(self);
    }

    #[inline]
    pub unsafe fn test(&self, args_untyped: Ptr<MoveOnlyAny>)
    where
        Ptr<FixtureDriverTestClosure_2<Option<T>, U>>:
            Apply<U, FixtureDriverTestClosure_2<Option<T>, U>, Ptr<U>, 0, 0, 0, 0, 0, 0, (), 0, 0, 0, 0>,
        U: TypeId,
    {
        <Ptr<FixtureDriverTestClosure_2<Option<T>, U>> as Apply<
            U,
            FixtureDriverTestClosure_2<Option<T>, U>,
            Ptr<U>,
            0,
            0,
            0,
            0,
            0,
            0,
            (),
            0,
            0,
            0,
            0,
        >>::apply(
            Ptr::to(&mut FixtureDriverTestClosure_2::<Option<T>, U> { this_: self.p(), _of: PhantomData }),
            args_untyped.get_as_mut::<U>(),
        );
    }

    #[inline]
    pub unsafe fn get_seeds_from_seed_provider(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) {
        if (*self.seed_provider()).is_null() {
            *ret.m() = vector::new();
            return;
        }
        *ret.m() = vector::new();
    }
}

pub type FixtureDriverFnI32 = FixtureDriverFn<Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>>;

impl FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn construct_string(
        &self,
        target_function: Option<unsafe fn(*const string, *const string)>,
        domain: Ptr<Domain<TupleStringBasicStringString>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleStringBasicStringString>,
                t = Domain::<TupleStringBasicStringString>::construct_copy::<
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
                >(domain)
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleStringBasicStringString>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_FN_STRING_VTABLE));
        self.m().target_function = target_function;
    }
}

impl FixtureDriverFn<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn construct_i8(
        &self,
        target_function: Option<unsafe fn(*mut string)>,
        domain: Ptr<Domain<TupleStringBasicStringI8>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleStringBasicStringI8>,
                t = Domain::<TupleStringBasicStringI8>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(
                    domain
                )
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleStringBasicStringI8>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_FN_I8_VTABLE));
        self.m().target_function = target_function;
    }
}

impl FixtureDriverFnI32 {
    #[inline]
    pub unsafe fn construct_i32(
        &self,
        target_function: Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
        domain: Ptr<Domain<TupleI32VectorI32>>,
        seeds: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        seed_provider: Ptr<Ptr<rt::c_void>>,
    ) {
        {
            rt::object!(
                Domain<TupleI32VectorI32>,
                t = Domain::<TupleI32VectorI32>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(
                    domain
                )
            );
            rt::scoped!(vector<CopyableAny, allocator<CopyableAny>>, t_2 = vector::new_move(seeds));
            TypedFixtureDriver::<TupleI32VectorI32>::construct(self, t, t_2.p(), seed_provider);
        }
        self.m().vptr = Ptr::new(rt::table!(FIXTURE_DRIVER_FN_I32_VTABLE));
        self.m().target_function = target_function;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverTestClosure_2<TargetFunction, T = TupleI32VectorI32> {
    pub this_: Ptr<FixtureDriverFn<TargetFunction, T>>,
    pub _of: PhantomData<T>,
}

impl FixtureDriverTestClosure_2<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn call_string_ref(&self, args: Ptr<string>, args_2: Ptr<string>) {
        rt::known(self.this_.target_function)(
            force_vector_for_string_view(args).raw(),
            force_vector_for_string_view(args_2).raw(),
        );
    }
}

impl FixtureDriverTestClosure_2<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn call_string_tuple(&self, args: Ptr<string>) {
        rt::known(self.this_.target_function)(
            Ptr::to(&mut rt::scoped(string::new_move(force_vector_for_string_view(args))).0).raw(),
        );
    }
}

impl FixtureDriverTestClosureI32 {
    #[inline]
    pub unsafe fn call_i32(&self, args: Ptr<vector<i32, allocator<i32>>>, args_2: Ptr<i32>) {
        rt::known(self.this_.target_function)(
            Ptr::to(&mut rt::scoped(vector::new_move(force_vector_for_string_view(args))).0).raw(),
            *force_vector_for_string_view(args_2),
        );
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
    pub _of: PhantomData<T>,
}

pub static FIXTURE_DRIVER_FN_STRING_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverFnVtable<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverFnVtable::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringString>).get_seeds::<FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringString>)
                .get_domains::<AggregateOfImplStringStringSequenceContainerOfImpl>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_FN_I8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverFnVtable<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverFnVtable::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe { (*p0).test(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringI8>).get_seeds_string(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringI8>).get_domains_string(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
        _of: PhantomData,
    },
},));

pub type FixtureDriverVtableFn = FixtureDriverFnVtable<Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>>;

pub static FIXTURE_DRIVER_FN_I32_VTABLE: rt::Const<(rt::VTable<FixtureDriverVtableFn>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FixtureDriverVtableFn {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
            },
            test: |p0, p1| unsafe { (*p0).test(Ptr::new(p1)) },
            get_seeds: |p0, p1| unsafe {
                Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32VectorI32>).get_seeds::<FixtureDriverFnI32>(Ptr::new(p0))
            },
            get_domains: |p0, p1| unsafe {
                Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32VectorI32>)
                    .get_domains::<AggregateOfImplI32Vector>(Ptr::new(p0))
            },
            get_seeds_from_seed_provider: |p0, p1| unsafe { (*p1).get_seeds_from_seed_provider(Ptr::new(p0)) },
            _of: PhantomData,
        },
    },));

pub type FixtureDriverTestClosureI32 =
    FixtureDriverTestClosure_2<Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>>;

rt::forward!(FixtureDriverTestClosure_2<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> as CallWith2ArgsString<string, string, Ptr<string>, Ptr<string>>: call(&self, args: Ptr<string>, args_2: Ptr<string>) = Self::call_string_ref);
rt::forward!(FixtureDriverTestClosureI32 as CallWith2ArgsString<vector<i32, allocator<i32>>, i32, Ptr<vector<i32, allocator<i32>>>, Ptr<i32>>: call(&self, args: Ptr<vector<i32, allocator<i32>>>, args_2: Ptr<i32>) = Self::call_i32);

impl<T: Copy, U: Copy> GetSeedsFromSeedProvider for FixtureDriverFn<Option<T>, U> {
    #[inline(always)]
    unsafe fn get_seeds_from_seed_provider(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) {
        FixtureDriverFn::<Option<T>, U>::get_seeds_from_seed_provider(self, ret)
    }
}

/// The fixture driver for "NoFixture", which is the tag used for the FUZZ_TEST
/// macro that uses no fixtures. No fixture is created.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImpl<TargetFunction, T = TupleI32VectorI32> {
    pub base: FixtureDriverFn<TargetFunction, T>,
    pub _of: PhantomData<T>,
}

rt::derives!([TargetFunction: Copy, T: Copy] FixtureDriverImpl<TargetFunction, T>, base: FixtureDriverFn<TargetFunction, T>);

impl FixtureDriverImpl<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn construct_string(
        &self,
        p1: Option<unsafe fn(*const string, *const string)>,
        p2: Ptr<Domain<TupleStringBasicStringString>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverFn::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>::construct_string(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_STRING_VTABLE));
    }
}

impl<T: Copy, U: Copy> FixtureDriverImpl<Option<T>, U> {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<FixtureDriverImplVtable<Option<T>, U>>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        TypedFixtureDriver<U>: Destroy_2,
    {
        FixtureDriverFn::<Option<T>, U>::destroy(self);
    }
}

impl FixtureDriverImpl<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn construct_i8(
        &self,
        p1: Option<unsafe fn(*mut string)>,
        p2: Ptr<Domain<TupleStringBasicStringI8>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverFn::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>::construct_i8(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_I8_VTABLE));
    }
}

pub type FixtureDriverImplI32 = FixtureDriverImpl<Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>>;

impl FixtureDriverImplI32 {
    #[inline]
    pub unsafe fn construct_i32(
        &self,
        p1: Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
        p2: Ptr<Domain<TupleI32VectorI32>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverFnI32::construct_i32(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_I32_VTABLE));
    }
}

rt::forward!(FixtureDriverImpl<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> as ConstructFn<unsafe fn(*const string, *const string), TupleStringBasicStringString>: construct(&self, p1: Option<unsafe fn(*const string, *const string)>, p2: Ptr<Domain<TupleStringBasicStringString>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct_string);
rt::forward!(FixtureDriverImpl<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> as ConstructFn<unsafe fn(*mut string), TupleStringBasicStringI8>: construct(&self, p1: Option<unsafe fn(*mut string)>, p2: Ptr<Domain<TupleStringBasicStringI8>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct_i8);
rt::forward!(FixtureDriverImplI32 as ConstructFn<unsafe fn(*mut vector<i32, allocator<i32>>, i32), TupleI32VectorI32>: construct(&self, p1: Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>, p2: Ptr<Domain<TupleI32VectorI32>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct_i32);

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
    pub _of: PhantomData<T>,
}

pub static FIXTURE_DRIVER_IMPL_STRING_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplVtable<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplVtable::<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe {
            Ptr::new(
                p0 as *mut FixtureDriverFn<
                    Option<unsafe fn(*const string, *const string)>,
                    TupleStringBasicStringString,
                >,
            )
            .test(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringString>).get_seeds::<FixtureDriverFn<Option<unsafe fn(*const string, *const string)>, TupleStringBasicStringString>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringString>)
                .get_domains::<AggregateOfImplStringStringSequenceContainerOfImpl>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(
                p1 as *mut FixtureDriverFn<
                    Option<unsafe fn(*const string, *const string)>,
                    TupleStringBasicStringString,
                >,
            )
            .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_I8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplVtable<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplVtable::<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
        },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverFn<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>)
                .test(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringI8>).get_seeds_string(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringI8>).get_domains_string(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverFn<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub type FixtureDriverImplVtable_2 = FixtureDriverImplVtable<Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>>;

pub static FIXTURE_DRIVER_IMPL_I32_VTABLE: rt::Const<(rt::VTable<FixtureDriverImplVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FixtureDriverImplVtable_2 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_fuzz_test: |p0, p1| unsafe { Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test(Ptr::new(p1)) },
            run_fuzz_test_iteration: |p0, p1| unsafe {
                Ptr::new(p0 as *mut UntypedFixtureDriver).run_fuzz_test_iteration(Ptr::new(p1))
            },
            test: |p0, p1| unsafe { Ptr::new(p0 as *mut FixtureDriverFnI32).test(Ptr::new(p1)) },
            get_seeds: |p0, p1| unsafe {
                Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32VectorI32>).get_seeds::<FixtureDriverFnI32>(Ptr::new(p0))
            },
            get_domains: |p0, p1| unsafe {
                Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32VectorI32>)
                    .get_domains::<AggregateOfImplI32Vector>(Ptr::new(p0))
            },
            get_seeds_from_seed_provider: |p0, p1| unsafe {
                Ptr::new(p1 as *mut FixtureDriverFnI32).get_seeds_from_seed_provider(Ptr::new(p0))
            },
            _of: PhantomData,
        },
    },));

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

/// The fixture driver for test fixtures with explicit setup that assume the
/// "per-fuzz-test" semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixtureDriverImplMember<Fixture, T> {
    pub base: FixtureDriverMember<Fixture, T>,
    pub _of: PhantomData<T>,
}

rt::derives!([Fixture: Copy, T: Copy] FixtureDriverImplMember<Fixture, T>, base: FixtureDriverMember<Fixture, T>);

impl FixtureDriverImplMember<ModuleGenerationTest, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleI32I32U8Allocator>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8Allocator>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GENERATION_TEST_BOOL_VTABLE));
    }
}

impl<Fixture: Copy, T: Copy> FixtureDriverImplMember<Fixture, T> {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<FixtureDriverImplMemberVtable<Fixture, T>>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        FixtureDriverMember<Fixture, T>: Destroy,
    {
        <FixtureDriverMember<Fixture, T> as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn run_fuzz_test_iteration(&self, run_iteration: Ptr<AnyInvocable<Impl>>) { run_iteration.call(); }
}

impl FixtureDriverImplMember<ModuleGenerationTest, TupleI32I32U8> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleI32I32U8>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<ModuleGenerationTest, TupleI32I32U8>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GENERATION_TEST_U8_VTABLE));
    }
}

impl FixtureDriverImplMember<SimplifiedLoweringFuzzTest, tuple_1_2> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<tuple_1_2>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<SimplifiedLoweringFuzzTest, tuple_1_2>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        self.fixture.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_simplified_lowering_fuzz_test()).0));
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>().set_up();
        run_test.call();
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<SimplifiedLoweringTest>>().tear_down();
        self.fixture.assign_ptrrtcvoid(Ptr::null());
    }
}

impl FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleSimd128ArraySimd128>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>::construct(
            self, p1, p2, p3, p4,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_4_VTABLE));
    }
}

impl FixtureDriverImplMember<SafepointTableFuzzTest, TupleI32Set> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleI32Set>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<SafepointTableFuzzTest, TupleI32Set>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SAFEPOINT_TABLE_FUZZ_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        self.fixture.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_safepoint_table_fuzz_test()).0));
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithZone>>().set_up();
        run_test.call();
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithZone>>().tear_down();
        self.fixture.assign_ptrrtcvoid(Ptr::null());
    }
}

impl FixtureDriverImplMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleStringBasicStringFlagsU8>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<RegExpOneByteTest, TupleStringBasicStringFlagsU8>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_REGEXP_ONE_BYTE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        self.fixture.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_regexp_one_byte_test()).0));
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up();
        run_test.call();
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down();
        self.fixture.assign_ptrrtcvoid(Ptr::null());
    }
}

impl FixtureDriverImplMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleStringBasicStringFlagsU16>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_REGEXP_TWO_BYTE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        self.fixture.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_regexp_two_byte_test()).0));
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up();
        run_test.call();
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down();
        self.fixture.assign_ptrrtcvoid(Ptr::null());
    }
}

impl FixtureDriverImplMember<JSONTest, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleStringBasicStringI8>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<JSONTest, TupleStringBasicStringI8>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_JSON_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        self.fixture.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_json_test()).0));
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up();
        run_test.call();
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down();
        self.fixture.assign_ptrrtcvoid(Ptr::null());
    }
}

impl FixtureDriverImplMember<TypeCanonicalizerTest, TupleModule> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleModule>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<TypeCanonicalizerTest, TupleModule>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_TYPE_CANONICALIZER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        self.fixture.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_type_canonicalizer_test()).0));
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithPlatform>>().set_up();
        run_test.call();
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithPlatform>>().tear_down();
        self.fixture.assign_ptrrtcvoid(Ptr::null());
    }
}

impl FixtureDriverImplMember<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleModuleGraphSpec>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<ModuleGraphFuzzTest, TupleModuleGraphSpec>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GRAPH_FUZZ_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        self.fixture.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_module_graph_fuzz_test()).0));
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>().set_up();
        run_test.call();
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<ModuleGraphTest>>().tear_down();
        self.fixture.assign_ptrrtcvoid(Ptr::null());
    }
}

impl FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleWasmOpcodeBoolSimd128>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::construct(
            self, p1, p2, p3, p4,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_3_VTABLE));
    }
}

pub type FixtureDriverImplMemberWasmOpcode =
    FixtureDriverImplMember<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

impl FixtureDriverImplMemberWasmOpcode {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<tuple<WasmOpcode, Float32, Float32>>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMemberWasmOpcode::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_FLOAT32_VTABLE));
    }
}

impl FixtureDriverImplMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleWasmOpcode>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::construct(self, p1, p2, p3, p4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE));
    }
}

impl FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::construct(
            self, p1, p2, p3, p4,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_FUZZ_BINOP_OP_VTABLE));
    }
}

impl FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleWasmOpcodeSimd128Simd128>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>::construct(
            self, p1, p2, p3, p4,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_U8_VTABLE));
    }
}

impl FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: rt::MemberFn,
        p2: Ptr<Domain<TupleWasmOpcodeWasmOpcodeSimd128>>,
        p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>,
        p4: Ptr<Ptr<rt::c_void>>,
    ) {
        FixtureDriverMember::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::construct(
            self, p1, p2, p3, p4,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_I32_VTABLE));
    }
}

rt::forward!(FixtureDriverImplMember<ModuleGenerationTest, TupleI32I32U8Allocator> as ConstructMember<TupleI32I32U8Allocator>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleI32I32U8Allocator>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<ModuleGenerationTest, TupleI32I32U8> as ConstructMember<TupleI32I32U8>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleI32I32U8>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<SimplifiedLoweringFuzzTest, tuple_1_2> as ConstructMember<tuple_1_2>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<tuple_1_2>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> as ConstructMember<TupleSimd128ArraySimd128>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleSimd128ArraySimd128>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<SafepointTableFuzzTest, TupleI32Set> as ConstructMember<TupleI32Set>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleI32Set>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8> as ConstructMember<TupleStringBasicStringFlagsU8>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleStringBasicStringFlagsU8>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> as ConstructMember<TupleStringBasicStringFlagsU16>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleStringBasicStringFlagsU16>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<JSONTest, TupleStringBasicStringI8> as ConstructMember<TupleStringBasicStringI8>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleStringBasicStringI8>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<TypeCanonicalizerTest, TupleModule> as ConstructMember<TupleModule>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleModule>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<ModuleGraphFuzzTest, TupleModuleGraphSpec> as ConstructMember<TupleModuleGraphSpec>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleModuleGraphSpec>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> as ConstructMember<TupleWasmOpcodeBoolSimd128>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleWasmOpcodeBoolSimd128>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMemberWasmOpcode as ConstructMember<tuple<WasmOpcode, Float32, Float32>>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<tuple<WasmOpcode, Float32, Float32>>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> as ConstructMember<TupleWasmOpcode>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleWasmOpcode>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> as ConstructMember<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> as ConstructMember<TupleWasmOpcodeSimd128Simd128>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleWasmOpcodeSimd128Simd128>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);
rt::forward!(FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> as ConstructMember<TupleWasmOpcodeWasmOpcodeSimd128>: construct(&self, p1: rt::MemberFn, p2: Ptr<Domain<TupleWasmOpcodeWasmOpcodeSimd128>>, p3: Ptr<vector<CopyableAny, allocator<CopyableAny>>>, p4: Ptr<Ptr<rt::c_void>>) = Self::construct);

impl<T: Copy> FixtureDriverImplMember<ModuleGenerationTest, T> {
    #[inline]
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        self.fixture.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_module_generation_test()).0));
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up();
        run_test.call();
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down();
        self.fixture.assign_ptrrtcvoid(Ptr::null());
    }
}

impl<T: Copy> FixtureDriverImplMember<SimdCrossCompilerDeterminismTest, T> {
    #[inline]
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        self.fixture
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_simd_cross_compiler_determinism_test()).0));
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().set_up();
        run_test.call();
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().tear_down();
        self.fixture.assign_ptrrtcvoid(Ptr::null());
    }
}

impl<T: Copy> FixtureDriverImplMember<Float32CrossCompilerDeterminismTest, T> {
    #[inline]
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) {
        self.fixture.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_float32_cross_compiler_determinism_test()).0,
        ));
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().set_up();
        run_test.call();
        self.fixture.arrow().cast::<GoogleTestFixtureAdapter<TestWithNativeContext>>().tear_down();
        self.fixture.assign_ptrrtcvoid(Ptr::null());
    }
}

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
    pub _of: PhantomData<T>,
}

pub static FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GENERATION_TEST_BOOL_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<ModuleGenerationTest, TupleI32I32U8Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<ModuleGenerationTest, TupleI32I32U8Allocator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>)
                .test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32I32U8Allocator>)
                .get_seeds::<FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32I32U8Allocator>)
                .get_domains::<AggregateOfImplU8SequenceContainerOfImplBool>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8Allocator>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GENERATION_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<ModuleGenerationTest, TupleI32I32U8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<ModuleGenerationTest, TupleI32I32U8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>).test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32I32U8>)
                .get_seeds::<FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32I32U8>)
                .get_domains::<AggregateOfImplU8SequenceContainerOfImplI32>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<ModuleGenerationTest, TupleI32I32U8>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMPLIFIED_LOWERING_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimplifiedLoweringFuzzTest, tuple_1_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<SimplifiedLoweringFuzzTest, tuple_1_2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_2>).test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<tuple_1_2>)
                .get_seeds::<FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_2>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<tuple_1_2>).get_domains::<AggregateOfImplI32>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<SimplifiedLoweringFuzzTest, tuple_1_2>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_4_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>)
                .test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleSimd128ArraySimd128>)
                .get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>(Ptr::new(
                    p0,
                ))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleSimd128ArraySimd128>)
                .get_domains::<AggregateOfImplI32InRangeImplSimd128>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SAFEPOINT_TABLE_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SafepointTableFuzzTest, TupleI32Set>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<SafepointTableFuzzTest, TupleI32Set> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>).test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32Set>)
                .get_seeds::<FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleI32Set>).get_domains::<AggregateOfImplI32Set>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<SafepointTableFuzzTest, TupleI32Set>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_REGEXP_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<RegExpOneByteTest, TupleStringBasicStringFlagsU8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<RegExpOneByteTest, TupleStringBasicStringFlagsU8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>)
                .test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU8>)
                .get_seeds::<FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU8>)
                .get_domains::<AggregateOfImplU8Domain>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<RegExpOneByteTest, TupleStringBasicStringFlagsU8>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_REGEXP_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<RegExpTwoByteTest, TupleStringBasicStringFlagsU16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>)
                .test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU16>)
                .get_seeds::<FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringFlagsU16>)
                .get_domains::<AggregateOfImplU16>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<RegExpTwoByteTest, TupleStringBasicStringFlagsU16>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_JSON_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<JSONTest, TupleStringBasicStringI8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<JSONTest, TupleStringBasicStringI8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<JSONTest, TupleStringBasicStringI8>).test::<string>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringI8>).get_seeds_string(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleStringBasicStringI8>).get_domains_string(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<JSONTest, TupleStringBasicStringI8>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_TYPE_CANONICALIZER_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<TypeCanonicalizerTest, TupleModule>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<TypeCanonicalizerTest, TupleModule> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<TypeCanonicalizerTest, TupleModule>).test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleModule>)
                .get_seeds::<FixtureDriverMember<TypeCanonicalizerTest, TupleModule>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleModule>).get_domains::<AggregateOfImplModule>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<TypeCanonicalizerTest, TupleModule>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_MODULE_GRAPH_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<ModuleGraphFuzzTest, TupleModuleGraphSpec>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<ModuleGraphFuzzTest, TupleModuleGraphSpec> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>).test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleModuleGraphSpec>)
                .get_seeds::<FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleModuleGraphSpec>)
                .get_domains::<AggregateOfImplModuleGraphSpec>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<ModuleGraphFuzzTest, TupleModuleGraphSpec>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_3_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>)
                .test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeBoolSimd128>)
                .get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>>(
                    Ptr::new(p0),
                )
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeBoolSimd128>)
                .get_domains::<AggregateOfImplI32InRangeImplWasmOpcode>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub type FixtureDriverImplVtableMember =
    FixtureDriverImplMemberVtable<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

pub static FIXTURE_DRIVER_IMPL_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_FLOAT32_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplVtableMember>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplVtableMember {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe { Ptr::new(p0 as *mut FixtureDriverMemberWasmOpcode).test::<()>(Ptr::new(p1)) },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>>)
                .get_seeds::<FixtureDriverMemberWasmOpcode>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<tuple<WasmOpcode, Float32, Float32>>)
                .get_domains::<AggregateOfImplFloat32>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMemberWasmOpcode).get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_FLOAT32_CROSS_COMPILER_DETERMINISM_TEST_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>)
                .test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcode>)
                .get_seeds::<FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcode>)
                .get_domains::<AggregateOfImplWasmOpcode>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_FUZZ_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(
                p0 as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            )
            .test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>).get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>(Ptr::new(p0))
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>)
                .get_domains::<AggregateOfImplSimd128DomainFuzzBinopOp>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(
                p1 as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            )
            .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>)
                .test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>)
                .get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>(
                    Ptr::new(p0),
                )
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeSimd128Simd128>)
                .get_domains::<AggregateOfImplWasmOpcodeElementOfImplSimd128>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

pub static FIXTURE_DRIVER_IMPL_MEMBER_SIMD_CROSS_COMPILER_DETERMINISM_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<FixtureDriverImplMemberVtable<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixtureDriverImplMemberVtable::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run_fuzz_test: |p0, p1| unsafe { (*p0).run_fuzz_test(Ptr::new(p1)) },
        run_fuzz_test_iteration: |p0, p1| unsafe { (*p0).run_fuzz_test_iteration(Ptr::new(p1)) },
        test: |p0, p1| unsafe {
            Ptr::new(p0 as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>)
                .test::<()>(Ptr::new(p1))
        },
        get_seeds: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>)
                .get_seeds::<FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>(
                    Ptr::new(p0),
                )
        },
        get_domains: |p0, p1| unsafe {
            Ptr::new(p1 as *mut TypedFixtureDriver<TupleWasmOpcodeWasmOpcodeSimd128>)
                .get_domains::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>(Ptr::new(p0))
        },
        get_seeds_from_seed_provider: |p0, p1| unsafe {
            Ptr::new(p1 as *mut FixtureDriverMember<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>)
                .get_seeds_from_seed_provider(Ptr::new(p0))
        },
        _of: PhantomData,
    },
},));

impl UntypedFixtureDriver {
    pub unsafe fn destroy(&self) { self.m().vptr = Ptr::new(rt::table!(UNTYPED_FIXTURE_DRIVER_VTABLE)); }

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
    pub unsafe fn run_fuzz_test(&self, run_test: Ptr<AnyInvocable<Impl>>) { run_test.call(); }

    /// SetUp-Run-TearDowns a test iteration using a move-only callback which
    /// should be called once and only once.
    pub unsafe fn run_fuzz_test_iteration(&self, run_iteration: Ptr<AnyInvocable<Impl>>) { run_iteration.call(); }
}
