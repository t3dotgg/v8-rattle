// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/page-casting-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_a88e_fa88e, make_unique_T_712, unique_ptr_7502, unique_ptr_7ae0, unique_ptr_c63f,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::read_only_spaces::{ReadOnlyPage, ReadOnlySpace};
use crate::src::heap::spaces::{Space, Space_vtable};
use crate::src::objects::casting::{
    SbxCast_LargePage_BasePage, SbxCast_MutablePage_BasePage, SbxCast_NormalPage_BasePage,
    SbxCast_const_MutablePage_const_BasePage, TryCast_LargePage_BasePage, TryCast_MutablePage_BasePage,
    internal_Is_BasePage_ptr_237_04d71, internal_Is_BasePage_ptr_237_089b7, internal_Is_BasePage_ptr_237_4429b,
    internal_Is_BasePage_ptr_237_4530b, internal_Is_BasePage_ref_227_3a6e3, internal_Is_BasePage_ref_227_64c2d,
    internal_Is_BasePage_ref_227_6d2e5, internal_Is_BasePage_ref_227_b7f29,
};
use crate::test_::unittests::copies::src::objects::casting::{
    CheckedCast_LargePage_BasePage, CheckedCast_MutablePage_BasePage, CheckedCast_MutablePage_BasePage_BasePage_ref,
    CheckedCast_NormalPage_BasePage, CheckedCast_NormalPage_BasePage_BasePage_ref, CheckedCast_ReadOnlyPage_BasePage,
    CheckedCast_ReadOnlyPage_BasePage_BasePage_ref, CheckedCast_aa13, CheckedCast_const_LargePage_BasePage,
    CheckedCast_const_LargePage_const_BasePage, CheckedCast_const_MutablePage_BasePage,
    CheckedCast_const_MutablePage_BasePage_BasePage_ref, CheckedCast_const_MutablePage_const_BasePage,
    CheckedCast_const_MutablePage_const_BasePage_BasePage_ref, CheckedCast_const_NormalPage_BasePage,
    CheckedCast_const_NormalPage_BasePage_BasePage_ref, CheckedCast_const_NormalPage_const_BasePage,
    CheckedCast_const_NormalPage_const_BasePage_BasePage_ref, CheckedCast_const_ReadOnlyPage_BasePage,
    CheckedCast_const_ReadOnlyPage_BasePage_BasePage_ref, CheckedCast_efea, SbxCast_1c84,
    SbxCast_ReadOnlyPage_BasePage, SbxCast_ReadOnlyPage_BasePage_BasePage_ref, SbxCast_a0d8,
    SbxCast_const_LargePage_BasePage, SbxCast_const_LargePage_const_BasePage, SbxCast_const_MutablePage_BasePage,
    SbxCast_const_MutablePage_BasePage_BasePage_ref, SbxCast_const_NormalPage_BasePage,
    SbxCast_const_NormalPage_BasePage_BasePage_ref, SbxCast_const_NormalPage_const_BasePage,
    SbxCast_const_NormalPage_const_BasePage_BasePage_ref, SbxCast_const_ReadOnlyPage_BasePage,
    SbxCast_const_ReadOnlyPage_BasePage_BasePage_ref, TryCast_210f, TryCast_95b6, TryCast_NormalPage_BasePage,
    TryCast_NormalPage_BasePage_BasePage_ref, TryCast_ReadOnlyPage_BasePage,
    TryCast_ReadOnlyPage_BasePage_BasePage_ref, TryCast_const_LargePage_BasePage,
    TryCast_const_LargePage_BasePage_BasePage_ref, TryCast_const_LargePage_const_BasePage,
    TryCast_const_LargePage_const_BasePage_BasePage_ref, TryCast_const_MutablePage_BasePage,
    TryCast_const_MutablePage_BasePage_BasePage_ref, TryCast_const_MutablePage_const_BasePage,
    TryCast_const_MutablePage_const_BasePage_BasePage_ref, TryCast_const_NormalPage_BasePage,
    TryCast_const_NormalPage_BasePage_BasePage_ref, TryCast_const_NormalPage_const_BasePage,
    TryCast_const_NormalPage_const_BasePage_BasePage_ref, TryCast_const_ReadOnlyPage_BasePage,
    TryCast_const_ReadOnlyPage_BasePage_BasePage_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn CheckNullCasts_LargePage() {
    let base_page_ptr: *mut BasePage = std::ptr::null_mut::<BasePage>();
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_4530b(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    20,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_4530b(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    21,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    let mut out_ro_page = std::ptr::null_mut::<LargePage>();
    let mut const_out_ro_page = std::ptr::null::<LargePage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_LargePage_BasePage(
                base_page_ptr,
                &raw mut out_ro_page,
            )),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    24,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_ro_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_LargePage_BasePage(
                base_page_ptr,
                &raw mut const_out_ro_page,
            )),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    25,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    SbxCast_LargePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_LargePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_LargePage_const_BasePage(const_base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_LargePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_LargePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_LargePage_const_BasePage(const_base_page_ptr, SourceLocation::CurrentIfDebug());
}

pub unsafe fn CheckNullCasts_MutablePage() {
    let base_page_ptr: *mut BasePage = std::ptr::null_mut::<BasePage>();
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_04d71(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    20,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_04d71(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    21,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    let mut out_ro_page = std::ptr::null_mut::<MutablePage>();
    let mut const_out_ro_page = std::ptr::null::<MutablePage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_MutablePage_BasePage(
                base_page_ptr,
                &raw mut out_ro_page,
            )),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    24,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_ro_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_MutablePage_BasePage(
                base_page_ptr,
                &raw mut const_out_ro_page,
            )),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    25,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    SbxCast_MutablePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_MutablePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_MutablePage_const_BasePage(const_base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_MutablePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_MutablePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_MutablePage_const_BasePage(const_base_page_ptr, SourceLocation::CurrentIfDebug());
}

pub unsafe fn CheckNullCasts_NormalPage() {
    let base_page_ptr: *mut BasePage = std::ptr::null_mut::<BasePage>();
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_4429b(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    20,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_4429b(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    21,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    let mut out_ro_page = std::ptr::null_mut::<NormalPage>();
    let mut const_out_ro_page = std::ptr::null::<NormalPage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_NormalPage_BasePage(
                base_page_ptr,
                &raw mut out_ro_page,
            )),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    24,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_ro_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_NormalPage_BasePage(
                base_page_ptr,
                &raw mut const_out_ro_page,
            )),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    25,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    SbxCast_NormalPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_NormalPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_NormalPage_const_BasePage(const_base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_NormalPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_NormalPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_NormalPage_const_BasePage(const_base_page_ptr, SourceLocation::CurrentIfDebug());
}

pub unsafe fn CheckNullCasts_ReadOnlyPage() {
    let base_page_ptr: *mut BasePage = std::ptr::null_mut::<BasePage>();
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_089b7(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    20,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_089b7(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    21,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    let mut out_ro_page = std::ptr::null_mut::<ReadOnlyPage>();
    let mut const_out_ro_page = std::ptr::null::<ReadOnlyPage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_ReadOnlyPage_BasePage(
                base_page_ptr,
                &raw mut out_ro_page,
            )),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    24,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_ro_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_ReadOnlyPage_BasePage(
                base_page_ptr,
                &raw mut const_out_ro_page,
            )),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    25,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    SbxCast_ReadOnlyPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_ReadOnlyPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_1c84(const_base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_ReadOnlyPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_ReadOnlyPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_aa13(const_base_page_ptr, SourceLocation::CurrentIfDebug());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTest_NullCasts_Test {
    pub base: WithContextMixin<TestWithIsolate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTest_NullCasts_Test_vtable {
    pub destroy: unsafe fn(*mut PageCastingTest_NullCasts_Test),
    pub delete: unsafe fn(*mut PageCastingTest_NullCasts_Test),
    pub SetUp: unsafe fn(*mut PageCastingTest_NullCasts_Test),
    pub TearDown: unsafe fn(*mut PageCastingTest_NullCasts_Test),
    pub TestBody: unsafe fn(*mut PageCastingTest_NullCasts_Test),
    pub Setup: unsafe fn(*mut PageCastingTest_NullCasts_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageCastingTest_NullCasts_Test_VTABLE: rt::Const<(rt::VTable<PageCastingTest_NullCasts_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageCastingTest_NullCasts_Test_vtable {
            destroy: PageCastingTest_NullCasts_Test::dtor,
            delete: |p0| unsafe {
                PageCastingTest_NullCasts_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PageCastingTest_NullCasts_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PageCastingTest_NullCasts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithIsolate>::v8_ctor_6507f(this as *mut WithContextMixin<TestWithIsolate>);
        *(this as *mut *const rt::Table) =
            &raw const PageCastingTest_NullCasts_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckNullCasts_ReadOnlyPage();
        CheckNullCasts_MutablePage();
        CheckNullCasts_NormalPage();
        CheckNullCasts_LargePage();
    }
}

pub static PageCastingTest_NullCasts_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageCastingTest_NullCasts_Test_test_info_() {
    *PageCastingTest_NullCasts_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ae0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageCastingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NullCasts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver::<WithContextMixin<TestWithIsolate>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<WithContextMixin<TestWithIsolate>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                37,
            ),
            unique_ptr_7ae0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageCastingTest_NullCasts_Test>>(TestFactoryImpl::<
                    PageCastingTest_NullCasts_Test,
                >::internal_new_02d18(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageCastingTest_NullCasts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithIsolate>::v8_dtor_59c8f(this as *mut WithContextMixin<TestWithIsolate>);
    }
}

pub unsafe fn ExpectAllowedCast_MutablePage(base_page_ptr: *mut BasePage) {
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_04d71(base_page_ptr)),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    51,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_64c2d(base_page_ref)),
            expected_result: true,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    52,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ref)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_04d71(base_page_ptr)),
            expected_result: true,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    53,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_64c2d(base_page_ref)),
            expected_result: true,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    54,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ref)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    let mut out_ro_page = std::ptr::null_mut::<MutablePage>();
    let mut const_out_ro_page = std::ptr::null::<MutablePage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_MutablePage_BasePage(
                base_page_ptr,
                &raw mut out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    57,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_20.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_20.live()
                    }),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(
                crate::test_::unittests::copies::src::objects::casting::TryCast_MutablePage_BasePage(
                    base_page_ref,
                    &raw mut out_ro_page,
                ),
            ),
            expected_result: true,
        };
        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    58,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ref, &out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_MutablePage_BasePage(
                base_page_ptr,
                &raw mut const_out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_28, basic_string<i8>);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = t_25.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_27.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    59,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_28.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_28.live()
                    }),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_MutablePage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut const_out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_29, Message);
                rt::temp!(t_32, basic_string<i8>);
                rt::temp!(t_31, AssertHelper);
                Message::ctor(t_29.p());
                let a_30 = t_29.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_31.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    60,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_32.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ref, &const_out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_32.live()
                    }),
                );
                AssertHelper::op_assign(t_31.live(), a_30);
            }
        }
    }
    SbxCast_MutablePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_MutablePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_MutablePage_const_BasePage(const_base_page_ptr, SourceLocation::CurrentIfDebug());
    crate::test_::unittests::copies::src::objects::casting::SbxCast_MutablePage_BasePage(
        base_page_ref,
        SourceLocation::CurrentIfDebug(),
    );
    SbxCast_const_MutablePage_BasePage_BasePage_ref(base_page_ref, SourceLocation::CurrentIfDebug());
    crate::test_::unittests::copies::src::objects::casting::SbxCast_const_MutablePage_const_BasePage(
        const_base_page_ref,
        SourceLocation::CurrentIfDebug(),
    );
    CheckedCast_MutablePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_MutablePage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_MutablePage_const_BasePage(const_base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_MutablePage_BasePage_BasePage_ref(base_page_ref, SourceLocation::CurrentIfDebug());
    CheckedCast_const_MutablePage_BasePage_BasePage_ref(base_page_ref, SourceLocation::CurrentIfDebug());
    CheckedCast_const_MutablePage_const_BasePage_BasePage_ref(const_base_page_ref, SourceLocation::CurrentIfDebug());
}

pub unsafe fn ExpectAllowedCast_NormalPage(base_page_ptr: *mut BasePage) {
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_4429b(base_page_ptr)),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    51,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_3a6e3(base_page_ref)),
            expected_result: true,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    52,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ref)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_4429b(base_page_ptr)),
            expected_result: true,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    53,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_3a6e3(base_page_ref)),
            expected_result: true,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    54,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ref)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    let mut out_ro_page = std::ptr::null_mut::<NormalPage>();
    let mut const_out_ro_page = std::ptr::null::<NormalPage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_NormalPage_BasePage(
                base_page_ptr,
                &raw mut out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    57,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_20.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_20.live()
                    }),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_NormalPage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    58,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ref, &out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_NormalPage_BasePage(
                base_page_ptr,
                &raw mut const_out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_28, basic_string<i8>);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = t_25.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_27.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    59,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_28.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_28.live()
                    }),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_NormalPage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut const_out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_29, Message);
                rt::temp!(t_32, basic_string<i8>);
                rt::temp!(t_31, AssertHelper);
                Message::ctor(t_29.p());
                let a_30 = t_29.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_31.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    60,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_32.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ref, &const_out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_32.live()
                    }),
                );
                AssertHelper::op_assign(t_31.live(), a_30);
            }
        }
    }
    SbxCast_NormalPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_NormalPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_NormalPage_const_BasePage(const_base_page_ptr, SourceLocation::CurrentIfDebug());
    crate::test_::unittests::copies::src::objects::casting::SbxCast_NormalPage_BasePage(
        base_page_ref,
        SourceLocation::CurrentIfDebug(),
    );
    SbxCast_const_NormalPage_BasePage_BasePage_ref(base_page_ref, SourceLocation::CurrentIfDebug());
    SbxCast_const_NormalPage_const_BasePage_BasePage_ref(const_base_page_ref, SourceLocation::CurrentIfDebug());
    CheckedCast_NormalPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_NormalPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_NormalPage_const_BasePage(const_base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_NormalPage_BasePage_BasePage_ref(base_page_ref, SourceLocation::CurrentIfDebug());
    CheckedCast_const_NormalPage_BasePage_BasePage_ref(base_page_ref, SourceLocation::CurrentIfDebug());
    CheckedCast_const_NormalPage_const_BasePage_BasePage_ref(const_base_page_ref, SourceLocation::CurrentIfDebug());
}

pub unsafe fn ExpectAllowedCast_ReadOnlyPage(base_page_ptr: *mut BasePage) {
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_089b7(base_page_ptr)),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    51,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_b7f29(base_page_ref)),
            expected_result: true,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    52,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ref)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_089b7(base_page_ptr)),
            expected_result: true,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    53,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_b7f29(base_page_ref)),
            expected_result: true,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    54,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ref)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    let mut out_ro_page = std::ptr::null_mut::<ReadOnlyPage>();
    let mut const_out_ro_page = std::ptr::null::<ReadOnlyPage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_ReadOnlyPage_BasePage(
                base_page_ptr,
                &raw mut out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    57,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_20.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_20.live()
                    }),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_ReadOnlyPage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    58,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ref, &out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_ReadOnlyPage_BasePage(
                base_page_ptr,
                &raw mut const_out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_28, basic_string<i8>);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = t_25.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_27.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    59,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_28.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_28.live()
                    }),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_ReadOnlyPage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut const_out_ro_page,
            )),
            expected_result: true,
        };
        let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_29, Message);
                rt::temp!(t_32, basic_string<i8>);
                rt::temp!(t_31, AssertHelper);
                Message::ctor(t_29.p());
                let a_30 = t_29.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_31.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    60,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_32.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ref, &const_out_ro_page)".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_32.live()
                    }),
                );
                AssertHelper::op_assign(t_31.live(), a_30);
            }
        }
    }
    SbxCast_ReadOnlyPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_const_ReadOnlyPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_1c84(const_base_page_ptr, SourceLocation::CurrentIfDebug());
    SbxCast_ReadOnlyPage_BasePage_BasePage_ref(base_page_ref, SourceLocation::CurrentIfDebug());
    SbxCast_const_ReadOnlyPage_BasePage_BasePage_ref(base_page_ref, SourceLocation::CurrentIfDebug());
    SbxCast_a0d8(const_base_page_ref, SourceLocation::CurrentIfDebug());
    CheckedCast_ReadOnlyPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_const_ReadOnlyPage_BasePage(base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_aa13(const_base_page_ptr, SourceLocation::CurrentIfDebug());
    CheckedCast_ReadOnlyPage_BasePage_BasePage_ref(base_page_ref, SourceLocation::CurrentIfDebug());
    CheckedCast_const_ReadOnlyPage_BasePage_BasePage_ref(base_page_ref, SourceLocation::CurrentIfDebug());
    CheckedCast_efea(const_base_page_ref, SourceLocation::CurrentIfDebug());
}

pub unsafe fn ExpectProhibitedCast_LargePage(base_page_ptr: *mut BasePage) {
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_4530b(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    88,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_6d2e5(base_page_ref)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    89,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ref)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_4530b(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    90,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_6d2e5(base_page_ref)),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    91,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ref)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    let mut out_normal_page = std::ptr::null_mut::<LargePage>();
    let mut const_out_normal_page = std::ptr::null::<LargePage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_LargePage_BasePage(
                base_page_ptr,
                &raw mut out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    94,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_20.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_20.live()
                    }),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(
                crate::test_::unittests::copies::src::objects::casting::TryCast_LargePage_BasePage(
                    base_page_ref,
                    &raw mut out_normal_page,
                ),
            ),
            expected_result: false,
        };
        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    95,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ref, &out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_LargePage_BasePage(
                base_page_ptr,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_28, basic_string<i8>);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = t_25.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_27.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    96,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_28.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_28.live()
                    }),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_LargePage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_29, Message);
                rt::temp!(t_32, basic_string<i8>);
                rt::temp!(t_31, AssertHelper);
                Message::ctor(t_29.p());
                let a_30 = t_29.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_31.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    97,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_32.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ref, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_32.live()
                    }),
                );
                AssertHelper::op_assign(t_31.live(), a_30);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_LargePage_const_BasePage(
                const_base_page_ptr,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_33, Message);
                rt::temp!(t_36, basic_string<i8>);
                rt::temp!(t_35, AssertHelper);
                Message::ctor(t_33.p());
                let a_34 = t_33.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_35.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    99,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_36.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(const_base_page_ptr, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_36.live()
                    }),
                );
                AssertHelper::op_assign(t_35.live(), a_34);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_LargePage_const_BasePage_BasePage_ref(
                const_base_page_ref,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_37, Message);
                rt::temp!(t_40, basic_string<i8>);
                rt::temp!(t_39, AssertHelper);
                Message::ctor(t_37.p());
                let a_38 = t_37.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_39.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    101,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_40.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(const_base_page_ref, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_40.live()
                    }),
                );
                AssertHelper::op_assign(t_39.live(), a_38);
            }
        }
    }
}

pub unsafe fn ExpectProhibitedCast_MutablePage(base_page_ptr: *mut BasePage) {
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_04d71(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    88,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_64c2d(base_page_ref)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    89,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ref)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_04d71(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    90,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_64c2d(base_page_ref)),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    91,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ref)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    let mut out_normal_page = std::ptr::null_mut::<MutablePage>();
    let mut const_out_normal_page = std::ptr::null::<MutablePage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_MutablePage_BasePage(
                base_page_ptr,
                &raw mut out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    94,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_20.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_20.live()
                    }),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(
                crate::test_::unittests::copies::src::objects::casting::TryCast_MutablePage_BasePage(
                    base_page_ref,
                    &raw mut out_normal_page,
                ),
            ),
            expected_result: false,
        };
        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    95,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ref, &out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_MutablePage_BasePage(
                base_page_ptr,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_28, basic_string<i8>);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = t_25.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_27.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    96,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_28.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_28.live()
                    }),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_MutablePage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_29, Message);
                rt::temp!(t_32, basic_string<i8>);
                rt::temp!(t_31, AssertHelper);
                Message::ctor(t_29.p());
                let a_30 = t_29.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_31.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    97,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_32.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ref, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_32.live()
                    }),
                );
                AssertHelper::op_assign(t_31.live(), a_30);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_MutablePage_const_BasePage(
                const_base_page_ptr,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_33, Message);
                rt::temp!(t_36, basic_string<i8>);
                rt::temp!(t_35, AssertHelper);
                Message::ctor(t_33.p());
                let a_34 = t_33.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_35.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    99,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_36.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(const_base_page_ptr, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_36.live()
                    }),
                );
                AssertHelper::op_assign(t_35.live(), a_34);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_MutablePage_const_BasePage_BasePage_ref(
                const_base_page_ref,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_37, Message);
                rt::temp!(t_40, basic_string<i8>);
                rt::temp!(t_39, AssertHelper);
                Message::ctor(t_37.p());
                let a_38 = t_37.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_39.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    101,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_40.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(const_base_page_ref, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_40.live()
                    }),
                );
                AssertHelper::op_assign(t_39.live(), a_38);
            }
        }
    }
}

pub unsafe fn ExpectProhibitedCast_NormalPage(base_page_ptr: *mut BasePage) {
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_4429b(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    88,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_3a6e3(base_page_ref)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    89,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ref)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_4429b(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    90,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_3a6e3(base_page_ref)),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    91,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ref)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    let mut out_normal_page = std::ptr::null_mut::<NormalPage>();
    let mut const_out_normal_page = std::ptr::null::<NormalPage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_NormalPage_BasePage(
                base_page_ptr,
                &raw mut out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    94,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_20.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_20.live()
                    }),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_NormalPage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    95,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ref, &out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_NormalPage_BasePage(
                base_page_ptr,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_28, basic_string<i8>);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = t_25.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_27.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    96,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_28.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_28.live()
                    }),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_NormalPage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_29, Message);
                rt::temp!(t_32, basic_string<i8>);
                rt::temp!(t_31, AssertHelper);
                Message::ctor(t_29.p());
                let a_30 = t_29.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_31.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    97,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_32.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ref, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_32.live()
                    }),
                );
                AssertHelper::op_assign(t_31.live(), a_30);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_NormalPage_const_BasePage(
                const_base_page_ptr,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_33, Message);
                rt::temp!(t_36, basic_string<i8>);
                rt::temp!(t_35, AssertHelper);
                Message::ctor(t_33.p());
                let a_34 = t_33.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_35.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    99,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_36.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(const_base_page_ptr, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_36.live()
                    }),
                );
                AssertHelper::op_assign(t_35.live(), a_34);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_NormalPage_const_BasePage_BasePage_ref(
                const_base_page_ref,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_37, Message);
                rt::temp!(t_40, basic_string<i8>);
                rt::temp!(t_39, AssertHelper);
                Message::ctor(t_37.p());
                let a_38 = t_37.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_39.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    101,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_40.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(const_base_page_ref, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_40.live()
                    }),
                );
                AssertHelper::op_assign(t_39.live(), a_38);
            }
        }
    }
}

pub unsafe fn ExpectProhibitedCast_ReadOnlyPage(base_page_ptr: *mut BasePage) {
    let const_base_page_ptr = base_page_ptr as *const BasePage;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_089b7(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    88,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_4.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_4.live()
                    }),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_b7f29(base_page_ref)),
            expected_result: false,
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_7.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    89,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_8.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<PageType>(base_page_ref)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_8.live()
                    }),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ptr_237_089b7(base_page_ptr)),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    90,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ptr)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(internal_Is_BasePage_ref_227_b7f29(base_page_ref)),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    91,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Is<const PageType>(base_page_ref)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    let mut out_normal_page = std::ptr::null_mut::<ReadOnlyPage>();
    let mut const_out_normal_page = std::ptr::null::<ReadOnlyPage>();
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_ReadOnlyPage_BasePage(
                base_page_ptr,
                &raw mut out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    94,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_20.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ptr, &out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_20.live()
                    }),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_ReadOnlyPage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    95,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<PageType>(base_page_ref, &out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_ReadOnlyPage_BasePage(
                base_page_ptr,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_28, basic_string<i8>);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = t_25.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_27.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    96,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_28.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ptr, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_28.live()
                    }),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_const_ReadOnlyPage_BasePage_BasePage_ref(
                base_page_ref,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_29, Message);
                rt::temp!(t_32, basic_string<i8>);
                rt::temp!(t_31, AssertHelper);
                Message::ctor(t_29.p());
                let a_30 = t_29.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_31.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    97,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_32.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(base_page_ref, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_32.live()
                    }),
                );
                AssertHelper::op_assign(t_31.live(), a_30);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_210f(
                const_base_page_ptr,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_33, Message);
                rt::temp!(t_36, basic_string<i8>);
                rt::temp!(t_35, AssertHelper);
                Message::ctor(t_33.p());
                let a_34 = t_33.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_35.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    99,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_36.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(const_base_page_ptr, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_36.live()
                    }),
                );
                AssertHelper::op_assign(t_35.live(), a_34);
            }
        }
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(TryCast_95b6(
                const_base_page_ref,
                &raw mut const_out_normal_page,
            )),
            expected_result: false,
        };
        let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_37, Message);
                rt::temp!(t_40, basic_string<i8>);
                rt::temp!(t_39, AssertHelper);
                Message::ctor(t_37.p());
                let a_38 = t_37.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_39.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                    101,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_40.p(),
                            &raw const gtest_are_.assertion_result,
                            c"TryCast<const PageType>(const_base_page_ref, &const_out_normal_page)".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_40.live()
                    }),
                );
                AssertHelper::op_assign(t_39.live(), a_38);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTest_ReadOnlyPage_Test {
    pub base: WithContextMixin<TestWithIsolate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTest_ReadOnlyPage_Test_vtable {
    pub destroy: unsafe fn(*mut PageCastingTest_ReadOnlyPage_Test),
    pub delete: unsafe fn(*mut PageCastingTest_ReadOnlyPage_Test),
    pub SetUp: unsafe fn(*mut PageCastingTest_ReadOnlyPage_Test),
    pub TearDown: unsafe fn(*mut PageCastingTest_ReadOnlyPage_Test),
    pub TestBody: unsafe fn(*mut PageCastingTest_ReadOnlyPage_Test),
    pub Setup: unsafe fn(*mut PageCastingTest_ReadOnlyPage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageCastingTest_ReadOnlyPage_Test_VTABLE: rt::Const<
    (rt::VTable<PageCastingTest_ReadOnlyPage_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageCastingTest_ReadOnlyPage_Test_vtable {
        destroy: PageCastingTest_ReadOnlyPage_Test::dtor,
        delete: |p0| unsafe {
            PageCastingTest_ReadOnlyPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageCastingTest_ReadOnlyPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageCastingTest_ReadOnlyPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithIsolate>::v8_ctor_6507f(this as *mut WithContextMixin<TestWithIsolate>);
        *(this as *mut *const rt::Table) =
            &raw const PageCastingTest_ReadOnlyPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let base_page_ptr = MemoryChunk::Metadata(MemoryChunk::FromAddress(ReadOnlySpace::FirstPageAddress(
            Heap::read_only_space(heap),
        )));
        ExpectAllowedCast_ReadOnlyPage(base_page_ptr);
        ExpectProhibitedCast_MutablePage(base_page_ptr);
        ExpectProhibitedCast_NormalPage(base_page_ptr);
        ExpectProhibitedCast_LargePage(base_page_ptr);
    }
}

pub static PageCastingTest_ReadOnlyPage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageCastingTest_ReadOnlyPage_Test_test_info_() {
    *PageCastingTest_ReadOnlyPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a88e_fa88e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageCastingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReadOnlyPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver::<WithContextMixin<TestWithIsolate>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<WithContextMixin<TestWithIsolate>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                104,
            ),
            __Cr_unique_ptr_a88e_fa88e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageCastingTest_ReadOnlyPage_Test>>(TestFactoryImpl::<
                    PageCastingTest_ReadOnlyPage_Test,
                >::internal_new_b77ca(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageCastingTest_ReadOnlyPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithIsolate>::v8_dtor_59c8f(this as *mut WithContextMixin<TestWithIsolate>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTest_NewSpacePage_Test {
    pub base: WithContextMixin<TestWithIsolate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTest_NewSpacePage_Test_vtable {
    pub destroy: unsafe fn(*mut PageCastingTest_NewSpacePage_Test),
    pub delete: unsafe fn(*mut PageCastingTest_NewSpacePage_Test),
    pub SetUp: unsafe fn(*mut PageCastingTest_NewSpacePage_Test),
    pub TearDown: unsafe fn(*mut PageCastingTest_NewSpacePage_Test),
    pub TestBody: unsafe fn(*mut PageCastingTest_NewSpacePage_Test),
    pub Setup: unsafe fn(*mut PageCastingTest_NewSpacePage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageCastingTest_NewSpacePage_Test_VTABLE: rt::Const<
    (rt::VTable<PageCastingTest_NewSpacePage_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageCastingTest_NewSpacePage_Test_vtable {
        destroy: PageCastingTest_NewSpacePage_Test::dtor,
        delete: |p0| unsafe {
            PageCastingTest_NewSpacePage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageCastingTest_NewSpacePage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageCastingTest_NewSpacePage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithIsolate>::v8_ctor_6507f(this as *mut WithContextMixin<TestWithIsolate>);
        *(this as *mut *const rt::Table) =
            &raw const PageCastingTest_NewSpacePage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        if Heap::new_space(heap).is_null() {
            return;
        }
        let this_1 = Heap::new_space(heap) as *mut Space;
        let base_page_ptr = ((**(this_1 as *const *const Space_vtable)).first_page)(this_1) as *mut BasePage;
        ExpectProhibitedCast_ReadOnlyPage(base_page_ptr);
        ExpectAllowedCast_MutablePage(base_page_ptr);
        ExpectAllowedCast_NormalPage(base_page_ptr);
        ExpectProhibitedCast_LargePage(base_page_ptr);
    }
}

pub static PageCastingTest_NewSpacePage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageCastingTest_NewSpacePage_Test_test_info_() {
    *PageCastingTest_NewSpacePage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7502);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageCastingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NewSpacePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver::<WithContextMixin<TestWithIsolate>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<WithContextMixin<TestWithIsolate>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                115,
            ),
            unique_ptr_7502::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageCastingTest_NewSpacePage_Test>>(TestFactoryImpl::<
                    PageCastingTest_NewSpacePage_Test,
                >::internal_new_ec5dd(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageCastingTest_NewSpacePage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithIsolate>::v8_dtor_59c8f(this as *mut WithContextMixin<TestWithIsolate>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTest_OldSpacePage_Test {
    pub base: WithContextMixin<TestWithIsolate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTest_OldSpacePage_Test_vtable {
    pub destroy: unsafe fn(*mut PageCastingTest_OldSpacePage_Test),
    pub delete: unsafe fn(*mut PageCastingTest_OldSpacePage_Test),
    pub SetUp: unsafe fn(*mut PageCastingTest_OldSpacePage_Test),
    pub TearDown: unsafe fn(*mut PageCastingTest_OldSpacePage_Test),
    pub TestBody: unsafe fn(*mut PageCastingTest_OldSpacePage_Test),
    pub Setup: unsafe fn(*mut PageCastingTest_OldSpacePage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PageCastingTest_OldSpacePage_Test_VTABLE: rt::Const<
    (rt::VTable<PageCastingTest_OldSpacePage_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageCastingTest_OldSpacePage_Test_vtable {
        destroy: PageCastingTest_OldSpacePage_Test::dtor,
        delete: |p0| unsafe {
            PageCastingTest_OldSpacePage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PageCastingTest_OldSpacePage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PageCastingTest_OldSpacePage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithIsolate>::v8_ctor_6507f(this as *mut WithContextMixin<TestWithIsolate>);
        *(this as *mut *const rt::Table) =
            &raw const PageCastingTest_OldSpacePage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let this_1 = Heap::old_space(heap) as *mut PagedSpaceBase;
        let base_page_ptr = PagedSpaceBase::first_page(this_1) as *mut BasePage;
        ExpectProhibitedCast_ReadOnlyPage(base_page_ptr);
        ExpectAllowedCast_MutablePage(base_page_ptr);
        ExpectAllowedCast_NormalPage(base_page_ptr);
        ExpectProhibitedCast_LargePage(base_page_ptr);
    }
}

pub static PageCastingTest_OldSpacePage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PageCastingTest_OldSpacePage_Test_test_info_() {
    *PageCastingTest_OldSpacePage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c63f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PageCastingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OldSpacePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver::<WithContextMixin<TestWithIsolate>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<WithContextMixin<TestWithIsolate>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/page-casting-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_c63f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PageCastingTest_OldSpacePage_Test>>(TestFactoryImpl::<
                    PageCastingTest_OldSpacePage_Test,
                >::internal_new_a98fb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageCastingTest_OldSpacePage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithIsolate>::v8_dtor_59c8f(this as *mut WithContextMixin<TestWithIsolate>);
    }
}
