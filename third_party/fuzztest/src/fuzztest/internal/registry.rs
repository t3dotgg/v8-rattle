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

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphFuzzTest, ModuleGraphTest};
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::functional::internal::any_invocable::{CoreImplFuzzTestFuzzer, Impl_3, InitializeStorage};
use crate::lib::deque::{deque, eq};
use crate::lib::memory::{
    ConstructFn, ConstructMember, allocator, default_delete, make_unique_with_args_0_copyable_any_fn,
    make_unique_with_args_0_copyable_any_member, make_unique_with_args_tuple, make_unique_with_args_tuple_2,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple, tuple_1_2,
};
use crate::lib::type_traits::CallWithTest;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::{SimplifiedLoweringFuzzTest, SimplifiedLoweringTest};
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleWasmOpcode,
};
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTwoByteTest};
use crate::test_::unittests::test_utils::{TestWithContext, TestWithNativeContext, TestWithPlatform, TestWithZone};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::SimdCrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::TypeCanonicalizerTest;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapFnPair;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{RawHashSetI8, ne_2};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::GoogleTestFixtureAdapter;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::Destroy;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Assign, Domain};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{FixtureDriverImpl, FixtureDriverImplMember};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    BasicTestInfo, DefaultRegistrationBase1, NoFixture, Registration, RegistrationDefaultRegistrationBase,
    RegistrationWithDomainsBase, RegistrationWithSeedsBase, RegistrationWithSeedsBaseWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzer};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken {
    pub _empty: u8,
}

impl RegistrationToken {
    #[inline]
    pub unsafe fn assign_string(
        &self,
        reg: Ptr<
            RegistrationDefaultRegistrationBase<
                NoFixture,
                Option<unsafe fn(*mut string)>,
                DefaultRegistrationBase1<string>,
            >,
        >,
    ) -> Ptr<Self> {
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(reg.test_info.p()));
        {
            rt::scoped!(BasicTestInfo, t = BasicTestInfo::new_move(test_info.p()));
            rt::object!(AnyInvocable<Impl_3>, t_2 = Self::get_fuzz_test_fuzzer_factory_string(reg));
            register_impl(t.p(), t_2);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign<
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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        reg: Ptr<Registration<Fixture, rt::MemberFn, RegBase>>,
    ) -> Ptr<Self>
    where
        GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>: rt::Destroy,
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
        Registration<Fixture, rt::MemberFn, RegBase>: Seeds,
        CoreImplFuzzTestFuzzer: InitializeStorage<
                RegBase,
                Fixture,
                rt::MemberFn,
                T,
                Ptr<GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>>,
            >,
    {
        register_set_up_tear_down_test_suite_functions(
            reg.test_info.suite_name.to_basic_string_view(),
            Some(GoogleTestFixtureAdapter::<TestWithContext>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<TestWithContext>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(reg.test_info.p()));
        {
            rt::scoped!(BasicTestInfo, t = BasicTestInfo::new_move(test_info.p()));
            rt::object!(
                AnyInvocable<Impl_3>,
                t_2 = Self::get_fuzz_test_fuzzer_factory::<
                    RegBase,
                    Fixture,
                    rt::MemberFn,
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
                    T2_4,
                    T2_5,
                    T2_6,
                >(reg)
            );
            register_impl(t.p(), t_2);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_2<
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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        reg: Ptr<Registration<Fixture, rt::MemberFn, RegBase>>,
    ) -> Ptr<Self>
    where
        GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>: rt::Destroy,
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
        Registration<Fixture, rt::MemberFn, RegBase>: Seeds,
        CoreImplFuzzTestFuzzer: InitializeStorage<
                RegBase,
                Fixture,
                rt::MemberFn,
                T,
                Ptr<GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>>,
            >,
    {
        register_set_up_tear_down_test_suite_functions(
            reg.test_info.suite_name.to_basic_string_view(),
            Some(GoogleTestFixtureAdapter::<TestWithNativeContext>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<TestWithNativeContext>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(reg.test_info.p()));
        {
            rt::scoped!(BasicTestInfo, t = BasicTestInfo::new_move(test_info.p()));
            rt::object!(
                AnyInvocable<Impl_3>,
                t_2 = Self::get_fuzz_test_fuzzer_factory::<
                    RegBase,
                    Fixture,
                    rt::MemberFn,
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
                    T2_4,
                    T2_5,
                    T2_6,
                >(reg)
            );
            register_impl(t.p(), t_2);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_registration_with_domains_base<T: Copy, U: Copy, V: Copy>(
        &self,
        reg: Ptr<Registration<NoFixture, Option<unsafe fn(T, U)>, RegistrationWithDomainsBase<V>>>,
    ) -> Ptr<Self>
    where
        GetFuzzTestFuzzerFactoryClosure<RegistrationWithDomainsBase<V>, NoFixture, Option<unsafe fn(T, U)>, V>:
            rt::Destroy,
        Domain<V>: Assign<(), (), (), (), (), (), (), (), (), ()>,
        CoreImplFuzzTestFuzzer: InitializeStorage<
                RegistrationWithDomainsBase<V>,
                NoFixture,
                Option<unsafe fn(T, U)>,
                V,
                Ptr<
                    GetFuzzTestFuzzerFactoryClosure<
                        RegistrationWithDomainsBase<V>,
                        NoFixture,
                        Option<unsafe fn(T, U)>,
                        V,
                    >,
                >,
            >,
    {
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(reg.test_info.p()));
        {
            rt::scoped!(BasicTestInfo, t = BasicTestInfo::new_move(test_info.p()));
            rt::object!(
                AnyInvocable<Impl_3>,
                t_2 = Self::get_fuzz_test_fuzzer_factory::<
                    RegistrationWithDomainsBase<V>,
                    NoFixture,
                    Option<unsafe fn(T, U)>,
                    V,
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
                >(reg)
            );
            register_impl(t.p(), t_2);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn get_fuzz_test_fuzzer_factory<
        RegBase: Copy,
        Fixture: Copy,
        TargetFunction: Copy,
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
    >(
        ret: Ptr<AnyInvocable<Impl_3>>,
        reg: Ptr<Registration<Fixture, TargetFunction, RegBase>>,
    ) where
        GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>: rt::Destroy,
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
        Registration<Fixture, TargetFunction, RegBase>: Seeds,
        CoreImplFuzzTestFuzzer: InitializeStorage<
                RegBase,
                Fixture,
                TargetFunction,
                T,
                Ptr<GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>>,
            >,
    {
        *ret.m() = {
            rt::temp!(t, GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>);
            let v = t.p();
            v.m().target_function = reg.target_function;
            v.domain.construct_copy::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(
                reg.cast::<RegistrationWithDomainsBase<T>>().get_domains(),
            );
            <Registration<Fixture, TargetFunction, RegBase> as Seeds>::seeds(&reg, v.seeds.p());
            v.m().seed_provider = reg.seed_provider();
            AnyInvocable::<Impl_3>::new::<GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>>(
                t.live(),
            )
        };
    }

    #[inline]
    pub unsafe fn assign_i32_registration_with_domains_base(
        &self,
        reg: Ptr<Registration<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<tuple_1_2>>>,
    ) -> Ptr<Self> {
        register_set_up_tear_down_test_suite_functions(
            reg.test_info.suite_name.to_basic_string_view(),
            Some(GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(reg.test_info.p()));
        {
            rt::scoped!(BasicTestInfo, t = BasicTestInfo::new_move(test_info.p()));
            rt::object!(
                AnyInvocable<Impl_3>,
                t_2 = Self::get_fuzz_test_fuzzer_factory::<
                    RegistrationWithDomainsBase<tuple_1_2>,
                    SimplifiedLoweringFuzzTest,
                    rt::MemberFn,
                    tuple_1_2,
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
                >(reg)
            );
            register_impl(t.p(), t_2);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_i32_set(
        &self,
        reg: Ptr<Registration<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32Set>>>,
    ) -> Ptr<Self> {
        register_set_up_tear_down_test_suite_functions(
            reg.test_info.suite_name.to_basic_string_view(),
            Some(GoogleTestFixtureAdapter::<TestWithZone>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<TestWithZone>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(reg.test_info.p()));
        {
            rt::scoped!(BasicTestInfo, t = BasicTestInfo::new_move(test_info.p()));
            rt::object!(
                AnyInvocable<Impl_3>,
                t_2 = Self::get_fuzz_test_fuzzer_factory::<
                    RegistrationWithDomainsBase<TupleI32Set>,
                    SafepointTableFuzzTest,
                    rt::MemberFn,
                    TupleI32Set,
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
                >(reg)
            );
            register_impl(t.p(), t_2);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_module(
        &self,
        reg: Ptr<Registration<TypeCanonicalizerTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModule>>>,
    ) -> Ptr<Self> {
        register_set_up_tear_down_test_suite_functions(
            reg.test_info.suite_name.to_basic_string_view(),
            Some(GoogleTestFixtureAdapter::<TestWithPlatform>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<TestWithPlatform>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(reg.test_info.p()));
        {
            rt::scoped!(BasicTestInfo, t = BasicTestInfo::new_move(test_info.p()));
            rt::object!(
                AnyInvocable<Impl_3>,
                t_2 = Self::get_fuzz_test_fuzzer_factory::<
                    RegistrationWithDomainsBase<TupleModule>,
                    TypeCanonicalizerTest,
                    rt::MemberFn,
                    TupleModule,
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
                >(reg)
            );
            register_impl(t.p(), t_2);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_module_graph_spec(
        &self,
        reg: Ptr<Registration<ModuleGraphFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModuleGraphSpec>>>,
    ) -> Ptr<Self> {
        register_set_up_tear_down_test_suite_functions(
            reg.test_info.suite_name.to_basic_string_view(),
            Some(GoogleTestFixtureAdapter::<ModuleGraphTest>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<ModuleGraphTest>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(reg.test_info.p()));
        {
            rt::scoped!(BasicTestInfo, t = BasicTestInfo::new_move(test_info.p()));
            rt::object!(
                AnyInvocable<Impl_3>,
                t_2 = Self::get_fuzz_test_fuzzer_factory::<
                    RegistrationWithDomainsBase<TupleModuleGraphSpec>,
                    ModuleGraphFuzzTest,
                    rt::MemberFn,
                    TupleModuleGraphSpec,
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
                >(reg)
            );
            register_impl(t.p(), t_2);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn get_fuzz_test_fuzzer_factory_string(
        ret: Ptr<AnyInvocable<Impl_3>>,
        reg: Ptr<
            RegistrationDefaultRegistrationBase<
                NoFixture,
                Option<unsafe fn(*mut string)>,
                DefaultRegistrationBase1<string>,
            >,
        >,
    ) {
        *ret.m() = {
            rt::temp!(t, GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase);
            let v = t.p();
            v.m().target_function = reg.target_function;
            DefaultRegistrationBase1::<string> { _empty: 0, _of: PhantomData }.get_domains(v.domain.p());
            reg.seeds(v.seeds.p());
            v.m().seed_provider = reg.seed_provider();
            AnyInvocable::<Impl_3>::new::<GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase>(t.live())
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T> {
    pub target_function: TargetFunction,
    pub domain: Domain<T>,
    pub seeds: vector<CopyableAny, allocator<CopyableAny>>,
    pub seed_provider: Ptr<rt::c_void>,
    pub _of: PhantomData<(RegBase, Fixture, T)>,
}

impl<RegBase: Copy, Fixture: Copy, TargetFunction: Copy, T: Copy>
    GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>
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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        other: Ptr<Self>,
    ) where
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
    {
        self.m().target_function = other.target_function;
        self.domain.construct_copy::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(other.domain.p());
        self.m().seeds = vector::new_move(other.seeds.p());
        self.m().seed_provider = other.seed_provider;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Domain<T>: Destroy,
    {
        self.seeds.destroy_2();
        <Domain<T> as Destroy>::destroy(&self.domain);
    }
}

impl<RegBase: Copy, T: Copy, U: Copy> GetFuzzTestFuzzerFactoryClosure<RegBase, NoFixture, Option<T>, U> {
    #[inline]
    pub unsafe fn call(&self, test: Ptr<FuzzTest>) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>
    where
        Domain<U>: rt::Destroy + Assign<(), (), (), (), (), (), (), (), (), ()>,
        unique_ptr<FixtureDriverImpl<Option<T>, U>, default_delete<FixtureDriverImpl<Option<T>, U>>>: rt::Destroy,
        FixtureDriverImpl<Option<T>, U>: ConstructFn<T, U>,
    {
        unique_ptr::<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_tuple_2(
                test,
                Ptr::to(
                    &mut rt::scoped(make_unique_with_args_0_copyable_any_fn::<T, _>(
                        self.target_function,
                        self.domain.p(),
                        self.seeds.p(),
                        self.seed_provider.p(),
                    ))
                    .0,
                ),
            ))
            .0,
        ))
    }
}

impl<RegBase: Copy, Fixture: Copy, T: Copy> GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T> {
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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        test: Ptr<FuzzTest>,
    ) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>
    where
        Domain<T>: rt::Destroy + Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
        unique_ptr<FixtureDriverImplMember<Fixture, T>, default_delete<FixtureDriverImplMember<Fixture, T>>>:
            rt::Destroy,
        FixtureDriverImplMember<Fixture, T>: ConstructMember<T>,
    {
        unique_ptr::<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_tuple(
                test,
                Ptr::to(
                    &mut rt::scoped(make_unique_with_args_0_copyable_any_member::<
                        _,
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
                        T2_5,
                        T2_6,
                    >(
                        self.target_function.p(),
                        self.domain.p(),
                        self.seeds.p(),
                        self.seed_provider.p(),
                    ))
                    .0,
                ),
            ))
            .0,
        ))
    }
}

impl<RegBase: Copy, Fixture: Copy, TargetFunction: Copy, T: Copy> rt::Destroy
    for GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>
where
    Domain<T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>) {
        GetFuzzTestFuzzerFactoryClosure::<RegBase, Fixture, TargetFunction, T>::destroy(&*this)
    }
}

pub trait Seeds: Sized {
    unsafe fn seeds(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>);
}

pub type GetFuzzTestFuzzerFactoryClosureI8CharTraits = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleStringBasicStringString>,
    NoFixture,
    Option<unsafe fn(*const string, *const string)>,
    TupleStringBasicStringString,
>;

pub type GetFuzzTestFuzzerFactoryClosureI32Allocator = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleI32VectorI32>,
    NoFixture,
    Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
    TupleI32VectorI32,
>;

pub type GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase = GetFuzzTestFuzzerFactoryClosure<
    DefaultRegistrationBase1<string>,
    NoFixture,
    Option<unsafe fn(*mut string)>,
    TupleStringBasicStringI8,
>;

pub type GetFuzzTestFuzzerFactoryClosureWasmOpcode = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleWasmOpcodeWasmOpcodeSimd128,
>;

pub type GetFuzzTestFuzzerFactoryClosureU8 = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleI32I32U8>,
    ModuleGenerationTest,
    rt::MemberFn,
    TupleI32I32U8,
>;

pub type GetFuzzTestFuzzerFactoryClosureFuzzBinopOp = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
>;

pub type GetFuzzTestFuzzerFactoryClosureBool = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleSimd128ArraySimd128>,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleSimd128ArraySimd128,
>;

pub type GetFuzzTestFuzzerFactoryClosureFloat32 = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithSeedsBaseWasmOpcode,
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    tuple<WasmOpcode, Float32, Float32>,
>;

pub type GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleStringBasicStringI8>,
    JSONTest,
    rt::MemberFn,
    TupleStringBasicStringI8,
>;

pub type GetFuzzTestFuzzerFactoryClosureI32_2 = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleWasmOpcodeBoolSimd128,
>;

pub type GetFuzzTestFuzzerFactoryClosureModule = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleModule>,
    TypeCanonicalizerTest,
    rt::MemberFn,
    TupleModule,
>;

pub type GetFuzzTestFuzzerFactoryClosureModuleGraphSpec = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleModuleGraphSpec>,
    ModuleGraphFuzzTest,
    rt::MemberFn,
    TupleModuleGraphSpec,
>;

pub type GetFuzzTestFuzzerFactoryClosureI32 = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<tuple_1_2>,
    SimplifiedLoweringFuzzTest,
    rt::MemberFn,
    tuple_1_2,
>;

pub type GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>,
    RegExpOneByteTest,
    rt::MemberFn,
    TupleStringBasicStringFlagsU8,
>;

pub type GetFuzzTestFuzzerFactoryClosureU8Vector = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>,
    ModuleGenerationTest,
    rt::MemberFn,
    TupleI32I32U8Allocator,
>;

pub type GetFuzzTestFuzzerFactoryClosureI32Less = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleI32Set>,
    SafepointTableFuzzTest,
    rt::MemberFn,
    TupleI32Set,
>;

pub type GetFuzzTestFuzzerFactoryClosureSimd128 = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleWasmOpcodeSimd128Simd128,
>;

pub type GetFuzzTestFuzzerFactoryClosureWasmOpcode_2 = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcode>>,
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    TupleWasmOpcode,
>;

pub type GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest = GetFuzzTestFuzzerFactoryClosure<
    RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>,
    RegExpTwoByteTest,
    rt::MemberFn,
    TupleStringBasicStringFlagsU16,
>;

impl<RegBase: Copy, T: Copy, U: Copy> CallWithTest<(), (), (), (), (), (), (), (), (), (), (), ()>
    for GetFuzzTestFuzzerFactoryClosure<RegBase, NoFixture, Option<T>, U>
where
    Domain<U>: rt::Destroy + Assign<(), (), (), (), (), (), (), (), (), ()>,
    unique_ptr<FixtureDriverImpl<Option<T>, U>, default_delete<FixtureDriverImpl<Option<T>, U>>>: rt::Destroy,
    FixtureDriverImpl<Option<T>, U>: ConstructFn<T, U>,
{
    #[inline(always)]
    unsafe fn call(&self, test: Ptr<FuzzTest>) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
        GetFuzzTestFuzzerFactoryClosure::<RegBase, NoFixture, Option<T>, U>::call(self, test)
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
    T2_5: Copy,
    T2_6: Copy,
> CallWithTest<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>
    for GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>
where
    Domain<T>: rt::Destroy + Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
    unique_ptr<FixtureDriverImplMember<Fixture, T>, default_delete<FixtureDriverImplMember<Fixture, T>>>: rt::Destroy,
    FixtureDriverImplMember<Fixture, T>: ConstructMember<T>,
{
    #[inline(always)]
    unsafe fn call(&self, test: Ptr<FuzzTest>) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
        GetFuzzTestFuzzerFactoryClosure::<RegBase, Fixture, rt::MemberFn, T>::call::<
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
            T2_5,
            T2_6,
        >(self, test)
    }
}

pub unsafe fn regs() -> Ptr<deque<FuzzTest>> {
    // We use a deque because FuzzTest is not copyable/movable.
    if REGS_REG_GUARD.begin() {
        *REGS_REG.p().m() = rt::new_at(
            rt::operator_new(size_of::<deque<FuzzTest>>()).cast::<deque<FuzzTest>>(),
            deque::<FuzzTest>::new(),
        );
        REGS_REG_GUARD.end();
    }
    *REGS_REG.p()
}

/// We use a deque because FuzzTest is not copyable/movable.
pub static REGS_REG: rt::Global<Ptr<deque<FuzzTest>>> = rt::Global::zeroed();

pub static REGS_REG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn set_up_tear_down_test_suite_registry() -> Ptr<FlatHashMapFnPair> {
    if SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY_GUARD.begin() {
        *SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY.start().m() = rt::new_at(
            rt::operator_new(size_of::<FlatHashMapFnPair>()).cast::<FlatHashMapFnPair>(),
            FlatHashMapFnPair::new(),
        );
        SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY_GUARD.end();
    }
    *SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY.p()
}

pub static SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY: rt::Late<Ptr<FlatHashMapFnPair>> = rt::Late::zeroed();

pub static SET_UP_TEAR_DOWN_TEST_SUITE_REGISTRY_REGISTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn get_set_up_tear_down_test_suite_functions(
    suite_name: string_view,
) -> pair<Option<unsafe fn()>, Option<unsafe fn()>> {
    let it = RawHashSetI8::find_mut_string::<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>(
        &*set_up_tear_down_test_suite_registry(),
        Ptr::to(&mut rt::scoped(string::with_string_view(suite_name, rt::zeroed!(allocator<i8>))).0),
    );
    if ne_2(
        it.p(),
        Ptr::to(&mut RawHashSetI8::end_mut::<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>(
            &*set_up_tear_down_test_suite_registry(),
        )),
    ) {
        return it.arrow().second;
    }
    pair::<Option<unsafe fn()>, Option<unsafe fn()>>::with_u1_fn(Ptr::to(&mut Ptr::null()), Ptr::to(&mut Ptr::null()))
}

pub unsafe fn for_each_test(func: FunctionRef<unsafe fn(usize, *mut FuzzTest)>) {
    let range = regs();
    let begin = range.begin_mut::<4>();
    let end = range.end_mut::<4>();
    while !eq(begin, end) {
        let t = begin.deref();
        func.call_fuzz_test(t);
        begin.inc::<4>();
    }
}

pub unsafe fn register_impl(test_info: Ptr<BasicTestInfo>, factory: Ptr<AnyInvocable<Impl_3>>) {
    regs().emplace_back_fn(test_info, factory);
}

pub unsafe fn register_set_up_tear_down_test_suite_functions(
    suite_name: string_view,
    mut set_up_test_suite: Option<unsafe fn()>,
    mut tear_down_test_suite: Option<unsafe fn()>,
) {
    raw_hash_map::<RawHashSetI8>::try_emplace_fn(
        &*set_up_tear_down_test_suite_registry(),
        Ptr::to(&mut rt::scoped(string::with_string_view(suite_name, rt::zeroed!(allocator<i8>))).0),
        set_up_test_suite.p(),
        tear_down_test_suite.p(),
    );
}

pub unsafe fn get_set_up_test_suite(suite_name: string_view) -> Option<unsafe fn()> {
    get_set_up_tear_down_test_suite_functions(suite_name).first
}

pub unsafe fn get_tear_down_test_suite(suite_name: string_view) -> Option<unsafe fn()> {
    get_set_up_tear_down_test_suite_functions(suite_name).second
}
