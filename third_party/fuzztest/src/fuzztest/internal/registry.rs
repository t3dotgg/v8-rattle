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

use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphFuzzTest, ModuleGraphTest};
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::functional::internal::any_invocable::{CoreImplFuzzTestFuzzer, Impl_3, InitializeStorage};
use crate::lib::deque::{__deque_iterator, deque, eq};
use crate::lib::memory::{
    ConstructWithFn, ConstructWithMember, allocator, default_delete, make_unique_with_args_0_copyable_any_fn,
    make_unique_with_args_0_copyable_any_member, make_unique_with_args_tuple, make_unique_with_args_tuple_2,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple, tuple_1_3,
};
use crate::lib::type_traits::CallWithTest;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::heap::memory_pool::ConstructMove;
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
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapFnPair, FlatHashMapPolicy, FlatHashMapPolicyBase,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetI8, RawHashSetIteratorStringFlatHashMapPolicyFn, ne,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::GoogleTestFixtureAdapter;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{FixtureDriverImpl, FixtureDriverImplMember};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    BasicTestInfo, DefaultRegistrationBase1, NoFixture, Registration, RegistrationDefaultRegistrationBase,
    RegistrationWithDomainsBase, RegistrationWithSeedsBase, RegistrationWithSeedsBaseWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzer, FuzzTestFuzzerImpl};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken {
    pub _empty: u8,
}

impl RegistrationToken {
    #[inline]
    pub unsafe fn assign_string(
        this: *mut Self,
        reg: *mut RegistrationDefaultRegistrationBase<
            NoFixture,
            Option<unsafe fn(*mut string)>,
            DefaultRegistrationBase1<string>,
        >,
    ) -> *mut Self {
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_3>);
            *t.p() = BasicTestInfo::new_move(&raw mut test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory_string(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn assign<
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
        T2_4: Copy,
    >(
        this: *mut Self,
        reg: *mut Registration<Fixture, rt::MemberFn, RegBase>,
    ) -> *mut Self
    where
        GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>: rt::Destroy,
        Domain<T>: ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
        Registration<Fixture, rt::MemberFn, RegBase>: Seeds,
        CoreImplFuzzTestFuzzer: InitializeStorage<
                RegBase,
                Fixture,
                rt::MemberFn,
                T,
                *const GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>,
            >,
    {
        register_set_up_tear_down_test_suite_functions(
            string::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapter::<TestWithContext>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<TestWithContext>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_3>);
            *t.p() = BasicTestInfo::new_move(&raw mut test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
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
                    T2_4,
                >(t_2.p(), reg);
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
        T2_4: Copy,
    >(
        this: *mut Self,
        reg: *mut Registration<Fixture, rt::MemberFn, RegBase>,
    ) -> *mut Self
    where
        GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>: rt::Destroy,
        Domain<T>: ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
        Registration<Fixture, rt::MemberFn, RegBase>: Seeds,
        CoreImplFuzzTestFuzzer: InitializeStorage<
                RegBase,
                Fixture,
                rt::MemberFn,
                T,
                *const GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>,
            >,
    {
        register_set_up_tear_down_test_suite_functions(
            string::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapter::<TestWithNativeContext>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<TestWithNativeContext>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_3>);
            *t.p() = BasicTestInfo::new_move(&raw mut test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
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
                    T2_4,
                >(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn assign_registration_with_domains_base<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        reg: *mut Registration<NoFixture, Option<unsafe fn(T, U)>, RegistrationWithDomainsBase<V>>,
    ) -> *mut Self
    where
        GetFuzzTestFuzzerFactoryClosure<RegistrationWithDomainsBase<V>, NoFixture, Option<unsafe fn(T, U)>, V>:
            rt::Destroy,
        Domain<V>: ConstructMove<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), ()>,
        CoreImplFuzzTestFuzzer: InitializeStorage<
                RegistrationWithDomainsBase<V>,
                NoFixture,
                Option<unsafe fn(T, U)>,
                V,
                *const GetFuzzTestFuzzerFactoryClosure<
                    RegistrationWithDomainsBase<V>,
                    NoFixture,
                    Option<unsafe fn(T, U)>,
                    V,
                >,
            >,
    {
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_3>);
            *t.p() = BasicTestInfo::new_move(&raw mut test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
                    NoFixture,
                    Option<unsafe fn(T, U)>,
                    RegistrationWithDomainsBase<V>,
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
        ret: *mut AnyInvocable<Impl_3>,
        reg: *mut Registration<Fixture, TargetFunction, RegBase>,
    ) where
        GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>: rt::Destroy,
        Domain<T>: ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
        Registration<Fixture, TargetFunction, RegBase>: Seeds,
        CoreImplFuzzTestFuzzer: InitializeStorage<
                RegBase,
                Fixture,
                TargetFunction,
                T,
                *const GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>,
            >,
    {
        *ret = {
            rt::temp!(t, GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>);
            let v = t.p();
            (*v).target_function = (*reg).target_function;
            <Domain<T> as ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>::construct_move(
                &raw mut (*v).domain,
                RegistrationWithDomainsBase::<T>::get_domains(reg as *const RegistrationWithDomainsBase<T>),
            );
            <Registration<Fixture, TargetFunction, RegBase> as Seeds>::seeds(&raw mut (*v).seeds, reg);
            (*v).seed_provider = Registration::<Fixture, TargetFunction, RegBase>::seed_provider(reg);
            AnyInvocable::<Impl_3>::new::<GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, TargetFunction, T>>(
                t.live(),
            )
        };
    }

    #[inline]
    pub unsafe fn assign_i32_registration_with_domains_base(
        this: *mut Self,
        reg: *mut Registration<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<tuple_1_3>>,
    ) -> *mut Self {
        register_set_up_tear_down_test_suite_functions(
            string::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<SimplifiedLoweringTest>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_3>);
            *t.p() = BasicTestInfo::new_move(&raw mut test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
                    SimplifiedLoweringFuzzTest,
                    rt::MemberFn,
                    RegistrationWithDomainsBase<tuple_1_3>,
                    tuple_1_3,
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
    pub unsafe fn assign_i32_set(
        this: *mut Self,
        reg: *mut Registration<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32Set>>,
    ) -> *mut Self {
        register_set_up_tear_down_test_suite_functions(
            string::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapter::<TestWithZone>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<TestWithZone>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_3>);
            *t.p() = BasicTestInfo::new_move(&raw mut test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
                    SafepointTableFuzzTest,
                    rt::MemberFn,
                    RegistrationWithDomainsBase<TupleI32Set>,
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
                >(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn assign_module(
        this: *mut Self,
        reg: *mut Registration<TypeCanonicalizerTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModule>>,
    ) -> *mut Self {
        register_set_up_tear_down_test_suite_functions(
            string::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapter::<TestWithPlatform>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<TestWithPlatform>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_3>);
            *t.p() = BasicTestInfo::new_move(&raw mut test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
                    TypeCanonicalizerTest,
                    rt::MemberFn,
                    RegistrationWithDomainsBase<TupleModule>,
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
                >(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn assign_module_graph_spec(
        this: *mut Self,
        reg: *mut Registration<ModuleGraphFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModuleGraphSpec>>,
    ) -> *mut Self {
        register_set_up_tear_down_test_suite_functions(
            string::to_string_view(&raw const (*reg).test_info.suite_name),
            Some(GoogleTestFixtureAdapter::<ModuleGraphTest>::set_up_test_suite),
            Some(GoogleTestFixtureAdapter::<ModuleGraphTest>::tear_down_test_suite),
        );
        rt::scoped!(BasicTestInfo, test_info = BasicTestInfo::new_copy(&raw const (*reg).test_info));
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl_3>);
            *t.p() = BasicTestInfo::new_move(&raw mut test_info);
            register_impl(t.live(), {
                Self::get_fuzz_test_fuzzer_factory::<
                    ModuleGraphFuzzTest,
                    rt::MemberFn,
                    RegistrationWithDomainsBase<TupleModuleGraphSpec>,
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
                >(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn get_fuzz_test_fuzzer_factory_string(
        ret: *mut AnyInvocable<Impl_3>,
        reg: *mut RegistrationDefaultRegistrationBase<
            NoFixture,
            Option<unsafe fn(*mut string)>,
            DefaultRegistrationBase1<string>,
        >,
    ) {
        *ret = {
            rt::temp!(t, GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase);
            let v = t.p();
            (*v).target_function = (*reg).target_function;
            DefaultRegistrationBase1::<string>::get_domains(
                &raw mut (*v).domain,
                DefaultRegistrationBase1::<string> { _empty: 0, _of: std::marker::PhantomData },
            );
            RegistrationDefaultRegistrationBase::<
                NoFixture,
                Option<unsafe fn(*mut string)>,
                DefaultRegistrationBase1<string>,
            >::seeds(&raw mut (*v).seeds, reg);
            (*v).seed_provider = RegistrationDefaultRegistrationBase::<
                NoFixture,
                Option<unsafe fn(*mut string)>,
                DefaultRegistrationBase1<string>,
            >::seed_provider(reg);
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
    pub seed_provider: *mut rt::c_void,
    pub _of: std::marker::PhantomData<(RegBase, Fixture, T)>,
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
    >(
        this: *mut Self,
        other: *mut Self,
    ) where
        Domain<T>: ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    {
        (*this).target_function = (*other).target_function;
        <Domain<T> as ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>::construct_move(
            &raw mut (*this).domain,
            &raw const (*other).domain,
        );
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(&raw mut (*other).seeds);
        (*this).seed_provider = (*other).seed_provider;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<T>::destroy(&raw mut (*this).domain);
    }
}

impl<RegBase: Copy, T: Copy, U: Copy> GetFuzzTestFuzzerFactoryClosure<RegBase, NoFixture, Option<T>, U> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>
    where
        Domain<U>: rt::Destroy + ConstructMove<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), ()>,
        unique_ptr<FixtureDriverImpl<Option<T>, U>, default_delete<FixtureDriverImpl<Option<T>, U>>>: rt::Destroy,
        FixtureDriverImpl<Option<T>, U>: ConstructWithFn<T, U>,
    {
        unique_ptr::<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>::from_unique_ptr::<
            unique_ptr<FuzzTestFuzzerImpl, default_delete<FuzzTestFuzzerImpl>>,
            FuzzTestFuzzerImpl,
        >(
            &mut rt::scoped(make_unique_with_args_tuple_2::<T, U>(
                test,
                &mut rt::scoped(make_unique_with_args_0_copyable_any_fn::<T, U>(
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
    >(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>
    where
        Domain<T>: rt::Destroy + ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
        unique_ptr<FixtureDriverImplMember<Fixture, T>, default_delete<FixtureDriverImplMember<Fixture, T>>>:
            rt::Destroy,
        FixtureDriverImplMember<Fixture, T>: ConstructWithMember<T>,
    {
        unique_ptr::<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>::from_unique_ptr::<
            unique_ptr<FuzzTestFuzzerImpl, default_delete<FuzzTestFuzzerImpl>>,
            FuzzTestFuzzerImpl,
        >(
            &mut rt::scoped(make_unique_with_args_tuple::<Fixture, T>(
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
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        Domain::<T>::destroy_2(&raw mut (*this).domain);
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureI32) {
        GetFuzzTestFuzzerFactoryClosureI32::destroy_2(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureU8) { GetFuzzTestFuzzerFactoryClosureU8::destroy(this) }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode) {
        GetFuzzTestFuzzerFactoryClosureWasmOpcode::destroy_2(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureModule) {
        GetFuzzTestFuzzerFactoryClosureModule::destroy(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureI32_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureI32_2) {
        GetFuzzTestFuzzerFactoryClosureI32_2::destroy_2(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest) {
        GetFuzzTestFuzzerFactoryClosureI8RegExpOneByteTest::destroy(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureFloat32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureFloat32) {
        GetFuzzTestFuzzerFactoryClosureFloat32::destroy_2(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureWasmOpcode_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureWasmOpcode_2) {
        GetFuzzTestFuzzerFactoryClosureWasmOpcode_2::destroy_2(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest) {
        GetFuzzTestFuzzerFactoryClosureI8RegExpTwoByteTest::destroy(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureI8CharTraits {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureI8CharTraits) {
        GetFuzzTestFuzzerFactoryClosureI8CharTraits::destroy(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureBool) {
        GetFuzzTestFuzzerFactoryClosureBool::destroy_2(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureI32Less {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureI32Less) {
        GetFuzzTestFuzzerFactoryClosureI32Less::destroy(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureFuzzBinopOp) {
        GetFuzzTestFuzzerFactoryClosureFuzzBinopOp::destroy(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureSimd128) {
        GetFuzzTestFuzzerFactoryClosureSimd128::destroy_2(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureModuleGraphSpec) {
        GetFuzzTestFuzzerFactoryClosureModuleGraphSpec::destroy(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureI32Allocator) {
        GetFuzzTestFuzzerFactoryClosureI32Allocator::destroy(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureU8Vector) {
        GetFuzzTestFuzzerFactoryClosureU8Vector::destroy(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase) {
        GetFuzzTestFuzzerFactoryClosureI8AllocatorDefaultRegistrationBase::destroy(this)
    }
}

impl rt::Destroy for GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase) {
        GetFuzzTestFuzzerFactoryClosureI8AllocatorRegistrationWithDomainsBase::destroy(this)
    }
}

pub trait Seeds: Sized {
    unsafe fn seeds(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self);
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
    RegistrationWithDomainsBase<tuple_1_3>,
    SimplifiedLoweringFuzzTest,
    rt::MemberFn,
    tuple_1_3,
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

impl<RegBase: Copy, T: Copy, U: Copy>
    CallWithTest<
        *const GetFuzzTestFuzzerFactoryClosure<RegBase, NoFixture, Option<T>, U>,
        *const FuzzTest,
        unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>,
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
    > for GetFuzzTestFuzzerFactoryClosure<RegBase, NoFixture, Option<T>, U>
where
    Domain<U>: rt::Destroy + ConstructMove<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    unique_ptr<FixtureDriverImpl<Option<T>, U>, default_delete<FixtureDriverImpl<Option<T>, U>>>: rt::Destroy,
    FixtureDriverImpl<Option<T>, U>: ConstructWithFn<T, U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
        GetFuzzTestFuzzerFactoryClosure::<RegBase, NoFixture, Option<T>, U>::call(this, test)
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
    CallWithTest<
        *const GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>,
        *const FuzzTest,
        unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>,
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
    > for GetFuzzTestFuzzerFactoryClosure<RegBase, Fixture, rt::MemberFn, T>
where
    Domain<T>: rt::Destroy + ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    unique_ptr<FixtureDriverImplMember<Fixture, T>, default_delete<FixtureDriverImplMember<Fixture, T>>>: rt::Destroy,
    FixtureDriverImplMember<Fixture, T>: ConstructWithMember<T>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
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
    suite_name: string_view,
) -> pair<Option<unsafe fn()>, Option<unsafe fn()>> {
    let it = RawHashSetI8::find_mut_string::<
        map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
        pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
        FlatHashMapPolicyBase,
    >(
        &raw mut (*set_up_tear_down_test_suite_registry()).base.base,
        &rt::scoped(string::with_t(suite_name, rt::zeroed!(allocator<i8>))).0,
    );
    if ne::<
        FlatHashMapPolicy<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
        map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>,
    >(
        &raw const it,
        &RawHashSetI8::end_mut::<map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>>(
            &raw mut (*set_up_tear_down_test_suite_registry()).base.base,
        ),
    ) {
        return (*RawHashSetIteratorStringFlatHashMapPolicyFn::arrow(&raw const it)).second;
    }
    pair::<Option<unsafe fn()>, Option<unsafe fn()>>::with_u1_mutrtcvoid_mutrtcvoid(
        &mut std::ptr::null_mut::<rt::c_void>(),
        &mut std::ptr::null_mut::<rt::c_void>(),
    )
}

pub unsafe fn for_each_test(func: FunctionRef<unsafe fn(usize, *mut FuzzTest)>) {
    let range = regs();
    let mut begin = deque::<FuzzTest>::begin_mut::<4>(range);
    let end = deque::<FuzzTest>::end_mut::<4>(range);
    while !eq::<FuzzTest>(begin, end) {
        let t = begin.deref();
        func.call_3(t);
        __deque_iterator::<FuzzTest, *mut FuzzTest, *mut *mut FuzzTest>::inc::<4>(&raw mut begin);
    }
}

pub unsafe fn register_impl(test_info: *mut BasicTestInfo, factory: *mut AnyInvocable<Impl_3>) {
    deque::<FuzzTest>::emplace_back_basic_test_info(regs(), test_info, factory);
}

pub unsafe fn register_set_up_tear_down_test_suite_functions(
    suite_name: string_view,
    mut set_up_test_suite: Option<unsafe fn()>,
    mut tear_down_test_suite: Option<unsafe fn()>,
) {
    raw_hash_map::<RawHashSetI8>::try_emplace_string(
        set_up_tear_down_test_suite_registry() as *mut raw_hash_map<RawHashSetI8>,
        &mut rt::scoped(string::with_t(suite_name, rt::zeroed!(allocator<i8>))).0,
        &raw mut set_up_test_suite,
        &raw mut tear_down_test_suite,
    );
}

pub unsafe fn get_set_up_test_suite(suite_name: string_view) -> Option<unsafe fn()> {
    get_set_up_tear_down_test_suite_functions(suite_name).first
}

pub unsafe fn get_tear_down_test_suite(suite_name: string_view) -> Option<unsafe fn()> {
    get_set_up_tear_down_test_suite_functions(suite_name).second
}
