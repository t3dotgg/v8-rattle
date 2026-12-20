// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-variables-unittest.cc

use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrRunVariablesTestContextLoadVariablesTest, UniquePtrRunVariablesTestContextStoreVariablesTest,
    UniquePtrRunVariablesTestSelfReferenceVariableTest, UniquePtrRunVariablesTestStackLoadVariablesTest,
    UniquePtrRunVariablesTestStackStoreVariablesTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::src::api::api::Utils;
use crate::src::base::strings::sn_print_f;
use crate::src::execution::isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects::Object;
use crate::src::utils::utils::print_f;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn compile_run(isolate: *mut Isolate, source: *const i8) -> Local<Value> {
    let context = Isolate::get_current_context(isolate);
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCase {
    pub code: basic_string_view<i8, CharTraitsI8>,
    pub expected_truthy: basic_string_view<i8, CharTraitsI8>,
    pub expected_falsy: basic_string_view<i8, CharTraitsI8>,
}

pub static THROWS: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"throws".as_ptr(),
        __size: 6,
        _of: std::marker::PhantomData,
    });

pub static LOAD_TESTS: rt::Const<array<TestCase, 11>> = rt::Const::new(array::<TestCase, 11> {
    __elems: [
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"var x = a; r = x".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"123".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"0".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"var x = (r = x)".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"undefined".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"undefined".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"var x = (a?1:2); r = x".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"1".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"2".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"const x = a; r = x".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"123".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"0".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"const x = (a?3:4); r = x".as_ptr(),
                __size: 24,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"3".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"4".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"'use strict'; const x = a; r = x".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"123".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"0".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"'use strict'; const x = (r = x)".as_ptr(),
                __size: 31,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"throws".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"throws".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"'use strict'; const x = (a?5:6); r = x".as_ptr(),
                __size: 38,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"5".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"6".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"'use strict'; let x = a; r = x".as_ptr(),
                __size: 30,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"123".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"0".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"'use strict'; let x = (r = x)".as_ptr(),
                __size: 29,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"throws".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"throws".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"'use strict'; let x = (a?7:8); r = x".as_ptr(),
                __size: 36,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"7".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"8".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
    ],
});

pub static STORE_TESTS: rt::Const<array<TestCase, 6>> = rt::Const::new(array::<TestCase, 6> {
    __elems: [
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"var x = 1; x = a; r = x".as_ptr(),
                __size: 23,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"123".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"0".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"var x = (a?(x=4,2):3); r = x".as_ptr(),
                __size: 28,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"2".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"3".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"var x = (a?4:5); x = a; r = x".as_ptr(),
                __size: 29,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"123".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"0".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"'use strict'; let x = 1; x = a; r = x".as_ptr(),
                __size: 37,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"123".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"0".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"'use strict'; let x = (a?(x=4,2):3); r = x".as_ptr(),
                __size: 42,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"throws".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"3".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
        TestCase {
            code: basic_string_view::<i8, CharTraitsI8> {
                __data: c"'use strict'; let x = (a?4:5); x = a; r = x".as_ptr(),
                __size: 43,
                _of: std::marker::PhantomData,
            },
            expected_truthy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"123".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            },
            expected_falsy: basic_string_view::<i8, CharTraitsI8> {
                __data: c"0".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            },
        },
    ],
});

pub unsafe fn run_variable_tests(
    isolate: *mut isolate::Isolate,
    source_format: basic_string_view<i8, CharTraitsI8>,
    test_cases: span<TestCase, *const TestCase>,
) {
    for i in 0..test_cases.size() {
        let test_case = test_cases.index(i);
        rt::local!(buffer, array<i8, 512>);
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 512>, 512>(buffer),
            source_format.data(),
            rt::va!((*test_case).code.data()),
        );
        print_f(c"#%zu: %s\n".as_ptr(), rt::va!(i, array::<i8, 512>::data(buffer)));
        rt::local!(tester = FunctionTester::construct(isolate, array::<i8, 512>::data(buffer), 0));
        // Check function with non-falsey parameter.
        if !eq((*test_case).expected_truthy, *THROWS.p()) {
            let expected_result = Utils::open_direct_handle_data(Local::<Value>::deref(&compile_run(
                isolate as *mut Isolate,
                (*test_case).expected_truthy.data(),
            )) as *const Data);
            FunctionTester::check_call_with_a_and_b(
                tester,
                expected_result,
                DirectHandle::<Object>::from_handle(FunctionTester::new_number(tester, 123.0)),
                DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(tester, c"result".as_ptr())),
            );
        } else {
            FunctionTester::check_throws_with_b(
                tester,
                DirectHandle::<Object>::from_handle(FunctionTester::new_number(tester, 123.0)),
                DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(tester, c"result".as_ptr())),
            );
        }
        // Check function with falsey parameter.
        if !eq((*test_case).expected_falsy, *THROWS.p()) {
            let expected_result = Utils::open_direct_handle_data(Local::<Value>::deref(&compile_run(
                isolate as *mut Isolate,
                (*test_case).expected_falsy.data(),
            )) as *const Data);
            FunctionTester::check_call_with_a_and_b(
                tester,
                expected_result,
                DirectHandle::<Object>::from_handle(FunctionTester::new_number(tester, 0.0)),
                DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(tester, c"result".as_ptr())),
            );
        } else {
            FunctionTester::check_throws_with_b(
                tester,
                DirectHandle::<Object>::from_handle(FunctionTester::new_number(tester, 0.0)),
                DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(tester, c"result".as_ptr())),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestStackLoadVariablesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunVariablesTestStackLoadVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_variable_tests(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), *TEST_BODY_SOURCE.p(), span::<TestCase, *const TestCase>::from_array_arr::<11>(LOAD_TESTS.p()));
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunVariablesTestStackLoadVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackLoadVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrRunVariablesTestStackLoadVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunVariablesTestStackLoadVariablesTest>>(TestFactoryImplVtable::<RunVariablesTestStackLoadVariablesTest>::new_run_variables_test_stack_load_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_SOURCE: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"(function(a,r) { %s; return r; })".as_ptr(),
        __size: 33,
        _of: std::marker::PhantomData,
    });

impl RunVariablesTestStackLoadVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_VARIABLES_TEST_STACK_LOAD_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestStackLoadVariablesTestVtable {
    pub destroy: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest),
    pub delete: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest),
    pub set_up: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest),
    pub tear_down: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest),
    pub test_body: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest),
    pub setup: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_VARIABLES_TEST_STACK_LOAD_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTestStackLoadVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunVariablesTestStackLoadVariablesTestVtable {
        destroy: RunVariablesTestStackLoadVariablesTest::destroy,
        delete: |p0| unsafe {
            RunVariablesTestStackLoadVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunVariablesTestStackLoadVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestContextLoadVariablesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunVariablesTestContextLoadVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_variable_tests(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), *RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_BODY_SOURCE.p(), span::<TestCase, *const TestCase>::from_array_arr::<11>(LOAD_TESTS.p()));
    }
}

pub static RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_context_load_variables_test_test_info() {
    *RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunVariablesTestContextLoadVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContextLoadVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                102,
            ),
            UniquePtrRunVariablesTestContextLoadVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunVariablesTestContextLoadVariablesTest>>(TestFactoryImplVtable::<RunVariablesTestContextLoadVariablesTest>::new_run_variables_test_context_load_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_BODY_SOURCE: rt::Const<
    basic_string_view<i8, CharTraitsI8>,
> = rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
    __data: c"(function(a,r) { %s; function f() {x} return r; })".as_ptr(),
    __size: 50,
    _of: std::marker::PhantomData,
});

impl RunVariablesTestContextLoadVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestContextLoadVariablesTestVtable {
    pub destroy: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest),
    pub delete: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest),
    pub set_up: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest),
    pub tear_down: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest),
    pub test_body: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest),
    pub setup: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTestContextLoadVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunVariablesTestContextLoadVariablesTestVtable {
        destroy: RunVariablesTestContextLoadVariablesTest::destroy,
        delete: |p0| unsafe {
            RunVariablesTestContextLoadVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunVariablesTestContextLoadVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestStackStoreVariablesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunVariablesTestStackStoreVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_variable_tests(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), *RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_BODY_SOURCE.p(), span::<TestCase, *const TestCase>::from_array_arr::<6>(STORE_TESTS.p()));
    }
}

pub static RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_stack_store_variables_test_test_info() {
    *RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunVariablesTestStackStoreVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackStoreVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                108,
            ),
            UniquePtrRunVariablesTestStackStoreVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunVariablesTestStackStoreVariablesTest>>(TestFactoryImplVtable::<RunVariablesTestStackStoreVariablesTest>::new_run_variables_test_stack_store_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_BODY_SOURCE: rt::Const<
    basic_string_view<i8, CharTraitsI8>,
> = rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
    __data: c"(function(a,r) { %s; return r; })".as_ptr(),
    __size: 33,
    _of: std::marker::PhantomData,
});

impl RunVariablesTestStackStoreVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestStackStoreVariablesTestVtable {
    pub destroy: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest),
    pub delete: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest),
    pub set_up: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest),
    pub tear_down: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest),
    pub test_body: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest),
    pub setup: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTestStackStoreVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunVariablesTestStackStoreVariablesTestVtable {
        destroy: RunVariablesTestStackStoreVariablesTest::destroy,
        delete: |p0| unsafe {
            RunVariablesTestStackStoreVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunVariablesTestStackStoreVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestContextStoreVariablesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunVariablesTestContextStoreVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_variable_tests(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), *RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_BODY_SOURCE.p(), span::<TestCase, *const TestCase>::from_array_arr::<6>(STORE_TESTS.p()));
    }
}

pub static RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_context_store_variables_test_test_info() {
    *RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunVariablesTestContextStoreVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContextStoreVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrRunVariablesTestContextStoreVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunVariablesTestContextStoreVariablesTest>>(TestFactoryImplVtable::<RunVariablesTestContextStoreVariablesTest>::new_run_variables_test_context_store_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_BODY_SOURCE: rt::Const<
    basic_string_view<i8, CharTraitsI8>,
> = rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
    __data: c"(function(a,r) { %s; function f() {x} return r; })".as_ptr(),
    __size: 50,
    _of: std::marker::PhantomData,
});

impl RunVariablesTestContextStoreVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestContextStoreVariablesTestVtable {
    pub destroy: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest),
    pub delete: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest),
    pub set_up: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest),
    pub tear_down: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest),
    pub test_body: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest),
    pub setup: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTestContextStoreVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunVariablesTestContextStoreVariablesTestVtable {
        destroy: RunVariablesTestContextStoreVariablesTest::destroy,
        delete: |p0| unsafe {
            RunVariablesTestContextStoreVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunVariablesTestContextStoreVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestSelfReferenceVariableTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunVariablesTestSelfReferenceVariableTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function self() { return self; })".as_ptr(), 0));
        FunctionTester::check_call(t, DirectHandle::<Object>::from_handle_js_function((*t).function));
        compile_run(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            c"var self = 'not a function'".as_ptr(),
        );
        FunctionTester::check_call(t, DirectHandle::<Object>::from_handle_js_function((*t).function));
    }
}

pub static RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_self_reference_variable_test_test_info() {
    *RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunVariablesTestSelfReferenceVariableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelfReferenceVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                119,
            ),
            UniquePtrRunVariablesTestSelfReferenceVariableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunVariablesTestSelfReferenceVariableTest>>(TestFactoryImplVtable::<RunVariablesTestSelfReferenceVariableTest>::new_run_variables_test_self_reference_variable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunVariablesTestSelfReferenceVariableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestSelfReferenceVariableTestVtable {
    pub destroy: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest),
    pub delete: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest),
    pub set_up: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest),
    pub tear_down: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest),
    pub test_body: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest),
    pub setup: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTestSelfReferenceVariableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunVariablesTestSelfReferenceVariableTestVtable {
        destroy: RunVariablesTestSelfReferenceVariableTest::destroy,
        delete: |p0| unsafe {
            RunVariablesTestSelfReferenceVariableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunVariablesTestSelfReferenceVariableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
