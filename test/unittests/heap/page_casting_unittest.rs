// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/page-casting-unittest.cc

use crate::lib::memory::{
    UniquePtrPageCastingTestNewSpacePageTest, UniquePtrPageCastingTestNullCastsTest,
    UniquePtrPageCastingTestOldSpacePageTest, UniquePtrPageCastingTestReadOnlyPageTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::large_page::{AllowFrom, CastTraitsLargePage, LargePage};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage};
use crate::src::heap::normal_page::{CastTraitsNormalPage, NormalPage};
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::read_only_spaces::{CastTraitsReadOnlyPage, ReadOnlyPage, ReadOnlySpace};
use crate::src::heap::spaces::{Space, SpaceVtable};
use crate::src::objects::casting::{
    checked_cast_2, checked_cast_3, checked_cast_base_page, checked_cast_base_page_2, checked_cast_base_page_const,
    checked_cast_const, is_base_page_2, is_ref, sbx_cast_2, sbx_cast_3, sbx_cast_const, sbx_cast_ptr,
    sbx_cast_ptr_base_page, sbx_cast_ptr_base_page_const, try_cast_base_page, try_cast_base_page_const_base_page,
    try_cast_base_page_const_base_page_const, try_cast_ptr, try_cast_ptr_2, try_cast_ptr_const,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub unsafe fn check_null_casts<T: Copy, PageType: Copy>()
where
    T: AllowFrom,
{
    let base_page_ptr: *mut BasePage = std::ptr::null_mut::<BasePage>();
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_base_page_2::<T>(base_page_ptr)),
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    20,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(is_base_page_2::<T>(base_page_ptr)),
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    21,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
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
    let mut out_ro_page = std::ptr::null_mut::<PageType>();
    let mut const_out_ro_page = std::ptr::null::<PageType>();
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(try_cast_base_page::<PageType, T>(
                    base_page_ptr,
                    &raw mut out_ro_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    24,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_ro_page)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(try_cast_base_page_const_base_page::<PageType, T>(
                    base_page_ptr,
                    &raw mut const_out_ro_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    25,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)".as_ptr(),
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
    sbx_cast_ptr::<BasePage, PageType, T>(base_page_ptr);
    sbx_cast_ptr_base_page::<PageType, T>(base_page_ptr);
    sbx_cast_ptr_base_page_const::<PageType, T>(const_base_page_ptr);
    checked_cast_base_page_2::<PageType, T>(base_page_ptr);
    checked_cast_base_page_const::<PageType, T>(base_page_ptr);
    checked_cast_base_page::<PageType, T>(const_base_page_ptr);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTestNullCastsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl PageCastingTestNullCastsTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_null_casts::<CastTraitsReadOnlyPage, ReadOnlyPage>();
        check_null_casts::<CastTraitsMutablePage, MutablePage>();
        check_null_casts::<CastTraitsNormalPage, NormalPage>();
        check_null_casts::<CastTraitsLargePage, LargePage>();
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageCastingTestNullCastsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageCastingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NullCasts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                37,
            ),
            UniquePtrPageCastingTestNullCastsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageCastingTestNullCastsTest>>(
                    TestFactoryImplVtable::<PageCastingTestNullCastsTest>::new_page_casting_test_null_casts_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageCastingTestNullCastsTest {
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
            &raw const PAGE_CASTING_TEST_NULL_CASTS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct PageCastingTestNullCastsTestVtable {
    pub destroy: unsafe fn(*mut PageCastingTestNullCastsTest),
    pub delete: unsafe fn(*mut PageCastingTestNullCastsTest),
    pub set_up: unsafe fn(*mut PageCastingTestNullCastsTest),
    pub tear_down: unsafe fn(*mut PageCastingTestNullCastsTest),
    pub test_body: unsafe fn(*mut PageCastingTestNullCastsTest),
    pub setup: unsafe fn(*mut PageCastingTestNullCastsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_CASTING_TEST_NULL_CASTS_TEST_VTABLE: rt::Const<(rt::VTable<PageCastingTestNullCastsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageCastingTestNullCastsTestVtable {
            destroy: PageCastingTestNullCastsTest::destroy,
            delete: |p0| unsafe {
                PageCastingTestNullCastsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PageCastingTestNullCastsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn expect_allowed_cast<T: Copy, PageType: Copy>(base_page_ptr: *mut BasePage)
where
    T: AllowFrom,
{
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_base_page_2::<T>(base_page_ptr)),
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    51,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(is_ref::<BasePage, PageType, T>(base_page_ref)),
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    52,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ref)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(is_base_page_2::<T>(base_page_ptr)),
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    53,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(is_ref::<BasePage, PageType, T>(base_page_ref)),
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    54,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ref)".as_ptr(),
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
    let mut out_ro_page = std::ptr::null_mut::<PageType>();
    let mut const_out_ro_page = std::ptr::null::<PageType>();
    expect_true!(
        try_cast_base_page::<PageType, T>(base_page_ptr, &raw mut out_ro_page),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<PageType>(base_page_ptr, &out_ro_page)"
    );
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(try_cast_ptr_2::<PageType, T>(
                    base_page_ref,
                    &raw mut out_ro_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    58,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ref, &out_ro_page)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(try_cast_base_page_const_base_page::<PageType, T>(
                    base_page_ptr,
                    &raw mut const_out_ro_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    59,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(try_cast_ptr::<PageType, T>(
                    base_page_ref,
                    &raw mut const_out_ro_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    60,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ref, &const_out_ro_page)".as_ptr(),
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
    sbx_cast_ptr::<BasePage, PageType, T>(base_page_ptr);
    sbx_cast_ptr_base_page::<PageType, T>(base_page_ptr);
    sbx_cast_ptr_base_page_const::<PageType, T>(const_base_page_ptr);
    sbx_cast_3::<PageType, T>(base_page_ref);
    sbx_cast_const::<PageType, T>(base_page_ref);
    sbx_cast_2::<PageType, T>(const_base_page_ref);
    checked_cast_base_page_2::<PageType, T>(base_page_ptr);
    checked_cast_base_page_const::<PageType, T>(base_page_ptr);
    checked_cast_base_page::<PageType, T>(const_base_page_ptr);
    checked_cast_3::<PageType, T>(base_page_ref);
    checked_cast_const::<PageType, T>(base_page_ref);
    checked_cast_2::<PageType, T>(const_base_page_ref);
}

pub unsafe fn expect_prohibited_cast<T: Copy, PageType: Copy>(base_page_ptr: *mut BasePage)
where
    T: AllowFrom,
{
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_base_page_2::<T>(base_page_ptr)),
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    88,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(is_ref::<BasePage, PageType, T>(base_page_ref)),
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    89,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ref)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(is_base_page_2::<T>(base_page_ptr)),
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    90,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(is_ref::<BasePage, PageType, T>(base_page_ref)),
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    91,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ref)".as_ptr(),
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
    let mut out_normal_page = std::ptr::null_mut::<PageType>();
    let mut const_out_normal_page = std::ptr::null::<PageType>();
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(try_cast_base_page::<PageType, T>(
                    base_page_ptr,
                    &raw mut out_normal_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    94,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_normal_page)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(try_cast_ptr_2::<PageType, T>(
                    base_page_ref,
                    &raw mut out_normal_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    95,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ref, &out_normal_page)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(try_cast_base_page_const_base_page::<PageType, T>(
                    base_page_ptr,
                    &raw mut const_out_normal_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    96,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_normal_page)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(try_cast_ptr::<PageType, T>(
                    base_page_ref,
                    &raw mut const_out_normal_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    97,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ref, &const_out_normal_page)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(try_cast_base_page_const_base_page_const::<PageType, T>(
                    const_base_page_ptr,
                    &raw mut const_out_normal_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    99,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(const_base_page_ptr, &const_out_normal_page)".as_ptr(),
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
                assertion_result: AssertionResult::from_bool(try_cast_ptr_const::<PageType, T>(
                    const_base_page_ref,
                    &raw mut const_out_normal_page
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
                        __data: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size: 50,
                        _of: std::marker::PhantomData,
                    },
                    101,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(const_base_page_ref, &const_out_normal_page)".as_ptr(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTestReadOnlyPageTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl PageCastingTestReadOnlyPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let base_page_ptr = MemoryChunk::metadata(MemoryChunk::from_address(ReadOnlySpace::first_page_address(
            Heap::read_only_space(heap),
        )));
        expect_allowed_cast::<CastTraitsReadOnlyPage, ReadOnlyPage>(base_page_ptr);
        expect_prohibited_cast::<CastTraitsMutablePage, MutablePage>(base_page_ptr);
        expect_prohibited_cast::<CastTraitsNormalPage, NormalPage>(base_page_ptr);
        expect_prohibited_cast::<CastTraitsLargePage, LargePage>(base_page_ptr);
    }
}

pub static PAGE_CASTING_TEST_READ_ONLY_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_casting_test_read_only_page_test_test_info() {
    *PAGE_CASTING_TEST_READ_ONLY_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageCastingTestReadOnlyPageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageCastingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReadOnlyPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrPageCastingTestReadOnlyPageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageCastingTestReadOnlyPageTest>>(
                    TestFactoryImplVtable::<PageCastingTestReadOnlyPageTest>::new_page_casting_test_read_only_page_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageCastingTestReadOnlyPageTest {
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
            &raw const PAGE_CASTING_TEST_READ_ONLY_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct PageCastingTestReadOnlyPageTestVtable {
    pub destroy: unsafe fn(*mut PageCastingTestReadOnlyPageTest),
    pub delete: unsafe fn(*mut PageCastingTestReadOnlyPageTest),
    pub set_up: unsafe fn(*mut PageCastingTestReadOnlyPageTest),
    pub tear_down: unsafe fn(*mut PageCastingTestReadOnlyPageTest),
    pub test_body: unsafe fn(*mut PageCastingTestReadOnlyPageTest),
    pub setup: unsafe fn(*mut PageCastingTestReadOnlyPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_CASTING_TEST_READ_ONLY_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<PageCastingTestReadOnlyPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageCastingTestReadOnlyPageTestVtable {
        destroy: PageCastingTestReadOnlyPageTest::destroy,
        delete: |p0| unsafe {
            PageCastingTestReadOnlyPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageCastingTestReadOnlyPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTestNewSpacePageTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl PageCastingTestNewSpacePageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        if Heap::new_space(heap).is_null() {
            return;
        }
        let object = Heap::new_space(heap) as *mut Space;
        let base_page_ptr = ((**(object as *const *const SpaceVtable)).first_page)(object) as *mut BasePage;
        expect_prohibited_cast::<CastTraitsReadOnlyPage, ReadOnlyPage>(base_page_ptr);
        expect_allowed_cast::<CastTraitsMutablePage, MutablePage>(base_page_ptr);
        expect_allowed_cast::<CastTraitsNormalPage, NormalPage>(base_page_ptr);
        expect_prohibited_cast::<CastTraitsLargePage, LargePage>(base_page_ptr);
    }
}

pub static PAGE_CASTING_TEST_NEW_SPACE_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_casting_test_new_space_page_test_test_info() {
    *PAGE_CASTING_TEST_NEW_SPACE_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageCastingTestNewSpacePageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageCastingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NewSpacePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrPageCastingTestNewSpacePageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageCastingTestNewSpacePageTest>>(
                    TestFactoryImplVtable::<PageCastingTestNewSpacePageTest>::new_page_casting_test_new_space_page_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageCastingTestNewSpacePageTest {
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
            &raw const PAGE_CASTING_TEST_NEW_SPACE_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct PageCastingTestNewSpacePageTestVtable {
    pub destroy: unsafe fn(*mut PageCastingTestNewSpacePageTest),
    pub delete: unsafe fn(*mut PageCastingTestNewSpacePageTest),
    pub set_up: unsafe fn(*mut PageCastingTestNewSpacePageTest),
    pub tear_down: unsafe fn(*mut PageCastingTestNewSpacePageTest),
    pub test_body: unsafe fn(*mut PageCastingTestNewSpacePageTest),
    pub setup: unsafe fn(*mut PageCastingTestNewSpacePageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_CASTING_TEST_NEW_SPACE_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<PageCastingTestNewSpacePageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageCastingTestNewSpacePageTestVtable {
        destroy: PageCastingTestNewSpacePageTest::destroy,
        delete: |p0| unsafe {
            PageCastingTestNewSpacePageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageCastingTestNewSpacePageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTestOldSpacePageTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl PageCastingTestOldSpacePageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let object = Heap::old_space(heap) as *mut PagedSpaceBase;
        let base_page_ptr = PagedSpaceBase::first_page(object) as *mut BasePage;
        expect_prohibited_cast::<CastTraitsReadOnlyPage, ReadOnlyPage>(base_page_ptr);
        expect_allowed_cast::<CastTraitsMutablePage, MutablePage>(base_page_ptr);
        expect_allowed_cast::<CastTraitsNormalPage, NormalPage>(base_page_ptr);
        expect_prohibited_cast::<CastTraitsLargePage, LargePage>(base_page_ptr);
    }
}

pub static PAGE_CASTING_TEST_OLD_SPACE_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_casting_test_old_space_page_test_test_info() {
    *PAGE_CASTING_TEST_OLD_SPACE_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageCastingTestOldSpacePageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageCastingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OldSpacePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrPageCastingTestOldSpacePageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageCastingTestOldSpacePageTest>>(
                    TestFactoryImplVtable::<PageCastingTestOldSpacePageTest>::new_page_casting_test_old_space_page_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageCastingTestOldSpacePageTest {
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
            &raw const PAGE_CASTING_TEST_OLD_SPACE_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct PageCastingTestOldSpacePageTestVtable {
    pub destroy: unsafe fn(*mut PageCastingTestOldSpacePageTest),
    pub delete: unsafe fn(*mut PageCastingTestOldSpacePageTest),
    pub set_up: unsafe fn(*mut PageCastingTestOldSpacePageTest),
    pub tear_down: unsafe fn(*mut PageCastingTestOldSpacePageTest),
    pub test_body: unsafe fn(*mut PageCastingTestOldSpacePageTest),
    pub setup: unsafe fn(*mut PageCastingTestOldSpacePageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_CASTING_TEST_OLD_SPACE_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<PageCastingTestOldSpacePageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageCastingTestOldSpacePageTestVtable {
        destroy: PageCastingTestOldSpacePageTest::destroy,
        delete: |p0| unsafe {
            PageCastingTestOldSpacePageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageCastingTestOldSpacePageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
