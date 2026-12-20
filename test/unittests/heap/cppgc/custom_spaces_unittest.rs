// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/custom-spaces-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher,
    MakeGarbageCollectedTraitInternalAllocationDispatcher_2, make_garbage_collected_allocation_handle_3,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::heap::{Heap, HeapOptions};
use crate::include::cppgc::platform::Platform;
use crate::lib::memory::{
    UniquePtrHeap, UniquePtrTestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest,
    UniquePtrTestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest,
    UniquePtrTestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest,
    UniquePtrTestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest,
    UniquePtrTestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest,
    UniquePtrTestWithHeapWithCustomSpacesSweepCustomSpaceTest, allocator, make_unique, shared_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorCustomSpaceBase;
use crate::samples::cppgc::hello_world::Destroy;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::heap_space::BaseSpace;
use crate::src::heap::cppgc_internal::raw_heap::{NUMBER_OF_REGULAR_SPACES_STATIC, RawHeap, RegularSpaceType};
use crate::test_::unittests::copies::include::cppgc::allocation::MakeGarbageCollectedTraitInternalAllocationDispatcherCustomSpace1;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_heap_with_compactable_custom_spaces, get_type_id_test_with_heap_with_custom_spaces,
};
use crate::test_::unittests::heap::cppgc::tests::{TEST_WITH_PLATFORM_PLATFORM, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, cmp_helper_ne_ptr,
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
pub struct CustomSpace1 {
    pub base: CustomSpace<CustomSpace1>,
}

impl CustomSpace1 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.base.base.vptr = &raw const CUSTOM_SPACE1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpace::<Self>::destroy(this as *mut CustomSpace<Self>); }

    pub const SPACE_INDEX: usize = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace1Vtable {
    pub destroy: unsafe fn(*mut CustomSpace1),
    pub delete: unsafe fn(*mut CustomSpace1),
    pub get_custom_space_index: unsafe fn(*const CustomSpace1) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const CustomSpace1) -> bool,
}

pub static CUSTOM_SPACE1_VTABLE: rt::Const<(rt::VTable<CustomSpace1Vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace1Vtable {
        destroy: CustomSpace1::destroy,
        delete: |p0| unsafe {
            CustomSpace1::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_custom_space_index: |p0| unsafe {
            CustomSpace::<CustomSpace1>::get_custom_space_index(p0 as *const CustomSpace<CustomSpace1>)
        },
        is_compactable: |p0| unsafe {
            CustomSpace::<CustomSpace1>::is_compactable(p0 as *const CustomSpace<CustomSpace1>)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace2 {
    pub base: CustomSpace<CustomSpace2>,
}

impl CustomSpace2 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.base.base.vptr = &raw const CUSTOM_SPACE2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpace::<Self>::destroy(this as *mut CustomSpace<Self>); }

    pub const SPACE_INDEX: usize = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace2Vtable {
    pub destroy: unsafe fn(*mut CustomSpace2),
    pub delete: unsafe fn(*mut CustomSpace2),
    pub get_custom_space_index: unsafe fn(*const CustomSpace2) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const CustomSpace2) -> bool,
}

pub static CUSTOM_SPACE2_VTABLE: rt::Const<(rt::VTable<CustomSpace2Vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace2Vtable {
        destroy: CustomSpace2::destroy,
        delete: |p0| unsafe {
            CustomSpace2::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_custom_space_index: |p0| unsafe {
            CustomSpace::<CustomSpace2>::get_custom_space_index(p0 as *const CustomSpace<CustomSpace2>)
        },
        is_compactable: |p0| unsafe {
            CustomSpace::<CustomSpace2>::is_compactable(p0 as *const CustomSpace<CustomSpace2>)
        },
    },
},));

pub static G_DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces {
    pub base: TestWithPlatform,
    pub heap: UniquePtrHeap,
}

impl TestWithHeapWithCustomSpaces {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const TEST_WITH_HEAP_WITH_CUSTOM_SPACES_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrHeap::destroy::<(), (), ()>(&raw mut (*this).heap);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const TEST_WITH_HEAP_WITH_CUSTOM_SPACES_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = UniquePtrHeap::new();
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        VectorCustomSpaceBase::emplace_back_custom_space1(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique::<CustomSpace1>(CustomSpace1::new())).0,
        );
        VectorCustomSpaceBase::emplace_back_custom_space2(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique::<CustomSpace2>(CustomSpace2::new())).0,
        );
        UniquePtrHeap::assign_move::<(), ()>(
            &raw mut (*this).heap,
            &mut rt::scoped(Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()),
                &mut rt::scoped(HeapOptions::new_move(&raw mut options)).0,
            ))
            .0,
        );
        *G_DESTRUCTOR_CALLCOUNT.p() = 0;
    }

    #[inline]
    pub unsafe fn precise_gc(this: *mut Self) {
        Heap::force_garbage_collection_slow(
            (*this).heap.arrow(),
            TestInfo::name(UnitTest::current_test_info(UnitTest::get_instance())),
            c"Testing".as_ptr(),
            EmbedderStackState::NoHeapPointers,
        );
    }

    #[inline]
    pub unsafe fn get_heap(this: *const Self) -> *mut Heap { (*this).heap.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesVtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpaces),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpaces),
    pub set_up: unsafe fn(*mut TestWithHeapWithCustomSpaces),
    pub tear_down: unsafe fn(*mut TestWithHeapWithCustomSpaces),
    pub test_body: unsafe fn(*mut TestWithHeapWithCustomSpaces),
    pub setup: unsafe fn(*mut TestWithHeapWithCustomSpaces) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_VTABLE: rt::Const<(rt::VTable<TestWithHeapWithCustomSpacesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithHeapWithCustomSpacesVtable {
            destroy: TestWithHeapWithCustomSpaces::destroy,
            delete: |p0| unsafe {
                TestWithHeapWithCustomSpaces::destroy(p0);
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
pub struct RegularGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCed1 {
    pub _empty: u8,
}

impl CustomGCed1 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl Destroy for CustomGCed1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CustomGCed1::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCed2 {
    pub _empty: u8,
}

impl CustomGCed2 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl Destroy for CustomGCed2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CustomGCed2::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCedFinal1 {
    pub _empty: u8,
}

impl CustomGCedFinal1 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl Destroy for CustomGCedFinal1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CustomGCedFinal1::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCedFinal2 {
    pub _empty: u8,
}

impl CustomGCedFinal2 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl Destroy for CustomGCedFinal2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CustomGCedFinal2::destroy(this) }
}

pub const DOUBLE_WORD: usize = 2 * size_of::<*mut rt::c_void>();

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct CustomGCedWithDoubleWordAlignment {
    pub _empty: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest {
    pub base: TestWithHeapWithCustomSpaces,
}

impl TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let regular = make_garbage_collected_allocation_handle_3::<
            RegularGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<RegularGCed, { CanContainMixins::No as i32 }>,
            0,
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        let custom1 = make_garbage_collected_allocation_handle_3::<
            CustomGCed1,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CustomGCed1, CustomSpace1>,
            { CustomSpace1::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        let custom2 = make_garbage_collected_allocation_handle_3::<
            CustomGCed2,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CustomGCed2, CustomSpace2>,
            { CustomSpace2::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"NormalPage::FromPayload(custom1)->space().index()".as_ptr(),
                NUMBER_OF_REGULAR_SPACES_STATIC.p(),
                &BaseSpace::index(BasePage::space(BasePage::from_payload(custom1 as *mut rt::c_void))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        123,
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
                c"RawHeap::kNumberOfRegularSpaces + 1".as_ptr(),
                c"NormalPage::FromPayload(custom2)->space().index()".as_ptr(),
                &(RawHeap::NUMBER_OF_REGULAR_SPACES + 1),
                &BaseSpace::index(BasePage::space(BasePage::from_payload(custom2 as *mut rt::c_void))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        125,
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
                c"static_cast<size_t>(RawHeap::RegularSpaceType::kNormal1)".as_ptr(),
                c"NormalPage::FromPayload(regular)->space().index()".as_ptr(),
                &(RegularSpaceType::Normal1 as usize),
                &BaseSpace::index(BasePage::space(BasePage::from_payload(regular as *mut rt::c_void))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        127,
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
        rt::temp!(t_4, UniquePtrTestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TestWithHeapWithCustomSpaces".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AllocateOnCustomSpaces".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_type_id_test_with_heap_with_custom_spaces(),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrTestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest>>(TestFactoryImplVtable::<TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest>::new_test_with_heap_with_custom_spaces_allocate_on_custom_spaces_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapWithCustomSpaces::construct(this as *mut TestWithHeapWithCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_ON_CUSTOM_SPACES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapWithCustomSpaces::destroy(this as *mut TestWithHeapWithCustomSpaces);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTestVtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest),
    pub set_up: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest),
    pub tear_down: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest),
    pub test_body: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest),
    pub setup:
        unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_ON_CUSTOM_SPACES_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTestVtable {
        destroy: TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest::destroy,
        delete: |p0| unsafe {
            TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest {
    pub base: TestWithHeapWithCustomSpaces,
}

impl TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let custom_aligned = make_garbage_collected_allocation_handle_3::<
            CustomGCedWithDoubleWordAlignment,
            MakeGarbageCollectedTraitInternalAllocationDispatcherCustomSpace1,
            0,
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"reinterpret_cast<uintptr_t>(custom_aligned) & kAlignmentMask".as_ptr(),
                &0,
                &(custom_aligned as usize & ALIGNMENT_MASK),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_DOUBLE_WORD_ALIGNED_ON_CUSTOM_SPACE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_test_with_heap_with_custom_spaces_allocate_double_word_aligned_on_custom_space_test_test_info() {
    *TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_DOUBLE_WORD_ALIGNED_ON_CUSTOM_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TestWithHeapWithCustomSpaces".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AllocateDoubleWordAlignedOnCustomSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    130,
                );
                t_2.live()
            },
            get_type_id_test_with_heap_with_custom_spaces(),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                130,
            ),
            UniquePtrTestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest>>(TestFactoryImplVtable::<TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest>::new_test_with_heap_with_custom_spaces_allocate_double_word_aligned_on_custom_space_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const ALIGNMENT_MASK: usize = DOUBLE_WORD - 1;

impl TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapWithCustomSpaces::construct(this as *mut TestWithHeapWithCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_DOUBLE_WORD_ALIGNED_ON_CUSTOM_SPACE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapWithCustomSpaces::destroy(this as *mut TestWithHeapWithCustomSpaces);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTestVtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest),
    pub set_up: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest),
    pub tear_down: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest),
    pub test_body: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest),
    pub setup: unsafe fn(
        *mut TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_DOUBLE_WORD_ALIGNED_ON_CUSTOM_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTestVtable {
        destroy: TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest::destroy,
        delete: |p0| unsafe {
            TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest {
    pub base: TestWithHeapWithCustomSpaces,
}

impl TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let regular = make_garbage_collected_allocation_handle_3::<
            RegularGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<RegularGCed, { CanContainMixins::No as i32 }>,
            0,
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        let custom1 = make_garbage_collected_allocation_handle_3::<
            CustomGCed1,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CustomGCed1, CustomSpace1>,
            { CustomSpace1::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        let custom2 = make_garbage_collected_allocation_handle_3::<
            CustomGCed2,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CustomGCed2, CustomSpace2>,
            { CustomSpace2::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr::<BasePage>(
                &raw mut gtest_ar,
                c"NormalPage::FromPayload(regular)".as_ptr(),
                c"NormalPage::FromPayload(custom1)".as_ptr(),
                &BasePage::from_payload(regular as *mut rt::c_void),
                &BasePage::from_payload(custom1 as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr::<BasePage>(
                &raw mut gtest_ar,
                c"NormalPage::FromPayload(regular)".as_ptr(),
                c"NormalPage::FromPayload(custom2)".as_ptr(),
                &BasePage::from_payload(regular as *mut rt::c_void),
                &BasePage::from_payload(custom2 as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr::<BasePage>(
                &raw mut gtest_ar,
                c"NormalPage::FromPayload(custom1)".as_ptr(),
                c"NormalPage::FromPayload(custom2)".as_ptr(),
                &BasePage::from_payload(custom1 as *mut rt::c_void),
                &BasePage::from_payload(custom2 as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_DIFFERENT_SPACES_USES_DIFFERENT_PAGES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_test_with_heap_with_custom_spaces_different_spaces_uses_different_pages_test_test_info() {
    *TEST_WITH_HEAP_WITH_CUSTOM_SPACES_DIFFERENT_SPACES_USES_DIFFERENT_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TestWithHeapWithCustomSpaces".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"DifferentSpacesUsesDifferentPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    138,
                );
                t_2.live()
            },
            get_type_id_test_with_heap_with_custom_spaces(),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                138,
            ),
            UniquePtrTestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest>>(TestFactoryImplVtable::<TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest>::new_test_with_heap_with_custom_spaces_different_spaces_uses_different_pages_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapWithCustomSpaces::construct(this as *mut TestWithHeapWithCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_HEAP_WITH_CUSTOM_SPACES_DIFFERENT_SPACES_USES_DIFFERENT_PAGES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapWithCustomSpaces::destroy(this as *mut TestWithHeapWithCustomSpaces);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTestVtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest),
    pub set_up: unsafe fn(*mut TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest),
    pub tear_down: unsafe fn(*mut TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest),
    pub test_body: unsafe fn(*mut TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest),
    pub setup: unsafe fn(
        *mut TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_DIFFERENT_SPACES_USES_DIFFERENT_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTestVtable {
        destroy: TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest::destroy,
        delete: |p0| unsafe {
            TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest {
    pub base: TestWithHeapWithCustomSpaces,
}

impl TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let regular = make_garbage_collected_allocation_handle_3::<
            RegularGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<RegularGCed, { CanContainMixins::No as i32 }>,
            0,
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        let custom1 = make_garbage_collected_allocation_handle_3::<
            CustomGCedFinal1,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CustomGCedFinal1, CustomSpace1>,
            { CustomSpace1::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        let custom2 = make_garbage_collected_allocation_handle_3::<
            CustomGCedFinal2,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CustomGCedFinal2, CustomSpace1>,
            { CustomSpace1::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"NormalPage::FromPayload(custom1)->space().index()".as_ptr(),
                NUMBER_OF_REGULAR_SPACES_STATIC.p(),
                &BaseSpace::index(BasePage::space(BasePage::from_payload(custom1 as *mut rt::c_void))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        159,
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
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"NormalPage::FromPayload(custom2)->space().index()".as_ptr(),
                NUMBER_OF_REGULAR_SPACES_STATIC.p(),
                &BaseSpace::index(BasePage::space(BasePage::from_payload(custom2 as *mut rt::c_void))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        161,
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
                c"static_cast<size_t>(RawHeap::RegularSpaceType::kNormal1)".as_ptr(),
                c"NormalPage::FromPayload(regular)->space().index()".as_ptr(),
                &(RegularSpaceType::Normal1 as usize),
                &BaseSpace::index(BasePage::space(BasePage::from_payload(regular as *mut rt::c_void))),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_ON_CUSTOM_SPACES_SPECIFIED_THROUGH_BASE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_test_with_heap_with_custom_spaces_allocate_on_custom_spaces_specified_through_base_test_test_info()
{
    *TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_ON_CUSTOM_SPACES_SPECIFIED_THROUGH_BASE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TestWithHeapWithCustomSpaces".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AllocateOnCustomSpacesSpecifiedThroughBase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            get_type_id_test_with_heap_with_custom_spaces(),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                151,
            ),
            UniquePtrTestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest,
                        >::new_test_with_heap_with_custom_spaces_allocate_on_custom_spaces_specified_through_base_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapWithCustomSpaces::construct(this as *mut TestWithHeapWithCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_ON_CUSTOM_SPACES_SPECIFIED_THROUGH_BASE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapWithCustomSpaces::destroy(this as *mut TestWithHeapWithCustomSpaces);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTestVtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest),
    pub set_up: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest),
    pub tear_down: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest),
    pub test_body: unsafe fn(*mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest),
    pub setup: unsafe fn(
        *mut TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_ON_CUSTOM_SPACES_SPECIFIED_THROUGH_BASE_TEST_VTABLE: rt::Const<
    (rt::VTable<TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTestVtable {
        destroy: TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest::destroy,
        delete: |p0| unsafe {
            TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesSweepCustomSpaceTest {
    pub base: TestWithHeapWithCustomSpaces,
}

impl TestWithHeapWithCustomSpacesSweepCustomSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected_allocation_handle_3::<
            CustomGCedFinal1,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CustomGCedFinal1, CustomSpace1>,
            { CustomSpace1::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        make_garbage_collected_allocation_handle_3::<
            CustomGCedFinal2,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CustomGCedFinal2, CustomSpace1>,
            { CustomSpace1::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        make_garbage_collected_allocation_handle_3::<
            CustomGCed1,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CustomGCed1, CustomSpace1>,
            { CustomSpace1::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        make_garbage_collected_allocation_handle_3::<
            CustomGCed2,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CustomGCed2, CustomSpace2>,
            { CustomSpace2::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCustomSpaces::get_heap(
            this as *const TestWithHeapWithCustomSpaces,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TestWithHeapWithCustomSpaces::precise_gc(this as *mut TestWithHeapWithCustomSpaces);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &4,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_SWEEP_CUSTOM_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_test_with_heap_with_custom_spaces_sweep_custom_space_test_test_info() {
    *TEST_WITH_HEAP_WITH_CUSTOM_SPACES_SWEEP_CUSTOM_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithHeapWithCustomSpacesSweepCustomSpaceTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TestWithHeapWithCustomSpaces".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SweepCustomSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            get_type_id_test_with_heap_with_custom_spaces(),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                166,
            ),
            UniquePtrTestWithHeapWithCustomSpacesSweepCustomSpaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithHeapWithCustomSpacesSweepCustomSpaceTest>>(TestFactoryImplVtable::<TestWithHeapWithCustomSpacesSweepCustomSpaceTest>::new_test_with_heap_with_custom_spaces_sweep_custom_space_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithHeapWithCustomSpacesSweepCustomSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapWithCustomSpaces::construct(this as *mut TestWithHeapWithCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_HEAP_WITH_CUSTOM_SPACES_SWEEP_CUSTOM_SPACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapWithCustomSpaces::destroy(this as *mut TestWithHeapWithCustomSpaces);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpacesSweepCustomSpaceTestVtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCustomSpacesSweepCustomSpaceTest),
    pub delete: unsafe fn(*mut TestWithHeapWithCustomSpacesSweepCustomSpaceTest),
    pub set_up: unsafe fn(*mut TestWithHeapWithCustomSpacesSweepCustomSpaceTest),
    pub tear_down: unsafe fn(*mut TestWithHeapWithCustomSpacesSweepCustomSpaceTest),
    pub test_body: unsafe fn(*mut TestWithHeapWithCustomSpacesSweepCustomSpaceTest),
    pub setup: unsafe fn(*mut TestWithHeapWithCustomSpacesSweepCustomSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_SWEEP_CUSTOM_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCustomSpacesSweepCustomSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCustomSpacesSweepCustomSpaceTestVtable {
        destroy: TestWithHeapWithCustomSpacesSweepCustomSpaceTest::destroy,
        delete: |p0| unsafe {
            TestWithHeapWithCustomSpacesSweepCustomSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithHeapWithCustomSpacesSweepCustomSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Test custom space compactability.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace {
    pub base: CustomSpace<CompactableCustomSpace>,
}

impl CompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.base.base.vptr = &raw const COMPACTABLE_CUSTOM_SPACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpace::<Self>::destroy(this as *mut CustomSpace<Self>); }

    pub const SPACE_INDEX: usize = 0;

    pub const SUPPORTS_COMPACTION: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpaceVtable {
    pub destroy: unsafe fn(*mut CompactableCustomSpace),
    pub delete: unsafe fn(*mut CompactableCustomSpace),
    pub get_custom_space_index: unsafe fn(*const CompactableCustomSpace) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const CompactableCustomSpace) -> bool,
}

pub static COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(rt::VTable<CompactableCustomSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompactableCustomSpaceVtable {
            destroy: CompactableCustomSpace::destroy,
            delete: |p0| unsafe {
                CompactableCustomSpace::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_custom_space_index: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::get_custom_space_index(
                    p0 as *const CustomSpace<CompactableCustomSpace>,
                )
            },
            is_compactable: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::is_compactable(p0 as *const CustomSpace<CompactableCustomSpace>)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotCompactableCustomSpace {
    pub base: CustomSpace<NotCompactableCustomSpace>,
}

impl NotCompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.base.base.vptr = &raw const NOT_COMPACTABLE_CUSTOM_SPACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpace::<Self>::destroy(this as *mut CustomSpace<Self>); }

    pub const SPACE_INDEX: usize = 1;

    pub const SUPPORTS_COMPACTION: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotCompactableCustomSpaceVtable {
    pub destroy: unsafe fn(*mut NotCompactableCustomSpace),
    pub delete: unsafe fn(*mut NotCompactableCustomSpace),
    pub get_custom_space_index: unsafe fn(*const NotCompactableCustomSpace) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const NotCompactableCustomSpace) -> bool,
}

pub static NOT_COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(rt::VTable<NotCompactableCustomSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NotCompactableCustomSpaceVtable {
            destroy: NotCompactableCustomSpace::destroy,
            delete: |p0| unsafe {
                NotCompactableCustomSpace::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_custom_space_index: |p0| unsafe {
                CustomSpace::<NotCompactableCustomSpace>::get_custom_space_index(
                    p0 as *const CustomSpace<NotCompactableCustomSpace>,
                )
            },
            is_compactable: |p0| unsafe {
                CustomSpace::<NotCompactableCustomSpace>::is_compactable(
                    p0 as *const CustomSpace<NotCompactableCustomSpace>,
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultCompactableCustomSpace {
    pub base: CustomSpace<DefaultCompactableCustomSpace>,
}

impl DefaultCompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.base.base.vptr = &raw const DEFAULT_COMPACTABLE_CUSTOM_SPACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpace::<Self>::destroy(this as *mut CustomSpace<Self>); }

    pub const SPACE_INDEX: usize = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultCompactableCustomSpaceVtable {
    pub destroy: unsafe fn(*mut DefaultCompactableCustomSpace),
    pub delete: unsafe fn(*mut DefaultCompactableCustomSpace),
    pub get_custom_space_index: unsafe fn(*const DefaultCompactableCustomSpace) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const DefaultCompactableCustomSpace) -> bool,
}

pub static DEFAULT_COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(rt::VTable<DefaultCompactableCustomSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultCompactableCustomSpaceVtable {
            destroy: DefaultCompactableCustomSpace::destroy,
            delete: |p0| unsafe {
                DefaultCompactableCustomSpace::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_custom_space_index: |p0| unsafe {
                CustomSpace::<DefaultCompactableCustomSpace>::get_custom_space_index(
                    p0 as *const CustomSpace<DefaultCompactableCustomSpace>,
                )
            },
            is_compactable: |p0| unsafe {
                CustomSpace::<DefaultCompactableCustomSpace>::is_compactable(
                    p0 as *const CustomSpace<DefaultCompactableCustomSpace>,
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCompactableCustomSpaces {
    pub base: TestWithPlatform,
    pub heap: UniquePtrHeap,
}

impl TestWithHeapWithCompactableCustomSpaces {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrHeap::destroy::<(), (), ()>(&raw mut (*this).heap);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = UniquePtrHeap::new();
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        VectorCustomSpaceBase::emplace_back_compactable_custom_space_2(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique::<CompactableCustomSpace>(CompactableCustomSpace::new())).0,
        );
        VectorCustomSpaceBase::emplace_back_not_compactable_custom_space(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique::<NotCompactableCustomSpace>(NotCompactableCustomSpace::new())).0,
        );
        VectorCustomSpaceBase::emplace_back_default_compactable_custom_space(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique::<DefaultCompactableCustomSpace>(DefaultCompactableCustomSpace::new())).0,
        );
        UniquePtrHeap::assign_move::<(), ()>(
            &raw mut (*this).heap,
            &mut rt::scoped(Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()),
                &mut rt::scoped(HeapOptions::new_move(&raw mut options)).0,
            ))
            .0,
        );
        *G_DESTRUCTOR_CALLCOUNT.p() = 0;
    }

    #[inline]
    pub unsafe fn get_heap(this: *const Self) -> *mut Heap { (*this).heap.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCompactableCustomSpacesVtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces),
    pub delete: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces),
    pub set_up: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces),
    pub tear_down: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces),
    pub test_body: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces),
    pub setup: unsafe fn(*mut TestWithHeapWithCompactableCustomSpaces) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapWithCompactableCustomSpacesVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCompactableCustomSpacesVtable {
        destroy: TestWithHeapWithCompactableCustomSpaces::destroy,
        delete: |p0| unsafe {
            TestWithHeapWithCompactableCustomSpaces::destroy(p0);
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
pub struct CompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest {
    pub base: TestWithHeapWithCompactableCustomSpaces,
}

impl TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let compactable = make_garbage_collected_allocation_handle_3::<
            CompactableGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>,
            { CompactableCustomSpace::SPACE_INDEX },
        >(Heap::get_allocation_handle(TestWithHeapWithCompactableCustomSpaces::get_heap(
            this as *const TestWithHeapWithCompactableCustomSpaces,
        )));
        let not_compactable = make_garbage_collected_allocation_handle_3::<
            NotCompactableGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<NotCompactableGCed, NotCompactableCustomSpace>,
            { NotCompactableCustomSpace::SPACE_INDEX },
        >(Heap::get_allocation_handle(
            TestWithHeapWithCompactableCustomSpaces::get_heap(this as *const TestWithHeapWithCompactableCustomSpaces),
        ));
        let default_compactable = make_garbage_collected_allocation_handle_3::<
            DefaultCompactableGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<
                DefaultCompactableGCed,
                DefaultCompactableCustomSpace,
            >,
            { DefaultCompactableCustomSpace::SPACE_INDEX },
        >(Heap::get_allocation_handle(
            TestWithHeapWithCompactableCustomSpaces::get_heap(this as *const TestWithHeapWithCompactableCustomSpaces),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseSpace::is_compactable(BasePage::space(
                        BasePage::from_payload(compactable as *mut rt::c_void)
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
                            __data: c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        270,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NormalPage::FromPayload(compactable)->space().is_compactable()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BaseSpace::is_compactable(BasePage::space(
                        BasePage::from_payload(not_compactable as *mut rt::c_void)
                    ))),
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
                            __data: c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        272,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NormalPage::FromPayload(not_compactable)->space().is_compactable()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BaseSpace::is_compactable(BasePage::space(
                        BasePage::from_payload(default_compactable as *mut rt::c_void)
                    ))),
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
                            __data: c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            __size: 57,
                            _of: std::marker::PhantomData,
                        },
                        274,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NormalPage::FromPayload(default_compactable)->space().is_compactable()".as_ptr(),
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
}

pub static TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_ALLOCATE_ON_COMPACTABLE_CUSTOM_SPACES_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_with_heap_with_compactable_custom_spaces_allocate_on_compactable_custom_spaces_test_test_info()
{
    *TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_ALLOCATE_ON_COMPACTABLE_CUSTOM_SPACES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TestWithHeapWithCompactableCustomSpaces".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AllocateOnCompactableCustomSpaces".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            get_type_id_test_with_heap_with_compactable_custom_spaces(),
            SuiteApiResolver::<TestWithHeapWithCompactableCustomSpaces>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver::<TestWithHeapWithCompactableCustomSpaces>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".as_ptr(),
                263,
            ),
            UniquePtrTestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest,
                        >::new_test_with_heap_with_compactable_custom_spaces_allocate_on_compactable_custom_spaces_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapWithCompactableCustomSpaces::construct(this as *mut TestWithHeapWithCompactableCustomSpaces);
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_ALLOCATE_ON_COMPACTABLE_CUSTOM_SPACES_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapWithCompactableCustomSpaces::destroy(this as *mut TestWithHeapWithCompactableCustomSpaces);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTestVtable {
    pub destroy: unsafe fn(*mut TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest),
    pub delete: unsafe fn(*mut TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest),
    pub set_up: unsafe fn(*mut TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest),
    pub tear_down: unsafe fn(*mut TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest),
    pub test_body: unsafe fn(*mut TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest),
    pub setup: unsafe fn(
        *mut TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_ALLOCATE_ON_COMPACTABLE_CUSTOM_SPACES_TEST_VTABLE: rt::Const<
    (rt::VTable<TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTestVtable {
        destroy: TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest::destroy,
        delete: |p0| unsafe {
            TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
