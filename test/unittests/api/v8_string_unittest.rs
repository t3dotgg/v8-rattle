// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-string-unittest.cc

use std::ptr;
use crate::include::v8_local_handle::HandleScope;
use crate::include::v8_primitive::{NewStringType, String};
use crate::lib::memory::{UniquePtrStringApiTestIsInStringTableTest, allocator, make_unique};
use crate::lib::string::string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringApiTestIsInStringTableTest {
    pub base: TestWithContext,
}

rt::derives!(StringApiTestIsInStringTableTest, base: TestWithContext);

impl StringApiTestIsInStringTableTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let foo = String::new_from_utf8_literal_with_type::<4, 4>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal,
        );
        let foo2 = String::new_from_utf8_literal_with_type::<4, 4>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal,
        );
        let bar = String::new_from_utf8_literal_with_type::<4, 4>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"bar\0")),
            NewStringType::Normal,
        );
        // Initially, neither is in the table if they were created with Normal
        // (default).
        expect_false!(
            foo.is_in_string_table(TestWithIsolate::isolate(self)),
            c"../../test/unittests/api/v8-string-unittest.cc",
            c"foo->IsInStringTable(isolate())",
            22
        );
        expect_false!(
            foo2.is_in_string_table(TestWithIsolate::isolate(self)),
            c"../../test/unittests/api/v8-string-unittest.cc",
            c"foo2->IsInStringTable(isolate())",
            23
        );
        expect_false!(
            bar.is_in_string_table(TestWithIsolate::isolate(self)),
            c"../../test/unittests/api/v8-string-unittest.cc",
            c"bar->IsInStringTable(isolate())",
            24
        );
        // Internalize 'foo'.
        let foo_internalized = foo.internalize_string(TestWithIsolate::isolate(self));
        expect_true!(
            foo_internalized.is_in_string_table(TestWithIsolate::isolate(self)),
            c"../../test/unittests/api/v8-string-unittest.cc",
            c"foo_internalized->IsInStringTable(isolate())",
            28
        );
        // Also the original string and the alternative string should now be found in
        // the table.
        expect_true!(
            foo.is_in_string_table(TestWithIsolate::isolate(self)),
            c"../../test/unittests/api/v8-string-unittest.cc",
            c"foo->IsInStringTable(isolate())",
            32
        );
        expect_true!(
            foo2.is_in_string_table(TestWithIsolate::isolate(self)),
            c"../../test/unittests/api/v8-string-unittest.cc",
            c"foo2->IsInStringTable(isolate())",
            33
        );
        expect_false!(
            bar.is_in_string_table(TestWithIsolate::isolate(self)),
            c"../../test/unittests/api/v8-string-unittest.cc",
            c"bar->IsInStringTable(isolate())",
            35
        );
        // Internalize 'bar'.
        let bar_internalized = bar.internalize_string(TestWithIsolate::isolate(self));
        expect_true!(
            bar_internalized.is_in_string_table(TestWithIsolate::isolate(self)),
            c"../../test/unittests/api/v8-string-unittest.cc",
            c"bar_internalized->IsInStringTable(isolate())",
            39
        );
        expect_true_2!(
            bar.is_in_string_table(TestWithIsolate::isolate(self)),
            c"../../test/unittests/api/v8-string-unittest.cc",
            c"bar->IsInStringTable(isolate())",
            40
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StringApiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsInStringTable".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-string-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    14,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-string-unittest.cc".p(),
                14,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-string-unittest.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStringApiTestIsInStringTableTest>(
                    TestFactoryImpl::<StringApiTestIsInStringTableTest>::new_string_api_test_is_in_string_table_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StringApiTestIsInStringTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRING_API_TEST_IS_IN_STRING_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringApiTestIsInStringTableTestVtable {
    pub destroy: unsafe fn(*mut StringApiTestIsInStringTableTest),
    pub delete: unsafe fn(*mut StringApiTestIsInStringTableTest),
    pub set_up: unsafe fn(*mut StringApiTestIsInStringTableTest),
    pub tear_down: unsafe fn(*mut StringApiTestIsInStringTableTest),
    pub test_body: unsafe fn(*mut StringApiTestIsInStringTableTest),
    pub setup: unsafe fn(*mut StringApiTestIsInStringTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_API_TEST_IS_IN_STRING_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringApiTestIsInStringTableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringApiTestIsInStringTableTestVtable {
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
