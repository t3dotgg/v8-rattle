// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/string-builder-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrStringBuilderDontLeakTest, UniquePtrStringBuilderSimpleTest, UniquePtrStringBuilderSuperLongStringsTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::wasm::string_builder::{StringBuilder, shl, shl_i32};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_3, expect_streq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::FormatForComparisonPtr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilderSimpleTest {
    pub base: Test,
}

rt::derives!(StringBuilderSimpleTest, base: Test);

impl StringBuilderSimpleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(sb = StringBuilder::construct());
        shl(shl_i32(shl(shl(sb, c"foo".p()), c"bar".p()), -42), c"\n".p());
        expect_streq_2!(
            rt::scoped(string::with_value_and_n(sb.start(), sb.length(), rt::zeroed!(allocator<i8>))).0.c_str(),
            c"foobar-42\n".p(),
            c"std::string(sb.start(), sb.length()).c_str()",
            c"\"foobar-42\\n\"",
            c"../../test/unittests/wasm/string-builder-unittest.cc",
            16
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringBuilder".p(), rt::zeroed!(allocator<i8>))).0),
            c"Simple".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/string-builder-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    12,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/string-builder-unittest.cc".p(),
                12,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/string-builder-unittest.cc".p(),
                12,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringBuilderSimpleTest>(TestFactoryImpl::<
                    StringBuilderSimpleTest,
                >::new_string_builder_simple_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringBuilderSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STRING_BUILDER_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: StringBuilderSimpleTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilderDontLeakTest {
    pub base: Test,
}

rt::derives!(StringBuilderDontLeakTest, base: Test);

impl StringBuilderDontLeakTest {
    pub unsafe fn test_body(&self) {
        // Should be bigger than StringBuilder::STACK_SIZE = 256.
        let more_than_stack_buffer_size: usize = 300;
        rt::object!(sb = StringBuilder::construct());
        let on_stack = sb.start();
        sb.allocate(more_than_stack_buffer_size);
        let on_heap = sb.start();
        // If this fails, then kMoreThanStackBufferSize was too small.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_3::<FormatForComparisonPtr<Ptr<i8>>>(c"on_stack".p(), c"on_heap".p(), on_stack.p(), on_heap.p()));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/wasm/string-builder-unittest.cc".p(),
                            27,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        // Still don't leak on further growth.
        sb.allocate(300 * 4);
    }
}

pub static STRING_BUILDER_DONT_LEAK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_string_builder_dont_leak_test_test_info() {
    *STRING_BUILDER_DONT_LEAK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringBuilder".p(), rt::zeroed!(allocator<i8>))).0),
            c"DontLeak".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/string-builder-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    19,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/string-builder-unittest.cc".p(),
                19,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/string-builder-unittest.cc".p(),
                19,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringBuilderDontLeakTest>(
                    TestFactoryImpl::<StringBuilderDontLeakTest>::new_string_builder_dont_leak_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringBuilderDontLeakTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STRING_BUILDER_DONT_LEAK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: StringBuilderDontLeakTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilderSuperLongStringsTest {
    pub base: Test,
}

rt::derives!(StringBuilderSuperLongStringsTest, base: Test);

impl StringBuilderSuperLongStringsTest {
    pub unsafe fn test_body(&self) {
        // Should be bigger than StringBuilder::CHUNK_SIZE = 1024 * 1024.
        let more_than_chunk_size: usize = 2 * 1024 * 1024;
        rt::object!(sb = StringBuilder::construct());
        let s = sb.allocate(more_than_chunk_size);
        for i in 0..more_than_chunk_size {
            *s.add(i).m() = b'a' as i8;
        }
    }
}

pub static STRING_BUILDER_SUPER_LONG_STRINGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_string_builder_super_long_strings_test_test_info() {
    *STRING_BUILDER_SUPER_LONG_STRINGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringBuilder".p(), rt::zeroed!(allocator<i8>))).0),
            c"SuperLongStrings".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/string-builder-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    32,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/string-builder-unittest.cc".p(),
                32,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/string-builder-unittest.cc".p(),
                32,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringBuilderSuperLongStringsTest>(
                    TestFactoryImpl::<StringBuilderSuperLongStringsTest>::new_string_builder_super_long_strings_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringBuilderSuperLongStringsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STRING_BUILDER_SUPER_LONG_STRINGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: StringBuilderSuperLongStringsTestVtable {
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
