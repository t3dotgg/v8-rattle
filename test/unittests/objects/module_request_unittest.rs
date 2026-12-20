// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/module-request-unittest.cc

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::lib::memory::{UniquePtrModuleRequestTestLargePositionTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::source_text_module::ModuleRequest;
use crate::src::objects::string::String;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequestTestLargePositionTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ModuleRequestTestLargePositionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        let specifier = FactoryBase::<Factory>::new_string_from_ascii_checked(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ) as *mut FactoryBase<Factory>,
            c"foo.js".as_ptr(),
            AllocationType::Young,
        );
        let import_attributes = FactoryBase::<Factory>::empty_fixed_array(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::factory(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ) as *mut FactoryBase<Factory>);
        // 270MB is 283115520.
        // 283115520 << 2 = 1132462080.
        // SMI_MAX_VALUE is 1073741823.
        let large_position: i32 = 283115520;
        let request = ModuleRequest::make::<Isolate, Factory>(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            DirectHandle::<String>::from_handle(specifier),
            ModuleImportPhase::Evaluation,
            DirectHandle::<FixedArray>::from_handle(import_attributes),
            large_position,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"request->position()".as_ptr(),
                c"static_cast<unsigned>(large_position)".as_ptr(),
                &ModuleRequest::position(request.arrow().arrow()),
                &(large_position as u32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/module-request-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrModuleRequestTestLargePositionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ModuleRequestTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargePosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/module-request-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/module-request-unittest.cc".as_ptr(),
                15,
            ),
            UniquePtrModuleRequestTestLargePositionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ModuleRequestTestLargePositionTest>>(TestFactoryImplVtable::<ModuleRequestTestLargePositionTest>::new_module_request_test_large_position_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ModuleRequestTestLargePositionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MODULE_REQUEST_TEST_LARGE_POSITION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: ModuleRequestTestLargePositionTestVtable {
        destroy: ModuleRequestTestLargePositionTest::destroy,
        delete: |p0| unsafe {
            ModuleRequestTestLargePositionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ModuleRequestTestLargePositionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
