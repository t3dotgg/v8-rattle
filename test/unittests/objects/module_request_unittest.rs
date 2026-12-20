// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/module-request-unittest.cc

use crate::include::v8_callbacks::module_import_phase;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_1345};
use crate::lib::string::string;
use crate::src::common::globals::allocation_type;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::source_text_module::ModuleRequest;
use crate::src::objects::string::String_;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequestTest_LargePosition_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequestTest_LargePosition_Test_vtable {
    pub destroy: unsafe fn(*mut ModuleRequestTest_LargePosition_Test),
    pub delete: unsafe fn(*mut ModuleRequestTest_LargePosition_Test),
    pub SetUp: unsafe fn(*mut ModuleRequestTest_LargePosition_Test),
    pub TearDown: unsafe fn(*mut ModuleRequestTest_LargePosition_Test),
    pub TestBody: unsafe fn(*mut ModuleRequestTest_LargePosition_Test),
    pub Setup: unsafe fn(*mut ModuleRequestTest_LargePosition_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleRequestTest_LargePosition_Test_VTABLE: rt::Const<(
    rt::VTable<ModuleRequestTest_LargePosition_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleRequestTest_LargePosition_Test_vtable {
        destroy: ModuleRequestTest_LargePosition_Test::dtor,
        delete: |p0| unsafe {
            ModuleRequestTest_LargePosition_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ModuleRequestTest_LargePosition_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleRequestTest_LargePosition_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ModuleRequestTest_LargePosition_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        )));
        let specifier = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ) as *mut FactoryBase<Factory>,
            c"foo.js".as_ptr(),
            allocation_type::kYoung,
        );
        let import_attributes =
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::factory::<WithDefaultPlatformMixin<Test>>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            ) as *mut FactoryBase<Factory>);
        // 270MB is 283115520.
        // 283115520 << 2 = 1132462080.
        // kSmiMaxValue is 1073741823.
        let large_position: i32 = 283115520;
        let request = ModuleRequest::New_Isolate(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            DirectHandle::<String_>::internal_new_T_674_f08ef(specifier),
            module_import_phase::kEvaluation,
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(import_attributes),
            large_position,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"request->position()".as_ptr(),
                c"static_cast<unsigned>(large_position)".as_ptr(),
                &ModuleRequest::position(request.internal_op_arrow_const_e867b().op_arrow()),
                &(large_position as u32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/module-request-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static ModuleRequestTest_LargePosition_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ModuleRequestTest_LargePosition_Test_test_info_() {
    *ModuleRequestTest_LargePosition_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1345);
        string::ctor_0(t_1.p(), c"ModuleRequestTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargePosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/module-request-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/module-request-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/module-request-unittest.cc".as_ptr(),
                15,
            ),
            unique_ptr_1345::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ModuleRequestTest_LargePosition_Test>>(TestFactoryImpl::<
                        ModuleRequestTest_LargePosition_Test,
                    >::internal_new_d8176(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleRequestTest_LargePosition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
