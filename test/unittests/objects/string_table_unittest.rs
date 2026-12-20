// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/string-table-unittest.cc

use crate::lib::memory::{
    UniquePtrStringTableTestHasStringTest,
    UniquePtrStringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest,
    UniquePtrStringTableTestInternalizeLongTwoByteWithOneByteContentTest,
    UniquePtrStringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest,
    UniquePtrStringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest,
    UniquePtrStringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest,
    UniquePtrStringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest,
    UniquePtrStringTableTestInternalizeTwoByteIntegerIndexTest, UniquePtrStringTableTestInternalizeUtf8StringTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    is_internalized_string_heap_object, is_sliced_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::name::Name;
use crate::src::objects::string::{InternalizedString, SeqTwoByteString, String, ThinString};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::Tagged;
use crate::src::utils::memcopy::copy_chars_i8_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestHasStringTest {
    pub base: InternalTestWithIsolate,
}

impl StringTableTestHasStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let foo = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<4>(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            rt::literal(b"foo\0"),
            AllocationType::Young,
        ));
        let foo2 = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<4>(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            rt::literal(b"foo\0"),
            AllocationType::Young,
        ));
        let bar = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<4>(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            rt::literal(b"bar\0"),
            AllocationType::Young,
        ));
        let string_table =
            Isolate::string_table(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate));
        // Initially, neither is in the table.
        expect_false!(
            StringTable::has_string(
                string_table,
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                foo
            ),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"string_table->HasString(isolate(), foo)"
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        string_table,
                        InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                        foo2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        26,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        string_table,
                        InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                        bar
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        27,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), bar)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Internalize 'foo'.
        let foo_internalized = Factory::internalize_string_direct_handle_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            foo,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        foo_internalized.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        31,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*foo_internalized)".as_ptr(),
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
        // Now 'foo' should be in the table, but 'bar' should not.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        string_table,
                        InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                        foo
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        34,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        string_table,
                        InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                        foo2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        35,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo2)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        string_table,
                        InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                        bar
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        36,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), bar)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Check with the internalized handle itself.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        string_table,
                        InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                        foo_internalized
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        39,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo_internalized)".as_ptr(),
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
        // Internalize 'bar'.
        let bar_internalized = Factory::internalize_string_direct_handle_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            bar,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        bar_internalized.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        43,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*bar_internalized)".as_ptr(),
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
        // Both should be in the table now.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        string_table,
                        InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                        foo
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        46,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        string_table,
                        InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                        bar
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        47,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), bar)".as_ptr(),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"HasString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                17,
            ))
            .0,
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrStringTableTestHasStringTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<StringTableTestHasStringTest>,
                    UniquePtrStringTableTestHasStringTest,
                >(
                    TestFactoryImpl::<StringTableTestHasStringTest>::new_string_table_test_has_string_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTestHasStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(STRING_TABLE_TEST_HAS_STRING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestHasStringTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestHasStringTest),
    pub delete: unsafe fn(*mut StringTableTestHasStringTest),
    pub set_up: unsafe fn(*mut StringTableTestHasStringTest),
    pub tear_down: unsafe fn(*mut StringTableTestHasStringTest),
    pub test_body: unsafe fn(*mut StringTableTestHasStringTest),
    pub setup: unsafe fn(*mut StringTableTestHasStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_HAS_STRING_TEST_VTABLE: rt::Const<(rt::VTable<StringTableTestHasStringTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringTableTestHasStringTestVtable {
            destroy: StringTableTestHasStringTest::destroy,
            delete: |p0| unsafe {
                StringTableTestHasStringTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringTableTestHasStringTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeUtf8StringTest {
    pub base: InternalTestWithIsolate,
}

impl StringTableTestInternalizeUtf8StringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_internalized_strings = move |strings: *const *const i8| {
            let mut ptr = strings;
            while !(*ptr).is_null() {
                {
                    let string = *ptr;
                    let _scope = rt::scoped(HandleScope::new(InternalTestWithIsolate::isolate(
                        this as *const InternalTestWithIsolate,
                    )));
                    let a = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                        InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
                        string_view::from_s(string),
                    ));
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                                    a.deref().base
                                )),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a_2 = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                                    71,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsInternalizedString(*a)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a_2);
                            }
                        }
                    }
                    let mut b = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                        InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
                        string_view::from_s(string),
                    ));
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<Tagged<String>, Tagged<String>>(
                            &raw mut gtest_ar,
                            c"*b".as_ptr(),
                            c"*a".as_ptr(),
                            &b.deref(),
                            &a.deref(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a_2 = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                                    73,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a_2);
                            }
                        }
                    }
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(String::is_one_byte_equal_to(
                                    b.arrow().arrow().arrow(),
                                    string_view::from_s(string)
                                )),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a_2 = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                                    74,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"b->IsOneByteEqualTo(string)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a_2);
                            }
                        }
                    }
                    b = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                        InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
                        string_view::from_s(string),
                    ));
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<Tagged<String>, Tagged<String>>(
                            &raw mut gtest_ar,
                            c"*b".as_ptr(),
                            c"*a".as_ptr(),
                            &b.deref(),
                            &a.deref(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a_2 = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                                    76,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a_2);
                            }
                        }
                    }
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(String::is_one_byte_equal_to(
                                    b.arrow().arrow().arrow(),
                                    string_view::from_s(string)
                                )),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a_2 = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                                    77,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"b->IsOneByteEqualTo(string)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a_2);
                            }
                        }
                    }
                }
                ptr = ptr.add(1);
            }
        };
        check_internalized_strings(TEST_STRINGS.p() as *const *const i8);
        // Re-checking lookups of already internalized strings.
        check_internalized_strings(TEST_STRINGS.p() as *const *const i8);
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_utf8_string_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InternalizeUtf8String".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 50)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 50), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 50), UniquePtrStringTableTestInternalizeUtf8StringTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StringTableTestInternalizeUtf8StringTest>, UniquePtrStringTableTestInternalizeUtf8StringTest>(TestFactoryImpl::<StringTableTestInternalizeUtf8StringTest>::new_string_table_test_internalize_utf8_string_test())).0) as *mut TestFactoryBase)
    };
}

pub static TEST_STRINGS: rt::Const<[*const i8; 60]> = rt::Const::new([
    c"abstract".as_ptr(),
    c"boolean".as_ptr(),
    c"break".as_ptr(),
    c"byte".as_ptr(),
    c"case".as_ptr(),
    c"catch".as_ptr(),
    c"char".as_ptr(),
    c"class".as_ptr(),
    c"const".as_ptr(),
    c"continue".as_ptr(),
    c"debugger".as_ptr(),
    c"default".as_ptr(),
    c"delete".as_ptr(),
    c"do".as_ptr(),
    c"double".as_ptr(),
    c"else".as_ptr(),
    c"enum".as_ptr(),
    c"export".as_ptr(),
    c"extends".as_ptr(),
    c"false".as_ptr(),
    c"final".as_ptr(),
    c"finally".as_ptr(),
    c"float".as_ptr(),
    c"for".as_ptr(),
    c"function".as_ptr(),
    c"goto".as_ptr(),
    c"if".as_ptr(),
    c"implements".as_ptr(),
    c"import".as_ptr(),
    c"in".as_ptr(),
    c"instanceof".as_ptr(),
    c"int".as_ptr(),
    c"interface".as_ptr(),
    c"long".as_ptr(),
    c"native".as_ptr(),
    c"new".as_ptr(),
    c"null".as_ptr(),
    c"package".as_ptr(),
    c"private".as_ptr(),
    c"protected".as_ptr(),
    c"public".as_ptr(),
    c"return".as_ptr(),
    c"short".as_ptr(),
    c"static".as_ptr(),
    c"super".as_ptr(),
    c"switch".as_ptr(),
    c"synchronized".as_ptr(),
    c"this".as_ptr(),
    c"throw".as_ptr(),
    c"throws".as_ptr(),
    c"transient".as_ptr(),
    c"true".as_ptr(),
    c"try".as_ptr(),
    c"typeof".as_ptr(),
    c"var".as_ptr(),
    c"void".as_ptr(),
    c"volatile".as_ptr(),
    c"while".as_ptr(),
    c"with".as_ptr(),
    std::ptr::null::<i8>(),
]);

impl StringTableTestInternalizeUtf8StringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeUtf8StringTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest),
    pub setup: unsafe fn(*mut StringTableTestInternalizeUtf8StringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizeUtf8StringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTestInternalizeUtf8StringTestVtable {
        destroy: StringTableTestInternalizeUtf8StringTest::destroy,
        delete: |p0| unsafe {
            StringTableTestInternalizeUtf8StringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringTableTestInternalizeUtf8StringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn new_two_byte_string_from_ascii(
    isolate: *mut Isolate,
    str_: string_view,
    allocation: AllocationType,
) -> DirectHandle<SeqTwoByteString> {
    let length = str_.length() as i32;
    let result = DirectHandle::<SeqTwoByteString>::from_handle(
        FactoryBase::<Factory>::new_raw_two_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            allocation,
            AllocationHint::new(),
        )
        .to_handle_checked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    copy_chars_i8_u16(SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc), str_.data(), length as usize);
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest {
    pub base: InternalTestWithIsolate,
}

impl StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_ = DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            string_view::of(c"prehashed_young_ascii"),
            AllocationType::Young,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        str_.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        106,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->IsTwoByteRepresentation()".as_ptr(),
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
        Name::ensure_hash(str_.arrow().arrow().arrow() as *mut Name);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Name::has_hash_code(
                        str_.arrow().arrow().arrow() as *const Name
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        108,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->HasHashCode()".as_ptr(),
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
        let internalized = Factory::internalize_string_direct_handle_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            str_,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        111,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        112,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized->IsOneByteRepresentation()".as_ptr(),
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

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_YOUNG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_pre_hashed_young_two_byte_with_one_byte_content_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_YOUNG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InternalizePreHashedYoungTwoByteWithOneByteContent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 103)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 103), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 103), UniquePtrStringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest>, UniquePtrStringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest>(TestFactoryImpl::<StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest>::new_string_table_test_internalize_pre_hashed_young_two_byte_with_one_byte_content_test())).0) as *mut TestFactoryBase)
    };
}

impl StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_YOUNG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_YOUNG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTestVtable {
        destroy: StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest::destroy,
        delete: |p0| unsafe {
            StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest {
    pub base: InternalTestWithIsolate,
}

impl StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Old-generation SeqTwoByteString would be in-place internalizable if not
        // canonicalized to one-byte.
        let str_ = DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            string_view::of(c"prehashed_old_ascii"),
            AllocationType::Old,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        str_.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        120,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->IsTwoByteRepresentation()".as_ptr(),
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
        Name::ensure_hash(str_.arrow().arrow().arrow() as *mut Name);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Name::has_hash_code(
                        str_.arrow().arrow().arrow() as *const Name
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        122,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->HasHashCode()".as_ptr(),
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
        let internalized = Factory::internalize_string_direct_handle_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            str_,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        125,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        126,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized->IsOneByteRepresentation()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_thin_string_heap_object(str_.deref().base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        127,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsThinString(*str)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<InternalizedString>, Tagged<String>>(
                &raw mut gtest_ar,
                c"Cast<ThinString>(*str)->actual()".as_ptr(),
                c"*internalized".as_ptr(),
                &ThinString::actual(
                    cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(str_.deref()).arrow(),
                ),
                &internalized.deref(),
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
                        c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_OLD_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_pre_hashed_old_two_byte_with_one_byte_content_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_OLD_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InternalizePreHashedOldTwoByteWithOneByteContent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 115)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 115), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 115), UniquePtrStringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest>, UniquePtrStringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest>(TestFactoryImpl::<StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest>::new_string_table_test_internalize_pre_hashed_old_two_byte_with_one_byte_content_test())).0) as *mut TestFactoryBase)
    };
}

impl StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_OLD_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_OLD_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTestVtable {
        destroy: StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest::destroy,
        delete: |p0| unsafe {
            StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest {
    pub base: InternalTestWithIsolate,
}

impl StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_ = DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            string_view::of(c"hashed_via_has_string"),
            AllocationType::Young,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        Isolate::string_table(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)),
                        InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                        str_
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        134,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"isolate()->string_table()->HasString(isolate(), str)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        expect_true_2!(
            Name::has_hash_code(str_.arrow().arrow().arrow() as *const Name),
            c"../../test/unittests/objects/string-table-unittest.cc",
            c"str->HasHashCode()"
        );
        let internalized = Factory::internalize_string_direct_handle_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            str_,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        138,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        139,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized->IsOneByteRepresentation()".as_ptr(),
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

pub static STRING_TABLE_TEST_INTERNALIZE_HAS_STRING_HASHED_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_has_string_hashed_two_byte_with_one_byte_content_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_HAS_STRING_HASHED_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InternalizeHasStringHashedTwoByteWithOneByteContent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 131)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 131), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 131), UniquePtrStringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest>, UniquePtrStringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest>(TestFactoryImpl::<StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest>::new_string_table_test_internalize_has_string_hashed_two_byte_with_one_byte_content_test())).0) as *mut TestFactoryBase)
    };
}

impl StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(STRING_TABLE_TEST_INTERNALIZE_HAS_STRING_HASHED_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_HAS_STRING_HASHED_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTestVtable {
        destroy: StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest::destroy,
        delete: |p0| unsafe {
            StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeLongTwoByteWithOneByteContentTest {
    pub base: InternalTestWithIsolate,
}

impl StringTableTestInternalizeLongTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Strings longer than MAX_HASH_CALC_LENGTH use a trivial hash without scanning
        // content in ensure_raw_hash.
        rt::scoped!(
            string,
            long_ascii =
                string::with_n((String::MAX_HASH_CALC_LENGTH + 10) as usize, b'a' as i8, rt::zeroed!(allocator<i8>))
        );
        let str_ = DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            string::to_string_view(&raw const long_ascii),
            AllocationType::Old,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        str_.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        148,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        let internalized = Factory::internalize_string_direct_handle_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            str_,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        151,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        152,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_LONG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_long_two_byte_with_one_byte_content_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_LONG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InternalizeLongTwoByteWithOneByteContent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 142)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 142), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 142), UniquePtrStringTableTestInternalizeLongTwoByteWithOneByteContentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StringTableTestInternalizeLongTwoByteWithOneByteContentTest>, UniquePtrStringTableTestInternalizeLongTwoByteWithOneByteContentTest>(TestFactoryImpl::<StringTableTestInternalizeLongTwoByteWithOneByteContentTest>::new_string_table_test_internalize_long_two_byte_with_one_byte_content_test())).0) as *mut TestFactoryBase)
    };
}

impl StringTableTestInternalizeLongTwoByteWithOneByteContentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(STRING_TABLE_TEST_INTERNALIZE_LONG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeLongTwoByteWithOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizeLongTwoByteWithOneByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_LONG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizeLongTwoByteWithOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTestInternalizeLongTwoByteWithOneByteContentTestVtable {
        destroy: StringTableTestInternalizeLongTwoByteWithOneByteContentTest::destroy,
        delete: |p0| unsafe {
            StringTableTestInternalizeLongTwoByteWithOneByteContentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringTableTestInternalizeLongTwoByteWithOneByteContentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeTwoByteIntegerIndexTest {
    pub base: InternalTestWithIsolate,
}

impl StringTableTestInternalizeTwoByteIntegerIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let unhashed_idx =
            DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                string_view::of(c"12345"),
                AllocationType::Old,
            ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        unhashed_idx.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        158,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unhashed_idx->IsTwoByteRepresentation()".as_ptr(),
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
        let internalized_unhashed = Factory::internalize_string_direct_handle_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            unhashed_idx,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized_unhashed.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        161,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_unhashed)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized_unhashed.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        162,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_unhashed->IsOneByteRepresentation()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Name::is_integer_index(Name::raw_hash_field(
                        internalized_unhashed.arrow().arrow().arrow() as *const Name
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        163,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Name::IsIntegerIndex(internalized_unhashed->raw_hash_field())".as_ptr(),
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
        let prehashed_idx =
            DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                string_view::of(c"67890"),
                AllocationType::Old,
            ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        prehashed_idx.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        167,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"prehashed_idx->IsTwoByteRepresentation()".as_ptr(),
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
        Name::ensure_hash(prehashed_idx.arrow().arrow().arrow() as *mut Name);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Name::is_integer_index(Name::raw_hash_field(
                        prehashed_idx.arrow().arrow().arrow() as *const Name
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        169,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Name::IsIntegerIndex(prehashed_idx->raw_hash_field())".as_ptr(),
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
        let internalized_prehashed = Factory::internalize_string_direct_handle_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            prehashed_idx,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized_prehashed.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        172,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_prehashed)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized_prehashed.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        173,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_prehashed->IsOneByteRepresentation()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Name::is_integer_index(Name::raw_hash_field(
                        internalized_prehashed.arrow().arrow().arrow() as *const Name
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        174,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Name::IsIntegerIndex(internalized_prehashed->raw_hash_field())".as_ptr(),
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

pub static STRING_TABLE_TEST_INTERNALIZE_TWO_BYTE_INTEGER_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_two_byte_integer_index_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_TWO_BYTE_INTEGER_INDEX_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InternalizeTwoByteIntegerIndex".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 155)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 155), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 155), UniquePtrStringTableTestInternalizeTwoByteIntegerIndexTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StringTableTestInternalizeTwoByteIntegerIndexTest>, UniquePtrStringTableTestInternalizeTwoByteIntegerIndexTest>(TestFactoryImpl::<StringTableTestInternalizeTwoByteIntegerIndexTest>::new_string_table_test_internalize_two_byte_integer_index_test())).0) as *mut TestFactoryBase)
    };
}

impl StringTableTestInternalizeTwoByteIntegerIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(STRING_TABLE_TEST_INTERNALIZE_TWO_BYTE_INTEGER_INDEX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeTwoByteIntegerIndexTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest),
    pub setup: unsafe fn(*mut StringTableTestInternalizeTwoByteIntegerIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_TWO_BYTE_INTEGER_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizeTwoByteIntegerIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTestInternalizeTwoByteIntegerIndexTestVtable {
        destroy: StringTableTestInternalizeTwoByteIntegerIndexTest::destroy,
        delete: |p0| unsafe {
            StringTableTestInternalizeTwoByteIntegerIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringTableTestInternalizeTwoByteIntegerIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest {
    pub base: InternalTestWithIsolate,
}

impl StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest {
    pub unsafe fn test_body(this: *mut Self) {
        // When parent is internalized to 1-byte, slice->is_one_byte_representation()
        // remains false while slice->get_flat_content().is_one_byte() becomes true.
        let parent = DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
            string_view::of(c"0123456789abcdefghij0123456789"),
            AllocationType::Old,
        ));
        let slice = DirectHandle::<String>::from_handle(Factory::new_proper_sub_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            parent,
            1,
            25,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_sliced_string_heap_object(slice.deref().base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        183,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSlicedString(*slice)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        slice.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        184,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"slice->IsTwoByteRepresentation()".as_ptr(),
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
        Name::ensure_hash(slice.arrow().arrow().arrow() as *mut Name);
        let internalized_parent = Factory::internalize_string_direct_handle_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            parent,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized_parent.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        189,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_parent->IsOneByteRepresentation()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        slice.arrow().arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        190,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"slice->IsOneByteRepresentation()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let internalized_slice = Factory::internalize_string_direct_handle_string(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            slice,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized_slice.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        193,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_slice)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized_slice.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        194,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_slice->IsOneByteRepresentation()".as_ptr(),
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

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_SLICED_TWO_BYTE_WITH_ONE_BYTE_PARENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_pre_hashed_sliced_two_byte_with_one_byte_parent_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_SLICED_TWO_BYTE_WITH_ONE_BYTE_PARENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InternalizePreHashedSlicedTwoByteWithOneByteParent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 177)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 177), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 177), UniquePtrStringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest>, UniquePtrStringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest>(TestFactoryImpl::<StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest>::new_string_table_test_internalize_pre_hashed_sliced_two_byte_with_one_byte_parent_test())).0) as *mut TestFactoryBase)
    };
}

impl StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_SLICED_TWO_BYTE_WITH_ONE_BYTE_PARENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_SLICED_TWO_BYTE_WITH_ONE_BYTE_PARENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTestVtable {
        destroy: StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest::destroy,
        delete: |p0| unsafe {
            StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest {
    pub base: InternalTestWithIsolate,
}

impl StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_ = DirectHandle::<SeqTwoByteString>::from_handle(
            FactoryBase::<Factory>::new_raw_two_byte_string(
                InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate) as *mut FactoryBase<Factory>,
                4,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        let chars = SeqTwoByteString::get_chars(str_.arrow().arrow().arrow(), no_gc);
        *chars.add(0) = b'a' as u16;
        *chars.add(1) = 0x1234;
        *chars.add(2) = b'b' as u16;
        *chars.add(3) = b'c' as u16;
        Name::ensure_hash(str_.arrow().arrow().arrow() as *mut Name);
        let internalized = Factory::internalize_string_direct_handle::<SeqTwoByteString>(
            InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate),
            str_,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        internalized.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        211,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        internalized.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/string-table-unittest.cc"),
                        212,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_TWO_BYTE_WITH_TWO_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_pre_hashed_two_byte_with_two_byte_content_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_TWO_BYTE_WITH_TWO_BYTE_CONTENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InternalizePreHashedTwoByteWithTwoByteContent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 197)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 197), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(), 197), UniquePtrStringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest>, UniquePtrStringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest>(TestFactoryImpl::<StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest>::new_string_table_test_internalize_pre_hashed_two_byte_with_two_byte_content_test())).0) as *mut TestFactoryBase)
    };
}

impl StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_TWO_BYTE_WITH_TWO_BYTE_CONTENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest),
    pub delete: unsafe fn(*mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest),
    pub set_up: unsafe fn(*mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest),
    pub tear_down: unsafe fn(*mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest),
    pub test_body: unsafe fn(*mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest),
    pub setup: unsafe fn(
        *mut StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_TWO_BYTE_WITH_TWO_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTestVtable {
        destroy: StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest::destroy,
        delete: |p0| unsafe {
            StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
