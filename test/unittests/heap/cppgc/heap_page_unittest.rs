// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-page-unittest.cc

use crate::include::cppgc::allocation::{
    MakeGarbageCollectedTraitInternalAllocationDispatcher128,
    MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_3,
    MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_3,
    MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_3,
    MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed_2,
    MakeGarbageCollectedTraitInternalAllocationDispatcher8, make_garbage_collected,
    make_garbage_collected_allocation_handle_5,
};
use crate::include::cppgc::persistent::{BasicPersistent131072GCed, BasicPersistent8};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::algorithm::find_base_page;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{
    UniquePtrPageTestHeapObjectHeaderOnBasePageIndexingTest, UniquePtrPageTestHeapObjectHeaderOnLargePageIndexingTest,
    UniquePtrPageTestLargePageCreationDestructionTest, UniquePtrPageTestLargePageIndexingTest,
    UniquePtrPageTestNormalPageCreationDestructionTest, UniquePtrPageTestNormalPageIndexingTest,
    UniquePtrPageTestObjectHeaderFromInnerAddressTest, UniquePtrPageTestPredefinedSpacesTest,
    UniquePtrPageTestSpaceIndexingTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorGCedBasicPersistentAllocator131072, VectorGCedBasicPersistentAllocator8};
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::globals::{AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage, NormalPageIteratorImpl};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::raw_heap::{NUMBER_OF_REGULAR_SPACES_STATIC, RawHeap, RegularSpaceType};
use crate::src::objects::string::New;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_usize, cmp_helper_ne_u8_mutrtcvoid,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_page_test;
use crate::test_::unittests::heap::cppgc::allocation_unittest::Construct;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_3,
    cmp_helper_ne_ptr___wrap_iter,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTest {
    pub base: TestWithHeap,
}

impl PageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn get_raw_heap(this: *mut Self) -> *mut RawHeap {
        HeapBase::raw_heap(Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase)
    }

    #[inline]
    pub unsafe fn get_page_backend(this: *mut Self) -> *mut PageBackend {
        HeapBase::page_backend(Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase)
    }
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
    type_info: std::ptr::null(),
    slots: PageTestVtable {
        destroy: PageTest::destroy,
        delete: |p0| unsafe {
            PageTest::destroy(p0);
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
pub struct GCedVtable<const SIZE: usize> {
    pub vptr: *const rt::Table,
    pub array: [i8; SIZE],
}

impl GCedVtable<128> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const G_CED_128_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCedVtable<131072> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const G_CED_131072_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCedVtable<1> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const G_CED_1_VTABLE.0.0.slots as *const rt::Table, array: [0; 1] }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCedVtable<32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const G_CED_32_VTABLE.0.0.slots as *const rt::Table, array: [0; 32] }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCedVtable<64> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const G_CED_64_VTABLE.0.0.slots as *const rt::Table, array: [0; 64] }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCedVtable<8> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const G_CED_8_VTABLE.0.0.slots as *const rt::Table, array: [0; 8] }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl Construct for GCedVtable<128> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCedVtable::<128>::construct(this) }
}

impl Construct for GCedVtable<131072> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCedVtable::<131072>::construct(this) }
}

impl New for GCedVtable<1> {
    #[inline(always)]
    unsafe fn new() -> Self { GCedVtable::<1>::new() }
}

impl New for GCedVtable<32> {
    #[inline(always)]
    unsafe fn new() -> Self { GCedVtable::<32>::new() }
}

impl New for GCedVtable<64> {
    #[inline(always)]
    unsafe fn new() -> Self { GCedVtable::<64>::new() }
}

impl New for GCedVtable<8> {
    #[inline(always)]
    unsafe fn new() -> Self { GCedVtable::<8>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable_2<const SIZE: usize> {
    pub trace: unsafe fn(*const GCedVtable<SIZE>, *mut Visitor),
}

pub static G_CED_128_VTABLE: rt::Const<(rt::VTable<GCedVtable_2<128>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedVtable_2::<128> { trace: GCedVtable::<128>::trace },
},));

pub static G_CED_131072_VTABLE: rt::Const<(rt::VTable<GCedVtable_2<131072>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedVtable_2::<131072> { trace: GCedVtable::<131072>::trace },
},));

pub static G_CED_1_VTABLE: rt::Const<(rt::VTable<GCedVtable_2<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedVtable_2::<1> { trace: GCedVtable::<1>::trace },
},));

pub static G_CED_32_VTABLE: rt::Const<(rt::VTable<GCedVtable_2<32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedVtable_2::<32> { trace: GCedVtable::<32>::trace },
},));

pub static G_CED_64_VTABLE: rt::Const<(rt::VTable<GCedVtable_2<64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedVtable_2::<64> { trace: GCedVtable::<64>::trace },
},));

pub static G_CED_8_VTABLE: rt::Const<(rt::VTable<GCedVtable_2<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedVtable_2::<8> { trace: GCedVtable::<8>::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestSpaceIndexingTest {
    pub base: PageTest,
}

impl PageTestSpaceIndexingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = PageTest::get_raw_heap(this as *mut PageTest);
        let mut space: usize = 0;
        for ptr in rt::each(RawHeap::begin(heap).__i, RawHeap::end(heap).__i) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut RawHeap, *mut RawHeap>(
                    &raw mut gtest_ar,
                    c"&heap".as_ptr(),
                    c"ptr.get()->raw_heap()".as_ptr(),
                    &{ heap },
                    &BaseSpace::raw_heap((*ptr).get()),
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
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"space".as_ptr(),
                    c"ptr->index()".as_ptr(),
                    &raw const space,
                    &BaseSpace::index((*ptr).arrow()),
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
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            space = space.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"space".as_ptr(),
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                &raw const space,
                NUMBER_OF_REGULAR_SPACES_STATIC.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        49,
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
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrPageTestSpaceIndexingTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"SpaceIndexing".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        41,
                    );
                    t_2.live()
                },
                get_type_id_page_test(),
                SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                    c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                    41,
                ),
                SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                    c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                    41,
                ),
                UniquePtrPageTestSpaceIndexingTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<PageTestSpaceIndexingTest>>(
                        TestFactoryImplVtable::<PageTestSpaceIndexingTest>::new_page_test_space_indexing_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl PageTestSpaceIndexingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PageTest::construct(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PAGE_TEST_SPACE_INDEXING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageTest::destroy(this as *mut PageTest); }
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
        type_info: std::ptr::null(),
        slots: PageTestSpaceIndexingTestVtable {
            destroy: PageTestSpaceIndexingTest::destroy,
            delete: |p0| unsafe {
                PageTestSpaceIndexingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PageTestSpaceIndexingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestPredefinedSpacesTest {
    pub base: PageTest,
}

impl PageTestPredefinedSpacesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = PageTest::get_raw_heap(this as *mut PageTest);
        let gced =
            make_garbage_collected::<GCedVtable<1>, MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_3, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
        let space = BasePage::space(BasePage::from_payload(gced as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BaseSpace, *mut BaseSpace>(
                &raw mut gtest_ar,
                c"heap.Space(SpaceType::kNormal1)".as_ptr(),
                c"&space".as_ptr(),
                &RawHeap::space(heap, RegularSpaceType::Normal1),
                &{ space },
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"space.index()".as_ptr(),
                &0,
                &BaseSpace::index(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseSpace::is_large(space)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        60,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.is_large()".as_ptr(),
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
        let gced =
            make_garbage_collected::<GCedVtable<32>, MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_3, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
        let space = BasePage::space(BasePage::from_payload(gced as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BaseSpace, *mut BaseSpace>(
                &raw mut gtest_ar,
                c"heap.Space(SpaceType::kNormal2)".as_ptr(),
                c"&space".as_ptr(),
                &RawHeap::space(heap, RegularSpaceType::Normal2),
                &{ space },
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"space.index()".as_ptr(),
                &1,
                &BaseSpace::index(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseSpace::is_large(space)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.is_large()".as_ptr(),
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
        let gced =
            make_garbage_collected::<GCedVtable<64>, MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed_2, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
        let space = BasePage::space(BasePage::from_payload(gced as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BaseSpace, *mut BaseSpace>(
                &raw mut gtest_ar,
                c"heap.Space(SpaceType::kNormal3)".as_ptr(),
                c"&space".as_ptr(),
                &RawHeap::space(heap, RegularSpaceType::Normal3),
                &{ space },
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"space.index()".as_ptr(),
                &2,
                &BaseSpace::index(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseSpace::is_large(space)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.is_large()".as_ptr(),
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
        let gced = make_garbage_collected_allocation_handle_5::<
            GCedVtable<128>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher128,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let space = BasePage::space(BasePage::from_payload(gced as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BaseSpace, *mut BaseSpace>(
                &raw mut gtest_ar,
                c"heap.Space(SpaceType::kNormal4)".as_ptr(),
                c"&space".as_ptr(),
                &RawHeap::space(heap, RegularSpaceType::Normal4),
                &{ space },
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"space.index()".as_ptr(),
                &3,
                &BaseSpace::index(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseSpace::is_large(space)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        81,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.is_large()".as_ptr(),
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
        let gced = make_garbage_collected_allocation_handle_5::<
            GCedVtable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_3,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let space = BasePage::space(BasePage::from_payload(gced as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut BaseSpace, *mut BaseSpace>(
                &raw mut gtest_ar,
                c"heap.Space(SpaceType::kLarge)".as_ptr(),
                c"&space".as_ptr(),
                &RawHeap::space(heap, RegularSpaceType::Large),
                &{ space },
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"space.index()".as_ptr(),
                &4,
                &BaseSpace::index(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseSpace::is_large(space)),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space.is_large()".as_ptr(),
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

pub static PAGE_TEST_PREDEFINED_SPACES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_test_predefined_spaces_test_test_info() {
    *PAGE_TEST_PREDEFINED_SPACES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageTestPredefinedSpacesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PredefinedSpaces".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                52,
            ),
            UniquePtrPageTestPredefinedSpacesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageTestPredefinedSpacesTest>>(
                    TestFactoryImplVtable::<PageTestPredefinedSpacesTest>::new_page_test_predefined_spaces_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTestPredefinedSpacesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PageTest::construct(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PAGE_TEST_PREDEFINED_SPACES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageTest::destroy(this as *mut PageTest); }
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
        type_info: std::ptr::null(),
        slots: PageTestPredefinedSpacesTestVtable {
            destroy: PageTestPredefinedSpacesTest::destroy,
            delete: |p0| unsafe {
                PageTestPredefinedSpacesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PageTestPredefinedSpacesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestNormalPageIndexingTest {
    pub base: PageTest,
}

impl PageTestNormalPageIndexingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let expected_number_of_pages: usize = 10;
        rt::object!(persistents = VectorGCedBasicPersistentAllocator8::construct(NUMBER_OF_OBJECTS));
        for p in rt::each(
            VectorGCedBasicPersistentAllocator8::begin(persistents).__i,
            VectorGCedBasicPersistentAllocator8::end(persistents).__i,
        ) {
            BasicPersistent8::assign_2(
                p,
                make_garbage_collected::<GCedVtable<8>, MakeGarbageCollectedTraitInternalAllocationDispatcher8, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                ),
            );
        }
        let heap = PageTest::get_raw_heap(this as *mut PageTest) as *const RawHeap;
        let space = RawHeap::space_const(heap, RegularSpaceType::Normal1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kExpectedNumberOfPages".as_ptr(),
                c"space->size()".as_ptr(),
                &raw const expected_number_of_pages,
                &BaseSpace::size(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut page_n: usize = 0;
        let mut begin = BaseSpace::begin_const(space);
        let end = BaseSpace::end_const(space);
        while !eq_wrap_iter_wrap_iter::<*mut BasePage>(begin, end) {
            let page = *begin.deref() as *const BasePage;
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BasePage::is_large(page)),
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
                                __data: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                                __size: 53,
                                _of: std::marker::PhantomData,
                            },
                            114,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"page->is_large()".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*const BaseSpace, *mut BaseSpace>(
                    &raw mut gtest_ar,
                    c"space".as_ptr(),
                    c"&page->space()".as_ptr(),
                    &raw const space,
                    &BasePage::space(page),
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
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            115,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            page_n = page_n.wrapping_add(1);
            __wrap_iter::<*const *mut BasePage>::inc(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"page_n".as_ptr(),
                c"space->size()".as_ptr(),
                &raw const page_n,
                &BaseSpace::size(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_TEST_NORMAL_PAGE_INDEXING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_test_normal_page_indexing_test_test_info() {
    *PAGE_TEST_NORMAL_PAGE_INDEXING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageTestNormalPageIndexingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NormalPageIndexing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                93,
            ),
            UniquePtrPageTestNormalPageIndexingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageTestNormalPageIndexingTest>>(
                    TestFactoryImplVtable::<PageTestNormalPageIndexingTest>::new_page_test_normal_page_indexing_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const NUMBER_OF_OBJECTS: usize = 53720;

impl PageTestNormalPageIndexingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PageTest::construct(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PAGE_TEST_NORMAL_PAGE_INDEXING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageTest::destroy(this as *mut PageTest); }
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
        type_info: std::ptr::null(),
        slots: PageTestNormalPageIndexingTestVtable {
            destroy: PageTestNormalPageIndexingTest::destroy,
            delete: |p0| unsafe {
                PageTestNormalPageIndexingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PageTestNormalPageIndexingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestLargePageIndexingTest {
    pub base: PageTest,
}

impl PageTestLargePageIndexingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let expected_number_of_pages: usize = 10;
        let number_of_objects = expected_number_of_pages;
        rt::object!(persistents = VectorGCedBasicPersistentAllocator131072::construct(number_of_objects));
        for p in rt::each(
            VectorGCedBasicPersistentAllocator131072::begin(persistents).__i,
            VectorGCedBasicPersistentAllocator131072::end(persistents).__i,
        ) {
            BasicPersistent131072GCed::assign_2(
                p,
                make_garbage_collected_allocation_handle_5::<
                    GCedVtable<131072>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_3,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
            );
        }
        let heap = PageTest::get_raw_heap(this as *mut PageTest) as *const RawHeap;
        let space = RawHeap::space_const(heap, RegularSpaceType::Large);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kExpectedNumberOfPages".as_ptr(),
                c"space->size()".as_ptr(),
                &raw const expected_number_of_pages,
                &BaseSpace::size(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut page_n: usize = 0;
        let mut begin = BaseSpace::begin_const(space);
        let end = BaseSpace::end_const(space);
        while !eq_wrap_iter_wrap_iter::<*mut BasePage>(begin, end) {
            let page = *begin.deref() as *const BasePage;
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(BasePage::is_large(page)),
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
                                __data: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                                __size: 53,
                                _of: std::marker::PhantomData,
                            },
                            139,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"page->is_large()".as_ptr(),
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
            page_n = page_n.wrapping_add(1);
            __wrap_iter::<*const *mut BasePage>::inc(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"page_n".as_ptr(),
                c"space->size()".as_ptr(),
                &raw const page_n,
                &BaseSpace::size(space),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_TEST_LARGE_PAGE_INDEXING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_test_large_page_indexing_test_test_info() {
    *PAGE_TEST_LARGE_PAGE_INDEXING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageTestLargePageIndexingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargePageIndexing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrPageTestLargePageIndexingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageTestLargePageIndexingTest>>(
                    TestFactoryImplVtable::<PageTestLargePageIndexingTest>::new_page_test_large_page_indexing_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTestLargePageIndexingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PageTest::construct(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PAGE_TEST_LARGE_PAGE_INDEXING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageTest::destroy(this as *mut PageTest); }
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
        type_info: std::ptr::null(),
        slots: PageTestLargePageIndexingTestVtable {
            destroy: PageTestLargePageIndexingTest::destroy,
            delete: |p0| unsafe {
                PageTestLargePageIndexingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PageTestLargePageIndexingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestHeapObjectHeaderOnBasePageIndexingTest {
    pub base: PageTest,
}

impl PageTestHeapObjectHeaderOnBasePageIndexingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let number_of_objects: usize = 5373;
        let left_space: usize = 0;
        rt::object!(persistents = VectorGCedBasicPersistentAllocator8::construct(number_of_objects));
        for p in rt::each(
            VectorGCedBasicPersistentAllocator8::begin(persistents).__i,
            VectorGCedBasicPersistentAllocator8::end(persistents).__i,
        ) {
            BasicPersistent8::assign_2(
                p,
                make_garbage_collected::<GCedVtable<8>, MakeGarbageCollectedTraitInternalAllocationDispatcher8, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                ),
            );
        }
        let page = BasePage::from_payload(BasicPersistent8::get(VectorGCedBasicPersistentAllocator8::index(
            persistents,
            0,
        )) as *mut rt::c_void) as *const NormalPage;
        let mut size: usize = 0;
        let mut num: usize = 0;
        let mut begin = NormalPage::begin_const(page);
        let end = NormalPage::end_const(page);
        while NormalPageIteratorImpl::<*const HeapObjectHeader>::ne(&raw const begin, end) {
            let header = NormalPageIteratorImpl::<*const HeapObjectHeader>::deref(&raw mut begin);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u8_ptr_u8(
                    &raw mut gtest_ar,
                    c"reinterpret_cast<Address>(persistents[num].Get())".as_ptr(),
                    c"header.ObjectStart()".as_ptr(),
                    &(BasicPersistent8::get(VectorGCedBasicPersistentAllocator8::index(persistents, num)) as *mut u8),
                    &HeapObjectHeader::object_start(header),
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
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            164,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            size = size.wrapping_add(HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header));
            num = num.wrapping_add(1);
            NormalPageIteratorImpl::<*const HeapObjectHeader>::inc(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"num".as_ptr(),
                c"persistents.size()".as_ptr(),
                &raw const num,
                &VectorGCedBasicPersistentAllocator8::size(persistents),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size + kLeftSpace".as_ptr(),
                c"NormalPage::PayloadSize()".as_ptr(),
                &(size + left_space),
                &NormalPage::payload_size(),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_TEST_HEAP_OBJECT_HEADER_ON_BASE_PAGE_INDEXING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_page_test_heap_object_header_on_base_page_indexing_test_test_info() {
    *PAGE_TEST_HEAP_OBJECT_HEADER_ON_BASE_PAGE_INDEXING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageTestHeapObjectHeaderOnBasePageIndexingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HeapObjectHeaderOnBasePageIndexing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                145,
            ),
            UniquePtrPageTestHeapObjectHeaderOnBasePageIndexingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageTestHeapObjectHeaderOnBasePageIndexingTest>>(TestFactoryImplVtable::<PageTestHeapObjectHeaderOnBasePageIndexingTest>::new_page_test_heap_object_header_on_base_page_indexing_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTestHeapObjectHeaderOnBasePageIndexingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PageTest::construct(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PAGE_TEST_HEAP_OBJECT_HEADER_ON_BASE_PAGE_INDEXING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageTest::destroy(this as *mut PageTest); }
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
    type_info: std::ptr::null(),
    slots: PageTestHeapObjectHeaderOnBasePageIndexingTestVtable {
        destroy: PageTestHeapObjectHeaderOnBasePageIndexingTest::destroy,
        delete: |p0| unsafe {
            PageTestHeapObjectHeaderOnBasePageIndexingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageTestHeapObjectHeaderOnBasePageIndexingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestHeapObjectHeaderOnLargePageIndexingTest {
    pub base: PageTest,
}

impl PageTestHeapObjectHeaderOnLargePageIndexingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected_allocation_handle_5::<
            GCedVtable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_3,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let page = BasePage::from_payload(gced as *mut rt::c_void) as *const LargePage;
        let expected_payload_size: usize = 131088;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_payload_size".as_ptr(),
                c"page->PayloadSize()".as_ptr(),
                &raw const expected_payload_size,
                &LargePage::payload_size(page),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let header = LargePage::object_header_const(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u8_ptr_u8(
                &raw mut gtest_ar,
                c"reinterpret_cast<Address>(gced)".as_ptr(),
                c"header->ObjectStart()".as_ptr(),
                &(gced as *mut u8),
                &HeapObjectHeader::object_start(header),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_TEST_HEAP_OBJECT_HEADER_ON_LARGE_PAGE_INDEXING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_page_test_heap_object_header_on_large_page_indexing_test_test_info() {
    *PAGE_TEST_HEAP_OBJECT_HEADER_ON_LARGE_PAGE_INDEXING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageTestHeapObjectHeaderOnLargePageIndexingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HeapObjectHeaderOnLargePageIndexing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                172,
            ),
            UniquePtrPageTestHeapObjectHeaderOnLargePageIndexingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageTestHeapObjectHeaderOnLargePageIndexingTest>>(TestFactoryImplVtable::<PageTestHeapObjectHeaderOnLargePageIndexingTest>::new_page_test_heap_object_header_on_large_page_indexing_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTestHeapObjectHeaderOnLargePageIndexingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PageTest::construct(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PAGE_TEST_HEAP_OBJECT_HEADER_ON_LARGE_PAGE_INDEXING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageTest::destroy(this as *mut PageTest); }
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
    type_info: std::ptr::null(),
    slots: PageTestHeapObjectHeaderOnLargePageIndexingTestVtable {
        destroy: PageTestHeapObjectHeaderOnLargePageIndexingTest::destroy,
        delete: |p0| unsafe {
            PageTestHeapObjectHeaderOnLargePageIndexingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageTestHeapObjectHeaderOnLargePageIndexingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestNormalPageCreationDestructionTest {
    pub base: PageTest,
}

impl PageTestNormalPageCreationDestructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = PageTest::get_raw_heap(this as *mut PageTest);
        let backend =
            HeapBase::page_backend(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase)
                as *const PageBackend;
        let space = RawHeap::space(heap, RegularSpaceType::Normal1) as *mut NormalPageSpace;
        let page = NormalPage::try_create(PageTest::get_page_backend(this as *mut PageTest), space);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<NormalPage>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"page".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const page,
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_u8_mutrtcvoid(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend->Lookup(page->PayloadStart())".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &PageBackend::lookup(backend, NormalPage::payload_start(page)),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BaseSpace::add_page(space as *mut BaseSpace, page as *mut BasePage);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr___wrap_iter::<*mut *mut BasePage>(
                &raw mut gtest_ar,
                c"space->end()".as_ptr(),
                c"std::find(space->begin(), space->end(), page)".as_ptr(),
                &BaseSpace::end(space as *mut BaseSpace),
                &find_base_page::<NormalPage>(
                    BaseSpace::begin(space as *mut BaseSpace),
                    BaseSpace::end(space as *mut BaseSpace),
                    &raw const page,
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        FreeList::add(
            NormalPageSpace::free_list(space),
            FreeListBlock {
                address: NormalPage::payload_start(page) as *mut rt::c_void,
                size: NormalPage::payload_size(),
            },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::contains_for_testing(
                        NormalPageSpace::free_list(space),
                        FreeListBlock {
                            address: NormalPage::payload_start(page) as *mut rt::c_void,
                            size: NormalPage::payload_size()
                        }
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
                            __data: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space->free_list().ContainsForTesting( {page->PayloadStart(), page->PayloadSize()})"
                                    .as_ptr(),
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
        FreeList::clear(NormalPageSpace::free_list(space));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::contains_for_testing(
                        NormalPageSpace::free_list(space),
                        FreeListBlock {
                            address: NormalPage::payload_start(page) as *mut rt::c_void,
                            size: NormalPage::payload_size()
                        }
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
                            __data: c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"space->free_list().ContainsForTesting( {page->PayloadStart(), page->PayloadSize()})"
                                    .as_ptr(),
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
        BaseSpace::remove_page(space as *mut BaseSpace, page as *mut BasePage);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*mut *mut BasePage>, __wrap_iter<*mut *mut BasePage>>(
                &raw mut gtest_ar,
                c"space->end()".as_ptr(),
                c"std::find(space->begin(), space->end(), page)".as_ptr(),
                &BaseSpace::end(space as *mut BaseSpace),
                &find_base_page::<NormalPage>(
                    BaseSpace::begin(space as *mut BaseSpace),
                    BaseSpace::end(space as *mut BaseSpace),
                    &raw const page,
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        NormalPage::destroy_with_page(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend->Lookup(page->PayloadStart())".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::lookup(backend, NormalPage::payload_start(page)),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_TEST_NORMAL_PAGE_CREATION_DESTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_test_normal_page_creation_destruction_test_test_info() {
    *PAGE_TEST_NORMAL_PAGE_CREATION_DESTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageTestNormalPageCreationDestructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NormalPageCreationDestruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    186,
                );
                t_2.live()
            },
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                186,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                186,
            ),
            UniquePtrPageTestNormalPageCreationDestructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageTestNormalPageCreationDestructionTest>>(TestFactoryImplVtable::<PageTestNormalPageCreationDestructionTest>::new_page_test_normal_page_creation_destruction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTestNormalPageCreationDestructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PageTest::construct(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PAGE_TEST_NORMAL_PAGE_CREATION_DESTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageTest::destroy(this as *mut PageTest); }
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
    type_info: std::ptr::null(),
    slots: PageTestNormalPageCreationDestructionTestVtable {
        destroy: PageTestNormalPageCreationDestructionTest::destroy,
        delete: |p0| unsafe {
            PageTestNormalPageCreationDestructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageTestNormalPageCreationDestructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestLargePageCreationDestructionTest {
    pub base: PageTest,
}

impl PageTestLargePageCreationDestructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object_size: usize = 2 * LARGE_OBJECT_SIZE_THRESHOLD;
        let heap = PageTest::get_raw_heap(this as *mut PageTest);
        let backend =
            HeapBase::page_backend(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase)
                as *const PageBackend;
        let space = RawHeap::space(heap, RegularSpaceType::Large) as *mut LargePageSpace;
        let page = LargePage::try_create(PageTest::get_page_backend(this as *mut PageTest), space, object_size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<LargePage>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"page".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const page,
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_u8_mutrtcvoid(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend->Lookup(page->PayloadStart())".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &PageBackend::lookup(backend, LargePage::payload_start(page)),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BaseSpace::add_page(space as *mut BaseSpace, page as *mut BasePage);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr___wrap_iter::<*mut *mut BasePage>(
                &raw mut gtest_ar,
                c"space->end()".as_ptr(),
                c"std::find(space->begin(), space->end(), page)".as_ptr(),
                &BaseSpace::end(space as *mut BaseSpace),
                &find_base_page::<LargePage>(
                    BaseSpace::begin(space as *mut BaseSpace),
                    BaseSpace::end(space as *mut BaseSpace),
                    &raw const page,
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BaseSpace::remove_page(space as *mut BaseSpace, page as *mut BasePage);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*mut *mut BasePage>, __wrap_iter<*mut *mut BasePage>>(
                &raw mut gtest_ar,
                c"space->end()".as_ptr(),
                c"std::find(space->begin(), space->end(), page)".as_ptr(),
                &BaseSpace::end(space as *mut BaseSpace),
                &find_base_page::<LargePage>(
                    BaseSpace::begin(space as *mut BaseSpace),
                    BaseSpace::end(space as *mut BaseSpace),
                    &raw const page,
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        LargePage::destroy_with_page(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"backend->Lookup(page->PayloadStart())".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::lookup(backend, LargePage::payload_start(page)),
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_TEST_LARGE_PAGE_CREATION_DESTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_test_large_page_creation_destruction_test_test_info() {
    *PAGE_TEST_LARGE_PAGE_CREATION_DESTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageTestLargePageCreationDestructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargePageCreationDestruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                211,
            ),
            UniquePtrPageTestLargePageCreationDestructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageTestLargePageCreationDestructionTest>>(TestFactoryImplVtable::<PageTestLargePageCreationDestructionTest>::new_page_test_large_page_creation_destruction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTestLargePageCreationDestructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PageTest::construct(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PAGE_TEST_LARGE_PAGE_CREATION_DESTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageTest::destroy(this as *mut PageTest); }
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
    type_info: std::ptr::null(),
    slots: PageTestLargePageCreationDestructionTestVtable {
        destroy: PageTestLargePageCreationDestructionTest::destroy,
        delete: |p0| unsafe {
            PageTestLargePageCreationDestructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageTestLargePageCreationDestructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageTestObjectHeaderFromInnerAddressTest {
    pub base: PageTest,
}

impl PageTestObjectHeaderFromInnerAddressTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object =
            make_garbage_collected::<GCedVtable<64>, MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed_2, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
        let expected = HeapObjectHeader::from_object(object as *mut rt::c_void) as *const HeapObjectHeader;
        let mut inner_ptr = object as *const u8;
        while inner_ptr < object.add(1) as *const u8 {
            let hoh = BasePage::object_header_from_inner_address_2::<{ AccessMode::NonAtomic as u8 }>(
                BasePage::from_payload(object as *mut rt::c_void),
                inner_ptr as *const rt::c_void,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*const HeapObjectHeader, *const HeapObjectHeader>(
                    &raw mut gtest_ar,
                    c"&expected".as_ptr(),
                    c"&hoh".as_ptr(),
                    &{ expected },
                    &{ hoh },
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
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            267,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            inner_ptr = inner_ptr.add(1);
        }
        let object = make_garbage_collected_allocation_handle_5::<
            GCedVtable<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_3,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let expected = HeapObjectHeader::from_object(object as *mut rt::c_void) as *const HeapObjectHeader;
        let hoh = BasePage::object_header_from_inner_address_2::<{ AccessMode::NonAtomic as u8 }>(
            BasePage::from_payload(object as *mut rt::c_void),
            (object as *const u8).add(LARGE_OBJECT_SIZE_THRESHOLD) as *const rt::c_void,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const HeapObjectHeader, *const HeapObjectHeader>(
                &raw mut gtest_ar,
                c"&expected".as_ptr(),
                c"&hoh".as_ptr(),
                &{ expected },
                &{ hoh },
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
                        c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PAGE_TEST_OBJECT_HEADER_FROM_INNER_ADDRESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_page_test_object_header_from_inner_address_test_test_info() {
    *PAGE_TEST_OBJECT_HEADER_FROM_INNER_ADDRESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPageTestObjectHeaderFromInnerAddressTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectHeaderFromInnerAddress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            get_type_id_page_test(),
            SuiteApiResolver::<PageTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<PageTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-page-unittest.cc".as_ptr(),
                257,
            ),
            UniquePtrPageTestObjectHeaderFromInnerAddressTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PageTestObjectHeaderFromInnerAddressTest>>(TestFactoryImplVtable::<PageTestObjectHeaderFromInnerAddressTest>::new_page_test_object_header_from_inner_address_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PageTestObjectHeaderFromInnerAddressTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PageTest::construct(this as *mut PageTest);
        *(this as *mut *const rt::Table) =
            &raw const PAGE_TEST_OBJECT_HEADER_FROM_INNER_ADDRESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageTest::destroy(this as *mut PageTest); }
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
    type_info: std::ptr::null(),
    slots: PageTestObjectHeaderFromInnerAddressTestVtable {
        destroy: PageTestObjectHeaderFromInnerAddressTest::destroy,
        delete: |p0| unsafe {
            PageTestObjectHeaderFromInnerAddressTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PageTestObjectHeaderFromInnerAddressTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
