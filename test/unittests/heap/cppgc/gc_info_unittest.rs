// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/gc-info-unittest.cc

use crate::include::cppgc::internal::gc_info::{
    GCInfo, GCInfoTrait, MAX_GC_INFO_INDEX_STATIC, MIN_GC_INFO_INDEX_STATIC, START_GC_INFO_SECTION,
    STOP_GC_INFO_SECTION,
};
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::lib::memory::{
    UniquePtrDummy, UniquePtrGCInfoTraitTestFoldingMatchesTest, UniquePtrGCInfoTraitTestIndexInBoundsTest,
    UniquePtrGCInfoTraitTestSectionBoundariesTest,
    UniquePtrGCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest,
    UniquePtrGCInfoTraitTestTraitReturnsSameIndexForSameTypeTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_u16, cmp_helper_gt_u32, cmp_helper_gt_usize_u32, cmp_helper_le_u16_u16, cmp_helper_le_u16_usize,
    cmp_helper_lt_gc_info, cmp_helper_ne_u16,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_gc_info_trait_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

// Tests using the global table and GCInfoTrait.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest {
    pub base: TestWithPlatform,
}

impl GCInfoTraitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const GC_INFO_TRAIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestVtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTest),
    pub delete: unsafe fn(*mut GCInfoTraitTest),
    pub set_up: unsafe fn(*mut GCInfoTraitTest),
    pub tear_down: unsafe fn(*mut GCInfoTraitTest),
    pub test_body: unsafe fn(*mut GCInfoTraitTest),
    pub setup: unsafe fn(*mut GCInfoTraitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INFO_TRAIT_TEST_VTABLE: rt::Const<(rt::VTable<GCInfoTraitTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTestVtable {
        destroy: GCInfoTraitTest::destroy,
        delete: |p0| unsafe {
            GCInfoTraitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherBasicType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestIndexInBoundsTest {
    pub base: GCInfoTraitTest,
}

impl GCInfoTraitTestIndexInBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let index = GCInfoTrait::<BasicType>::index();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_u16(
                &raw mut gtest_ar,
                c"kMaxGCInfoIndex".as_ptr(),
                c"index".as_ptr(),
                MAX_GC_INFO_INDEX_STATIC.p(),
                &raw const index,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_u16_u16(
                &raw mut gtest_ar,
                c"kMinGCInfoIndex".as_ptr(),
                c"index".as_ptr(),
                MIN_GC_INFO_INDEX_STATIC.p(),
                &raw const index,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        165,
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
        rt::temp!(t_4, UniquePtrGCInfoTraitTestIndexInBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCInfoTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IndexInBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            get_type_id_gc_info_trait_test(),
            SuiteApiResolver::<GCInfoTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrGCInfoTraitTestIndexInBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCInfoTraitTestIndexInBoundsTest>>(TestFactoryImplVtable::<GCInfoTraitTestIndexInBoundsTest>::new_gc_info_trait_test_index_in_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInfoTraitTestIndexInBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCInfoTraitTest::construct(this as *mut GCInfoTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_INFO_TRAIT_TEST_INDEX_IN_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCInfoTraitTest::destroy(this as *mut GCInfoTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestIndexInBoundsTestVtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTestIndexInBoundsTest),
    pub delete: unsafe fn(*mut GCInfoTraitTestIndexInBoundsTest),
    pub set_up: unsafe fn(*mut GCInfoTraitTestIndexInBoundsTest),
    pub tear_down: unsafe fn(*mut GCInfoTraitTestIndexInBoundsTest),
    pub test_body: unsafe fn(*mut GCInfoTraitTestIndexInBoundsTest),
    pub setup: unsafe fn(*mut GCInfoTraitTestIndexInBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INFO_TRAIT_TEST_INDEX_IN_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<GCInfoTraitTestIndexInBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTestIndexInBoundsTestVtable {
        destroy: GCInfoTraitTestIndexInBoundsTest::destroy,
        delete: |p0| unsafe {
            GCInfoTraitTestIndexInBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCInfoTraitTestIndexInBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest {
    pub base: GCInfoTraitTest,
}

impl GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let index1 = GCInfoTrait::<BasicType>::index();
        let index2 = GCInfoTrait::<BasicType>::index();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"index1".as_ptr(),
                c"index2".as_ptr(),
                &raw const index1,
                &raw const index2,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_INFO_TRAIT_TEST_TRAIT_RETURNS_SAME_INDEX_FOR_SAME_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_info_trait_test_trait_returns_same_index_for_same_type_test_test_info() {
    *GC_INFO_TRAIT_TEST_TRAIT_RETURNS_SAME_INDEX_FOR_SAME_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCInfoTraitTestTraitReturnsSameIndexForSameTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCInfoTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TraitReturnsSameIndexForSameType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            get_type_id_gc_info_trait_test(),
            SuiteApiResolver::<GCInfoTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                168,
            ),
            UniquePtrGCInfoTraitTestTraitReturnsSameIndexForSameTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest>>(TestFactoryImplVtable::<GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest>::new_gc_info_trait_test_trait_returns_same_index_for_same_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCInfoTraitTest::construct(this as *mut GCInfoTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_INFO_TRAIT_TEST_TRAIT_RETURNS_SAME_INDEX_FOR_SAME_TYPE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCInfoTraitTest::destroy(this as *mut GCInfoTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestTraitReturnsSameIndexForSameTypeTestVtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest),
    pub delete: unsafe fn(*mut GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest),
    pub set_up: unsafe fn(*mut GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest),
    pub tear_down: unsafe fn(*mut GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest),
    pub test_body: unsafe fn(*mut GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest),
    pub setup:
        unsafe fn(*mut GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INFO_TRAIT_TEST_TRAIT_RETURNS_SAME_INDEX_FOR_SAME_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCInfoTraitTestTraitReturnsSameIndexForSameTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTestTraitReturnsSameIndexForSameTypeTestVtable {
        destroy: GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest::destroy,
        delete: |p0| unsafe {
            GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest {
    pub base: GCInfoTraitTest,
}

impl GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let index1 = GCInfoTrait::<BasicType>::index();
        let index2 = GCInfoTrait::<OtherBasicType>::index();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_u16(
                &raw mut gtest_ar,
                c"index1".as_ptr(),
                c"index2".as_ptr(),
                &raw const index1,
                &raw const index2,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_INFO_TRAIT_TEST_TRAIT_RETURNS_DIFFERENT_INDEX_FOR_DIFFERENT_TYPES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_gc_info_trait_test_trait_returns_different_index_for_different_types_test_test_info() {
    *GC_INFO_TRAIT_TEST_TRAIT_RETURNS_DIFFERENT_INDEX_FOR_DIFFERENT_TYPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCInfoTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TraitReturnsDifferentIndexForDifferentTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            get_type_id_gc_info_trait_test(),
            SuiteApiResolver::<GCInfoTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                174,
            ),
            UniquePtrGCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest>>(TestFactoryImplVtable::<GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest>::new_gc_info_trait_test_trait_returns_different_index_for_different_types_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCInfoTraitTest::construct(this as *mut GCInfoTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_INFO_TRAIT_TEST_TRAIT_RETURNS_DIFFERENT_INDEX_FOR_DIFFERENT_TYPES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCInfoTraitTest::destroy(this as *mut GCInfoTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTestVtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest),
    pub delete: unsafe fn(*mut GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest),
    pub set_up: unsafe fn(*mut GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest),
    pub tear_down: unsafe fn(*mut GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest),
    pub test_body: unsafe fn(*mut GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest),
    pub setup: unsafe fn(
        *mut GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INFO_TRAIT_TEST_TRAIT_RETURNS_DIFFERENT_INDEX_FOR_DIFFERENT_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTestVtable {
        destroy: GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest::destroy,
        delete: |p0| unsafe {
            GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestSectionBoundariesTest {
    pub base: GCInfoTraitTest,
}

impl GCInfoTraitTestSectionBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_gc_info(
                &raw mut gtest_ar,
                c"__start_gc_info_section".as_ptr(),
                c"__stop_gc_info_section".as_ptr(),
                START_GC_INFO_SECTION.p(),
                STOP_GC_INFO_SECTION.p(),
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let num_infos =
            rt::ptr_diff(STOP_GC_INFO_SECTION.p() as *const GCInfo, START_GC_INFO_SECTION.p() as *const GCInfo)
                as usize;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_u32(&raw mut gtest_ar, c"num_infos".as_ptr(), c"0u".as_ptr(), &raw const num_infos, &0);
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let basic_index = GCInfoTrait::<BasicType>::index();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_u32(&raw mut gtest_ar, c"basic_index".as_ptr(), c"0u".as_ptr(), &raw const basic_index, &0);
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_u16_usize(
                &raw mut gtest_ar,
                c"basic_index".as_ptr(),
                c"num_infos".as_ptr(),
                &raw const basic_index,
                &raw const num_infos,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let basic_info = (START_GC_INFO_SECTION.p() as *const GCInfo).offset((basic_index as i32 - 1) as isize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_fn(
                &raw mut gtest_ar,
                c"TraceTrait<BasicType>::Trace".as_ptr(),
                c"basic_info.trace".as_ptr(),
                Some(TraceTraitBase::<BasicType>::trace_basic_type),
                &raw const (*basic_info).trace,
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_INFO_TRAIT_TEST_SECTION_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_info_trait_test_section_boundaries_test_test_info() {
    *GC_INFO_TRAIT_TEST_SECTION_BOUNDARIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCInfoTraitTestSectionBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCInfoTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SectionBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    181,
                );
                t_2.live()
            },
            get_type_id_gc_info_trait_test(),
            SuiteApiResolver::<GCInfoTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                181,
            ),
            UniquePtrGCInfoTraitTestSectionBoundariesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCInfoTraitTestSectionBoundariesTest>>(TestFactoryImplVtable::<GCInfoTraitTestSectionBoundariesTest>::new_gc_info_trait_test_section_boundaries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInfoTraitTestSectionBoundariesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCInfoTraitTest::construct(this as *mut GCInfoTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_INFO_TRAIT_TEST_SECTION_BOUNDARIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCInfoTraitTest::destroy(this as *mut GCInfoTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestSectionBoundariesTestVtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTestSectionBoundariesTest),
    pub delete: unsafe fn(*mut GCInfoTraitTestSectionBoundariesTest),
    pub set_up: unsafe fn(*mut GCInfoTraitTestSectionBoundariesTest),
    pub tear_down: unsafe fn(*mut GCInfoTraitTestSectionBoundariesTest),
    pub test_body: unsafe fn(*mut GCInfoTraitTestSectionBoundariesTest),
    pub setup: unsafe fn(*mut GCInfoTraitTestSectionBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INFO_TRAIT_TEST_SECTION_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<GCInfoTraitTestSectionBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTestSectionBoundariesTestVtable {
        destroy: GCInfoTraitTestSectionBoundariesTest::destroy,
        delete: |p0| unsafe {
            GCInfoTraitTestSectionBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCInfoTraitTestSectionBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithVirtualDestructor {
    pub vptr: *const rt::Table,
    pub non_trivially_destructible: UniquePtrDummy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithVirtualDestructorVtable {
    pub destroy: unsafe fn(*mut BaseWithVirtualDestructor),
    pub delete: unsafe fn(*mut BaseWithVirtualDestructor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChildOfBaseWithVirtualDestructor {
    pub base: BaseWithVirtualDestructor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChildOfBaseWithVirtualDestructorVtable {
    pub destroy: unsafe fn(*mut ChildOfBaseWithVirtualDestructor),
    pub delete: unsafe fn(*mut ChildOfBaseWithVirtualDestructor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestFoldingMatchesTest {
    pub base: GCInfoTraitTest,
}

impl GCInfoTraitTestFoldingMatchesTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_u16(
                &raw mut gtest_ar,
                c"GCInfoTrait<BaseWithVirtualDestructor>::Index()".as_ptr(),
                c"GCInfoTrait<ChildOfBaseWithVirtualDestructor>::Index()".as_ptr(),
                &GCInfoTrait::<BaseWithVirtualDestructor>::index(),
                &GCInfoTrait::<ChildOfBaseWithVirtualDestructor>::index(),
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
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                        345,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_INFO_TRAIT_TEST_FOLDING_MATCHES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_info_trait_test_folding_matches_test_test_info() {
    *GC_INFO_TRAIT_TEST_FOLDING_MATCHES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCInfoTraitTestFoldingMatchesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCInfoTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FoldingMatches".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    339,
                );
                t_2.live()
            },
            get_type_id_gc_info_trait_test(),
            SuiteApiResolver::<GCInfoTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                339,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".as_ptr(),
                339,
            ),
            UniquePtrGCInfoTraitTestFoldingMatchesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCInfoTraitTestFoldingMatchesTest>>(TestFactoryImplVtable::<GCInfoTraitTestFoldingMatchesTest>::new_gc_info_trait_test_folding_matches_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInfoTraitTestFoldingMatchesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCInfoTraitTest::construct(this as *mut GCInfoTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_INFO_TRAIT_TEST_FOLDING_MATCHES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCInfoTraitTest::destroy(this as *mut GCInfoTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTestFoldingMatchesTestVtable {
    pub destroy: unsafe fn(*mut GCInfoTraitTestFoldingMatchesTest),
    pub delete: unsafe fn(*mut GCInfoTraitTestFoldingMatchesTest),
    pub set_up: unsafe fn(*mut GCInfoTraitTestFoldingMatchesTest),
    pub tear_down: unsafe fn(*mut GCInfoTraitTestFoldingMatchesTest),
    pub test_body: unsafe fn(*mut GCInfoTraitTestFoldingMatchesTest),
    pub setup: unsafe fn(*mut GCInfoTraitTestFoldingMatchesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INFO_TRAIT_TEST_FOLDING_MATCHES_TEST_VTABLE: rt::Const<(
    rt::VTable<GCInfoTraitTestFoldingMatchesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInfoTraitTestFoldingMatchesTestVtable {
        destroy: GCInfoTraitTestFoldingMatchesTest::destroy,
        delete: |p0| unsafe {
            GCInfoTraitTestFoldingMatchesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCInfoTraitTestFoldingMatchesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
