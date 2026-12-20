// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/string-builder-unittest.cc

use crate::lib::memory::{
    UniquePtrStringBuilderDontLeakTest, UniquePtrStringBuilderSimpleTest, UniquePtrStringBuilderSuperLongStringsTest,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::wasm::string_builder::{StringBuilder, shl, shl_i32};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_str;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    cmp_helper_streq, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilderSimpleTest {
    pub base: Test,
}

impl StringBuilderSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(sb = StringBuilder::construct());
        shl(shl_i32(shl(shl(sb, c"foo".as_ptr()), c"bar".as_ptr()), -42), c"\n".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                cmp_helper_streq(
                    &raw mut gtest_ar,
                    c"std::string(sb.start(), sb.length()).c_str()".as_ptr(),
                    c"\"foobar-42\\n\"".as_ptr(),
                    <basic_string<i8>>::c_str({
                        <basic_string<i8>>::construct_with_s_and_n(
                            t.p(),
                            StringBuilder::start(sb),
                            StringBuilder::length(sb),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    }),
                    c"foobar-42\n".as_ptr(),
                );
            }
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
                        c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                        16,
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
        rt::temp!(t_4, UniquePtrStringBuilderSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringBuilder".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    12,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                12,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                12,
            ),
            UniquePtrStringBuilderSimpleTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<StringBuilderSimpleTest>>(TestFactoryImplVtable::<
                        StringBuilderSimpleTest,
                    >::new_string_builder_simple_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringBuilderSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const STRING_BUILDER_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilderSimpleTestVtable {
    pub destroy: unsafe fn(*mut StringBuilderSimpleTest),
    pub delete: unsafe fn(*mut StringBuilderSimpleTest),
    pub set_up: unsafe fn(*mut StringBuilderSimpleTest),
    pub tear_down: unsafe fn(*mut StringBuilderSimpleTest),
    pub test_body: unsafe fn(*mut StringBuilderSimpleTest),
    pub setup: unsafe fn(*mut StringBuilderSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_BUILDER_SIMPLE_TEST_VTABLE: rt::Const<(rt::VTable<StringBuilderSimpleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringBuilderSimpleTestVtable {
            destroy: StringBuilderSimpleTest::destroy,
            delete: |p0| unsafe {
                StringBuilderSimpleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringBuilderSimpleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilderDontLeakTest {
    pub base: Test,
}

impl StringBuilderDontLeakTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Should be bigger than StringBuilder::STACK_SIZE = 256.
        let more_than_stack_buffer_size: usize = 300;
        rt::object!(sb = StringBuilder::construct());
        let on_stack = StringBuilder::start(sb);
        StringBuilder::allocate(sb, more_than_stack_buffer_size);
        let on_heap = StringBuilder::start(sb);
        // If this fails, then kMoreThanStackBufferSize was too small.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_str(
                &raw mut gtest_ar,
                c"on_stack".as_ptr(),
                c"on_heap".as_ptr(),
                &raw const on_stack,
                &raw const on_heap,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Still don't leak on further growth.
        StringBuilder::allocate(sb, 300 * 4);
    }
}

pub static STRING_BUILDER_DONT_LEAK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_string_builder_dont_leak_test_test_info() {
    *STRING_BUILDER_DONT_LEAK_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrStringBuilderDontLeakTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"StringBuilder".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"DontLeak".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        19,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                    19,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                    19,
                ),
                UniquePtrStringBuilderDontLeakTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<StringBuilderDontLeakTest>>(
                        TestFactoryImplVtable::<StringBuilderDontLeakTest>::new_string_builder_dont_leak_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl StringBuilderDontLeakTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const STRING_BUILDER_DONT_LEAK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilderDontLeakTestVtable {
    pub destroy: unsafe fn(*mut StringBuilderDontLeakTest),
    pub delete: unsafe fn(*mut StringBuilderDontLeakTest),
    pub set_up: unsafe fn(*mut StringBuilderDontLeakTest),
    pub tear_down: unsafe fn(*mut StringBuilderDontLeakTest),
    pub test_body: unsafe fn(*mut StringBuilderDontLeakTest),
    pub setup: unsafe fn(*mut StringBuilderDontLeakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_BUILDER_DONT_LEAK_TEST_VTABLE: rt::Const<(rt::VTable<StringBuilderDontLeakTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringBuilderDontLeakTestVtable {
            destroy: StringBuilderDontLeakTest::destroy,
            delete: |p0| unsafe {
                StringBuilderDontLeakTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringBuilderDontLeakTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilderSuperLongStringsTest {
    pub base: Test,
}

impl StringBuilderSuperLongStringsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Should be bigger than StringBuilder::CHUNK_SIZE = 1024 * 1024.
        let more_than_chunk_size: usize = 2 * 1024 * 1024;
        rt::object!(sb = StringBuilder::construct());
        let s = StringBuilder::allocate(sb, more_than_chunk_size);
        for i in 0..more_than_chunk_size {
            *s.add(i) = b'a' as i8;
        }
    }
}

pub static STRING_BUILDER_SUPER_LONG_STRINGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_string_builder_super_long_strings_test_test_info() {
    *STRING_BUILDER_SUPER_LONG_STRINGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringBuilderSuperLongStringsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringBuilder".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SuperLongStrings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                32,
            ),
            UniquePtrStringBuilderSuperLongStringsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringBuilderSuperLongStringsTest>>(TestFactoryImplVtable::<StringBuilderSuperLongStringsTest>::new_string_builder_super_long_strings_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringBuilderSuperLongStringsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const STRING_BUILDER_SUPER_LONG_STRINGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilderSuperLongStringsTestVtable {
    pub destroy: unsafe fn(*mut StringBuilderSuperLongStringsTest),
    pub delete: unsafe fn(*mut StringBuilderSuperLongStringsTest),
    pub set_up: unsafe fn(*mut StringBuilderSuperLongStringsTest),
    pub tear_down: unsafe fn(*mut StringBuilderSuperLongStringsTest),
    pub test_body: unsafe fn(*mut StringBuilderSuperLongStringsTest),
    pub setup: unsafe fn(*mut StringBuilderSuperLongStringsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_BUILDER_SUPER_LONG_STRINGS_TEST_VTABLE: rt::Const<(
    rt::VTable<StringBuilderSuperLongStringsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBuilderSuperLongStringsTestVtable {
        destroy: StringBuilderSuperLongStringsTest::destroy,
        delete: |p0| unsafe {
            StringBuilderSuperLongStringsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringBuilderSuperLongStringsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
