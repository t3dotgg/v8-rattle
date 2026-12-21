// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-page-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{Construct_2, New, make_garbage_collected};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::algorithm::find_ptr_wrap_iter;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrPageTestHeapObjectHeaderOnBasePageIndexingTest, UniquePtrPageTestHeapObjectHeaderOnLargePageIndexingTest,
    UniquePtrPageTestLargePageCreationDestructionTest, UniquePtrPageTestLargePageIndexingTest,
    UniquePtrPageTestNormalPageCreationDestructionTest, UniquePtrPageTestNormalPageIndexingTest,
    UniquePtrPageTestObjectHeaderFromInnerAddressTest, UniquePtrPageTestPredefinedSpacesTest,
    UniquePtrPageTestSpaceIndexingTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::{VectorGCedBasicPersistent131072, VectorGCedBasicPersistent8};
use crate::src::heap::cppgc_internal::free_list::FreeListBlock;
use crate::src::heap::cppgc_internal::globals::{
    ALLOCATION_GRANULARITY, AccessMode, LARGE_OBJECT_SIZE_THRESHOLD, PAGE_SIZE,
};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::raw_heap::{NUMBER_OF_REGULAR_SPACES_STATIC, RawHeap, RegularSpaceType};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_page_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_wrap_iter, expect_eq,
    expect_eq_2, expect_false, expect_false_2, expect_ge_5, expect_ne, expect_ne_3, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest {
    pub base: TestWithHeap,
}

rt::derives!(PageTest, base: TestWithHeap);

impl PageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    #[inline]
    pub unsafe fn get_raw_heap(&self) -> Ptr<RawHeap> { Heap::from_mut(self.get_heap()).raw_heap_mut() }

    #[inline]
    pub unsafe fn get_page_backend(&self) -> Ptr<PageBackend> { Heap::from_mut(self.get_heap()).page_backend_mut() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestVtable {
    pub destroy: unsafe fn(*mut PageTest),
    pub delete: unsafe fn(*mut PageTest),
    pub set_up: unsafe fn(*mut PageTest),
    pub tear_down: unsafe fn(*mut PageTest),
    pub test_body: unsafe fn(*mut PageTest),
    pub setup: unsafe fn(*mut PageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_TEST_VTABLE: rt::Const<(rt::VTable<PageTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageTestVtable {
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
pub struct GCed<const SIZE: usize> {
    pub vptr: Ptr<rt::Table>,
    pub array: [i8; SIZE],
}

impl GCed<128> {
    #[inline]
    pub unsafe fn construct(&self) { self.m().vptr = Ptr::new(rt::table!(G_CED_128_VTABLE)); }
}

impl GCed<131072> {
    #[inline]
    pub unsafe fn construct(&self) { self.m().vptr = Ptr::new(rt::table!(G_CED_131072_VTABLE)); }
}

impl GCed<1> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_1_VTABLE)), array: [0; 1] } }
}

impl GCed<32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_32_VTABLE)), array: [0; 32] } }
}

impl GCed<64> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_64_VTABLE)), array: [0; 64] } }
}

impl GCed<8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_8_VTABLE)), array: [0; 8] } }
}

rt::forward!(GCed<128> as Construct_2: construct(&self) = Self::construct);
rt::forward!(GCed<131072> as Construct_2: construct(&self) = Self::construct);
rt::forward!(GCed<1> as New: new() -> Self = Self::new);
rt::forward!(GCed<32> as New: new() -> Self = Self::new);
rt::forward!(GCed<64> as New: new() -> Self = Self::new);
rt::forward!(GCed<8> as New: new() -> Self = Self::new);

impl<const SIZE: usize> GCed<SIZE> {
    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable<const SIZE: usize> {
    pub trace: unsafe fn(*const GCed<SIZE>, *mut Visitor),
}

pub static G_CED_128_VTABLE: rt::Const<(rt::VTable<GCedVtable<128>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<128> { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::derives!([const SIZE: usize] GCed<SIZE> as GarbageCollected<GCed<SIZE>>);

pub static G_CED_131072_VTABLE: rt::Const<(rt::VTable<GCedVtable<131072>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<131072> { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

pub static G_CED_1_VTABLE: rt::Const<(rt::VTable<GCedVtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<1> { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

pub static G_CED_32_VTABLE: rt::Const<(rt::VTable<GCedVtable<32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<32> { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

pub static G_CED_64_VTABLE: rt::Const<(rt::VTable<GCedVtable<64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<64> { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

pub static G_CED_8_VTABLE: rt::Const<(rt::VTable<GCedVtable<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable::<8> { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

impl<const SIZE: usize> Trace for GCed<SIZE> {
    #[inline(always)]
    unsafe fn trace(&self, p1: Ptr<Visitor>) { GCed::<SIZE>::trace(self, p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestSpaceIndexingTest {
    pub base: PageTest,
}

rt::derives!(PageTestSpaceIndexingTest, base: PageTest);

impl PageTestSpaceIndexingTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_raw_heap();
        let mut space: usize = 0;
        for ptr in rt::each(heap.begin().__i, heap.end().__i) {
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<RawHeap>, Ptr<RawHeap>, ()>(c"&heap".p(), c"ptr.get()->raw_heap()".p(), Ptr::to(&mut { heap }), Ptr::to(&mut ptr.get().raw_heap())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            45,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                space.p(),
                Ptr::to(&mut ptr.index()),
                usize,
                usize,
                c"space",
                c"ptr->index()",
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                46
            );
            space = space.wrapping_add(1);
        }
        expect_ge_5!(
            space.p(),
            NUMBER_OF_REGULAR_SPACES_STATIC.p(),
            c"space",
            c"RawHeap::kNumberOfRegularSpaces",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            49
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SpaceIndexing".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    41,
                ))
                .0,
            ),
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                41,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                41,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageTestSpaceIndexingTest>(
                    TestFactoryImpl::<PageTestSpaceIndexingTest>::new_page_test_space_indexing_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageTestSpaceIndexingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGE_TEST_SPACE_INDEXING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestSpaceIndexingTestVtable {
    pub destroy: unsafe fn(*mut PageTestSpaceIndexingTest),
    pub delete: unsafe fn(*mut PageTestSpaceIndexingTest),
    pub set_up: unsafe fn(*mut PageTestSpaceIndexingTest),
    pub tear_down: unsafe fn(*mut PageTestSpaceIndexingTest),
    pub test_body: unsafe fn(*mut PageTestSpaceIndexingTest),
    pub setup: unsafe fn(*mut PageTestSpaceIndexingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_TEST_SPACE_INDEXING_TEST_VTABLE: rt::Const<(rt::VTable<PageTestSpaceIndexingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PageTestSpaceIndexingTestVtable {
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
pub struct PageTestPredefinedSpacesTest {
    pub base: PageTest,
}

rt::derives!(PageTestPredefinedSpacesTest, base: PageTest);

impl PageTestPredefinedSpacesTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_raw_heap();
        {
            let gced = make_garbage_collected::<GCed<1>>(self.get_allocation_handle());
            let space = BasePage::from_payload_mut(gced.cast()).space();
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BaseSpace>, Ptr<BaseSpace>, ()>(c"heap.Space(SpaceType::kNormal1)".p(), c"&space".p(), Ptr::to(&mut heap.space_mut(RegularSpaceType::Normal1)), Ptr::to(&mut { space })));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            58,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut space.index()),
                u32,
                usize,
                c"0u",
                c"space.index()",
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                59
            );
            expect_false_2!(
                space.is_large(),
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                c"space.is_large()",
                60
            );
        }
        {
            let gced = make_garbage_collected::<GCed<32>>(self.get_allocation_handle());
            let space = BasePage::from_payload_mut(gced.cast()).space();
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BaseSpace>, Ptr<BaseSpace>, ()>(c"heap.Space(SpaceType::kNormal2)".p(), c"&space".p(), Ptr::to(&mut heap.space_mut(RegularSpaceType::Normal2)), Ptr::to(&mut { space })));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            65,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut space.index()),
                u32,
                usize,
                c"1u",
                c"space.index()",
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                66
            );
            expect_false_2!(
                space.is_large(),
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                c"space.is_large()",
                67
            );
        }
        {
            let gced = make_garbage_collected::<GCed<64>>(self.get_allocation_handle());
            let space = BasePage::from_payload_mut(gced.cast()).space();
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BaseSpace>, Ptr<BaseSpace>, ()>(c"heap.Space(SpaceType::kNormal3)".p(), c"&space".p(), Ptr::to(&mut heap.space_mut(RegularSpaceType::Normal3)), Ptr::to(&mut { space })));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            72,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                Ptr::to(&mut 2),
                Ptr::to(&mut space.index()),
                u32,
                usize,
                c"2u",
                c"space.index()",
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                73
            );
            expect_false_2!(
                space.is_large(),
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                c"space.is_large()",
                74
            );
        }
        {
            let gced = make_garbage_collected::<GCed<128>>(self.get_allocation_handle());
            let space = BasePage::from_payload_mut(gced.cast()).space();
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BaseSpace>, Ptr<BaseSpace>, ()>(c"heap.Space(SpaceType::kNormal4)".p(), c"&space".p(), Ptr::to(&mut heap.space_mut(RegularSpaceType::Normal4)), Ptr::to(&mut { space })));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            79,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                Ptr::to(&mut 3),
                Ptr::to(&mut space.index()),
                u32,
                usize,
                c"3u",
                c"space.index()",
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                80
            );
            expect_false_2!(
                space.is_large(),
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                c"space.is_large()",
                81
            );
        }
        let gced = make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
        let space = BasePage::from_payload_mut(gced.cast()).space();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BaseSpace>, Ptr<BaseSpace>, ()>(c"heap.Space(SpaceType::kLarge)".p(), c"&space".p(), Ptr::to(&mut heap.space_mut(RegularSpaceType::Large)), Ptr::to(&mut { space })));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                        87,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut space.index()),
            u32,
            usize,
            c"4u",
            c"space.index()",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            88
        );
        expect_true_2!(
            space.is_large(),
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            c"space.is_large()",
            89
        );
    }
}

pub static PAGE_TEST_PREDEFINED_SPACES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_test_predefined_spaces_test_test_info() {
    *PAGE_TEST_PREDEFINED_SPACES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PredefinedSpaces".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    52,
                ))
                .0,
            ),
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                52,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                52,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageTestPredefinedSpacesTest>(
                    TestFactoryImpl::<PageTestPredefinedSpacesTest>::new_page_test_predefined_spaces_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageTestPredefinedSpacesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGE_TEST_PREDEFINED_SPACES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestPredefinedSpacesTestVtable {
    pub destroy: unsafe fn(*mut PageTestPredefinedSpacesTest),
    pub delete: unsafe fn(*mut PageTestPredefinedSpacesTest),
    pub set_up: unsafe fn(*mut PageTestPredefinedSpacesTest),
    pub tear_down: unsafe fn(*mut PageTestPredefinedSpacesTest),
    pub test_body: unsafe fn(*mut PageTestPredefinedSpacesTest),
    pub setup: unsafe fn(*mut PageTestPredefinedSpacesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_TEST_PREDEFINED_SPACES_TEST_VTABLE: rt::Const<(rt::VTable<PageTestPredefinedSpacesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PageTestPredefinedSpacesTestVtable {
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
pub struct PageTestNormalPageIndexingTest {
    pub base: PageTest,
}

rt::derives!(PageTestNormalPageIndexingTest, base: PageTest);

impl PageTestNormalPageIndexingTest {
    pub unsafe fn test_body(&self) {
        let expected_number_of_pages: usize = 10;
        rt::scoped!(VectorGCedBasicPersistent8, persistents = VectorGCedBasicPersistent8::with_n(NUMBER_OF_OBJECTS));
        for p in rt::each(persistents.begin_mut().__i, persistents.end_mut().__i) {
            p.assign_2(make_garbage_collected::<GCed<8>>(self.get_allocation_handle()));
        }
        let heap = self.get_raw_heap();
        let space = heap.space(RegularSpaceType::Normal1);
        expect_eq!(
            expected_number_of_pages.p(),
            Ptr::to(&mut space.size()),
            usize,
            usize,
            c"kExpectedNumberOfPages",
            c"space->size()",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            110
        );
        let mut page_n: usize = 0;
        let begin = space.begin();
        let end = space.end();
        while !eq_wrap_iter(begin, end) {
            let page = *begin.deref();
            expect_false!(
                page.is_large(),
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                c"page->is_large()",
                114
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<BaseSpace>, Ptr<BaseSpace>, ()>(c"space".p(), c"&page->space()".p(), space.p(), Ptr::to(&mut page.space())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            115,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            page_n = page_n.wrapping_add(1);
            begin.inc();
        }
        expect_eq_2!(
            page_n.p(),
            Ptr::to(&mut space.size()),
            usize,
            usize,
            c"page_n",
            c"space->size()",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            118
        );
    }
}

pub static PAGE_TEST_NORMAL_PAGE_INDEXING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_test_normal_page_indexing_test_test_info() {
    *PAGE_TEST_NORMAL_PAGE_INDEXING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NormalPageIndexing".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    93,
                ))
                .0,
            ),
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                93,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                93,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageTestNormalPageIndexingTest>(
                    TestFactoryImpl::<PageTestNormalPageIndexingTest>::new_page_test_normal_page_indexing_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const NUMBER_OF_OBJECTS: usize = 10
    * (PAGE_SIZE
        - ((size_of::<NormalPage>() + ALLOCATION_GRANULARITY.wrapping_sub(1))
            & -(ALLOCATION_GRANULARITY as isize) as usize))
    / (size_of::<GCed<8>>() + size_of::<HeapObjectHeader>())
    - 10;

impl PageTestNormalPageIndexingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGE_TEST_NORMAL_PAGE_INDEXING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestNormalPageIndexingTestVtable {
    pub destroy: unsafe fn(*mut PageTestNormalPageIndexingTest),
    pub delete: unsafe fn(*mut PageTestNormalPageIndexingTest),
    pub set_up: unsafe fn(*mut PageTestNormalPageIndexingTest),
    pub tear_down: unsafe fn(*mut PageTestNormalPageIndexingTest),
    pub test_body: unsafe fn(*mut PageTestNormalPageIndexingTest),
    pub setup: unsafe fn(*mut PageTestNormalPageIndexingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_TEST_NORMAL_PAGE_INDEXING_TEST_VTABLE: rt::Const<(rt::VTable<PageTestNormalPageIndexingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PageTestNormalPageIndexingTestVtable {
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
pub struct PageTestLargePageIndexingTest {
    pub base: PageTest,
}

rt::derives!(PageTestLargePageIndexingTest, base: PageTest);

impl PageTestLargePageIndexingTest {
    pub unsafe fn test_body(&self) {
        let expected_number_of_pages: usize = 10;
        let number_of_objects = expected_number_of_pages;
        rt::scoped!(
            VectorGCedBasicPersistent131072,
            persistents = VectorGCedBasicPersistent131072::with_n(number_of_objects)
        );
        for p in rt::each(persistents.begin_mut().__i, persistents.end_mut().__i) {
            p.assign_2(make_garbage_collected::<GCed<131072>>(self.get_allocation_handle()));
        }
        let heap = self.get_raw_heap();
        let space = heap.space(RegularSpaceType::Large);
        expect_eq!(
            expected_number_of_pages.p(),
            Ptr::to(&mut space.size()),
            usize,
            usize,
            c"kExpectedNumberOfPages",
            c"space->size()",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            135
        );
        let mut page_n: usize = 0;
        let begin = space.begin();
        let end = space.end();
        while !eq_wrap_iter(begin, end) {
            let page = *begin.deref();
            expect_true!(
                page.is_large(),
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
                c"page->is_large()",
                139
            );
            page_n = page_n.wrapping_add(1);
            begin.inc();
        }
        expect_eq_2!(
            page_n.p(),
            Ptr::to(&mut space.size()),
            usize,
            usize,
            c"page_n",
            c"space->size()",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            142
        );
    }
}

pub static PAGE_TEST_LARGE_PAGE_INDEXING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_test_large_page_indexing_test_test_info() {
    *PAGE_TEST_LARGE_PAGE_INDEXING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LargePageIndexing".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    121,
                ))
                .0,
            ),
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                121,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                121,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageTestLargePageIndexingTest>(
                    TestFactoryImpl::<PageTestLargePageIndexingTest>::new_page_test_large_page_indexing_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageTestLargePageIndexingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGE_TEST_LARGE_PAGE_INDEXING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestLargePageIndexingTestVtable {
    pub destroy: unsafe fn(*mut PageTestLargePageIndexingTest),
    pub delete: unsafe fn(*mut PageTestLargePageIndexingTest),
    pub set_up: unsafe fn(*mut PageTestLargePageIndexingTest),
    pub tear_down: unsafe fn(*mut PageTestLargePageIndexingTest),
    pub test_body: unsafe fn(*mut PageTestLargePageIndexingTest),
    pub setup: unsafe fn(*mut PageTestLargePageIndexingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_TEST_LARGE_PAGE_INDEXING_TEST_VTABLE: rt::Const<(rt::VTable<PageTestLargePageIndexingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PageTestLargePageIndexingTestVtable {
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
pub struct PageTestHeapObjectHeaderOnBasePageIndexingTest {
    pub base: PageTest,
}

rt::derives!(PageTestHeapObjectHeaderOnBasePageIndexingTest, base: PageTest);

impl PageTestHeapObjectHeaderOnBasePageIndexingTest {
    pub unsafe fn test_body(&self) {
        let number_of_objects: usize = 5373;
        let left_space: usize = 0;
        rt::scoped!(VectorGCedBasicPersistent8, persistents = VectorGCedBasicPersistent8::with_n(number_of_objects));
        for p in rt::each(persistents.begin_mut().__i, persistents.end_mut().__i) {
            p.assign_2(make_garbage_collected::<GCed<8>>(self.get_allocation_handle()));
        }
        let page = BasePage::from_payload_mut(persistents.index_mut(0).get().cast()).cast::<NormalPage>();
        let mut size: usize = 0;
        let mut num: usize = 0;
        let begin = page.begin();
        let end = page.end();
        while begin.ne(end) {
            let header = begin.deref();
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"reinterpret_cast<Address>(persistents[num].Get())".p(), c"header.ObjectStart()".p(), Ptr::to(&mut persistents.index_mut(num).get().cast()), Ptr::to(&mut header.object_start())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            164,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            size = size.wrapping_add(header.allocated_size::<{ AccessMode::NonAtomic as u8 }>());
            num = num.wrapping_add(1);
            begin.inc();
        }
        expect_eq!(
            num.p(),
            Ptr::to(&mut persistents.size()),
            usize,
            usize,
            c"num",
            c"persistents.size()",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            168
        );
        expect_eq_2!(
            Ptr::to(&mut size.wrapping_add(left_space)),
            Ptr::to(&mut NormalPage::payload_size()),
            usize,
            usize,
            c"size + kLeftSpace",
            c"NormalPage::PayloadSize()",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            169
        );
    }
}

pub static PAGE_TEST_HEAP_OBJECT_HEADER_ON_BASE_PAGE_INDEXING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_page_test_heap_object_header_on_base_page_indexing_test_test_info() {
    *PAGE_TEST_HEAP_OBJECT_HEADER_ON_BASE_PAGE_INDEXING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageTest".p(), rt::zeroed!(allocator<i8>))).0), c"HeapObjectHeaderOnBasePageIndexing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_type_id_page_test(), SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), 145), SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageTestHeapObjectHeaderOnBasePageIndexingTest>(TestFactoryImpl::<PageTestHeapObjectHeaderOnBasePageIndexingTest>::new_page_test_heap_object_header_on_base_page_indexing_test())).0).release().cast())
    };
}

impl PageTestHeapObjectHeaderOnBasePageIndexingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PAGE_TEST_HEAP_OBJECT_HEADER_ON_BASE_PAGE_INDEXING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestHeapObjectHeaderOnBasePageIndexingTestVtable {
    pub destroy: unsafe fn(*mut PageTestHeapObjectHeaderOnBasePageIndexingTest),
    pub delete: unsafe fn(*mut PageTestHeapObjectHeaderOnBasePageIndexingTest),
    pub set_up: unsafe fn(*mut PageTestHeapObjectHeaderOnBasePageIndexingTest),
    pub tear_down: unsafe fn(*mut PageTestHeapObjectHeaderOnBasePageIndexingTest),
    pub test_body: unsafe fn(*mut PageTestHeapObjectHeaderOnBasePageIndexingTest),
    pub setup: unsafe fn(*mut PageTestHeapObjectHeaderOnBasePageIndexingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_TEST_HEAP_OBJECT_HEADER_ON_BASE_PAGE_INDEXING_TEST_VTABLE: rt::Const<(
    rt::VTable<PageTestHeapObjectHeaderOnBasePageIndexingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageTestHeapObjectHeaderOnBasePageIndexingTestVtable {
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
pub struct PageTestHeapObjectHeaderOnLargePageIndexingTest {
    pub base: PageTest,
}

rt::derives!(PageTestHeapObjectHeaderOnLargePageIndexingTest, base: PageTest);

impl PageTestHeapObjectHeaderOnLargePageIndexingTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
        let page = BasePage::from_payload_mut(gced.cast()).cast::<LargePage>();
        let expected_payload_size: usize = 131088;
        expect_eq!(
            expected_payload_size.p(),
            Ptr::to(&mut page.payload_size()),
            usize,
            usize,
            c"expected_payload_size",
            c"page->PayloadSize()",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            180
        );
        let header = page.object_header();
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"reinterpret_cast<Address>(gced)".p(), c"header->ObjectStart()".p(), Ptr::to(&mut gced.cast()), Ptr::to(&mut header.object_start())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                    183,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PAGE_TEST_HEAP_OBJECT_HEADER_ON_LARGE_PAGE_INDEXING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_page_test_heap_object_header_on_large_page_indexing_test_test_info() {
    *PAGE_TEST_HEAP_OBJECT_HEADER_ON_LARGE_PAGE_INDEXING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageTest".p(), rt::zeroed!(allocator<i8>))).0), c"HeapObjectHeaderOnLargePageIndexing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 172)).0), get_type_id_page_test(), SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), 172), SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), 172), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageTestHeapObjectHeaderOnLargePageIndexingTest>(TestFactoryImpl::<PageTestHeapObjectHeaderOnLargePageIndexingTest>::new_page_test_heap_object_header_on_large_page_indexing_test())).0).release().cast())
    };
}

impl PageTestHeapObjectHeaderOnLargePageIndexingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PAGE_TEST_HEAP_OBJECT_HEADER_ON_LARGE_PAGE_INDEXING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestHeapObjectHeaderOnLargePageIndexingTestVtable {
    pub destroy: unsafe fn(*mut PageTestHeapObjectHeaderOnLargePageIndexingTest),
    pub delete: unsafe fn(*mut PageTestHeapObjectHeaderOnLargePageIndexingTest),
    pub set_up: unsafe fn(*mut PageTestHeapObjectHeaderOnLargePageIndexingTest),
    pub tear_down: unsafe fn(*mut PageTestHeapObjectHeaderOnLargePageIndexingTest),
    pub test_body: unsafe fn(*mut PageTestHeapObjectHeaderOnLargePageIndexingTest),
    pub setup: unsafe fn(*mut PageTestHeapObjectHeaderOnLargePageIndexingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_TEST_HEAP_OBJECT_HEADER_ON_LARGE_PAGE_INDEXING_TEST_VTABLE: rt::Const<(
    rt::VTable<PageTestHeapObjectHeaderOnLargePageIndexingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageTestHeapObjectHeaderOnLargePageIndexingTestVtable {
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
pub struct PageTestNormalPageCreationDestructionTest {
    pub base: PageTest,
}

rt::derives!(PageTestNormalPageCreationDestructionTest, base: PageTest);

impl PageTestNormalPageCreationDestructionTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_raw_heap();
        let backend = Heap::from_mut(self.get_heap()).page_backend_mut();
        let space = heap.space_mut(RegularSpaceType::Normal1).cast::<NormalPageSpace>();
        let page = NormalPage::try_create(self.get_page_backend(), space);
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            page.p(),
            NormalPage,
            c"page",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            192
        );
        expect_ne_3!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut backend.lookup(page.payload_start_mut())),
            c"backend->Lookup(page->PayloadStart())",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            193
        );
        space.add_page(page.cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wrap_iter::<Ptr<BasePage>>(c"space->end()".p(), c"std::find(space->begin(), space->end(), page)".p(), Ptr::to(&mut space.end_mut()), Ptr::to(&mut find_ptr_wrap_iter(space.begin_mut(), space.end_mut(), page.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                        196,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        (*space.free_list_mut())
            .add(FreeListBlock { address: page.payload_start_mut().cast(), size: NormalPage::payload_size() });
        expect_true!(
            space.free_list_mut().contains_for_testing(FreeListBlock {
                address: page.payload_start_mut().cast(),
                size: NormalPage::payload_size()
            }),
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            c"space->free_list().ContainsForTesting( {page->PayloadStart(), page->PayloadSize()})",
            200
        );
        space.free_list_mut().clear();
        expect_false!(
            space.free_list_mut().contains_for_testing(FreeListBlock {
                address: page.payload_start_mut().cast(),
                size: NormalPage::payload_size()
            }),
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            c"space->free_list().ContainsForTesting( {page->PayloadStart(), page->PayloadSize()})",
            204
        );
        space.remove_page(page.cast());
        expect_eq!(
            Ptr::to(&mut space.end_mut()),
            Ptr::to(&mut find_ptr_wrap_iter(space.begin_mut(), space.end_mut(), page.p())),
            __wrap_iter<Ptr<Ptr<BasePage>>>,
            __wrap_iter<Ptr<Ptr<BasePage>>>,
            c"space->end()",
            c"std::find(space->begin(), space->end(), page)",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            206
        );
        NormalPage::destroy_with_page(page);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_u8(c"nullptr".p(), c"backend->Lookup(page->PayloadStart())".p(), Ptr::null(), backend.lookup(page.payload_start_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                    208,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PAGE_TEST_NORMAL_PAGE_CREATION_DESTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_test_normal_page_creation_destruction_test_test_info() {
    *PAGE_TEST_NORMAL_PAGE_CREATION_DESTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageTest".p(), rt::zeroed!(allocator<i8>))).0), c"NormalPageCreationDestruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 186)).0), get_type_id_page_test(), SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), 186), SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), 186), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageTestNormalPageCreationDestructionTest>(TestFactoryImpl::<PageTestNormalPageCreationDestructionTest>::new_page_test_normal_page_creation_destruction_test())).0).release().cast())
    };
}

impl PageTestNormalPageCreationDestructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PAGE_TEST_NORMAL_PAGE_CREATION_DESTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestNormalPageCreationDestructionTestVtable {
    pub destroy: unsafe fn(*mut PageTestNormalPageCreationDestructionTest),
    pub delete: unsafe fn(*mut PageTestNormalPageCreationDestructionTest),
    pub set_up: unsafe fn(*mut PageTestNormalPageCreationDestructionTest),
    pub tear_down: unsafe fn(*mut PageTestNormalPageCreationDestructionTest),
    pub test_body: unsafe fn(*mut PageTestNormalPageCreationDestructionTest),
    pub setup: unsafe fn(*mut PageTestNormalPageCreationDestructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_TEST_NORMAL_PAGE_CREATION_DESTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<PageTestNormalPageCreationDestructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageTestNormalPageCreationDestructionTestVtable {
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
pub struct PageTestLargePageCreationDestructionTest {
    pub base: PageTest,
}

rt::derives!(PageTestLargePageCreationDestructionTest, base: PageTest);

impl PageTestLargePageCreationDestructionTest {
    pub unsafe fn test_body(&self) {
        let object_size: usize = 2 * LARGE_OBJECT_SIZE_THRESHOLD;
        let heap = self.get_raw_heap();
        let backend = Heap::from_mut(self.get_heap()).page_backend_mut();
        let space = heap.space_mut(RegularSpaceType::Large).cast::<LargePageSpace>();
        let page = LargePage::try_create(self.get_page_backend(), space, object_size);
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            page.p(),
            LargePage,
            c"page",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            218
        );
        expect_ne_3!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut backend.lookup(page.payload_start_mut())),
            c"backend->Lookup(page->PayloadStart())",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            219
        );
        space.add_page(page.cast());
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wrap_iter::<Ptr<BasePage>>(c"space->end()".p(), c"std::find(space->begin(), space->end(), page)".p(), Ptr::to(&mut space.end_mut()), Ptr::to(&mut find_ptr_wrap_iter(space.begin_mut(), space.end_mut(), page.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                        222,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        space.remove_page(page.cast());
        expect_eq!(
            Ptr::to(&mut space.end_mut()),
            Ptr::to(&mut find_ptr_wrap_iter(space.begin_mut(), space.end_mut(), page.p())),
            __wrap_iter<Ptr<Ptr<BasePage>>>,
            __wrap_iter<Ptr<Ptr<BasePage>>>,
            c"space->end()",
            c"std::find(space->begin(), space->end(), page)",
            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc",
            225
        );
        LargePage::destroy_with_page(page);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_u8(c"nullptr".p(), c"backend->Lookup(page->PayloadStart())".p(), Ptr::null(), backend.lookup(page.payload_start_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                    227,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PAGE_TEST_LARGE_PAGE_CREATION_DESTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_test_large_page_creation_destruction_test_test_info() {
    *PAGE_TEST_LARGE_PAGE_CREATION_DESTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargePageCreationDestruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 211)).0), get_type_id_page_test(), SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), 211), SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), 211), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageTestLargePageCreationDestructionTest>(TestFactoryImpl::<PageTestLargePageCreationDestructionTest>::new_page_test_large_page_creation_destruction_test())).0).release().cast())
    };
}

impl PageTestLargePageCreationDestructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PAGE_TEST_LARGE_PAGE_CREATION_DESTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestLargePageCreationDestructionTestVtable {
    pub destroy: unsafe fn(*mut PageTestLargePageCreationDestructionTest),
    pub delete: unsafe fn(*mut PageTestLargePageCreationDestructionTest),
    pub set_up: unsafe fn(*mut PageTestLargePageCreationDestructionTest),
    pub tear_down: unsafe fn(*mut PageTestLargePageCreationDestructionTest),
    pub test_body: unsafe fn(*mut PageTestLargePageCreationDestructionTest),
    pub setup: unsafe fn(*mut PageTestLargePageCreationDestructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_TEST_LARGE_PAGE_CREATION_DESTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<PageTestLargePageCreationDestructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageTestLargePageCreationDestructionTestVtable {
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
pub struct PageTestObjectHeaderFromInnerAddressTest {
    pub base: PageTest,
}

rt::derives!(PageTestObjectHeaderFromInnerAddressTest, base: PageTest);

impl PageTestObjectHeaderFromInnerAddressTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCed<64>>(self.get_allocation_handle());
        let expected = HeapObjectHeader::from_object_mut(object.cast());
        let mut inner_ptr = object.cast::<u8>();
        while inner_ptr < object.add(1).cast() {
            {
                let hoh = BasePage::from_payload_mut(object.cast())
                    .object_header_from_inner_address::<{ AccessMode::NonAtomic as u8 }>(inner_ptr.cast());
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, ()>(c"&expected".p(), c"&hoh".p(), Ptr::to(&mut { expected }), Ptr::to(&mut { hoh })));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                            267,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            inner_ptr = inner_ptr.add(1);
        }
        let object = make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
        let expected = HeapObjectHeader::from_object_mut(object.cast());
        let hoh = BasePage::from_payload_mut(object.cast())
            .object_header_from_inner_address::<{ AccessMode::NonAtomic as u8 }>(
                object.cast::<u8>().add(LARGE_OBJECT_SIZE_THRESHOLD).cast(),
            );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, ()>(c"&expected".p(), c"&hoh".p(), Ptr::to(&mut { expected }), Ptr::to(&mut { hoh })));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(),
                    278,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PAGE_TEST_OBJECT_HEADER_FROM_INNER_ADDRESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_test_object_header_from_inner_address_test_test_info() {
    *PAGE_TEST_OBJECT_HEADER_FROM_INNER_ADDRESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PageTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectHeaderFromInnerAddress".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 257)).0), get_type_id_page_test(), SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), 257), SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".p(), 257), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPageTestObjectHeaderFromInnerAddressTest>(TestFactoryImpl::<PageTestObjectHeaderFromInnerAddressTest>::new_page_test_object_header_from_inner_address_test())).0).release().cast())
    };
}

impl PageTestObjectHeaderFromInnerAddressTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PAGE_TEST_OBJECT_HEADER_FROM_INNER_ADDRESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestObjectHeaderFromInnerAddressTestVtable {
    pub destroy: unsafe fn(*mut PageTestObjectHeaderFromInnerAddressTest),
    pub delete: unsafe fn(*mut PageTestObjectHeaderFromInnerAddressTest),
    pub set_up: unsafe fn(*mut PageTestObjectHeaderFromInnerAddressTest),
    pub tear_down: unsafe fn(*mut PageTestObjectHeaderFromInnerAddressTest),
    pub test_body: unsafe fn(*mut PageTestObjectHeaderFromInnerAddressTest),
    pub setup: unsafe fn(*mut PageTestObjectHeaderFromInnerAddressTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_TEST_OBJECT_HEADER_FROM_INNER_ADDRESS_TEST_VTABLE: rt::Const<(
    rt::VTable<PageTestObjectHeaderFromInnerAddressTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageTestObjectHeaderFromInnerAddressTestVtable {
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
