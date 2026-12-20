// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/module-request-unittest.cc

use crate::include::v8_callbacks::module_import_phase;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::common::globals::allocation_type;
use crate::src::handles::handles::{DirectHandle_FixedArray, DirectHandle_String_, HandleScope};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::source_text_module::ModuleRequest;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_be80, unique_ptr_1345};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::test_utils::internal_TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequestTest_LargePosition_Test {
    pub base: internal_TestWithIsolate,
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
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ModuleRequestTest_LargePosition_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope =
            rt::scoped(HandleScope::new(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)));
        let specifier = FactoryBase_Factory::NewStringFromAsciiChecked(
            internal_TestWithIsolate::factory(this as *const internal_TestWithIsolate) as *mut FactoryBase_Factory,
            c"foo.js".as_ptr(),
            allocation_type::kYoung,
        );
        let import_attributes = FactoryBase_Factory::empty_fixed_array(internal_TestWithIsolate::factory(
            this as *const internal_TestWithIsolate,
        ) as *mut FactoryBase_Factory);
        // 270MB is 283115520.
        // 283115520 << 2 = 1132462080.
        // kSmiMaxValue is 1073741823.
        let large_position: i32 = 283115520;
        let request = ModuleRequest::New_Isolate(
            internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
            DirectHandle_String_::new_String_(specifier),
            module_import_phase::kEvaluation,
            DirectHandle_FixedArray::new_FixedArray(import_attributes),
            large_position,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"request->position()".as_ptr(),
                c"static_cast<unsigned>(large_position)".as_ptr(),
                &ModuleRequest::position(request.op_arrow().op_arrow()),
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
        string::ctor_0(t_1.p(), c"ModuleRequestTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/module-request-unittest.cc".as_ptr(),
                15,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/module-request-unittest.cc".as_ptr(),
                15,
            ),
            unique_ptr_1345::release({
                *t_4.p() = make_unique_be80();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleRequestTest_LargePosition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
