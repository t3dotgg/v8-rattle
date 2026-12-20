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
// From third_party/fuzztest/src/fuzztest/internal/registry.cc, third_party/fuzztest/src/fuzztest/internal/registry.h

use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphFuzzTest, ModuleGraphSpec, ModuleGraphTest};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::functional::internal::any_invocable::{CoreImplFuzzTest, Impl_2, InitializeStorage};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::deque::{DequeIteratorFuzzTest, deque, eq};
use crate::lib::list::ListI32Allocator;
use crate::lib::memory::{
    UniquePtrFuzzTestFuzzer, UniquePtrFuzzTestFuzzerImpl, allocator, default_delete,
    make_unique_with_args_0_copyable_any_fn, make_unique_with_args_0_copyable_any_member,
    make_unique_with_args_tuple_domain_fixture_driver_impl_unique_ptr_move,
    make_unique_with_args_tuple_domain_fixture_driver_impl_unique_ptr_move_2, unique_ptr,
};
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, optional_2};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleFlagsFlagsU16, TupleFlagsFlagsU8, TupleFloat32_2, TupleFuzzExtMulPairwiseTreeSimd128, TupleI32U8U8,
    TupleI32U8U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringString,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple,
    tuple_2, tuple_3, tuple_4,
};
use crate::lib::utility::{PairStringBasicStringConstFn, pair};
use crate::lib::vector::{VectorCopyableAnyAllocator, VectorI32Allocator, VectorModuleAllocator, vector};
use crate::src::maglev::maglev_graph_builder::Call;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::{SimplifiedLoweringFuzzTest, SimplifiedLoweringTest};
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTwoByteTest};
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithInternalIsolateMixinTestWithContext};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::SimdCrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::TypeCanonicalizerTest;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapFnPair, FlatHashMapPolicyBase, FlatHashMapPolicyFnPair,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeFnPair;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapFlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne, raw_hash_set, raw_hash_set_iterator};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapterTestWithContext, GoogleTestFixtureAdapterTestWithZone, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl_3, AggregateOfImpl_4, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImplI32, SequenceContainerOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, TypedClone, TypedDomainConceptI32Set, TypedDomainConceptVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{
    Construct, Construct_2, FixtureDriverImpl, FixtureDriverImplTupleDomainNoFixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    BasicTestInfo, DefaultRegistrationBase_2, GetDomains, NoFixture, Registration,
    RegistrationI32RegistrationWithDomainsBase, RegistrationI32SetRegistrationWithDomainsBase,
    RegistrationModuleGraphSpecRegistrationWithDomainsBase, RegistrationModuleVectorRegistrationWithDomainsBase,
    RegistrationStringDefaultRegistrationBaseNoFixtureI8,
    RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeSimd128, RegistrationWithDomainsBase,
    RegistrationWithDomainsBaseFloat32, RegistrationWithDomainsBaseFuzzBinopOp, RegistrationWithDomainsBaseI32,
    RegistrationWithDomainsBaseI8Allocator, RegistrationWithDomainsBaseI8CharTraitsU16,
    RegistrationWithDomainsBaseI8CharTraitsU8, RegistrationWithDomainsBaseSimd128Simd128,
    RegistrationWithDomainsBaseSimd128WasmOpcode, RegistrationWithDomainsBaseU8,
    RegistrationWithDomainsBaseU8Allocator, RegistrationWithDomainsBaseU8Array, RegistrationWithDomainsBase_2,
    RegistrationWithDomainsBase_3, RegistrationWithDomainsBase_4, RegistrationWithSeedsBase,
    RegistrationWithSeedsBaseWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken {
    pub _empty: u8,
}

impl RegistrationToken {
    #[inline]
    pub unsafe fn assign_string(
        this: *mut Self,
        reg: *mut RegistrationStringDefaultRegistrationBaseNoFixtureI8,
    ) -> *mut Self {
        rt::object!(test_info = BasicTestInfo::construct_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_2<CoreImplFuzzTest>>);
            BasicTestInfo::construct_move(t.p(), test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory_string(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn assign<Fixture: Copy, RegBase: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        reg: *mut Registration<Fixture, rt::MemberFn, RegBase>,
    ) -> *mut Self
    where
        Self: GetFuzzTestFuzzerFactory<Fixture, rt::MemberFn, RegBase, T, U, V, W, X, Y, (), (), (), ()>,
    {
        register_set_up_tear_down_test_suite_functions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapterTestWithContext::set_up_test_suite),
            Some(GoogleTestFixtureAdapterTestWithContext::tear_down_test_suite),
        );
        rt::object!(test_info = BasicTestInfo::construct_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_2<CoreImplFuzzTest>>);
            BasicTestInfo::construct_move(t.p(), test_info);
            register_impl(t.live(), {
                <Self as GetFuzzTestFuzzerFactory<Fixture, rt::MemberFn, RegBase, T, U, V, W, X, Y, (), (), (), ()>>::get_fuzz_test_fuzzer_factory(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn assign_2<
        Fixture: Copy,
        RegBase: Copy,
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
    >(
        this: *mut Self,
        reg: *mut Registration<Fixture, rt::MemberFn, RegBase>,
    ) -> *mut Self
    where
        Self: GetFuzzTestFuzzerFactory<Fixture, rt::MemberFn, RegBase, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
    {
        register_set_up_tear_down_test_suite_functions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::set_up_test_suite),
            Some(GoogleTestFixtureAdapterVtable::<WithInternalIsolateMixinTestWithContext>::tear_down_test_suite),
        );
        rt::object!(test_info = BasicTestInfo::construct_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_2<CoreImplFuzzTest>>);
            BasicTestInfo::construct_move(t.p(), test_info);
            register_impl(t.live(), {
                <Self as GetFuzzTestFuzzerFactory<
                    Fixture,
                    rt::MemberFn,
                    RegBase,
                    T,
                    U,
                    V,
                    W,
                    X,
                    Y,
                    Z,
                    T2,
                    T2_2,
                    T2_3,
                >>::get_fuzz_test_fuzzer_factory(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn assign_registration_with_domains_base<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        reg: *mut Registration<NoFixture, Option<unsafe fn(T, U)>, RegistrationWithDomainsBase_3<V, W>>,
    ) -> *mut Self
    where
        RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
            RegistrationWithDomainsBase_3<V, W>,
            NoFixture,
            Option<unsafe fn(T, U)>,
            tuple_2<V, W>,
        >: rt::Destroy,
        unique_ptr<TypedDomainConceptVtable<tuple_2<V, W>>, default_delete<TypedDomainConceptVtable<tuple_2<V, W>>>>:
            rt::Destroy,
        DomainModel<
            AggregateOfImpl<
                tuple_2<V, W>,
                { RequireCustomCorpusType::No as i32 },
                SequenceContainerOfImpl<
                    V,
                    InRangeImpl<X>,
                    V,
                    ContainerDictionary<V>,
                    optional_2<
                        DictionaryEntry<V>,
                        __optional_move_base<DictionaryEntry<V>, __optional_destruct_base<DictionaryEntry<V>>>,
                    >,
                >,
                Y,
                V,
                W,
            >,
            tuple_2<V, W>,
        >: TypedClone<tuple_2<V, W>>,
        CoreImplFuzzTest: InitializeStorage<
                RegistrationWithDomainsBase_3<V, W>,
                NoFixture,
                Option<unsafe fn(T, U)>,
                tuple_2<V, W>,
                *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
                    RegistrationWithDomainsBase_3<V, W>,
                    NoFixture,
                    Option<unsafe fn(T, U)>,
                    tuple_2<V, W>,
                >,
            >,
    {
        rt::object!(test_info = BasicTestInfo::construct_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_2<CoreImplFuzzTest>>);
            BasicTestInfo::construct_move(t.p(), test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
                    NoFixture,
                    Option<unsafe fn(T, U)>,
                    RegistrationWithDomainsBase_3<V, W>,
                    tuple_2<V, W>,
                    unsafe fn(*mut tuple_2<V, W>, *mut TypedDomainConceptVtable<tuple_2<V, W>>, BitGenRef),
                    unsafe fn(*mut tuple_2<V, W>, *const TypedDomainConceptVtable<tuple_2<V, W>>, *const CopyableAny),
                    SequenceContainerOfImpl<
                        V,
                        InRangeImpl<X>,
                        V,
                        ContainerDictionary<V>,
                        optional_2<
                            DictionaryEntry<V>,
                            __optional_move_base<DictionaryEntry<V>, __optional_destruct_base<DictionaryEntry<V>>>,
                        >,
                    >,
                    Y,
                    V,
                    W,
                    (),
                    (),
                    (),
                    (),
                >(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn get_fuzz_test_fuzzer_factory<
        Fixture: Copy,
        TargetFunction: Copy,
        RegBase: Copy,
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
    >(
        ret: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        reg: *mut Registration<Fixture, TargetFunction, RegBase>,
    ) where
        RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>: rt::Destroy,
        Domain<T>: ConstructCopy<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, 0>,
        RegBase: GetDomains<T>,
        CoreImplFuzzTest: InitializeStorage<
                RegBase,
                Fixture,
                TargetFunction,
                T,
                *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>,
            >,
    {
        *ret = {
            rt::temp!(t, RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>);
            let v = t.p();
            (*v).target_function = (*reg).target_function;
            <Domain<T> as ConstructCopy<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, 0>>::construct_copy(&raw mut (*v).domain, <RegBase as GetDomains<T>>::get_domains(reg as *const RegBase));
            Registration::<Fixture, TargetFunction, RegBase>::seeds(&raw mut (*v).seeds, reg);
            (*v).seed_provider = Registration::<Fixture, TargetFunction, RegBase>::seed_provider(reg);
            AnyInvocable::<Impl_2<CoreImplFuzzTest>>::new::<
                RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>,
            >(t.live())
        };
    }

    #[inline]
    pub unsafe fn get_fuzz_test_fuzzer_factory_registration_with_domains_base_registration_with_seeds_base<
        Fixture: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        ret: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        reg: *mut Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<T>>,
    ) where
        unique_ptr<TypedDomainConceptVtable<U>, default_delete<TypedDomainConceptVtable<U>>>: rt::Destroy,
        RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegistrationWithSeedsBase<T>, Fixture, rt::MemberFn, U>:
            rt::Destroy,
        DomainModel<X, U>: TypedClone<U>,
        T: GetDomains<U>,
        CoreImplFuzzTest: InitializeStorage<
                RegistrationWithSeedsBase<T>,
                Fixture,
                rt::MemberFn,
                U,
                *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
                    RegistrationWithSeedsBase<T>,
                    Fixture,
                    rt::MemberFn,
                    U,
                >,
            >,
    {
        *ret = {
            rt::temp!(
                t,
                RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
                    RegistrationWithSeedsBase<T>,
                    Fixture,
                    rt::MemberFn,
                    U,
                >
            );
            let v = t.p();
            (*v).target_function = (*reg).target_function;
            Domain::<U>::construct_copy::<V, W, X>(
                &raw mut (*v).domain,
                <T as GetDomains<U>>::get_domains(reg as *const T),
            );
            Registration::<Fixture, rt::MemberFn, RegistrationWithSeedsBase<T>>::seeds_2(&raw mut (*v).seeds, reg);
            (*v).seed_provider =
                Registration::<Fixture, rt::MemberFn, RegistrationWithSeedsBase<T>>::seed_provider(reg);
            AnyInvocable::<Impl_2<CoreImplFuzzTest>>::new::<
                RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
                    RegistrationWithSeedsBase<T>,
                    Fixture,
                    rt::MemberFn,
                    U,
                >,
            >(t.live())
        };
    }

    #[inline]
    pub unsafe fn assign_i32_registration_with_domains_base(
        this: *mut Self,
        reg: *mut RegistrationI32RegistrationWithDomainsBase,
    ) -> *mut Self {
        register_set_up_tear_down_test_suite_functions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::set_up_test_suite),
            Some(GoogleTestFixtureAdapterVtable::<SimplifiedLoweringTest>::tear_down_test_suite),
        );
        rt::object!(test_info = BasicTestInfo::construct_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_2<CoreImplFuzzTest>>);
            BasicTestInfo::construct_move(t.p(), test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
                    SimplifiedLoweringFuzzTest,
                    rt::MemberFn,
                    RegistrationWithDomainsBase_4<i32>,
                    tuple<i32>,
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
                >(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn assign_i32_set_registration_with_domains_base(
        this: *mut Self,
        reg: *mut RegistrationI32SetRegistrationWithDomainsBase,
    ) -> *mut Self {
        register_set_up_tear_down_test_suite_functions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapterTestWithZone::set_up_test_suite),
            Some(GoogleTestFixtureAdapterTestWithZone::tear_down_test_suite),
        );
        rt::object!(test_info = BasicTestInfo::construct_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_2<CoreImplFuzzTest>>);
            BasicTestInfo::construct_move(t.p(), test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
                    SafepointTableFuzzTest,
                    rt::MemberFn,
                    RegistrationWithDomainsBase_3<SetI32Allocator, SetI32Allocator>,
                    tuple_2<SetI32Allocator, SetI32Allocator>,
                    unsafe fn(*mut tuple_2<SetI32Allocator, SetI32Allocator>, *mut TypedDomainConceptI32Set, BitGenRef),
                    unsafe fn(
                        *mut tuple_2<SetI32Allocator, SetI32Allocator>,
                        *const TypedDomainConceptI32Set,
                        *const CopyableAny,
                    ),
                    AssociativeContainerOfImplI32,
                    AssociativeContainerOfImplI32,
                    ListI32Allocator,
                    ListI32Allocator,
                    (),
                    (),
                    (),
                    (),
                >(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn assign_module(
        this: *mut Self,
        reg: *mut RegistrationModuleVectorRegistrationWithDomainsBase,
    ) -> *mut Self {
        register_set_up_tear_down_test_suite_functions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::set_up_test_suite),
            Some(GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::tear_down_test_suite),
        );
        rt::object!(test_info = BasicTestInfo::construct_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_2<CoreImplFuzzTest>>);
            BasicTestInfo::construct_move(t.p(), test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
                    TypeCanonicalizerTest,
                    rt::MemberFn,
                    RegistrationWithDomainsBase_4<VectorModuleAllocator>,
                    tuple<VectorModuleAllocator>,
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
                >(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn assign_module_graph_spec(
        this: *mut Self,
        reg: *mut RegistrationModuleGraphSpecRegistrationWithDomainsBase,
    ) -> *mut Self {
        register_set_up_tear_down_test_suite_functions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::set_up_test_suite),
            Some(GoogleTestFixtureAdapterVtable::<ModuleGraphTest>::tear_down_test_suite),
        );
        rt::object!(test_info = BasicTestInfo::construct_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_2<CoreImplFuzzTest>>);
            BasicTestInfo::construct_move(t.p(), test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
                    ModuleGraphFuzzTest,
                    rt::MemberFn,
                    RegistrationWithDomainsBase_4<ModuleGraphSpec>,
                    tuple<ModuleGraphSpec>,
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
                >(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn get_fuzz_test_fuzzer_factory_string(
        ret: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        reg: *mut RegistrationStringDefaultRegistrationBaseNoFixtureI8,
    ) {
        *ret = {
            rt::temp!(t, RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase);
            let v = t.p();
            (*v).target_function = (*reg).target_function;
            DefaultRegistrationBase_2::<basic_string<i8>>::get_domains(
                &raw mut (*v).domain,
                DefaultRegistrationBase_2::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData },
            );
            RegistrationStringDefaultRegistrationBaseNoFixtureI8::seeds(&raw mut (*v).seeds, reg);
            (*v).seed_provider = RegistrationStringDefaultRegistrationBaseNoFixtureI8::seed_provider(reg);
            AnyInvocable::<Impl_2<CoreImplFuzzTest>>::new::<
                RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase,
            >(t.live())
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T> {
    pub target_function: TargetFunction,
    pub domain: Domain<T>,
    pub seeds: VectorCopyableAnyAllocator,
    pub seed_provider: *mut rt::c_void,
    pub _of: std::marker::PhantomData<(RegBase, Fixture, T)>,
}

impl<RegBase: Copy, Fixture: Copy, TargetFunction: Copy, T: Copy>
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>
{
    #[inline]
    pub unsafe fn construct_move<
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
    >(
        this: *mut Self,
        p1: *mut Self,
    ) where
        Domain<T>: ConstructCopy<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, 0>,
    {
        (*this).target_function = (*p1).target_function;
        <Domain<T> as ConstructCopy<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, 0>>::construct_copy(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = VectorCopyableAnyAllocator::new_move(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<T>::destroy(&raw mut (*this).domain);
    }
}

impl<RegBase: Copy, T: Copy, U: Copy>
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, NoFixture, Option<T>, U>
{
    #[inline]
    pub unsafe fn call_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *const Self,
        test: *const FuzzTest,
    ) -> UniquePtrFuzzTestFuzzer
    where
        Domain<U>: rt::Destroy + ConstructCopy<*const Domain<U>, 0, V, W, X, Y, Z, T2, (), (), (), (), 0>,
        unique_ptr<
            FixtureDriverImplTupleDomainNoFixture<Option<T>, U>,
            default_delete<FixtureDriverImplTupleDomainNoFixture<Option<T>, U>>,
        >: rt::Destroy,
        FixtureDriverImplTupleDomainNoFixture<Option<T>, U>: Construct_2<T, U>,
    {
        UniquePtrFuzzTestFuzzer::from_unique_ptr::<UniquePtrFuzzTestFuzzerImpl, FuzzTestFuzzerImpl>(
            &mut rt::scoped(make_unique_with_args_tuple_domain_fixture_driver_impl_unique_ptr_move_2::<T, U>(
                test,
                &mut rt::scoped(make_unique_with_args_0_copyable_any_fn::<T, U, V, W, X, Y, Z, T2>(
                    (*this).target_function,
                    &raw const (*this).domain,
                    &raw const (*this).seeds,
                    &raw const (*this).seed_provider,
                ))
                .0,
            ))
            .0,
        )
    }
}

impl<RegBase: Copy, Fixture: Copy, T: Copy>
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>
{
    #[inline]
    pub unsafe fn call<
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
    >(
        this: *const Self,
        test: *const FuzzTest,
    ) -> UniquePtrFuzzTestFuzzer
    where
        Domain<T>: rt::Destroy + ConstructCopy<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, 0>,
        unique_ptr<FixtureDriverImpl<Fixture, T>, default_delete<FixtureDriverImpl<Fixture, T>>>: rt::Destroy,
        FixtureDriverImpl<Fixture, T>: Construct<T>,
    {
        UniquePtrFuzzTestFuzzer::from_unique_ptr::<UniquePtrFuzzTestFuzzerImpl, FuzzTestFuzzerImpl>(
            &mut rt::scoped(make_unique_with_args_tuple_domain_fixture_driver_impl_unique_ptr_move::<Fixture, T>(
                test,
                &mut rt::scoped(make_unique_with_args_0_copyable_any_member::<
                    T,
                    Fixture,
                    U,
                    V,
                    W,
                    X,
                    Y,
                    Z,
                    T2,
                    T2_2,
                    T2_3,
                    T2_4,
                >(
                    &raw const (*this).target_function,
                    &raw const (*this).domain,
                    &raw const (*this).seeds,
                    &raw const (*this).seed_provider,
                ))
                .0,
            ))
            .0,
        )
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        Domain::<T>::destroy_2(&raw mut (*this).domain);
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase,
    ) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase::destroy(this)
    }
}

impl rt::Destroy for RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase,
    ) {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase::destroy(this)
    }
}

pub trait GetFuzzTestFuzzerFactory<Fixture, TargetFunction, RegBase, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>:
    Sized
{
    unsafe fn get_fuzz_test_fuzzer_factory(
        ret: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        reg: *mut Registration<Fixture, TargetFunction, RegBase>,
    );
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    GetFuzzTestFuzzerFactory<
        T,
        rt::MemberFn,
        RegistrationWithDomainsBase_2<U, V, vector<W, allocator<W>>>,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        (),
        (),
        (),
        (),
    > for RegistrationToken
where
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
        RegistrationWithDomainsBase_2<U, V, vector<W, allocator<W>>>,
        T,
        rt::MemberFn,
        tuple_3<U, V, vector<W, allocator<W>>>,
    >: rt::Destroy,
    unique_ptr<
        TypedDomainConceptVtable<tuple_3<U, V, vector<W, allocator<W>>>>,
        default_delete<TypedDomainConceptVtable<tuple_3<U, V, vector<W, allocator<W>>>>>,
    >: rt::Destroy,
    DomainModel<
        AggregateOfImpl_4<
            tuple_3<U, V, vector<W, allocator<W>>>,
            { RequireCustomCorpusType::No as i32 },
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
        >,
        tuple_3<U, V, vector<W, allocator<W>>>,
    >: TypedClone<tuple_3<U, V, vector<W, allocator<W>>>>,
    CoreImplFuzzTest: InitializeStorage<
            RegistrationWithDomainsBase_2<U, V, vector<W, allocator<W>>>,
            T,
            rt::MemberFn,
            tuple_3<U, V, vector<W, allocator<W>>>,
            *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
                RegistrationWithDomainsBase_2<U, V, vector<W, allocator<W>>>,
                T,
                rt::MemberFn,
                tuple_3<U, V, vector<W, allocator<W>>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn get_fuzz_test_fuzzer_factory(
        ret: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        reg: *mut Registration<T, rt::MemberFn, RegistrationWithDomainsBase_2<U, V, vector<W, allocator<W>>>>,
    ) {
        RegistrationToken::get_fuzz_test_fuzzer_factory::<
            T,
            rt::MemberFn,
            RegistrationWithDomainsBase_2<U, V, vector<W, allocator<W>>>,
            tuple_3<U, V, vector<W, allocator<W>>>,
            unsafe fn(
                *mut tuple_3<U, V, vector<W, allocator<W>>>,
                *mut TypedDomainConceptVtable<tuple_3<U, V, vector<W, allocator<W>>>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_3<U, V, vector<W, allocator<W>>>,
                *const TypedDomainConceptVtable<tuple_3<U, V, vector<W, allocator<W>>>>,
                *const CopyableAny,
            ),
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            (),
            (),
        >(ret, reg)
    }
}

impl<T: Copy, U: Copy>
    GetFuzzTestFuzzerFactory<T, rt::MemberFn, RegistrationWithDomainsBase_4<U>, (), (), (), (), (), (), (), (), (), ()>
    for RegistrationToken
where
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegistrationWithDomainsBase_4<U>, T, rt::MemberFn, tuple<U>>:
        rt::Destroy,
    Domain<tuple<U>>: ConstructCopy<*const Domain<tuple<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    CoreImplFuzzTest: InitializeStorage<
            RegistrationWithDomainsBase_4<U>,
            T,
            rt::MemberFn,
            tuple<U>,
            *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
                RegistrationWithDomainsBase_4<U>,
                T,
                rt::MemberFn,
                tuple<U>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn get_fuzz_test_fuzzer_factory(
        ret: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        reg: *mut Registration<T, rt::MemberFn, RegistrationWithDomainsBase_4<U>>,
    ) {
        RegistrationToken::get_fuzz_test_fuzzer_factory::<
            T,
            rt::MemberFn,
            RegistrationWithDomainsBase_4<U>,
            tuple<U>,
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
        >(ret, reg)
    }
}

impl<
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
>
    GetFuzzTestFuzzerFactory<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        RegistrationWithDomainsBase<T, U, V, W>,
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
    > for RegistrationToken
where
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
        RegistrationWithDomainsBase<T, U, V, W>,
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        tuple_4<T, U, V, W>,
    >: rt::Destroy,
    unique_ptr<
        TypedDomainConceptVtable<tuple_4<T, U, V, W>>,
        default_delete<TypedDomainConceptVtable<tuple_4<T, U, V, W>>>,
    >: rt::Destroy,
    DomainModel<
        AggregateOfImpl_3<
            tuple_4<T, U, V, W>,
            { RequireCustomCorpusType::No as i32 },
            Z,
            T2,
            T2_2,
            T2_3,
            tuple_4<T2_4, T2_5, T2_6, T2_7>,
        >,
        tuple_4<T, U, V, W>,
    >: TypedClone<tuple_4<T, U, V, W>>,
    CoreImplFuzzTest: InitializeStorage<
            RegistrationWithDomainsBase<T, U, V, W>,
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            tuple_4<T, U, V, W>,
            *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
                RegistrationWithDomainsBase<T, U, V, W>,
                SimdCrossCompilerDeterminismTest,
                rt::MemberFn,
                tuple_4<T, U, V, W>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn get_fuzz_test_fuzzer_factory(
        ret: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        reg: *mut Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase<T, U, V, W>>,
    ) {
        RegistrationToken::get_fuzz_test_fuzzer_factory::<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<T, U, V, W>,
            tuple_4<T, U, V, W>,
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
        >(ret, reg)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    GetFuzzTestFuzzerFactory<T, U, RegistrationWithDomainsBase_3<V, W>, X, Y, Z, T2, (), (), (), (), (), ()>
    for RegistrationToken
where
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegistrationWithDomainsBase_3<V, W>, T, U, tuple_2<V, W>>:
        rt::Destroy,
    unique_ptr<TypedDomainConceptVtable<tuple_2<V, W>>, default_delete<TypedDomainConceptVtable<tuple_2<V, W>>>>:
        rt::Destroy,
    DomainModel<AggregateOfImpl<tuple_2<V, W>, { RequireCustomCorpusType::No as i32 }, X, Y, Z, T2>, tuple_2<V, W>>:
        TypedClone<tuple_2<V, W>>,
    CoreImplFuzzTest: InitializeStorage<
            RegistrationWithDomainsBase_3<V, W>,
            T,
            U,
            tuple_2<V, W>,
            *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
                RegistrationWithDomainsBase_3<V, W>,
                T,
                U,
                tuple_2<V, W>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn get_fuzz_test_fuzzer_factory(
        ret: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        reg: *mut Registration<T, U, RegistrationWithDomainsBase_3<V, W>>,
    ) {
        RegistrationToken::get_fuzz_test_fuzzer_factory::<
            T,
            U,
            RegistrationWithDomainsBase_3<V, W>,
            tuple_2<V, W>,
            unsafe fn(*mut tuple_2<V, W>, *mut TypedDomainConceptVtable<tuple_2<V, W>>, BitGenRef),
            unsafe fn(*mut tuple_2<V, W>, *const TypedDomainConceptVtable<tuple_2<V, W>>, *const CopyableAny),
            X,
            Y,
            Z,
            T2,
            (),
            (),
            (),
            (),
        >(ret, reg)
    }
}

impl
    GetFuzzTestFuzzerFactory<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        RegistrationWithDomainsBaseU8Array,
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
    > for RegistrationToken
{
    #[inline(always)]
    unsafe fn get_fuzz_test_fuzzer_factory(
        ret: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        reg: *mut RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeSimd128,
    ) {
        RegistrationToken::get_fuzz_test_fuzzer_factory::<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBaseU8Array,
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
        >(ret, reg)
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetFuzzTestFuzzerFactory<Fixture, rt::MemberFn, RegistrationWithSeedsBase<T>, U, V, W, X, (), (), (), (), (), ()>
    for RegistrationToken
where
    unique_ptr<TypedDomainConceptVtable<U>, default_delete<TypedDomainConceptVtable<U>>>: rt::Destroy,
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegistrationWithSeedsBase<T>, Fixture, rt::MemberFn, U>:
        rt::Destroy,
    DomainModel<X, U>: TypedClone<U>,
    T: GetDomains<U>,
    CoreImplFuzzTest: InitializeStorage<
            RegistrationWithSeedsBase<T>,
            Fixture,
            rt::MemberFn,
            U,
            *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
                RegistrationWithSeedsBase<T>,
                Fixture,
                rt::MemberFn,
                U,
            >,
        >,
{
    #[inline(always)]
    unsafe fn get_fuzz_test_fuzzer_factory(
        ret: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        reg: *mut Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<T>>,
    ) {
        RegistrationToken::get_fuzz_test_fuzzer_factory_registration_with_domains_base_registration_with_seeds_base::<
            Fixture,
            T,
            U,
            V,
            W,
            X,
        >(ret, reg)
    }
}

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8CharTraits =
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
        RegistrationWithDomainsBaseI8Allocator,
        NoFixture,
        Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
        TupleStringBasicStringString,
    >;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Allocator =
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
        RegistrationWithDomainsBase_3<VectorI32Allocator, i32>,
        NoFixture,
        Option<unsafe fn(*mut VectorI32Allocator, i32)>,
        tuple_2<VectorI32Allocator, i32>,
    >;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringDefaultRegistrationBase =
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
        DefaultRegistrationBase_2<basic_string<i8>>,
        NoFixture,
        Option<unsafe fn(*mut basic_string<i8>)>,
        tuple<basic_string<i8>>,
    >;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseI32>,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleWasmOpcodeWasmOpcodeSimd128,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8 = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBaseU8Allocator,
    ModuleGenerationTest,
    rt::MemberFn,
    TupleI32U8U8Allocator,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureFuzzBinopOp = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBaseFuzzBinopOp,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureBool = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBaseSimd128Simd128,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleFuzzExtMulPairwiseTreeSimd128,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureFloat32 = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseFloat32>,
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleFloat32_2,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8AllocatorStringRegistrationWithDomainsBase =
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
        RegistrationWithDomainsBase_4<basic_string<i8>>,
        JSONTest,
        rt::MemberFn,
        tuple<basic_string<i8>>,
    >;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32_2 = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseSimd128WasmOpcode>,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleSimd128ArraySimd128,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureModule = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase_4<VectorModuleAllocator>,
    TypeCanonicalizerTest,
    rt::MemberFn,
    tuple<VectorModuleAllocator>,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureModuleGraphSpec =
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
        RegistrationWithDomainsBase_4<ModuleGraphSpec>,
        ModuleGraphFuzzTest,
        rt::MemberFn,
        tuple<ModuleGraphSpec>,
    >;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32 = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase_4<i32>,
    SimplifiedLoweringFuzzTest,
    rt::MemberFn,
    tuple<i32>,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest =
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
        RegistrationWithDomainsBaseI8CharTraitsU8,
        RegExpOneByteTest,
        rt::MemberFn,
        TupleFlagsFlagsU8,
    >;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureU8Vector = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseU8>,
    ModuleGenerationTest,
    rt::MemberFn,
    TupleI32U8U8,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureI32Less = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase_3<SetI32Allocator, SetI32Allocator>,
    SafepointTableFuzzTest,
    rt::MemberFn,
    tuple_2<SetI32Allocator, SetI32Allocator>,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureSimd128 = RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBaseU8Array,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleWasmOpcodeSimd128Simd128,
>;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureWasmOpcode_2 =
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
        RegistrationWithSeedsBaseWasmOpcode,
        Float32CrossCompilerDeterminismTest,
        rt::MemberFn,
        tuple_2<WasmOpcode, Float32>,
    >;

pub type RegistrationTokenGetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest =
    RegistrationTokenGetFuzzTestFuzzerFactoryClosure<
        RegistrationWithDomainsBaseI8CharTraitsU16,
        RegExpTwoByteTest,
        rt::MemberFn,
        TupleFlagsFlagsU16,
    >;

impl<RegBase: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    Call<
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, NoFixture, Option<T>, U>,
        *const FuzzTest,
        UniquePtrFuzzTestFuzzer,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        (),
        (),
        (),
        (),
    > for RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, NoFixture, Option<T>, U>
where
    Domain<U>: rt::Destroy + ConstructCopy<*const Domain<U>, 0, V, W, X, Y, Z, T2, (), (), (), (), 0>,
    unique_ptr<
        FixtureDriverImplTupleDomainNoFixture<Option<T>, U>,
        default_delete<FixtureDriverImplTupleDomainNoFixture<Option<T>, U>>,
    >: rt::Destroy,
    FixtureDriverImplTupleDomainNoFixture<Option<T>, U>: Construct_2<T, U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, test: *const FuzzTest) -> UniquePtrFuzzTestFuzzer {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosure::<RegBase, NoFixture, Option<T>, U>::call_2::<V, W, X, Y, Z, T2>(
            this, test,
        )
    }
}

impl<
    RegBase: Copy,
    Fixture: Copy,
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
>
    Call<
        *const RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>,
        *const FuzzTest,
        UniquePtrFuzzTestFuzzer,
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        T2_4,
    > for RegistrationTokenGetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>
where
    Domain<T>: rt::Destroy + ConstructCopy<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, 0>,
    unique_ptr<FixtureDriverImpl<Fixture, T>, default_delete<FixtureDriverImpl<Fixture, T>>>: rt::Destroy,
    FixtureDriverImpl<Fixture, T>: Construct<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, test: *const FuzzTest) -> UniquePtrFuzzTestFuzzer {
        RegistrationTokenGetFuzzTestFuzzerFactoryClosure::<RegBase, Fixture, rt::MemberFn, T>::call::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
        >(this, test)
    }
}

pub unsafe fn regs() -> *mut deque<FuzzTest> {
    // We use a deque because FuzzTest is not copyable/movable.
    if REGS_REG_GUARD.begin() {
        *REGS_REG.p() = rt::new_at(
            rt::operator_new(size_of::<deque<FuzzTest>>()) as *mut deque<FuzzTest>,
            deque::<FuzzTest>::new(),
        );
        REGS_REG_GUARD.end();
    }
    *REGS_REG.p()
}

/// We use a deque because FuzzTest is not copyable/movable.
pub static REGS_REG: rt::Global<*mut deque<FuzzTest>> = rt::Global::zeroed();

pub static REGS_REG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn set_up_tear_down_test_suite_registry() -> *mut FlatHashMapFnPair {
    if SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY_GUARD.begin() {
        *SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY.start() = rt::new_at(
            rt::operator_new(size_of::<FlatHashMapFnPair>()) as *mut FlatHashMapFnPair,
            FlatHashMapFnPair::new(),
        );
        SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY_GUARD.end();
    }
    *SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY.p()
}

pub static SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY: rt::Late<*mut FlatHashMapFnPair> = rt::Late::zeroed();

pub static SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn get_set_up_tear_down_test_suite_functions(
    suite_name: basic_string_view<i8, CharTraitsI8>,
) -> pair<Option<unsafe fn()>, Option<unsafe fn()>> {
    let it: raw_hash_set_iterator<FlatHashMapPolicyFnPair, MapSlotTypeFnPair> = {
        rt::temp!(t, basic_string<i8>);
        raw_hash_set::<FlatHashMapPolicyFnPair>::find_string::<
            MapSlotTypeFnPair,
            PairStringBasicStringConstFn,
            FlatHashMapPolicyBase,
        >(&raw mut (*set_up_tear_down_test_suite_registry()).base.base, {
            <basic_string<i8>>::construct_with_t(t.p(), suite_name, rt::zeroed!(allocator<i8>));
            t.live()
        })
    };
    if ne::<FlatHashMapPolicyFnPair, MapSlotTypeFnPair>(
        &raw const it,
        &raw_hash_set::<FlatHashMapPolicyFnPair>::end::<MapSlotTypeFnPair>(
            &raw mut (*set_up_tear_down_test_suite_registry()).base.base,
        ),
    ) {
        return (*raw_hash_set_iterator::<FlatHashMapPolicyFnPair, MapSlotTypeFnPair>::arrow(&raw const it)).second;
    }
    pair::<Option<unsafe fn()>, Option<unsafe fn()>>::with_u1_mutrtcvoid_mutrtcvoid(
        &mut std::ptr::null_mut::<rt::c_void>(),
        &mut std::ptr::null_mut::<rt::c_void>(),
    )
}

pub unsafe fn for_each_test(func: FunctionRef<unsafe fn(usize, *mut FuzzTest)>) {
    let range = regs();
    let mut begin = deque::<FuzzTest>::begin::<4>(range);
    let end = deque::<FuzzTest>::end::<4>(range);
    while !eq::<FuzzTest>(begin, end) {
        let t = begin.deref();
        func.call_4(t);
        DequeIteratorFuzzTest::inc::<4>(&raw mut begin);
    }
}

pub unsafe fn register_impl(test_info: *mut BasicTestInfo, factory: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>) {
    deque::<FuzzTest>::emplace_back_basic_test_info(regs(), test_info, factory);
}

pub unsafe fn register_set_up_tear_down_test_suite_functions(
    suite_name: basic_string_view<i8, CharTraitsI8>,
    mut set_up_test_suite: Option<unsafe fn()>,
    mut tear_down_test_suite: Option<unsafe fn()>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        RawHashMapFlatHashMapPolicy::<FlatHashMapPolicyFnPair>::try_emplace_string(
            set_up_tear_down_test_suite_registry() as *mut RawHashMapFlatHashMapPolicy<FlatHashMapPolicyFnPair>,
            {
                <basic_string<i8>>::construct_with_t(t.p(), suite_name, rt::zeroed!(allocator<i8>));
                t.live()
            },
            &raw mut set_up_test_suite,
            &raw mut tear_down_test_suite,
        );
    }
}

pub unsafe fn get_set_up_test_suite(suite_name: basic_string_view<i8, CharTraitsI8>) -> Option<unsafe fn()> {
    get_set_up_tear_down_test_suite_functions(suite_name).first
}

pub unsafe fn get_tear_down_test_suite(suite_name: basic_string_view<i8, CharTraitsI8>) -> Option<unsafe fn()> {
    get_set_up_tear_down_test_suite_functions(suite_name).second
}
