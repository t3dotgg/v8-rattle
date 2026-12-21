// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/gc-info-unittest.cc

use std::ptr;
use crate::include::cppgc::internal::gc_info::{
    GCInfo, GCInfoTrait, MAX_GC_INFO_INDEX_STATIC, MIN_GC_INFO_INDEX_STATIC, START_GC_INFO_SECTION,
    STOP_GC_INFO_SECTION,
};
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::lib::memory::{
    UniquePtrGCInfoTraitTestFoldingMatchesTest, UniquePtrGCInfoTraitTestIndexInBoundsTest,
    UniquePtrGCInfoTraitTestSectionBoundariesTest,
    UniquePtrGCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest,
    UniquePtrGCInfoTraitTestTraitReturnsSameIndexForSameTypeTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_u16, cmp_helper_gt_u32, cmp_helper_le_u16_u16, cmp_helper_le_u16_usize, cmp_helper_lt_gc_info,
    cmp_helper_ne_u16,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_gc_info_trait_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2, expect_gt,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

// Tests using the global table and GCInfoTrait.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTraitTest {
    pub base: TestWithPlatform,
}

rt::derives!(GCInfoTraitTest, base: TestWithPlatform);

impl GCInfoTraitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_INFO_TRAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: GCInfoTraitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(GCInfoTraitTestIndexInBoundsTest, base: GCInfoTraitTest);

impl GCInfoTraitTestIndexInBoundsTest {
    pub unsafe fn test_body(&self) {
        let index = GCInfoTrait::<BasicType>::index();
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_u16(c"kMaxGCInfoIndex".p(), c"index".p(), MAX_GC_INFO_INDEX_STATIC.p(), index.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                        164,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_u16_u16(c"kMinGCInfoIndex".p(), c"index".p(), MIN_GC_INFO_INDEX_STATIC.p(), index.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                    165,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCInfoTraitTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IndexInBounds".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    162,
                ))
                .0,
            ),
            get_type_id_gc_info_trait_test(),
            SuiteApiResolver::<GCInfoTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                162,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                162,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCInfoTraitTestIndexInBoundsTest>(
                    TestFactoryImpl::<GCInfoTraitTestIndexInBoundsTest>::new_gc_info_trait_test_index_in_bounds_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCInfoTraitTestIndexInBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCInfoTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_INFO_TRAIT_TEST_INDEX_IN_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCInfoTraitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GCInfoTraitTestIndexInBoundsTestVtable {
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
pub struct GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest {
    pub base: GCInfoTraitTest,
}

rt::derives!(GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest, base: GCInfoTraitTest);

impl GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest {
    pub unsafe fn test_body(&self) {
        let index1 = GCInfoTrait::<BasicType>::index();
        let index2 = GCInfoTrait::<BasicType>::index();
        expect_eq_2!(
            index1.p(),
            index2.p(),
            u16,
            u16,
            c"index1",
            c"index2",
            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc",
            171
        );
    }
}

pub static GC_INFO_TRAIT_TEST_TRAIT_RETURNS_SAME_INDEX_FOR_SAME_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_info_trait_test_trait_returns_same_index_for_same_type_test_test_info() {
    *GC_INFO_TRAIT_TEST_TRAIT_RETURNS_SAME_INDEX_FOR_SAME_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCInfoTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"TraitReturnsSameIndexForSameType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 168)).0), get_type_id_gc_info_trait_test(), SuiteApiResolver::<GCInfoTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(), 168), SuiteApiResolver::<GCInfoTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(), 168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCInfoTraitTestTraitReturnsSameIndexForSameTypeTest>(TestFactoryImpl::<GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest>::new_gc_info_trait_test_trait_returns_same_index_for_same_type_test())).0).release().cast())
    };
}

impl GCInfoTraitTestTraitReturnsSameIndexForSameTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCInfoTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_INFO_TRAIT_TEST_TRAIT_RETURNS_SAME_INDEX_FOR_SAME_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCInfoTraitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GCInfoTraitTestTraitReturnsSameIndexForSameTypeTestVtable {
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
pub struct GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest {
    pub base: GCInfoTraitTest,
}

rt::derives!(GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest, base: GCInfoTraitTest);

impl GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest {
    pub unsafe fn test_body(&self) {
        let index1 = GCInfoTrait::<BasicType>::index();
        let index2 = GCInfoTrait::<OtherBasicType>::index();
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u16(c"index1".p(), c"index2".p(), index1.p(), index2.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                    177,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GC_INFO_TRAIT_TEST_TRAIT_RETURNS_DIFFERENT_INDEX_FOR_DIFFERENT_TYPES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_gc_info_trait_test_trait_returns_different_index_for_different_types_test_test_info() {
    *GC_INFO_TRAIT_TEST_TRAIT_RETURNS_DIFFERENT_INDEX_FOR_DIFFERENT_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCInfoTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"TraitReturnsDifferentIndexForDifferentTypes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 174)).0), get_type_id_gc_info_trait_test(), SuiteApiResolver::<GCInfoTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(), 174), SuiteApiResolver::<GCInfoTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(), 174), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest>(TestFactoryImpl::<GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest>::new_gc_info_trait_test_trait_returns_different_index_for_different_types_test())).0).release().cast())
    };
}

impl GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCInfoTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_INFO_TRAIT_TEST_TRAIT_RETURNS_DIFFERENT_INDEX_FOR_DIFFERENT_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCInfoTraitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GCInfoTraitTestTraitReturnsDifferentIndexForDifferentTypesTestVtable {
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
pub struct GCInfoTraitTestSectionBoundariesTest {
    pub base: GCInfoTraitTest,
}

rt::derives!(GCInfoTraitTestSectionBoundariesTest, base: GCInfoTraitTest);

impl GCInfoTraitTestSectionBoundariesTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_gc_info(c"__start_gc_info_section".p(), c"__stop_gc_info_section".p(), START_GC_INFO_SECTION.p(), STOP_GC_INFO_SECTION.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                        182,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let num_infos =
            rt::ptr_diff(STOP_GC_INFO_SECTION.p().cast::<GCInfo>(), START_GC_INFO_SECTION.p().cast::<GCInfo>())
                as usize;
        expect_gt!(
            num_infos.p(),
            Ptr::to(&mut 0),
            c"num_infos",
            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc",
            184
        );
        let basic_index = GCInfoTrait::<BasicType>::index();
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_u32(c"basic_index".p(), c"0u".p(), basic_index.p(), Ptr::to(&mut 0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                        187,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_u16_usize(c"basic_index".p(), c"num_infos".p(), basic_index.p(), num_infos.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                        188,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let basic_info = START_GC_INFO_SECTION.p().cast::<GCInfo>().offset((basic_index as i32 - 1) as isize);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_fn(c"TraceTrait<BasicType>::Trace".p(), c"basic_info.trace".p(), Some(TraceTraitBase::<BasicType>::trace_plain_basic_type), basic_info.trace.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                    191,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GC_INFO_TRAIT_TEST_SECTION_BOUNDARIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_info_trait_test_section_boundaries_test_test_info() {
    *GC_INFO_TRAIT_TEST_SECTION_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCInfoTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"SectionBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 181)).0), get_type_id_gc_info_trait_test(), SuiteApiResolver::<GCInfoTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(), 181), SuiteApiResolver::<GCInfoTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(), 181), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCInfoTraitTestSectionBoundariesTest>(TestFactoryImpl::<GCInfoTraitTestSectionBoundariesTest>::new_gc_info_trait_test_section_boundaries_test())).0).release().cast())
    };
}

impl GCInfoTraitTestSectionBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCInfoTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_INFO_TRAIT_TEST_SECTION_BOUNDARIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCInfoTraitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GCInfoTraitTestSectionBoundariesTestVtable {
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
pub struct Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithVirtualDestructor {
    pub vptr: Ptr<rt::Table>,
    pub non_trivially_destructible: unique_ptr<Dummy, default_delete<Dummy>>,
}

impl BaseWithVirtualDestructor {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<BaseWithVirtualDestructorVtable>>()).destroy)(self.p().raw())
    }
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

rt::derives!(ChildOfBaseWithVirtualDestructor, base: BaseWithVirtualDestructor);

impl ChildOfBaseWithVirtualDestructor {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<ChildOfBaseWithVirtualDestructorVtable>>()).destroy)(self.p().raw())
    }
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

rt::derives!(GCInfoTraitTestFoldingMatchesTest, base: GCInfoTraitTest);

impl GCInfoTraitTestFoldingMatchesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u16(c"GCInfoTrait<BaseWithVirtualDestructor>::Index()".p(), c"GCInfoTrait<ChildOfBaseWithVirtualDestructor>::Index()".p(), Ptr::to(&mut GCInfoTrait::<BaseWithVirtualDestructor>::index()), Ptr::to(&mut GCInfoTrait::<ChildOfBaseWithVirtualDestructor>::index())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                    345,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GC_INFO_TRAIT_TEST_FOLDING_MATCHES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_info_trait_test_folding_matches_test_test_info() {
    *GC_INFO_TRAIT_TEST_FOLDING_MATCHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCInfoTraitTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FoldingMatches".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    339,
                ))
                .0,
            ),
            get_type_id_gc_info_trait_test(),
            SuiteApiResolver::<GCInfoTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                339,
            ),
            SuiteApiResolver::<GCInfoTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/gc-info-unittest.cc".p(),
                339,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCInfoTraitTestFoldingMatchesTest>(
                    TestFactoryImpl::<GCInfoTraitTestFoldingMatchesTest>::new_gc_info_trait_test_folding_matches_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCInfoTraitTestFoldingMatchesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCInfoTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_INFO_TRAIT_TEST_FOLDING_MATCHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCInfoTraitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: GCInfoTraitTestFoldingMatchesTestVtable {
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
