// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/custom-spaces-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::make_garbage_collected;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::heap::{Heap, HeapOptions};
use crate::lib::memory::{
    UniquePtrTestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest,
    UniquePtrTestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest,
    UniquePtrTestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest,
    UniquePtrTestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest,
    UniquePtrTestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest,
    UniquePtrTestWithHeapWithCustomSpacesSweepCustomSpaceTest, allocator, default_delete, make_unique, shared_ptr,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::raw_heap::{NUMBER_OF_REGULAR_SPACES_STATIC, RawHeap, RegularSpaceType};
use crate::test_::unittests::copies::include::cppgc::custom_space::SUPPORTS_COMPACTION;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_heap_with_compactable_custom_spaces, get_type_id_test_with_heap_with_custom_spaces,
};
use crate::test_::unittests::heap::cppgc::tests::{TEST_WITH_PLATFORM_PLATFORM, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, cmp_helper_ne_ptr, expect_eq, expect_eq_2,
    expect_false, expect_false_2, expect_true,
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
pub struct CustomSpace1 {
    pub base: CustomSpace<CustomSpace1>,
}

rt::derives!(CustomSpace1, base: CustomSpace<CustomSpace1>);

impl CustomSpace1 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE1_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CustomSpace1Vtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CustomSpace::<Self>::destroy(self); }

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
    type_info: ptr::null(),
    slots: CustomSpace1Vtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_custom_space_index: |p0| unsafe {
            Ptr::new(p0 as *mut CustomSpace<CustomSpace1>).get_custom_space_index::<{ CustomSpace1::SPACE_INDEX }>()
        },
        is_compactable: |p0| unsafe {
            Ptr::new(p0 as *mut CustomSpace<CustomSpace1>).is_compactable::<{ SUPPORTS_COMPACTION }>()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace2 {
    pub base: CustomSpace<CustomSpace2>,
}

rt::derives!(CustomSpace2, base: CustomSpace<CustomSpace2>);

impl CustomSpace2 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE2_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CustomSpace2Vtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CustomSpace::<Self>::destroy(self); }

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
    type_info: ptr::null(),
    slots: CustomSpace2Vtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_custom_space_index: |p0| unsafe {
            Ptr::new(p0 as *mut CustomSpace<CustomSpace2>).get_custom_space_index::<{ CustomSpace2::SPACE_INDEX }>()
        },
        is_compactable: |p0| unsafe {
            Ptr::new(p0 as *mut CustomSpace<CustomSpace2>).is_compactable::<{ SUPPORTS_COMPACTION }>()
        },
    },
},));

pub static G_DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCustomSpaces {
    pub base: TestWithPlatform,
    pub heap: unique_ptr<Heap, default_delete<Heap>>,
}

rt::derives!(TestWithHeapWithCustomSpaces, base: TestWithPlatform);

impl TestWithHeapWithCustomSpaces {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_HEAP_WITH_CUSTOM_SPACES_VTABLE));
        self.heap.destroy::<(), (), (), ()>();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_HEAP_WITH_CUSTOM_SPACES_VTABLE));
        self.m().heap = unique_ptr::<Heap, default_delete<Heap>>::new();
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        options.custom_spaces.emplace_back_with_arg::<unique_ptr<CustomSpace1, default_delete<CustomSpace1>>, Ptr<unique_ptr<CustomSpace1, default_delete<CustomSpace1>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<CustomSpace1, default_delete<CustomSpace1>>>(CustomSpace1::new())).0));
        options.custom_spaces.emplace_back_with_arg::<unique_ptr<CustomSpace2, default_delete<CustomSpace2>>, Ptr<unique_ptr<CustomSpace2, default_delete<CustomSpace2>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<CustomSpace2, default_delete<CustomSpace2>>>(CustomSpace2::new())).0));
        self.heap.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(Heap::create(
                shared_ptr::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p()),
                Ptr::to(&mut rt::scoped(HeapOptions::new_move(options.p())).0),
            ))
            .0,
        ));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = 0;
    }

    #[inline]
    pub unsafe fn precise_gc(&self) {
        self.heap.force_garbage_collection_slow(
            UnitTest::get_instance().current_test_info().name(),
            c"Testing".p(),
            EmbedderStackState::NoHeapPointers,
        );
    }

    #[inline]
    pub unsafe fn get_heap(&self) -> Ptr<Heap> { self.heap.get() }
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
        type_info: ptr::null(),
        slots: TestWithHeapWithCustomSpacesVtable {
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
    pub unsafe fn destroy(&self) { *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCed2 {
    pub _empty: u8,
}

impl CustomGCed2 {
    #[inline]
    pub unsafe fn destroy(&self) { *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCedFinal1 {
    pub _empty: u8,
}

impl CustomGCedFinal1 {
    #[inline]
    pub unsafe fn destroy(&self) { *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomGCedFinal2 {
    pub _empty: u8,
}

impl CustomGCedFinal2 {
    #[inline]
    pub unsafe fn destroy(&self) { *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }
}

pub const DOUBLE_WORD: usize = 2 * size_of::<Ptr<rt::c_void>>();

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

rt::derives!(TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest, base: TestWithHeapWithCustomSpaces);

impl TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest {
    pub unsafe fn test_body(&self) {
        let regular = make_garbage_collected::<RegularGCed>(self.get_heap().get_allocation_handle());
        let custom1 = make_garbage_collected::<CustomGCed1>(self.get_heap().get_allocation_handle());
        let custom2 = make_garbage_collected::<CustomGCed2>(self.get_heap().get_allocation_handle());
        expect_eq!(
            NUMBER_OF_REGULAR_SPACES_STATIC.p(),
            Ptr::to(&mut BasePage::from_payload_mut(custom1.cast()).space().index()),
            usize,
            usize,
            c"RawHeap::kNumberOfRegularSpaces",
            c"NormalPage::FromPayload(custom1)->space().index()",
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            123
        );
        expect_eq!(
            Ptr::to(&mut (RawHeap::NUMBER_OF_REGULAR_SPACES + 1)),
            Ptr::to(&mut BasePage::from_payload_mut(custom2.cast()).space().index()),
            usize,
            usize,
            c"RawHeap::kNumberOfRegularSpaces + 1",
            c"NormalPage::FromPayload(custom2)->space().index()",
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            125
        );
        expect_eq_2!(
            Ptr::to(&mut (RegularSpaceType::Normal1 as usize)),
            Ptr::to(&mut BasePage::from_payload_mut(regular.cast()).space().index()),
            usize,
            usize,
            c"static_cast<size_t>(RawHeap::RegularSpaceType::kNormal1)",
            c"NormalPage::FromPayload(regular)->space().index()",
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            127
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithHeapWithCustomSpaces".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateOnCustomSpaces".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_type_id_test_with_heap_with_custom_spaces(), SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 115), SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest>(TestFactoryImpl::<TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest>::new_test_with_heap_with_custom_spaces_allocate_on_custom_spaces_test())).0).release().cast())
    };
}

impl TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapWithCustomSpaces::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_ON_CUSTOM_SPACES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapWithCustomSpaces::destroy(self); }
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
    type_info: ptr::null(),
    slots: TestWithHeapWithCustomSpacesAllocateOnCustomSpacesTestVtable {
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
pub struct TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest {
    pub base: TestWithHeapWithCustomSpaces,
}

rt::derives!(TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest, base: TestWithHeapWithCustomSpaces);

impl TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest {
    pub unsafe fn test_body(&self) {
        let custom_aligned =
            make_garbage_collected::<CustomGCedWithDoubleWordAlignment>(self.get_heap().get_allocation_handle());
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut (custom_aligned.raw() as usize & ALIGNMENT_MASK)),
            u32,
            usize,
            c"0u",
            c"reinterpret_cast<uintptr_t>(custom_aligned) & kAlignmentMask",
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            135
        );
    }
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_DOUBLE_WORD_ALIGNED_ON_CUSTOM_SPACE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_test_with_heap_with_custom_spaces_allocate_double_word_aligned_on_custom_space_test_test_info() {
    *TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_DOUBLE_WORD_ALIGNED_ON_CUSTOM_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithHeapWithCustomSpaces".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateDoubleWordAlignedOnCustomSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 130)).0), get_type_id_test_with_heap_with_custom_spaces(), SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 130), SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 130), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest>(TestFactoryImpl::<TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest>::new_test_with_heap_with_custom_spaces_allocate_double_word_aligned_on_custom_space_test())).0).release().cast())
    };
}

pub const ALIGNMENT_MASK: usize = DOUBLE_WORD - 1;

impl TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapWithCustomSpaces::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_DOUBLE_WORD_ALIGNED_ON_CUSTOM_SPACE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapWithCustomSpaces::destroy(self); }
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
    type_info: ptr::null(),
    slots: TestWithHeapWithCustomSpacesAllocateDoubleWordAlignedOnCustomSpaceTestVtable {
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
pub struct TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest {
    pub base: TestWithHeapWithCustomSpaces,
}

rt::derives!(TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest, base: TestWithHeapWithCustomSpaces);

impl TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest {
    pub unsafe fn test_body(&self) {
        let regular = make_garbage_collected::<RegularGCed>(self.get_heap().get_allocation_handle());
        let custom1 = make_garbage_collected::<CustomGCed1>(self.get_heap().get_allocation_handle());
        let custom2 = make_garbage_collected::<CustomGCed2>(self.get_heap().get_allocation_handle());
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptr::<BasePage>(c"NormalPage::FromPayload(regular)".p(), c"NormalPage::FromPayload(custom1)".p(), Ptr::to(&mut BasePage::from_payload_mut(regular.cast())), Ptr::to(&mut BasePage::from_payload_mut(custom1.cast()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(),
                        145,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptr::<BasePage>(c"NormalPage::FromPayload(regular)".p(), c"NormalPage::FromPayload(custom2)".p(), Ptr::to(&mut BasePage::from_payload_mut(regular.cast())), Ptr::to(&mut BasePage::from_payload_mut(custom2.cast()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(),
                        146,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptr::<BasePage>(c"NormalPage::FromPayload(custom1)".p(), c"NormalPage::FromPayload(custom2)".p(), Ptr::to(&mut BasePage::from_payload_mut(custom1.cast())), Ptr::to(&mut BasePage::from_payload_mut(custom2.cast()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(),
                    147,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_DIFFERENT_SPACES_USES_DIFFERENT_PAGES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_test_with_heap_with_custom_spaces_different_spaces_uses_different_pages_test_test_info() {
    *TEST_WITH_HEAP_WITH_CUSTOM_SPACES_DIFFERENT_SPACES_USES_DIFFERENT_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithHeapWithCustomSpaces".p(), rt::zeroed!(allocator<i8>))).0), c"DifferentSpacesUsesDifferentPages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 138)).0), get_type_id_test_with_heap_with_custom_spaces(), SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 138), SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 138), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest>(TestFactoryImpl::<TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest>::new_test_with_heap_with_custom_spaces_different_spaces_uses_different_pages_test())).0).release().cast())
    };
}

impl TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapWithCustomSpaces::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_HEAP_WITH_CUSTOM_SPACES_DIFFERENT_SPACES_USES_DIFFERENT_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapWithCustomSpaces::destroy(self); }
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
    type_info: ptr::null(),
    slots: TestWithHeapWithCustomSpacesDifferentSpacesUsesDifferentPagesTestVtable {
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
pub struct TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest {
    pub base: TestWithHeapWithCustomSpaces,
}

rt::derives!(TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest, base: TestWithHeapWithCustomSpaces);

impl TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest {
    pub unsafe fn test_body(&self) {
        let regular = make_garbage_collected::<RegularGCed>(self.get_heap().get_allocation_handle());
        let custom1 = make_garbage_collected::<CustomGCedFinal1>(self.get_heap().get_allocation_handle());
        let custom2 = make_garbage_collected::<CustomGCedFinal2>(self.get_heap().get_allocation_handle());
        expect_eq!(
            NUMBER_OF_REGULAR_SPACES_STATIC.p(),
            Ptr::to(&mut BasePage::from_payload_mut(custom1.cast()).space().index()),
            usize,
            usize,
            c"RawHeap::kNumberOfRegularSpaces",
            c"NormalPage::FromPayload(custom1)->space().index()",
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            159
        );
        expect_eq!(
            NUMBER_OF_REGULAR_SPACES_STATIC.p(),
            Ptr::to(&mut BasePage::from_payload_mut(custom2.cast()).space().index()),
            usize,
            usize,
            c"RawHeap::kNumberOfRegularSpaces",
            c"NormalPage::FromPayload(custom2)->space().index()",
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            161
        );
        expect_eq_2!(
            Ptr::to(&mut (RegularSpaceType::Normal1 as usize)),
            Ptr::to(&mut BasePage::from_payload_mut(regular.cast()).space().index()),
            usize,
            usize,
            c"static_cast<size_t>(RawHeap::RegularSpaceType::kNormal1)",
            c"NormalPage::FromPayload(regular)->space().index()",
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            163
        );
    }
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_ON_CUSTOM_SPACES_SPECIFIED_THROUGH_BASE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_test_with_heap_with_custom_spaces_allocate_on_custom_spaces_specified_through_base_test_test_info()
{
    *TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_ON_CUSTOM_SPACES_SPECIFIED_THROUGH_BASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithHeapWithCustomSpaces".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateOnCustomSpacesSpecifiedThroughBase".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 151)).0), get_type_id_test_with_heap_with_custom_spaces(), SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 151), SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest>(TestFactoryImpl::<TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest>::new_test_with_heap_with_custom_spaces_allocate_on_custom_spaces_specified_through_base_test())).0).release().cast())
    };
}

impl TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapWithCustomSpaces::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            TEST_WITH_HEAP_WITH_CUSTOM_SPACES_ALLOCATE_ON_CUSTOM_SPACES_SPECIFIED_THROUGH_BASE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapWithCustomSpaces::destroy(self); }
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
    type_info: ptr::null(),
    slots: TestWithHeapWithCustomSpacesAllocateOnCustomSpacesSpecifiedThroughBaseTestVtable {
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
pub struct TestWithHeapWithCustomSpacesSweepCustomSpaceTest {
    pub base: TestWithHeapWithCustomSpaces,
}

rt::derives!(TestWithHeapWithCustomSpacesSweepCustomSpaceTest, base: TestWithHeapWithCustomSpaces);

impl TestWithHeapWithCustomSpacesSweepCustomSpaceTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected::<CustomGCedFinal1>(self.get_heap().get_allocation_handle());
        make_garbage_collected::<CustomGCedFinal2>(self.get_heap().get_allocation_handle());
        make_garbage_collected::<CustomGCed1>(self.get_heap().get_allocation_handle());
        make_garbage_collected::<CustomGCed2>(self.get_heap().get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            171
        );
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 4),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"4u",
            c"g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            173
        );
    }
}

pub static TEST_WITH_HEAP_WITH_CUSTOM_SPACES_SWEEP_CUSTOM_SPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_test_with_heap_with_custom_spaces_sweep_custom_space_test_test_info() {
    *TEST_WITH_HEAP_WITH_CUSTOM_SPACES_SWEEP_CUSTOM_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithHeapWithCustomSpaces".p(), rt::zeroed!(allocator<i8>))).0), c"SweepCustomSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 166)).0), get_type_id_test_with_heap_with_custom_spaces(), SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 166), SuiteApiResolver::<TestWithHeapWithCustomSpaces>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 166), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithHeapWithCustomSpacesSweepCustomSpaceTest>(TestFactoryImpl::<TestWithHeapWithCustomSpacesSweepCustomSpaceTest>::new_test_with_heap_with_custom_spaces_sweep_custom_space_test())).0).release().cast())
    };
}

impl TestWithHeapWithCustomSpacesSweepCustomSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapWithCustomSpaces::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_HEAP_WITH_CUSTOM_SPACES_SWEEP_CUSTOM_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapWithCustomSpaces::destroy(self); }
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
    type_info: ptr::null(),
    slots: TestWithHeapWithCustomSpacesSweepCustomSpaceTestVtable {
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

// Test custom space compactability.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace {
    pub base: CustomSpace<CompactableCustomSpace>,
}

rt::derives!(CompactableCustomSpace, base: CustomSpace<CompactableCustomSpace>);

impl CompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.vptr = Ptr::new(rt::table!(COMPACTABLE_CUSTOM_SPACE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CompactableCustomSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CustomSpace::<Self>::destroy(self); }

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
        type_info: ptr::null(),
        slots: CompactableCustomSpaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_custom_space_index: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<CompactableCustomSpace>)
                    .get_custom_space_index::<{ CompactableCustomSpace::SPACE_INDEX }>()
            },
            is_compactable: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<CompactableCustomSpace>)
                    .is_compactable::<{ CompactableCustomSpace::SUPPORTS_COMPACTION }>()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotCompactableCustomSpace {
    pub base: CustomSpace<NotCompactableCustomSpace>,
}

rt::derives!(NotCompactableCustomSpace, base: CustomSpace<NotCompactableCustomSpace>);

impl NotCompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.vptr = Ptr::new(rt::table!(NOT_COMPACTABLE_CUSTOM_SPACE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NotCompactableCustomSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CustomSpace::<Self>::destroy(self); }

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
        type_info: ptr::null(),
        slots: NotCompactableCustomSpaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_custom_space_index: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<NotCompactableCustomSpace>)
                    .get_custom_space_index::<{ NotCompactableCustomSpace::SPACE_INDEX }>()
            },
            is_compactable: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<NotCompactableCustomSpace>)
                    .is_compactable::<{ NotCompactableCustomSpace::SUPPORTS_COMPACTION }>()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultCompactableCustomSpace {
    pub base: CustomSpace<DefaultCompactableCustomSpace>,
}

rt::derives!(DefaultCompactableCustomSpace, base: CustomSpace<DefaultCompactableCustomSpace>);

impl DefaultCompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.vptr = Ptr::new(rt::table!(DEFAULT_COMPACTABLE_CUSTOM_SPACE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DefaultCompactableCustomSpaceVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { CustomSpace::<Self>::destroy(self); }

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
        type_info: ptr::null(),
        slots: DefaultCompactableCustomSpaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_custom_space_index: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<DefaultCompactableCustomSpace>)
                    .get_custom_space_index::<{ DefaultCompactableCustomSpace::SPACE_INDEX }>()
            },
            is_compactable: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<DefaultCompactableCustomSpace>)
                    .is_compactable::<{ SUPPORTS_COMPACTION }>()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapWithCompactableCustomSpaces {
    pub base: TestWithPlatform,
    pub heap: unique_ptr<Heap, default_delete<Heap>>,
}

rt::derives!(TestWithHeapWithCompactableCustomSpaces, base: TestWithPlatform);

impl TestWithHeapWithCompactableCustomSpaces {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_VTABLE));
        self.heap.destroy::<(), (), (), ()>();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_VTABLE));
        self.m().heap = unique_ptr::<Heap, default_delete<Heap>>::new();
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        options.custom_spaces.emplace_back_with_arg::<unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>, Ptr<unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>>(CompactableCustomSpace::new())).0));
        options.custom_spaces.emplace_back_with_arg::<unique_ptr<NotCompactableCustomSpace, default_delete<NotCompactableCustomSpace>>, Ptr<unique_ptr<NotCompactableCustomSpace, default_delete<NotCompactableCustomSpace>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<NotCompactableCustomSpace, default_delete<NotCompactableCustomSpace>>>(NotCompactableCustomSpace::new())).0));
        options.custom_spaces.emplace_back_with_arg::<unique_ptr<DefaultCompactableCustomSpace, default_delete<DefaultCompactableCustomSpace>>, Ptr<unique_ptr<DefaultCompactableCustomSpace, default_delete<DefaultCompactableCustomSpace>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<DefaultCompactableCustomSpace, default_delete<DefaultCompactableCustomSpace>>>(DefaultCompactableCustomSpace::new())).0));
        self.heap.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(Heap::create(
                shared_ptr::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p()),
                Ptr::to(&mut rt::scoped(HeapOptions::new_move(options.p())).0),
            ))
            .0,
        ));
        *G_DESTRUCTOR_CALLCOUNT.p().m() = 0;
    }

    #[inline]
    pub unsafe fn get_heap(&self) -> Ptr<Heap> { self.heap.get() }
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
    type_info: ptr::null(),
    slots: TestWithHeapWithCompactableCustomSpacesVtable {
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

rt::derives!(TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest, base: TestWithHeapWithCompactableCustomSpaces);

impl TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest {
    pub unsafe fn test_body(&self) {
        let compactable = make_garbage_collected::<CompactableGCed>(self.get_heap().get_allocation_handle());
        let not_compactable = make_garbage_collected::<NotCompactableGCed>(self.get_heap().get_allocation_handle());
        let default_compactable =
            make_garbage_collected::<DefaultCompactableGCed>(self.get_heap().get_allocation_handle());
        expect_true!(
            BasePage::from_payload_mut(compactable.cast()).space().is_compactable(),
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            c"NormalPage::FromPayload(compactable)->space().is_compactable()",
            270
        );
        expect_false!(
            BasePage::from_payload_mut(not_compactable.cast()).space().is_compactable(),
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            c"NormalPage::FromPayload(not_compactable)->space().is_compactable()",
            272
        );
        expect_false_2!(
            BasePage::from_payload_mut(default_compactable.cast()).space().is_compactable(),
            c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc",
            c"NormalPage::FromPayload(default_compactable)->space().is_compactable()",
            274
        );
    }
}

pub static TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_ALLOCATE_ON_COMPACTABLE_CUSTOM_SPACES_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_with_heap_with_compactable_custom_spaces_allocate_on_compactable_custom_spaces_test_test_info()
{
    *TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_ALLOCATE_ON_COMPACTABLE_CUSTOM_SPACES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithHeapWithCompactableCustomSpaces".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateOnCompactableCustomSpaces".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 263)).0), get_type_id_test_with_heap_with_compactable_custom_spaces(), SuiteApiResolver::<TestWithHeapWithCompactableCustomSpaces>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 263), SuiteApiResolver::<TestWithHeapWithCompactableCustomSpaces>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/custom-spaces-unittest.cc".p(), 263), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest>(TestFactoryImpl::<TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest>::new_test_with_heap_with_compactable_custom_spaces_allocate_on_compactable_custom_spaces_test())).0).release().cast())
    };
}

impl TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapWithCompactableCustomSpaces::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            TEST_WITH_HEAP_WITH_COMPACTABLE_CUSTOM_SPACES_ALLOCATE_ON_COMPACTABLE_CUSTOM_SPACES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapWithCompactableCustomSpaces::destroy(self); }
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
    type_info: ptr::null(),
    slots: TestWithHeapWithCompactableCustomSpacesAllocateOnCompactableCustomSpacesTestVtable {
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
