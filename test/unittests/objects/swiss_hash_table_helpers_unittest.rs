// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-hash-table-helpers-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::objects::swiss_hash_table_helpers::{
    GroupPortableImpl, GroupSse2Impl, GroupSse2Polyfill, kDeleted, kEmpty, kSentinel,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre, ElementsAre_i32, ElementsAre_i32_i32, ElementsAre_i32_i32_i32, ElementsAre_i32_i32_i32_i32_i32_i32,
    MakePredicateFormatterFromMatcher_1d67, MakePredicateFormatterFromMatcher_236f,
    MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple,
    MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32,
    MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32, PredicateFormatterFromMatcher_744d,
    PredicateFormatterFromMatcher_ElementsAreMatcher_tuple, PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32,
    PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32, PredicateFormatterFromMatcher_fe48,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GenerateNames_f320, TypeParameterizedTest_2796, TypeParameterizedTest_38d9, TypeParameterizedTest_a91f,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::CodeLocation;
use crate::third_party::googletest::src::googletest::src::gtest::GetBoolAssertionFailureMessage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_GroupPortableImpl {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_GroupPortableImpl_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_GroupPortableImpl),
    pub delete: unsafe fn(*mut SwissTableGroupTest_GroupPortableImpl),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_GroupPortableImpl),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_GroupPortableImpl),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_GroupPortableImpl),
    pub Setup: unsafe fn(*mut SwissTableGroupTest_GroupPortableImpl) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_GroupPortableImpl_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_GroupPortableImpl_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_GroupPortableImpl_vtable {
        destroy: SwissTableGroupTest_GroupPortableImpl::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_GroupPortableImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_GroupPortableImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SwissTableGroupTest_GroupPortableImpl_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_GroupSse2Impl {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_GroupSse2Impl_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_GroupSse2Impl),
    pub delete: unsafe fn(*mut SwissTableGroupTest_GroupSse2Impl),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_GroupSse2Impl),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_GroupSse2Impl),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_GroupSse2Impl),
    pub Setup: unsafe fn(*mut SwissTableGroupTest_GroupSse2Impl) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_GroupSse2Impl_VTABLE: rt::Const<
    (rt::VTable<SwissTableGroupTest_GroupSse2Impl_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_GroupSse2Impl_vtable {
        destroy: SwissTableGroupTest_GroupSse2Impl::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_GroupSse2Impl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_GroupSse2Impl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SwissTableGroupTest_GroupSse2Impl_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_GroupSse2Polyfill {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_GroupSse2Polyfill_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_GroupSse2Polyfill),
    pub delete: unsafe fn(*mut SwissTableGroupTest_GroupSse2Polyfill),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_GroupSse2Polyfill),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_GroupSse2Polyfill),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_GroupSse2Polyfill),
    pub Setup: unsafe fn(*mut SwissTableGroupTest_GroupSse2Polyfill) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_GroupSse2Polyfill_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_GroupSse2Polyfill_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_GroupSse2Polyfill_vtable {
        destroy: SwissTableGroupTest_GroupSse2Polyfill::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_GroupSse2Polyfill::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_GroupSse2Polyfill {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SwissTableGroupTest_GroupSse2Polyfill_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl {
    pub base: SwissTableGroupTest_GroupPortableImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl),
    pub delete: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl),
    pub Setup: unsafe fn(
        *mut SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl_vtable {
        destroy: SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SwissTableGroupTest_GroupPortableImpl::ctor(this as *mut SwissTableGroupTest_GroupPortableImpl);
        (*this).base.base.vptr =
            &raw const SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h: u8 = 0;
        while h != 128 {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_BitMask_usize_8_3_0(
                        GroupPortableImpl::new(
                            SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl_TestBody_kEmptyGroup.p() as *const i8,
                        )
                        .Match(h),
                    ),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                                __size_: 65,
                            },
                            36,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TypeParam{kEmptyGroup}.Match(h)".as_ptr(),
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
            h = h.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SwissTableGroupTest_GroupPortableImpl::dtor(this as *mut SwissTableGroupTest_GroupPortableImpl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl {
    pub base: SwissTableGroupTest_GroupSse2Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl),
    pub delete: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl),
    pub Setup:
        unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl_vtable {
        destroy: SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Impl::ctor(this as *mut SwissTableGroupTest_GroupSse2Impl);
        (*this).base.base.vptr =
            &raw const SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h: u8 = 0;
        while h != 128 {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_BitMask_u32_16_0(
                        GroupSse2Impl::new(
                            SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl_TestBody_kEmptyGroup.p() as *const i8
                        )
                        .Match(h),
                    ),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                                __size_: 65,
                            },
                            36,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TypeParam{kEmptyGroup}.Match(h)".as_ptr(),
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
            h = h.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Impl::dtor(this as *mut SwissTableGroupTest_GroupSse2Impl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill {
    pub base: SwissTableGroupTest_GroupSse2Polyfill,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill),
    pub delete: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill),
    pub Setup: unsafe fn(
        *mut SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill_vtable {
        destroy: SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Polyfill::ctor(this as *mut SwissTableGroupTest_GroupSse2Polyfill);
        (*this).base.base.vptr =
            &raw const SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h: u8 = 0;
        while h != 128 {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_BitMask_u32_16_0(
                        GroupSse2Polyfill::new(
                            SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill_TestBody_kEmptyGroup.p() as *const i8,
                        )
                        .Match(h),
                    ),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                                __size_: 65,
                            },
                            36,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TypeParam{kEmptyGroup}.Match(h)".as_ptr(),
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
            h = h.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Polyfill::dtor(this as *mut SwissTableGroupTest_GroupSse2Polyfill);
    }
}

pub static gtest_SwissTableGroupTest_EmptyGroup_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_SwissTableGroupTest_EmptyGroup_registered_() {
    *gtest_SwissTableGroupTest_EmptyGroup_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_2796::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    31,
                );
                t_1.live()
            },
            c"SwissTableGroupTest".as_ptr(),
            c"EmptyGroup".as_ptr(),
            0,
            {
                GenerateNames_f320(t_3.p());
                t_3.live()
            },
        )
    };
}

pub static SwissTableGroupTest_EmptyGroup_Test_GroupPortableImpl_TestBody_kEmptyGroup: rt::Const<[i8; 16]> =
    rt::Const::new([
        kSentinel, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty,
        kEmpty, kEmpty, kEmpty,
    ]);

pub static SwissTableGroupTest_EmptyGroup_Test_GroupSse2Impl_TestBody_kEmptyGroup: rt::Const<[i8; 16]> =
    rt::Const::new([
        kSentinel, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty,
        kEmpty, kEmpty, kEmpty,
    ]);

pub static SwissTableGroupTest_EmptyGroup_Test_GroupSse2Polyfill_TestBody_kEmptyGroup: rt::Const<[i8; 16]> =
    rt::Const::new([
        kSentinel, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty, kEmpty,
        kEmpty, kEmpty, kEmpty,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_Match_Test_GroupPortableImpl {
    pub base: SwissTableGroupTest_GroupPortableImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_Match_Test_GroupPortableImpl_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupPortableImpl),
    pub delete: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupPortableImpl),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupPortableImpl),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupPortableImpl),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupPortableImpl),
    pub Setup:
        unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupPortableImpl) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_Match_Test_GroupPortableImpl_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_Match_Test_GroupPortableImpl_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_Match_Test_GroupPortableImpl_vtable {
        destroy: SwissTableGroupTest_Match_Test_GroupPortableImpl::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_Match_Test_GroupPortableImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissTableGroupTest_Match_Test_GroupPortableImpl::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_Match_Test_GroupPortableImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SwissTableGroupTest_GroupPortableImpl::ctor(this as *mut SwissTableGroupTest_GroupPortableImpl);
        (*this).base.base.vptr =
            &raw const SwissTableGroupTest_Match_Test_GroupPortableImpl_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if GroupPortableImpl::kWidth == 16 {
            let mut group: [i8; 16] = [kEmpty, 1, kDeleted, 3, kEmpty, 5, kSentinel, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple::call_BitMask_usize_8_3(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple(ElementsAre()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).Match(0),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            43,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_744d::call_BitMask_usize_8_3(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_236f(ElementsAre_i32_i32_i32_i32_i32_i32(1, 11, 12, 13, 14, 15)),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).Match(1),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_usize_8_3(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(3, 10)),
                    c"TypeParam{group}.Match(3)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).Match(3),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_usize_8_3(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(5, 9)),
                    c"TypeParam{group}.Match(5)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).Match(5),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_usize_8_3(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(7, 8)),
                    c"TypeParam{group}.Match(7)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).Match(7),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        } else if GroupPortableImpl::kWidth == 8 {
            let mut group: [i8; 8] = [kEmpty, 1, 2, kDeleted, 2, 1, kSentinel, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple::call_BitMask_usize_8_3(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple(ElementsAre()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).Match(0),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            50,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_fe48::call_BitMask_usize_8_3(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(1, 5, 7)),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).Match(1),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_usize_8_3(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(2, 4)),
                    c"TypeParam{group}.Match(2)".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).Match(2),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        } else {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = Message::op_shl_usize(
                    Message::testing_op_shl_i8_array_i8_array_ref_132_103b2(
                        t_25.live(),
                        c"No test coverage for kWidth==".as_ptr() as *const [i8; 30],
                    ),
                    GroupPortableImpl::kWidth,
                ) as *const Message;
                AssertHelper::ctor(
                    t_27.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    54,
                    c"Failed".as_ptr(),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SwissTableGroupTest_GroupPortableImpl::dtor(this as *mut SwissTableGroupTest_GroupPortableImpl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_Match_Test_GroupSse2Impl {
    pub base: SwissTableGroupTest_GroupSse2Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_Match_Test_GroupSse2Impl_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Impl),
    pub delete: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Impl),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Impl),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Impl),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Impl),
    pub Setup: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Impl) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_Match_Test_GroupSse2Impl_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_Match_Test_GroupSse2Impl_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_Match_Test_GroupSse2Impl_vtable {
        destroy: SwissTableGroupTest_Match_Test_GroupSse2Impl::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_Match_Test_GroupSse2Impl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissTableGroupTest_Match_Test_GroupSse2Impl::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_Match_Test_GroupSse2Impl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Impl::ctor(this as *mut SwissTableGroupTest_GroupSse2Impl);
        (*this).base.base.vptr =
            &raw const SwissTableGroupTest_Match_Test_GroupSse2Impl_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if GroupSse2Impl::kWidth == 16 {
            let mut group: [i8; 16] = [kEmpty, 1, kDeleted, 3, kEmpty, 5, kSentinel, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple(ElementsAre()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).Match(0),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            43,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_744d::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_236f(ElementsAre_i32_i32_i32_i32_i32_i32(1, 11, 12, 13, 14, 15)),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).Match(1),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(3, 10)),
                    c"TypeParam{group}.Match(3)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).Match(3),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(5, 9)),
                    c"TypeParam{group}.Match(5)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).Match(5),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(7, 8)),
                    c"TypeParam{group}.Match(7)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).Match(7),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        } else if GroupSse2Impl::kWidth == 8 {
            let mut group: [i8; 8] = [kEmpty, 1, 2, kDeleted, 2, 1, kSentinel, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple(ElementsAre()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).Match(0),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            50,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_fe48::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(1, 5, 7)),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).Match(1),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(2, 4)),
                    c"TypeParam{group}.Match(2)".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).Match(2),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        } else {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = Message::op_shl_usize(
                    Message::testing_op_shl_i8_array_i8_array_ref_132_103b2(
                        t_25.live(),
                        c"No test coverage for kWidth==".as_ptr() as *const [i8; 30],
                    ),
                    GroupSse2Impl::kWidth,
                ) as *const Message;
                AssertHelper::ctor(
                    t_27.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    54,
                    c"Failed".as_ptr(),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Impl::dtor(this as *mut SwissTableGroupTest_GroupSse2Impl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_Match_Test_GroupSse2Polyfill {
    pub base: SwissTableGroupTest_GroupSse2Polyfill,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_Match_Test_GroupSse2Polyfill_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Polyfill),
    pub delete: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Polyfill),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Polyfill),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Polyfill),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Polyfill),
    pub Setup:
        unsafe fn(*mut SwissTableGroupTest_Match_Test_GroupSse2Polyfill) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_Match_Test_GroupSse2Polyfill_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_Match_Test_GroupSse2Polyfill_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_Match_Test_GroupSse2Polyfill_vtable {
        destroy: SwissTableGroupTest_Match_Test_GroupSse2Polyfill::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_Match_Test_GroupSse2Polyfill::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissTableGroupTest_Match_Test_GroupSse2Polyfill::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_Match_Test_GroupSse2Polyfill {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Polyfill::ctor(this as *mut SwissTableGroupTest_GroupSse2Polyfill);
        (*this).base.base.vptr =
            &raw const SwissTableGroupTest_Match_Test_GroupSse2Polyfill_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if GroupSse2Polyfill::kWidth == 16 {
            let mut group: [i8; 16] = [kEmpty, 1, kDeleted, 3, kEmpty, 5, kSentinel, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple(ElementsAre()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).Match(0),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            43,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_744d::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_236f(ElementsAre_i32_i32_i32_i32_i32_i32(1, 11, 12, 13, 14, 15)),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).Match(1),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(3, 10)),
                    c"TypeParam{group}.Match(3)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).Match(3),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(5, 9)),
                    c"TypeParam{group}.Match(5)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).Match(5),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(7, 8)),
                    c"TypeParam{group}.Match(7)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).Match(7),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        } else if GroupSse2Polyfill::kWidth == 8 {
            let mut group: [i8; 8] = [kEmpty, 1, 2, kDeleted, 2, 1, kSentinel, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple(ElementsAre()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).Match(0),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            50,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_fe48::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(1, 5, 7)),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).Match(1),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(2, 4)),
                    c"TypeParam{group}.Match(2)".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).Match(2),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        } else {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = Message::op_shl_usize(
                    Message::testing_op_shl_i8_array_i8_array_ref_132_103b2(
                        t_25.live(),
                        c"No test coverage for kWidth==".as_ptr() as *const [i8; 30],
                    ),
                    GroupSse2Polyfill::kWidth,
                ) as *const Message;
                AssertHelper::ctor(
                    t_27.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    54,
                    c"Failed".as_ptr(),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Polyfill::dtor(this as *mut SwissTableGroupTest_GroupSse2Polyfill);
    }
}

pub static gtest_SwissTableGroupTest_Match_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_SwissTableGroupTest_Match_registered_() {
    *gtest_SwissTableGroupTest_Match_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_38d9::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    39,
                );
                t_1.live()
            },
            c"SwissTableGroupTest".as_ptr(),
            c"Match".as_ptr(),
            0,
            {
                GenerateNames_f320(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl {
    pub base: SwissTableGroupTest_GroupPortableImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl),
    pub delete: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl),
    pub Setup: unsafe fn(
        *mut SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl_vtable {
        destroy: SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SwissTableGroupTest_GroupPortableImpl::ctor(this as *mut SwissTableGroupTest_GroupPortableImpl);
        (*this).base.base.vptr =
            &raw const SwissTableGroupTest_MatchEmpty_Test_GroupPortableImpl_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if GroupPortableImpl::kWidth == 16 {
            let mut group: [i8; 16] = [kEmpty, 1, kDeleted, 3, kEmpty, 5, kSentinel, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_usize_8_3(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(0, 4)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).MatchEmpty(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        } else if GroupPortableImpl::kWidth == 8 {
            let mut group: [i8; 8] = [kEmpty, 1, 2, kDeleted, 2, 1, kSentinel, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32::call_BitMask_usize_8_3(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32(ElementsAre_i32(0)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupPortableImpl::new(&raw mut group as *const i8).MatchEmpty(),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        } else {
            {
                rt::temp!(t_7, Message);
                rt::temp!(t_9, AssertHelper);
                Message::ctor(t_7.p());
                let a_8 = Message::op_shl_usize(
                    Message::testing_op_shl_i8_array_i8_array_ref_132_103b2(
                        t_7.live(),
                        c"No test coverage for kWidth==".as_ptr() as *const [i8; 30],
                    ),
                    GroupPortableImpl::kWidth,
                ) as *const Message;
                AssertHelper::ctor(
                    t_9.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    67,
                    c"Failed".as_ptr(),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SwissTableGroupTest_GroupPortableImpl::dtor(this as *mut SwissTableGroupTest_GroupPortableImpl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl {
    pub base: SwissTableGroupTest_GroupSse2Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl),
    pub delete: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl),
    pub Setup:
        unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl_vtable {
        destroy: SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Impl::ctor(this as *mut SwissTableGroupTest_GroupSse2Impl);
        (*this).base.base.vptr =
            &raw const SwissTableGroupTest_MatchEmpty_Test_GroupSse2Impl_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if GroupSse2Impl::kWidth == 16 {
            let mut group: [i8; 16] = [kEmpty, 1, kDeleted, 3, kEmpty, 5, kSentinel, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(0, 4)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).MatchEmpty(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        } else if GroupSse2Impl::kWidth == 8 {
            let mut group: [i8; 8] = [kEmpty, 1, 2, kDeleted, 2, 1, kSentinel, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32(ElementsAre_i32(0)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupSse2Impl::new(&raw mut group as *const i8).MatchEmpty(),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        } else {
            {
                rt::temp!(t_7, Message);
                rt::temp!(t_9, AssertHelper);
                Message::ctor(t_7.p());
                let a_8 = Message::op_shl_usize(
                    Message::testing_op_shl_i8_array_i8_array_ref_132_103b2(
                        t_7.live(),
                        c"No test coverage for kWidth==".as_ptr() as *const [i8; 30],
                    ),
                    GroupSse2Impl::kWidth,
                ) as *const Message;
                AssertHelper::ctor(
                    t_9.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    67,
                    c"Failed".as_ptr(),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Impl::dtor(this as *mut SwissTableGroupTest_GroupSse2Impl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill {
    pub base: SwissTableGroupTest_GroupSse2Polyfill,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill_vtable {
    pub destroy: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill),
    pub delete: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill),
    pub SetUp: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill),
    pub TearDown: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill),
    pub TestBody: unsafe fn(*mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill),
    pub Setup: unsafe fn(
        *mut SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill_vtable {
        destroy: SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill::dtor,
        delete: |p0| unsafe {
            SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Polyfill::ctor(this as *mut SwissTableGroupTest_GroupSse2Polyfill);
        (*this).base.base.vptr =
            &raw const SwissTableGroupTest_MatchEmpty_Test_GroupSse2Polyfill_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if GroupSse2Polyfill::kWidth == 16 {
            let mut group: [i8; 16] = [kEmpty, 1, kDeleted, 3, kEmpty, 5, kSentinel, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(0, 4)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).MatchEmpty(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        } else if GroupSse2Polyfill::kWidth == 8 {
            let mut group: [i8; 8] = [kEmpty, 1, 2, kDeleted, 2, 1, kSentinel, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32::call_BitMask_u32_16(
                    &raw mut gtest_ar,
                    &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32(ElementsAre_i32(0)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &GroupSse2Polyfill::new(&raw mut group as *const i8).MatchEmpty(),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        } else {
            {
                rt::temp!(t_7, Message);
                rt::temp!(t_9, AssertHelper);
                Message::ctor(t_7.p());
                let a_8 = Message::op_shl_usize(
                    Message::testing_op_shl_i8_array_i8_array_ref_132_103b2(
                        t_7.live(),
                        c"No test coverage for kWidth==".as_ptr() as *const [i8; 30],
                    ),
                    GroupSse2Polyfill::kWidth,
                ) as *const Message;
                AssertHelper::ctor(
                    t_9.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    67,
                    c"Failed".as_ptr(),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SwissTableGroupTest_GroupSse2Polyfill::dtor(this as *mut SwissTableGroupTest_GroupSse2Polyfill);
    }
}

pub static gtest_SwissTableGroupTest_MatchEmpty_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_SwissTableGroupTest_MatchEmpty_registered_() {
    *gtest_SwissTableGroupTest_MatchEmpty_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_a91f::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    58,
                );
                t_1.live()
            },
            c"SwissTableGroupTest".as_ptr(),
            c"MatchEmpty".as_ptr(),
            0,
            {
                GenerateNames_f320(t_3.p());
                t_3.live()
            },
        )
    };
}
