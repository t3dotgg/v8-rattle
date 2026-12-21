// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/module-request-unittest.cc

use std::ptr;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::lib::memory::{UniquePtrModuleRequestTestLargePositionTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::common::globals::AllocationType;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::objects::source_text_module::ModuleRequest;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequestTestLargePositionTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ModuleRequestTestLargePositionTest, base: InternalTestWithIsolate);

impl ModuleRequestTestLargePositionTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let specifier = self.factory().new_string_from_ascii_checked(c"foo.js".p(), AllocationType::Young);
        let import_attributes = self.factory().empty_fixed_array();
        // 270MB is 283115520.
        // 283115520 << 2 = 1132462080.
        // SMI_MAX_VALUE is 1073741823.
        let large_position: i32 = 283115520;
        let request = ModuleRequest::make_isolate(
            self.isolate(),
            DirectHandle::from_handle(specifier),
            ModuleImportPhase::Evaluation,
            DirectHandle::from_handle(import_attributes),
            large_position,
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"request->position()".p(), c"static_cast<unsigned>(large_position)".p(), Ptr::to(&mut request.position()), Ptr::to(&mut (large_position as u32))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/objects/module-request-unittest.cc".p(),
                    29,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ModuleRequestTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LargePosition".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/module-request-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    15,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/module-request-unittest.cc".p(),
                15,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/module-request-unittest.cc".p(),
                15,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrModuleRequestTestLargePositionTest>(
                    TestFactoryImpl::<ModuleRequestTestLargePositionTest>::new_module_request_test_large_position_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ModuleRequestTestLargePositionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MODULE_REQUEST_TEST_LARGE_POSITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequestTestLargePositionTestVtable {
    pub destroy: unsafe fn(*mut ModuleRequestTestLargePositionTest),
    pub delete: unsafe fn(*mut ModuleRequestTestLargePositionTest),
    pub set_up: unsafe fn(*mut ModuleRequestTestLargePositionTest),
    pub tear_down: unsafe fn(*mut ModuleRequestTestLargePositionTest),
    pub test_body: unsafe fn(*mut ModuleRequestTestLargePositionTest),
    pub setup: unsafe fn(*mut ModuleRequestTestLargePositionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_REQUEST_TEST_LARGE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<ModuleRequestTestLargePositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ModuleRequestTestLargePositionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
