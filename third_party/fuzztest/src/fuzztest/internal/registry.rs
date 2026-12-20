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

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_ec2af;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_08c3, make_unique_0ac4, make_unique_0f45, make_unique_15e6_FuzzTest_ref, make_unique_23b4,
    make_unique_31fd, make_unique_3ba4, make_unique_52af, make_unique_532f, make_unique_5421, make_unique_5d97,
    make_unique_60c8_FuzzTest_ref, make_unique_68d5, make_unique_6b05, make_unique_715d, make_unique_8387,
    make_unique_87f0, make_unique_8b28, make_unique_8f83, make_unique_8f88, make_unique_96a7, make_unique_a9e3,
    make_unique_b0df, make_unique_b56a, make_unique_bc52, make_unique_c1cc, make_unique_c301, make_unique_c673,
    make_unique_caee_fn_ref, make_unique_cc1e, make_unique_cfcc_member_ref, make_unique_d9a1, make_unique_e005,
    make_unique_e03c, make_unique_e5a3, make_unique_ede1, make_unique_f30c, make_unique_f550,
    unique_ptr_FuzzTestFuzzer,
};
use crate::test_::unittests::copies::lib::__utility::pair::pair_fn_fn;
use crate::test_::unittests::copies::lib::__vector::vector::vector_CopyableAny;
use crate::test_::unittests::copies::lib::deque::{
    __deque_iterator_FuzzTest_8b07, deque_FuzzTest, op_eq___deque_iterator_FuzzTest_8b07_ref,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_ff192;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_string_9344;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_2074;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_470e3, raw_hash_set_e872, raw_hash_set_e872_iterator,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_14c1, GoogleTestFixtureAdapter_4459, GoogleTestFixtureAdapter_ModuleGraphTest_a649,
    GoogleTestFixtureAdapter_TestWithContext_c75b, GoogleTestFixtureAdapter_TestWithPlatform_a22b,
    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain_38bd, Domain_5b9d, Domain_7d8e, Domain_e303, Domain_e5c6, Domain_tuple_ModuleGraphSpec,
    Domain_tuple_WasmOpcode_Float32, Domain_tuple_WasmOpcode_Float32_Float32, Domain_tuple_i32,
    Domain_tuple_i32_i32_vector_u8, Domain_tuple_i32_i32_vector_u8_bool, Domain_tuple_set_i32_set_i32,
    Domain_tuple_string, Domain_tuple_string_Flags_vector_u16, Domain_tuple_string_Flags_vector_u8,
    Domain_tuple_string_string, Domain_tuple_vector_Module, Domain_tuple_vector_i32_i32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    BasicTestInfo, DefaultRegistrationBase_string, RegistrationWithDomainsBase_ModuleGraphSpec,
    RegistrationWithDomainsBase_WasmOpcode_4194, RegistrationWithDomainsBase_WasmOpcode_4d8f,
    RegistrationWithDomainsBase_WasmOpcode_749c, RegistrationWithDomainsBase_WasmOpcode_Float32,
    RegistrationWithDomainsBase_WasmOpcode_Float32_Float32, RegistrationWithDomainsBase_WasmOpcode_dd45,
    RegistrationWithDomainsBase_array_Simd128_4_dfa1, RegistrationWithDomainsBase_i32,
    RegistrationWithDomainsBase_i32_i32_vector_u8, RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
    RegistrationWithDomainsBase_set_i32_set_i32, RegistrationWithDomainsBase_string,
    RegistrationWithDomainsBase_string_Flags_vector_u16, RegistrationWithDomainsBase_string_Flags_vector_u8,
    RegistrationWithDomainsBase_string_string, RegistrationWithDomainsBase_vector_Module,
    RegistrationWithDomainsBase_vector_i32_i32, Registration_06c6, Registration_168e, Registration_181a,
    Registration_230c, Registration_236f, Registration_2ba0, Registration_3564, Registration_53ff, Registration_78b3,
    Registration_8f4b, Registration_93e9, Registration_JSONTest_member_1aff, Registration_NoFixture_fn_204e,
    Registration_NoFixture_fn_61b4, Registration_NoFixture_fn_d06d, Registration_a721, Registration_a9a6,
    Registration_c06f, Registration_f95d,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTest;

pub unsafe fn Regs() -> *mut deque_FuzzTest {
    // We use a deque because FuzzTest is not copyable/movable.
    if Regs_reg_guard.begin() {
        *Regs_reg.p() =
            rt::new_at(rt::operator_new(size_of::<deque_FuzzTest>()) as *mut deque_FuzzTest, deque_FuzzTest::new());
        Regs_reg_guard.end();
    }
    *Regs_reg.p()
}

// We use a deque because FuzzTest is not copyable/movable.
pub static Regs_reg: rt::Global<*mut deque_FuzzTest> = rt::Global::zeroed();

pub static Regs_reg_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn SetUpTearDownTestSuiteRegistry() -> *mut flat_hash_map_string_9344 {
    if SetUpTearDownTestSuiteRegistry_registry_guard.begin() {
        *SetUpTearDownTestSuiteRegistry_registry.start() = rt::new_at(
            rt::operator_new(size_of::<flat_hash_map_string_9344>()) as *mut flat_hash_map_string_9344,
            flat_hash_map_string_9344::new(),
        );
        SetUpTearDownTestSuiteRegistry_registry_guard.end();
    }
    *SetUpTearDownTestSuiteRegistry_registry.p()
}

pub static SetUpTearDownTestSuiteRegistry_registry: rt::Late<*mut flat_hash_map_string_9344> = rt::Late::zeroed();

pub static SetUpTearDownTestSuiteRegistry_registry_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetSetUpTearDownTestSuiteFunctions(suite_name: string_view) -> pair_fn_fn {
    let it: raw_hash_set_e872_iterator = {
        rt::temp!(t_1, string);
        raw_hash_set_e872::find_string(&raw mut (*SetUpTearDownTestSuiteRegistry()).base.base, {
            string::ctor_string_view_0(t_1.p(), suite_name, rt::zeroed!(allocator_i8));
            t_1.live()
        })
    };
    if container_internal_op_ne_iterator_ref_iterator_ref_470e3(
        &raw const it,
        &raw_hash_set_e872::end(&raw mut (*SetUpTearDownTestSuiteRegistry()).base.base),
    ) {
        return (*raw_hash_set_e872_iterator::op_arrow(&raw const it)).second;
    }
    pair_fn_fn::new_mutrtcvoid_mutrtcvoid_0(
        &mut std::ptr::null_mut::<rt::c_void>(),
        &mut std::ptr::null_mut::<rt::c_void>(),
    )
}

pub unsafe fn ForEachTest(func: absl_FunctionRef_fn_ff192) {
    let range_1: *mut deque_FuzzTest = Regs();
    let mut begin_1 = deque_FuzzTest::begin(range_1);
    let end_1 = deque_FuzzTest::end(range_1);
    while !op_eq___deque_iterator_FuzzTest_8b07_ref(begin_1, end_1) {
        let t: *mut FuzzTest = begin_1.op_deref();
        func.call(t);
        __deque_iterator_FuzzTest_8b07::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn RegisterImpl(test_info: *mut BasicTestInfo, factory: *mut absl_AnyInvocable_fn_ec2af) {
    deque_FuzzTest::emplace_back_BasicTestInfo_AnyInvocable_fn(Regs(), test_info, factory);
}

pub unsafe fn RegisterSetUpTearDownTestSuiteFunctions(
    suite_name: string_view,
    mut set_up_test_suite: Option<unsafe fn()>,
    mut tear_down_test_suite: Option<unsafe fn()>,
) {
    {
        rt::temp!(t_1, string);
        raw_hash_map_2074::try_emplace_string_0_fn_ref_fn_ref_0(
            SetUpTearDownTestSuiteRegistry() as *mut raw_hash_map_2074,
            {
                string::ctor_string_view_0(t_1.p(), suite_name, rt::zeroed!(allocator_i8));
                t_1.live()
            },
            &raw mut set_up_test_suite,
            &raw mut tear_down_test_suite,
        )
    };
}

pub unsafe fn GetSetUpTestSuite(suite_name: string_view) -> Option<unsafe fn()> {
    GetSetUpTearDownTestSuiteFunctions(suite_name).first
}

pub unsafe fn GetTearDownTestSuite(suite_name: string_view) -> Option<unsafe fn()> {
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
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_4459::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_4459::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_6d21(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_e829(this: *mut Self, reg: *mut Registration_NoFixture_fn_61b4) -> *mut Self {
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_bd2d(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_b818(this: *mut Self, reg: *mut Registration_NoFixture_fn_204e) -> *mut Self {
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_TestWithContext_c75b::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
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
            string::to_string_view(&raw const (*reg).test_info_.suite_name),
            Some(GoogleTestFixtureAdapter_14c1::SetUpTestSuite),
            Some(GoogleTestFixtureAdapter_14c1::TearDownTestSuite),
        );
        let mut test_info = rt::room!(BasicTestInfo);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_4de5b(&raw mut test_info, &raw const (*reg).test_info_);
        let _test_info = rt::guard(&raw mut test_info);
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, absl_AnyInvocable_fn_ec2af);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut test_info);
            RegisterImpl(t_1.live(), {
                Self::GetFuzzTestFuzzerFactory_f6ae(t_2.p(), reg);
                t_2.live()
            });
        }
        this
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_9c4a(
        ret: *mut absl_AnyInvocable_fn_ec2af,
        reg: *mut Registration_NoFixture_fn_d06d,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            DefaultRegistrationBase_string::GetDomains(
                &raw mut (*v_2).domain,
                *(reg as *const DefaultRegistrationBase_string),
            );
            Registration_NoFixture_fn_d06d::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_NoFixture_fn_d06d::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_dd474(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_81c0(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_78b3) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_i32_i32_vector_u8::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_i32_i32_vector_u8::GetDomains(
                    reg as *const RegistrationWithDomainsBase_i32_i32_vector_u8,
                ),
            );
            Registration_78b3::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_78b3::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_f2e22(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_0d37(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_f95d) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_i32::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_i32::GetDomains(reg as *const RegistrationWithDomainsBase_i32),
            );
            Registration_f95d::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_f95d::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_c38e5(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_6b27(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_8f4b) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_7d8e::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_array_Simd128_4_dfa1::GetDomains(
                    reg as *const RegistrationWithDomainsBase_array_Simd128_4_dfa1,
                ),
            );
            Registration_8f4b::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_8f4b::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_f3817(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_6d21(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_a9a6) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_set_i32_set_i32::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_set_i32_set_i32::GetDomains(
                    reg as *const RegistrationWithDomainsBase_set_i32_set_i32,
                ),
            );
            Registration_a9a6::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_a9a6::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_c585f(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_cf0d(
        ret: *mut absl_AnyInvocable_fn_ec2af,
        reg: *mut Registration_NoFixture_fn_61b4,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_string_string::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_string_string::GetDomains(
                    reg as *const RegistrationWithDomainsBase_string_string,
                ),
            );
            Registration_NoFixture_fn_61b4::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_NoFixture_fn_61b4::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_70436(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_3218(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_181a) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_string_Flags_vector_u8::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_string_Flags_vector_u8::GetDomains(
                    reg as *const RegistrationWithDomainsBase_string_Flags_vector_u8,
                ),
            );
            Registration_181a::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_181a::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_b155c(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_4c18(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_a721) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_string_Flags_vector_u16::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_string_Flags_vector_u16::GetDomains(
                    reg as *const RegistrationWithDomainsBase_string_Flags_vector_u16,
                ),
            );
            Registration_a721::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_a721::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_74ba9(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_bd2d(
        ret: *mut absl_AnyInvocable_fn_ec2af,
        reg: *mut Registration_JSONTest_member_1aff,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_string::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_string::GetDomains(reg as *const RegistrationWithDomainsBase_string),
            );
            Registration_JSONTest_member_1aff::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_JSONTest_member_1aff::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_fea71(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_ff78(
        ret: *mut absl_AnyInvocable_fn_ec2af,
        reg: *mut Registration_NoFixture_fn_204e,
    ) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_vector_i32_i32::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_vector_i32_i32::GetDomains(
                    reg as *const RegistrationWithDomainsBase_vector_i32_i32,
                ),
            );
            Registration_NoFixture_fn_204e::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_NoFixture_fn_204e::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_67864(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_fcce(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_53ff) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_vector_Module::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_vector_Module::GetDomains(
                    reg as *const RegistrationWithDomainsBase_vector_Module,
                ),
            );
            Registration_53ff::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_53ff::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_b3fe8(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_861e(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_168e) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_ModuleGraphSpec::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_ModuleGraphSpec::GetDomains(
                    reg as *const RegistrationWithDomainsBase_ModuleGraphSpec,
                ),
            );
            Registration_168e::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_168e::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_f9cfb(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_8eb7(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_2ba0) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_5b9d::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_749c::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_749c,
                ),
            );
            Registration_2ba0::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_2ba0::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_ecf0c(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_94d6(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_3564) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_e5c6::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_4d8f::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_4d8f,
                ),
            );
            Registration_3564::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_3564::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_97e7f(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_8708(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_06c6) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_i32_i32_vector_u8_bool::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_i32_i32_vector_u8_bool::GetDomains(
                    reg as *const RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
                ),
            );
            Registration_06c6::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_06c6::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_d0200(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_713d(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_230c) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_e303::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_dd45::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_dd45,
                ),
            );
            Registration_230c::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_230c::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_97a0b(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_e9cb(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_93e9) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_WasmOpcode_Float32_Float32::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
                ),
            );
            Registration_93e9::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_93e9::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_f87f1(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_e919(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_236f) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_tuple_WasmOpcode_Float32::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_Float32::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_Float32,
                ),
            );
            Registration_236f::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_236f::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_837d4(t_1.live())
        };
    }

    #[inline]
    pub unsafe fn GetFuzzTestFuzzerFactory_f6ae(ret: *mut absl_AnyInvocable_fn_ec2af, reg: *mut Registration_c06f) {
        *ret = {
            rt::temp!(t_1, RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda);
            let v_2 = t_1.p();
            (*v_2).target_function = (*reg).target_function_;
            Domain_38bd::ctor(
                &raw mut (*v_2).domain,
                RegistrationWithDomainsBase_WasmOpcode_4194::GetDomains(
                    reg as *const RegistrationWithDomainsBase_WasmOpcode_4194,
                ),
            );
            Registration_c06f::seeds(&raw mut (*v_2).seeds, reg);
            (*v_2).seed_provider = Registration_c06f::seed_provider(reg);
            absl_AnyInvocable_fn_ec2af::absl_new_Lambda_void_Lambda_ref_196_a721c(t_1.live())
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda {
    pub target_function: Option<unsafe fn(*const string, *const string)>,
    pub domain: Domain_tuple_string_string,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda {
    pub target_function: Option<unsafe fn(*mut vector_i32, i32)>,
    pub domain: Domain_tuple_vector_i32_i32,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda {
    pub target_function: Option<unsafe fn(*mut string)>,
    pub domain: Domain_tuple_string,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_38bd,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_i32_i32_vector_u8,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_5b9d,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_7d8e,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_WasmOpcode_Float32_Float32,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_string,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_e303,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_vector_Module,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_ModuleGraphSpec,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_i32,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_string_Flags_vector_u8,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_i32_i32_vector_u8_bool,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_set_i32_set_i32,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_e5c6,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_WasmOpcode_Float32,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda {
    pub target_function: rt::MemberFn,
    pub domain: Domain_tuple_string_Flags_vector_u16,
    pub seeds: vector_CopyableAny,
    pub seed_provider: *mut rt::c_void,
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda::dtor(this)
    }
}

impl rt::Destroy for RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda) {
        RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda::dtor(this)
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_string_string::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_31fd(
                test,
                &mut rt::scoped(make_unique_caee_fn_ref(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_string_string::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_string::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_8b28(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_string::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_vector_i32_i32::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_e005(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_vector_i32_i32::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_string::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_a9e3(
                test,
                &mut rt::scoped(make_unique_cfcc_member_ref(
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
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_string::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_ModuleGraphSpec::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_e5a3(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_ModuleGraphSpec::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_string_Flags_vector_u8::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_bc52(
                test,
                &mut rt::scoped(make_unique_715d(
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
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_string_Flags_vector_u8::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_string_Flags_vector_u16::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_cc1e(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_string_Flags_vector_u16::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_set_i32_set_i32::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_b56a(
                test,
                &mut rt::scoped(make_unique_68d5(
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
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_set_i32_set_i32::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_i32::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_87f0(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_i32::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_WasmOpcode_Float32::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_b0df(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_WasmOpcode_Float32::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_WasmOpcode_Float32_Float32::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_8f88(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_WasmOpcode_Float32_Float32::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_7d8e::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_6b05(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_7d8e::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_e303::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_5d97(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_e303::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_5b9d::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_60c8_FuzzTest_ref(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_5b9d::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_e5c6::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_15e6_FuzzTest_ref(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_e5c6::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_38bd::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_23b4(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_38bd::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_vector_Module::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_5421(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_vector_Module::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_i32_i32_vector_u8::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_e03c(
                test,
                &mut rt::scoped(make_unique_8387(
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
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_i32_i32_vector_u8::dtor(&raw mut (*this).domain);
    }
}

impl RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).target_function = (*p1).target_function;
        Domain_tuple_i32_i32_vector_u8_bool::ctor(&raw mut (*this).domain, &raw const (*p1).domain);
        (*this).seeds = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds);
        (*this).seed_provider = (*p1).seed_provider;
    }

    #[inline]
    pub unsafe fn call(this: *const Self, test: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        unique_ptr_FuzzTestFuzzer::new_629a(
            &mut rt::scoped(make_unique_532f(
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds);
        Domain_tuple_i32_i32_vector_u8_bool::dtor(&raw mut (*this).domain);
    }
}
