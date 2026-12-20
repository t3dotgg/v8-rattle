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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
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
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestHasStringTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringTableTestHasStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let foo = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<4>(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            rt::literal(b"foo\0"),
            AllocationType::Young,
        ));
        let foo2 = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<4>(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            rt::literal(b"foo\0"),
            AllocationType::Young,
        ));
        let bar = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<4>(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            rt::literal(b"bar\0"),
            AllocationType::Young,
        ));
        let string_table = Isolate::string_table(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        // Initially, neither is in the table.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        string_table,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ),
                        foo
                    )),
                    expected_result: false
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
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        25,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo)".as_ptr(),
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
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ),
                        foo2
                    )),
                    expected_result: false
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
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        26,
                        <basic_string<i8>>::to_string_view({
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
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ),
                        bar
                    )),
                    expected_result: false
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
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        27,
                        <basic_string<i8>>::to_string_view({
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
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        31,
                        <basic_string<i8>>::to_string_view({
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
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ),
                        foo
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
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        34,
                        <basic_string<i8>>::to_string_view({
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
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ),
                        foo2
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
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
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
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ),
                        bar
                    )),
                    expected_result: false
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
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        <basic_string<i8>>::to_string_view({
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
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ),
                        foo_internalized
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
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        39,
                        <basic_string<i8>>::to_string_view({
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
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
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
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ),
                        foo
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
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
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
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ),
                        bar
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
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        47,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringTableTestHasStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HasString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrStringTableTestHasStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringTableTestHasStringTest>>(
                    TestFactoryImplVtable::<StringTableTestHasStringTest>::new_string_table_test_has_string_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTestHasStringTest {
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
            &raw const STRING_TABLE_TEST_HAS_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringTableTestInternalizeUtf8StringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_internalized_strings = StringTableTestInternalizeUtf8StringTestTestBodyClosure { this_: this };
        StringTableTestInternalizeUtf8StringTestTestBodyClosure::call(
            &raw const check_internalized_strings,
            TEST_STRINGS.p() as *const *const i8,
        );
        // Re-checking lookups of already internalized strings.
        StringTableTestInternalizeUtf8StringTestTestBodyClosure::call(
            &raw const check_internalized_strings,
            TEST_STRINGS.p() as *const *const i8,
        );
    }
}

pub static STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_string_table_test_internalize_utf8_string_test_test_info() {
    *STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringTableTestInternalizeUtf8StringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeUtf8String".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                50,
            ),
            UniquePtrStringTableTestInternalizeUtf8StringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringTableTestInternalizeUtf8StringTest>>(TestFactoryImplVtable::<StringTableTestInternalizeUtf8StringTest>::new_string_table_test_internalize_utf8_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizeUtf8StringTestTestBodyClosure {
    pub this_: *mut StringTableTestInternalizeUtf8StringTest,
}

impl StringTableTestInternalizeUtf8StringTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, strings: *const *const i8) {
        let mut ptr = strings;
        while !(*ptr).is_null() {
            {
                let string = *ptr;
                let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    (*this).this_
                        as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                )));
                let a = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::factory(
                        (*this).this_
                            as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                    ),
                    basic_string_view::<i8, CharTraitsI8>::from_s(string),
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
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a_2 = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                                    __size: 53,
                                    _of: std::marker::PhantomData,
                                },
                                71,
                                <basic_string<i8>>::to_string_view({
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
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::factory(
                        (*this).this_
                            as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                    ),
                    basic_string_view::<i8, CharTraitsI8>::from_s(string),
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
                                basic_string_view::<i8, CharTraitsI8>::from_s(string)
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
                            let a_2 = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                                    __size: 53,
                                    _of: std::marker::PhantomData,
                                },
                                74,
                                <basic_string<i8>>::to_string_view({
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
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::factory(
                        (*this).this_
                            as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                    ),
                    basic_string_view::<i8, CharTraitsI8>::from_s(string),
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
                                basic_string_view::<i8, CharTraitsI8>::from_s(string)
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
                            let a_2 = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                                    __size: 53,
                                    _of: std::marker::PhantomData,
                                },
                                77,
                                <basic_string<i8>>::to_string_view({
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
    }
}

impl StringTableTestInternalizeUtf8StringTest {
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
            &raw const STRING_TABLE_TEST_INTERNALIZE_UTF8_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    str_: basic_string_view<i8, CharTraitsI8>,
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
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    copy_chars_i8_u16(SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc), str_.data(), length as usize);
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_ = DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prehashed_young_ascii".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        108,
                        <basic_string<i8>>::to_string_view({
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
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizePreHashedYoungTwoByteWithOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                103,
            ),
            UniquePtrStringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest>>(TestFactoryImplVtable::<StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest>::new_string_table_test_internalize_pre_hashed_young_two_byte_with_one_byte_content_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTestInternalizePreHashedYoungTwoByteWithOneByteContentTest {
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
            &raw const STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_YOUNG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Old-generation SeqTwoByteString would be in-place internalizable if not
        // canonicalized to one-byte.
        let str_ = DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prehashed_old_ascii".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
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
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizePreHashedOldTwoByteWithOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrStringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest>>(TestFactoryImplVtable::<StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest>::new_string_table_test_internalize_pre_hashed_old_two_byte_with_one_byte_content_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTestInternalizePreHashedOldTwoByteWithOneByteContentTest {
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
            &raw const STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_OLD_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_ = DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"hashed_via_has_string".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            AllocationType::Young,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StringTable::has_string(
                        Isolate::string_table(WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        )),
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ),
                        str_
                    )),
                    expected_result: false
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
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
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
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeHasStringHashedTwoByteWithOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    131,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                131,
            ),
            UniquePtrStringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest>>(TestFactoryImplVtable::<StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest>::new_string_table_test_internalize_has_string_hashed_two_byte_with_one_byte_content_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTestInternalizeHasStringHashedTwoByteWithOneByteContentTest {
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
            &raw const STRING_TABLE_TEST_INTERNALIZE_HAS_STRING_HASHED_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringTableTestInternalizeLongTwoByteWithOneByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Strings longer than MAX_HASH_CALC_LENGTH use a trivial hash without scanning
        // content in ensure_raw_hash.
        rt::object!(
            basic_string<i8>,
            long_ascii = <basic_string<i8>>::construct_with_n(
                (String::MAX_HASH_CALC_LENGTH + 10) as usize,
                b'a' as i8,
                rt::zeroed!(allocator<i8>)
            )
        );
        let str_ = DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            <basic_string<i8>>::to_string_view(long_ascii),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        148,
                        <basic_string<i8>>::to_string_view({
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
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        151,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringTableTestInternalizeLongTwoByteWithOneByteContentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeLongTwoByteWithOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrStringTableTestInternalizeLongTwoByteWithOneByteContentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringTableTestInternalizeLongTwoByteWithOneByteContentTest>>(TestFactoryImplVtable::<StringTableTestInternalizeLongTwoByteWithOneByteContentTest>::new_string_table_test_internalize_long_two_byte_with_one_byte_content_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTestInternalizeLongTwoByteWithOneByteContentTest {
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
            &raw const STRING_TABLE_TEST_INTERNALIZE_LONG_TWO_BYTE_WITH_ONE_BYTE_CONTENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringTableTestInternalizeTwoByteIntegerIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let unhashed_idx =
            DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"12345".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        158,
                        <basic_string<i8>>::to_string_view({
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
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        163,
                        <basic_string<i8>>::to_string_view({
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
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"67890".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        169,
                        <basic_string<i8>>::to_string_view({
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
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringTableTestInternalizeTwoByteIntegerIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeTwoByteIntegerIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrStringTableTestInternalizeTwoByteIntegerIndexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringTableTestInternalizeTwoByteIntegerIndexTest>>(TestFactoryImplVtable::<StringTableTestInternalizeTwoByteIntegerIndexTest>::new_string_table_test_internalize_two_byte_integer_index_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTestInternalizeTwoByteIntegerIndexTest {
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
            &raw const STRING_TABLE_TEST_INTERNALIZE_TWO_BYTE_INTEGER_INDEX_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest {
    pub unsafe fn test_body(this: *mut Self) {
        // When parent is internalized to 1-byte, slice->is_one_byte_representation()
        // remains false while slice->get_flat_content().is_one_byte() becomes true.
        let parent = DirectHandle::<String>::from_direct_handle_seq_two_byte_string(new_two_byte_string_from_ascii(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"0123456789abcdefghij0123456789".as_ptr(),
                __size: 30,
                _of: std::marker::PhantomData,
            },
            AllocationType::Old,
        ));
        let slice = DirectHandle::<String>::from_handle(Factory::new_proper_sub_string(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        183,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        184,
                        <basic_string<i8>>::to_string_view({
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
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        190,
                        <basic_string<i8>>::to_string_view({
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
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        193,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        194,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizePreHashedSlicedTwoByteWithOneByteParent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                177,
            ),
            UniquePtrStringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest>>(TestFactoryImplVtable::<StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest>::new_string_table_test_internalize_pre_hashed_sliced_two_byte_with_one_byte_parent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTestInternalizePreHashedSlicedTwoByteWithOneByteParentTest {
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
            &raw const STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_SLICED_TWO_BYTE_WITH_ONE_BYTE_PARENT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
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
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_ = DirectHandle::<SeqTwoByteString>::from_handle(
            FactoryBase::<Factory>::new_raw_two_byte_string(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::factory(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ) as *mut FactoryBase<Factory>,
                4,
                AllocationType::Old,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        );
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let chars = SeqTwoByteString::get_chars(str_.arrow().arrow().arrow(), no_gc);
        *chars.add(0) = b'a' as u16;
        *chars.add(1) = 0x1234;
        *chars.add(2) = b'b' as u16;
        *chars.add(3) = b'c' as u16;
        Name::ensure_hash(str_.arrow().arrow().arrow() as *mut Name);
        let internalized = Factory::internalize_string_direct_handle::<SeqTwoByteString>(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        211,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizePreHashedTwoByteWithTwoByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    197,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                197,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                197,
            ),
            UniquePtrStringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest>>(TestFactoryImplVtable::<StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest>::new_string_table_test_internalize_pre_hashed_two_byte_with_two_byte_content_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTestInternalizePreHashedTwoByteWithTwoByteContentTest {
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
            &raw const STRING_TABLE_TEST_INTERNALIZE_PRE_HASHED_TWO_BYTE_WITH_TWO_BYTE_CONTENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
