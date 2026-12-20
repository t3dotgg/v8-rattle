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

use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphFuzzTest, ModuleGraphSpec};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_make_unique_FuzzTest_ref_T_712_0bcaf, __Cr_make_unique_FuzzTest_ref_T_712_8c645, unique_ptr_FuzzTestFuzzer,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_CopyableAny, vector_Module, vector_i32};
use crate::lib::deque::{__Cr_deque_04573, __Cr_op_eq_T_T_4611b, __deque_iterator_FuzzTest_8b07};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_9a01, Impl};
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_WasmOpcode_25df, tuple_WasmOpcode_7741, tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32,
    tuple_WasmOpcode_Float32_Float32, tuple_WasmOpcode_ca5a, tuple_array_Simd128_4_a123, tuple_i32_i32_vector_u8,
    tuple_i32_i32_vector_u8_bool, tuple_set_i32_set_i32, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8,
    tuple_string_string, tuple_vector_i32_i32,
};
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringFuzzTest;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_08c3, make_unique_0ac4, make_unique_0f45, make_unique_3ba4, make_unique_52af, make_unique_68d5,
    make_unique_715d, make_unique_8387, make_unique_8f83, make_unique_96a7, make_unique_c1cc, make_unique_c301,
    make_unique_c673, make_unique_caee, make_unique_cfcc, make_unique_d9a1, make_unique_ede1, make_unique_f30c,
    make_unique_f550,
};
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTwoByteTest};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::SimdCrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::TypeCanonicalizerTest;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_string_pair_fn_fn, flat_hash_map_string_9344,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_string_pair_fn_fn;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::container_internal_raw_hash_map_b3e01;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_60269,
    container_internal_raw_hash_set_iterator_4711d,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_14c1, GoogleTestFixtureAdapter_4459, GoogleTestFixtureAdapter_ModuleGraphTest_a649,
    GoogleTestFixtureAdapter_TestWithContext_c75b, GoogleTestFixtureAdapter_TestWithPlatform_a22b,
    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, Domain_tuple_string};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    TypedDomainConcept, TypedDomainConcept_tuple_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    BasicTestInfo, NoFixture, RegistrationWithDomainsBase_WasmOpcode_4194, RegistrationWithDomainsBase_WasmOpcode_4d8f,
    RegistrationWithDomainsBase_WasmOpcode_749c, RegistrationWithDomainsBase_WasmOpcode_Float32,
    RegistrationWithDomainsBase_WasmOpcode_Float32_Float32, RegistrationWithDomainsBase_WasmOpcode_dd45,
    RegistrationWithDomainsBase_array_Simd128_4_dfa1, RegistrationWithDomainsBase_i32_i32_vector_u8,
    RegistrationWithDomainsBase_i32_i32_vector_u8_bool, RegistrationWithDomainsBase_set_i32_set_i32,
    RegistrationWithDomainsBase_string_Flags_vector_u16, RegistrationWithDomainsBase_string_Flags_vector_u8,
    RegistrationWithDomainsBase_string_string, RegistrationWithSeedsBase, Registration_06c6, Registration_168e,
    Registration_181a, Registration_230c, Registration_236f, Registration_2ba0, Registration_3564, Registration_53ff,
    Registration_78b3, Registration_8f4b, Registration_93e9, Registration_JSONTest_member_1aff,
    Registration_NoFixture_fn_204e, Registration_NoFixture_fn_61b4, Registration_NoFixture_fn_d06d, Registration_a721,
    Registration_a9a6, Registration_c06f, Registration_f95d, internal_DefaultRegistrationBase_47789,
    internal_RegistrationWithDomainsBase_b6571, internal_RegistrationWithDomainsBase_d3725,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl};

pub unsafe fn Regs() -> *mut __Cr_deque_04573<FuzzTest> {
    // We use a deque because FuzzTest is not copyable/movable.
    if Regs_reg_guard.begin() {
        *Regs_reg.p() = rt::new_at(
            rt::operator_new(size_of::<__Cr_deque_04573<FuzzTest>>()) as *mut __Cr_deque_04573<FuzzTest>,
            __Cr_deque_04573::<FuzzTest>::new(),
        );
        Regs_reg_guard.end();
    }
    *Regs_reg.p()
}

/// We use a deque because FuzzTest is not copyable/movable.
pub static Regs_reg: rt::Global<*mut __Cr_deque_04573<FuzzTest>> = rt::Global::zeroed();

pub static Regs_reg_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn SetUpTearDownTestSuiteRegistry() -> *mut flat_hash_map_string_9344 {
    if SetUpTearDownTestSuiteRegistry_registry_guard.begin() {
        *SetUpTearDownTestSuiteRegistry_registry.start() = rt::new_at(
            rt::operator_new(size_of::<flat_hash_map_string_9344>()) as *mut flat_hash_map_string_9344,
            flat_hash_map_string_9344::absl_new_62f29(),
        );
        SetUpTearDownTestSuiteRegistry_registry_guard.end();
    }
    *SetUpTearDownTestSuiteRegistry_registry.p()
}

pub static SetUpTearDownTestSuiteRegistry_registry: rt::Late<*mut flat_hash_map_string_9344> = rt::Late::zeroed();

pub static SetUpTearDownTestSuiteRegistry_registry_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetSetUpTearDownTestSuiteFunctions(
    suite_name: basic_string_view<i8, char_traits_i8>,
) -> pair<Option<unsafe fn()>, Option<unsafe fn()>> {
    let it: container_internal_raw_hash_set_iterator_4711d<
        FlatHashMapPolicy_string_pair_fn_fn,
        map_slot_type_string_pair_fn_fn,
    > = {
        rt::temp!(t_1, basic_string<i8>);
        container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_pair_fn_fn>::container_internal_find_string_string_ref_3509_4db2b(&raw mut (*SetUpTearDownTestSuiteRegistry()).base.base, {
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), suite_name, rt::zeroed!(allocator<i8>));
            t_1.live()
        })
    };
    if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
        FlatHashMapPolicy_string_pair_fn_fn,
        map_slot_type_string_pair_fn_fn,
    >(
        &raw const it,
        &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_pair_fn_fn>::end::<
            map_slot_type_string_pair_fn_fn,
        >(&raw mut (*SetUpTearDownTestSuiteRegistry()).base.base),
    ) {
        return (*container_internal_raw_hash_set_iterator_4711d::<
            FlatHashMapPolicy_string_pair_fn_fn,
            map_slot_type_string_pair_fn_fn,
        >::op_arrow(&raw const it))
        .second;
    }
    pair::<Option<unsafe fn()>, Option<unsafe fn()>>::new_mutrtcvoid_mutrtcvoid_0(
        &mut std::ptr::null_mut::<rt::c_void>(),
        &mut std::ptr::null_mut::<rt::c_void>(),
    )
}

pub unsafe fn ForEachTest(func: FunctionRef<unsafe fn(usize, *mut FuzzTest)>) {
    let range_1 = Regs();
    let mut begin_1 = __Cr_deque_04573::<FuzzTest>::__Cr_begin_a401d::<4>(range_1);
    let end_1 = __Cr_deque_04573::<FuzzTest>::__Cr_end_062c3::<4>(range_1);
    while !__Cr_op_eq_T_T_4611b::<FuzzTest>(begin_1, end_1) {
        let t = begin_1.op_deref();
        func.absl_call_T_const_05d7b(t);
        __deque_iterator_FuzzTest_8b07::__Cr_op_inc_f0405::<4>(&raw mut begin_1);
    }
}

pub unsafe fn RegisterImpl(test_info: *mut BasicTestInfo, factory: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>) {
    __Cr_deque_04573::<FuzzTest>::emplace_back_BasicTestInfo_AnyInvocable_fn(Regs(), test_info, factory);
}

pub unsafe fn RegisterSetUpTearDownTestSuiteFunctions(
    suite_name: basic_string_view<i8, char_traits_i8>,
    mut set_up_test_suite: Option<unsafe fn()>,
    mut tear_down_test_suite: Option<unsafe fn()>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy_string_pair_fn_fn>::try_emplace_string_0_fn_ref_fn_ref_0(SetUpTearDownTestSuiteRegistry() as *mut container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_pair_fn_fn>, {
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), suite_name, rt::zeroed!(allocator<i8>));
            t_1.live()
        }, &raw mut set_up_test_suite, &raw mut tear_down_test_suite);
    }
}

pub unsafe fn GetSetUpTestSuite(suite_name: basic_string_view<i8, char_traits_i8>) -> Option<unsafe fn()> {
    GetSetUpTearDownTestSuiteFunctions(suite_name).first
}

pub unsafe fn GetTearDownTestSuite(suite_name: basic_string_view<i8, char_traits_i8>) -> Option<unsafe fn()> {
    GetSetUpTearDownTestSuiteFunctions(suite_name).second
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken {
    pub _empty: u8,
}

impl RegistrationToken {
    #[inline]
    pub unsafe fn op_assign_5c21(this: *mut Self, reg: *mut Registration_NoFixture_fn_d06d) -> *mut Self {
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_9c4a(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_0bd9(this: *mut Self, reg: *mut Registration_78b3) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_81c0(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_163a(this: *mut Self, reg: *mut Registration_f95d) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_4459::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_4459::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_0d37(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_3475(this: *mut Self, reg: *mut Registration_8f4b) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_6b27(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_9ef5(this: *mut Self, reg: *mut Registration_a9a6) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_6d21(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_e829(this: *mut Self, reg: *mut Registration_NoFixture_fn_61b4) -> *mut Self {
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_cf0d(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_f337(this: *mut Self, reg: *mut Registration_181a) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_3218(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_7315(this: *mut Self, reg: *mut Registration_a721) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_4c18(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_9f4e(this: *mut Self, reg: *mut Registration_JSONTest_member_1aff) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_bd2d(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_b818(this: *mut Self, reg: *mut Registration_NoFixture_fn_204e) -> *mut Self {
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_ff78(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_c24b(this: *mut Self, reg: *mut Registration_53ff) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_fcce(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_4ada(this: *mut Self, reg: *mut Registration_168e) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_861e(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_a171(this: *mut Self, reg: *mut Registration_2ba0) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_8eb7(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_b79e(this: *mut Self, reg: *mut Registration_3564) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_94d6(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_4b7e(this: *mut Self, reg: *mut Registration_06c6) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_8708(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_250b(this: *mut Self, reg: *mut Registration_230c) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_713d(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_728f(this: *mut Self, reg: *mut Registration_93e9) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_e9cb(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_b95f(this: *mut Self, reg: *mut Registration_236f) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_e919(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_eeed(this: *mut Self, reg: *mut Registration_c06f) -> *mut Self {
        RegisterSetUpTearDownTestSuiteFunctions(
            <basic_string<i8>>::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        rt::local!(test_info, BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, AnyInvocable<Impl<CoreImpl_0_9a01>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_f6ae(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_9c4a(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_NoFixture_fn_d06d,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            internal_DefaultRegistrationBase_47789::<basic_string<i8>>::GetDomains(
                &raw mut (*v_2).domain,
                internal_DefaultRegistrationBase_47789::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData },
            );
            Registration_NoFixture_fn_d06d::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_NoFixture_fn_d06d::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_dd474(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_81c0(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_78b3,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_i32_i32_vector_u8>::ctor_Domain_tuple_i32_i32_vector_u8_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_i32_i32_vector_u8::GetDomains(
                    reg as *const RegistrationWithDomainsBase_i32_i32_vector_u8,
                ),
            );
            Registration_78b3::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_78b3::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_f2e22(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_0d37(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_f95d,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<__Cr_tuple_39ed7<i32>>::ctor_Domain_tuple_i32_ref(
                &raw mut (*v_2).domain,
                internal_RegistrationWithDomainsBase_d3725::<i32>::GetDomains(
                    reg as *const internal_RegistrationWithDomainsBase_d3725<i32>,
                ),
            );
            Registration_f95d::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_f95d::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_c38e5(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_6b27(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_8f4b,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_array_Simd128_4_a123>::ctor_Domain_7d8e_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_array_Simd128_4_dfa1::GetDomains(
                    reg as *const RegistrationWithDomainsBase_array_Simd128_4_dfa1,
                ),
            );
            Registration_8f4b::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_8f4b::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_f3817(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_6d21(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_a9a6,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_set_i32_set_i32>::ctor_Domain_tuple_set_i32_set_i32_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_set_i32_set_i32::GetDomains(
                    reg as *const RegistrationWithDomainsBase_set_i32_set_i32,
                ),
            );
            Registration_a9a6::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_a9a6::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_c585f(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_cf0d(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_NoFixture_fn_61b4,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_string_string>::ctor_Domain_tuple_string_string_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_string_string::GetDomains(
                    reg as *const RegistrationWithDomainsBase_string_string,
                ),
            );
            Registration_NoFixture_fn_61b4::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_NoFixture_fn_61b4::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_70436(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_3218(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_181a,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_string_Flags_vector_u8>::ctor_Domain_tuple_string_Flags_vector_u8_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_string_Flags_vector_u8::GetDomains(
                    reg as *const RegistrationWithDomainsBase_string_Flags_vector_u8,
                ),
            );
            Registration_181a::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_181a::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_b155c(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_4c18(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_a721,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_string_Flags_vector_u16>::ctor_Domain_tuple_string_Flags_vector_u16_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_string_Flags_vector_u16::GetDomains(
                    reg as *const RegistrationWithDomainsBase_string_Flags_vector_u16,
                ),
            );
            Registration_a721::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_a721::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_74ba9(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_bd2d(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_JSONTest_member_1aff,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_string::ctor::<
                unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
                unsafe fn(
                    *mut __Cr_tuple_39ed7<basic_string<i8>>,
                    *const TypedDomainConcept_tuple_string,
                    *const CopyableAny,
                ),
            >(
                &raw mut (*v_2).domain,
                internal_RegistrationWithDomainsBase_d3725::<basic_string<i8>>::GetDomains(
                    reg as *const internal_RegistrationWithDomainsBase_d3725<basic_string<i8>>,
                ),
            );
            Registration_JSONTest_member_1aff::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_JSONTest_member_1aff::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_fea71(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_ff78(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_NoFixture_fn_204e,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_vector_i32_i32>::ctor_Domain_tuple_vector_i32_i32_ref(
                &raw mut (*v_2).domain,
                <internal_RegistrationWithDomainsBase_b6571<vector_i32, i32>>::GetDomains(
                    reg as *const internal_RegistrationWithDomainsBase_b6571<vector_i32, i32>,
                ),
            );
            Registration_NoFixture_fn_204e::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_NoFixture_fn_204e::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_67864(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_fcce(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_53ff,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<__Cr_tuple_39ed7<vector_Module>>::ctor_Domain_tuple_vector_Module_ref(
                &raw mut (*v_2).domain,
                internal_RegistrationWithDomainsBase_d3725::<vector_Module>::GetDomains(
                    reg as *const internal_RegistrationWithDomainsBase_d3725<vector_Module>,
                ),
            );
            Registration_53ff::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_53ff::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_b3fe8(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_861e(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_168e,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<__Cr_tuple_39ed7<ModuleGraphSpec>>::ctor_Domain_tuple_ModuleGraphSpec_ref(
                &raw mut (*v_2).domain,
                internal_RegistrationWithDomainsBase_d3725::<ModuleGraphSpec>::GetDomains(
                    reg as *const internal_RegistrationWithDomainsBase_d3725<ModuleGraphSpec>,
                ),
            );
            Registration_168e::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_168e::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_f9cfb(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_8eb7(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_2ba0,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_WasmOpcode_ca5a>::ctor_Domain_5b9d_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_749c::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_749c,
                ),
            );
            Registration_2ba0::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_2ba0::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_ecf0c(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_94d6(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_3564,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_WasmOpcode_913c>::ctor_Domain_e5c6_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_4d8f::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_4d8f,
                ),
            );
            Registration_3564::internal_seeds_const_dc57b(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_3564::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_97e7f(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_8708(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_06c6,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_i32_i32_vector_u8_bool>::ctor_Domain_tuple_i32_i32_vector_u8_bool_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_i32_i32_vector_u8_bool::GetDomains(
                    reg as *const RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
                ),
            );
            Registration_06c6::internal_seeds_const_45961(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_06c6::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_d0200(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_713d(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_230c,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_WasmOpcode_7741>::ctor_Domain_e303_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_dd45::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_dd45,
                ),
            );
            Registration_230c::internal_seeds_const_45961(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_230c::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_97a0b(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_e9cb(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_93e9,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_WasmOpcode_Float32_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_Float32_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
                ),
            );
            Registration_93e9::internal_seeds_const_45961(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_93e9::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_f87f1(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_e919(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_236f,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_WasmOpcode_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_Float32::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_Float32,
                ),
            );
            Registration_236f::internal_seeds_const_45961(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_236f::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_837d4(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_f6ae(
        ret: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
        reg: *mut Registration_c06f,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain::<tuple_WasmOpcode_25df>::ctor_Domain_38bd_ref(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_4194::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_4194,
                ),
            );
            Registration_c06f::internal_seeds_const_45961(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_c06f::seed_provider(reg);
            AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_new_Lambda_void_Lambda_ref_196_a721c(t_1.live())
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<RegBase, Fixture, TargetFunction, T> {
    pub target_function: TargetFunction,
    pub domain: Domain<T>,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
    pub _of: std::marker::PhantomData<(RegBase, Fixture, T)>,
}

pub type RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithDomainsBase_string_string,
    NoFixture,
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    tuple_string_string,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    internal_RegistrationWithDomainsBase_b6571<vector_i32, i32>,
    NoFixture,
    Option<unsafe fn(*mut vector_i32, i32)>,
    tuple_vector_i32_i32,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    internal_DefaultRegistrationBase_47789<basic_string<i8>>,
    NoFixture,
    Option<unsafe fn(*mut basic_string<i8>)>,
    __Cr_tuple_39ed7<basic_string<i8>>,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    tuple_WasmOpcode_25df,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithDomainsBase_i32_i32_vector_u8,
    ModuleGenerationTest,
    rt::MemberFn,
    tuple_i32_i32_vector_u8,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithDomainsBase_WasmOpcode_749c,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    tuple_WasmOpcode_ca5a,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithDomainsBase_array_Simd128_4_dfa1,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    tuple_array_Simd128_4_a123,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>,
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    tuple_WasmOpcode_Float32_Float32,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    internal_RegistrationWithDomainsBase_d3725<basic_string<i8>>,
    JSONTest,
    rt::MemberFn,
    __Cr_tuple_39ed7<basic_string<i8>>,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45>,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    tuple_WasmOpcode_7741,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    internal_RegistrationWithDomainsBase_d3725<vector_Module>,
    TypeCanonicalizerTest,
    rt::MemberFn,
    __Cr_tuple_39ed7<vector_Module>,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    internal_RegistrationWithDomainsBase_d3725<ModuleGraphSpec>,
    ModuleGraphFuzzTest,
    rt::MemberFn,
    __Cr_tuple_39ed7<ModuleGraphSpec>,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    internal_RegistrationWithDomainsBase_d3725<i32>,
    SimplifiedLoweringFuzzTest,
    rt::MemberFn,
    __Cr_tuple_39ed7<i32>,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithDomainsBase_string_Flags_vector_u8,
    RegExpOneByteTest,
    rt::MemberFn,
    tuple_string_Flags_vector_u8,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>,
    ModuleGenerationTest,
    rt::MemberFn,
    tuple_i32_i32_vector_u8_bool,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithDomainsBase_set_i32_set_i32,
    SafepointTableFuzzTest,
    rt::MemberFn,
    tuple_set_i32_set_i32,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithDomainsBase_WasmOpcode_4d8f,
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    tuple_WasmOpcode_913c,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>,
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    tuple_WasmOpcode_Float32,
>;

pub type RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda = RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
    RegistrationWithDomainsBase_string_Flags_vector_u16,
    RegExpTwoByteTest,
    rt::MemberFn,
    tuple_string_Flags_vector_u16,
>;

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda::dtor::<
            unsafe fn(*mut TypedDomainConcept<__Cr_tuple_39ed7<i32>>, BitGenRef) -> __Cr_tuple_39ed7<i32>,
            unsafe fn(*const TypedDomainConcept<__Cr_tuple_39ed7<i32>>, *const CopyableAny) -> __Cr_tuple_39ed7<i32>,
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda::dtor::<
            unsafe fn(*mut tuple_i32_i32_vector_u8, *mut TypedDomainConcept<tuple_i32_i32_vector_u8>, BitGenRef),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_25df>, BitGenRef) -> tuple_WasmOpcode_25df,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_25df>, *const CopyableAny) -> tuple_WasmOpcode_25df,
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda::dtor::<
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
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_7741>, BitGenRef) -> tuple_WasmOpcode_7741,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_7741>, *const CopyableAny) -> tuple_WasmOpcode_7741,
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda::dtor::<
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
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda::dtor::<
            unsafe fn(
                *mut TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                BitGenRef,
            ) -> tuple_WasmOpcode_Float32_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32_Float32,
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_Float32>, BitGenRef) -> tuple_WasmOpcode_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32,
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda::dtor::<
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
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda::dtor::<
            unsafe fn(*mut tuple_string_string, *mut TypedDomainConcept<tuple_string_string>, BitGenRef),
            unsafe fn(*mut tuple_string_string, *const TypedDomainConcept<tuple_string_string>, *const CopyableAny),
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_array_Simd128_4_a123>, BitGenRef) -> tuple_array_Simd128_4_a123,
            unsafe fn(
                *const TypedDomainConcept<tuple_array_Simd128_4_a123>,
                *const CopyableAny,
            ) -> tuple_array_Simd128_4_a123,
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda::dtor::<
            unsafe fn(*mut tuple_set_i32_set_i32, *mut TypedDomainConcept<tuple_set_i32_set_i32>, BitGenRef),
            unsafe fn(*mut tuple_set_i32_set_i32, *const TypedDomainConcept<tuple_set_i32_set_i32>, *const CopyableAny),
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda::dtor::<
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *mut TypedDomainConcept<tuple_WasmOpcode_ca5a>, BitGenRef),
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *const TypedDomainConcept<tuple_WasmOpcode_ca5a>, *const CopyableAny),
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_913c>, BitGenRef) -> tuple_WasmOpcode_913c,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_913c>, *const CopyableAny) -> tuple_WasmOpcode_913c,
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda::dtor::<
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
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda::dtor::<
            unsafe fn(*mut tuple_vector_i32_i32, *mut TypedDomainConcept<tuple_vector_i32_i32>, BitGenRef),
            unsafe fn(*mut tuple_vector_i32_i32, *const TypedDomainConcept<tuple_vector_i32_i32>, *const CopyableAny),
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda::dtor::<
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
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda::dtor::<
            unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
            unsafe fn(
                *mut __Cr_tuple_39ed7<basic_string<i8>>,
                *const TypedDomainConcept_tuple_string,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda::dtor::<
            unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
            unsafe fn(
                *mut __Cr_tuple_39ed7<basic_string<i8>>,
                *const TypedDomainConcept_tuple_string,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_f7ad0(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_string_string>::ctor_Domain_tuple_string_string_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_9198e(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_8c645::<
                unsafe fn(*const basic_string<i8>, *const basic_string<i8>),
                tuple_string_string,
            >(
                test,
                &mut rt::scoped(make_unique_caee(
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

impl<RegBase: Copy, Fixture: Copy, TargetFunction: Copy, T: Copy>
    RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<RegBase, Fixture, TargetFunction, T>
{
    #[inline]
    pub unsafe fn dtor<U: Copy, V: Copy>(this: *mut Self) {
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds);
        Domain::<T>::dtor::<U, V>(&raw mut (*this).domain);
    }
}

impl<RegBase: Copy, Fixture: Copy, TargetFunction: Copy>
    RegistrationToken_GetFuzzTestFuzzerFactory_Lambda<
        RegBase,
        Fixture,
        TargetFunction,
        __Cr_tuple_39ed7<basic_string<i8>>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_38ac5(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_string::ctor::<
            unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
            unsafe fn(
                *mut __Cr_tuple_39ed7<basic_string<i8>>,
                *const TypedDomainConcept_tuple_string,
                *const CopyableAny,
            ),
        >(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda {
    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_45bef(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_8c645::<
                unsafe fn(*mut basic_string<i8>),
                __Cr_tuple_39ed7<basic_string<i8>>,
            >(
                test,
                &mut rt::scoped(make_unique_c301(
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

impl RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_e4662(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_vector_i32_i32>::ctor_Domain_tuple_vector_i32_i32_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_8dba7(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_8c645::<
                unsafe fn(*mut vector_i32, i32),
                tuple_vector_i32_i32,
            >(
                test,
                &mut rt::scoped(make_unique_3ba4(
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

impl RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda {
    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_0eeb1(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<JSONTest, __Cr_tuple_39ed7<basic_string<i8>>>(
                test,
                &mut rt::scoped(make_unique_cfcc(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_ce0f6(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<__Cr_tuple_39ed7<ModuleGraphSpec>>::ctor_Domain_tuple_ModuleGraphSpec_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_647b5(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                ModuleGraphFuzzTest,
                __Cr_tuple_39ed7<ModuleGraphSpec>,
            >(
                test,
                &mut rt::scoped(make_unique_c673(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_512fe(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_string_Flags_vector_u8>::ctor_Domain_tuple_string_Flags_vector_u8_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_6d525(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(
                __Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<RegExpOneByteTest, tuple_string_Flags_vector_u8>(
                    test,
                    &mut rt::scoped(make_unique_715d(
                        &raw const (*this).target_function,
                        &raw const (*this).domain,
                        &raw const (*this).seeds,
                        &raw const (*this).seed_provider,
                    ))
                    .0,
                ),
            )
            .0,
        )
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_f9e5e(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_string_Flags_vector_u16>::ctor_Domain_tuple_string_Flags_vector_u16_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_2fc74(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                RegExpTwoByteTest,
                tuple_string_Flags_vector_u16,
            >(
                test,
                &mut rt::scoped(make_unique_c1cc(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_8fba3(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_set_i32_set_i32>::ctor_Domain_tuple_set_i32_set_i32_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_d7ef8(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(
                __Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<SafepointTableFuzzTest, tuple_set_i32_set_i32>(
                    test,
                    &mut rt::scoped(make_unique_68d5(
                        &raw const (*this).target_function,
                        &raw const (*this).domain,
                        &raw const (*this).seeds,
                        &raw const (*this).seed_provider,
                    ))
                    .0,
                ),
            )
            .0,
        )
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_1338f(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<__Cr_tuple_39ed7<i32>>::ctor_Domain_tuple_i32_ref(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_0bcb8(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                SimplifiedLoweringFuzzTest,
                __Cr_tuple_39ed7<i32>,
            >(
                test,
                &mut rt::scoped(make_unique_8f83(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_6752f(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_WasmOpcode_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_92a9c(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                Float32CrossCompilerDeterminismTest,
                tuple_WasmOpcode_Float32,
            >(
                test,
                &mut rt::scoped(make_unique_0ac4(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_c4b74(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_WasmOpcode_Float32_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_Float32_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_50951(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                Float32CrossCompilerDeterminismTest,
                tuple_WasmOpcode_Float32_Float32,
            >(
                test,
                &mut rt::scoped(make_unique_ede1(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_791d1(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_array_Simd128_4_a123>::ctor_Domain_7d8e_ref(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_c18fc(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                SimdCrossCompilerDeterminismTest,
                tuple_array_Simd128_4_a123,
            >(
                test,
                &mut rt::scoped(make_unique_08c3(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_8fd84(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_WasmOpcode_7741>::ctor_Domain_e303_ref(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_53c0d(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                SimdCrossCompilerDeterminismTest,
                tuple_WasmOpcode_7741,
            >(
                test,
                &mut rt::scoped(make_unique_52af(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_4a15a(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_WasmOpcode_ca5a>::ctor_Domain_5b9d_ref(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_64eab(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                SimdCrossCompilerDeterminismTest,
                tuple_WasmOpcode_ca5a,
            >(
                test,
                &mut rt::scoped(make_unique_f30c(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_910fb(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_WasmOpcode_913c>::ctor_Domain_e5c6_ref(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_c7d46(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                SimdCrossCompilerDeterminismTest,
                tuple_WasmOpcode_913c,
            >(
                test,
                &mut rt::scoped(make_unique_96a7(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_96743(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_WasmOpcode_25df>::ctor_Domain_38bd_ref(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_699e9(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                SimdCrossCompilerDeterminismTest,
                tuple_WasmOpcode_25df,
            >(
                test,
                &mut rt::scoped(make_unique_0f45(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_6f5dd(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<__Cr_tuple_39ed7<vector_Module>>::ctor_Domain_tuple_vector_Module_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_4a05c(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                TypeCanonicalizerTest,
                __Cr_tuple_39ed7<vector_Module>,
            >(
                test,
                &mut rt::scoped(make_unique_f550(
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
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_008a6(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_i32_i32_vector_u8>::ctor_Domain_tuple_i32_i32_vector_u8_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_a5aa6(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(
                __Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<ModuleGenerationTest, tuple_i32_i32_vector_u8>(
                    test,
                    &mut rt::scoped(make_unique_8387(
                        &raw const (*this).target_function,
                        &raw const (*this).domain,
                        &raw const (*this).seeds,
                        &raw const (*this).seed_provider,
                    ))
                    .0,
                ),
            )
            .0,
        )
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_f32cd(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain::<tuple_i32_i32_vector_u8_bool>::ctor_Domain_tuple_i32_i32_vector_u8_bool_ref(
            &raw mut (*this).domain,
            &raw const (*p1).domain,
        );
        (*this).seeds = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn internal_call_FuzzTest_ref_const_1e386(
        this: *const Self,
        test: *const FuzzTest,
    ) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::__Cr_new_T_192_5224d::<FuzzTestFuzzerImpl>(
            &mut rt::scoped(__Cr_make_unique_FuzzTest_ref_T_712_0bcaf::<
                ModuleGenerationTest,
                tuple_i32_i32_vector_u8_bool,
            >(
                test,
                &mut rt::scoped(make_unique_d9a1(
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
}
