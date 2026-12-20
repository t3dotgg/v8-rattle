// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-unwinding-info-unittest.cc

use crate::lib::memory::{UniquePtrRunUnwindingInfoTestRunUnwindingInfoTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, FlagValue, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_platform_with_default_platform_mixin;
use crate::test_::unittests::test_utils::{IsolateWithContextWrapper, WithDefaultPlatformMixinVtable};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunUnwindingInfoTestRunUnwindingInfoTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl RunUnwindingInfoTestRunUnwindingInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(save_flags = SaveFlags::construct());
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).perf_prof_unwinding_info, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).jit_fuzzing, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_recompilation, false);
        FlagList::enforce_flag_implications();
        rt::object!(isolate_wrapper = IsolateWithContextWrapper::construct());
        let i_isolate = IsolateWithContextWrapper::isolate(isolate_wrapper);
        rt::local!(
            tester = FunctionTester::construct(
                i_isolate,
                c"(function (x) {\n  function f(x) { return x*x; }\n  return x > 0 ? x+1 : f(x);\n})".as_ptr(),
                0
            )
        );
        for _ in 0..500i32 {
            FunctionTester::call_with_arg1_2::<Handle<Object>, Object>(
                tester,
                FunctionTester::new_number(tester, -1.0),
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Code::has_unwinding_info(
                        JSFunction::code(
                            (*tester).function.arrow().arrow(),
                            IsolateForSandbox::new::<Isolate>(i_isolate)
                        )
                        .arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tester.function->code(i_isolate)->has_unwinding_info()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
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
        rt::temp!(t_4, UniquePtrRunUnwindingInfoTestRunUnwindingInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunUnwindingInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunUnwindingInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-unwinding-info-unittest.cc".as_ptr(),
                23,
            ),
            UniquePtrRunUnwindingInfoTestRunUnwindingInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunUnwindingInfoTestRunUnwindingInfoTest>>(TestFactoryImplVtable::<RunUnwindingInfoTestRunUnwindingInfoTest>::new_run_unwinding_info_test_run_unwinding_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunUnwindingInfoTestRunUnwindingInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const RUN_UNWINDING_INFO_TEST_RUN_UNWINDING_INFO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunUnwindingInfoTestRunUnwindingInfoTestVtable {
    pub destroy: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest),
    pub delete: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest),
    pub set_up: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest),
    pub tear_down: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest),
    pub test_body: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest),
    pub setup: unsafe fn(*mut RunUnwindingInfoTestRunUnwindingInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_UNWINDING_INFO_TEST_RUN_UNWINDING_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunUnwindingInfoTestRunUnwindingInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunUnwindingInfoTestRunUnwindingInfoTestVtable {
        destroy: RunUnwindingInfoTestRunUnwindingInfoTest::destroy,
        delete: |p0| unsafe {
            RunUnwindingInfoTestRunUnwindingInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunUnwindingInfoTestRunUnwindingInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
