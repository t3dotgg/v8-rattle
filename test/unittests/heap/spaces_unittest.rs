// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/spaces-unittest.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_internal::{MB, kApiTaggedSize};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_platform::{
    PageAllocator, PageAllocator_AllocationHint, PageAllocator_Permission, PageAllocator_vtable,
};
use crate::include::v8_primitive::String_;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_SharedMemory_2ba76, __Cr_unique_ptr_a92a_5a92a, __Cr_unique_ptr_abfc_1abfc,
    __Cr_unique_ptr_f187_df187, make_unique_T_712, unique_ptr_07f1, unique_ptr_0a48, unique_ptr_0d07, unique_ptr_1409,
    unique_ptr_1c24, unique_ptr_1d5f, unique_ptr_2ce2, unique_ptr_356b, unique_ptr_5f0b, unique_ptr_63fb,
    unique_ptr_683c, unique_ptr_7521, unique_ptr_8319, unique_ptr_9c54, unique_ptr_CompactionSpace,
    unique_ptr_DeathTest, unique_ptr_MemoryAllocator, unique_ptr_PagedNewSpace, unique_ptr_SemiSpaceNewSpace,
    unique_ptr_ae16, unique_ptr_b485, unique_ptr_ba53, unique_ptr_be3c, unique_ptr_c279, unique_ptr_d3aa,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_ElementOfImplCorpusType, vector_MemoryRange, vector_ReadOnlyPage_ptr};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, CmpGTImpl_usize_usize, CmpLEImpl_usize_usize, CmpLTImpl_usize_usize,
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_acb25,
};
use crate::src::base::macros::{IsAligned_usize_usize, RoundUp_usize};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationHint, CODE_SPACE, EXECUTABLE, Executability, FIRST_GROWABLE_PAGED_SPACE, LAST_GROWABLE_PAGED_SPACE,
    NOT_EXECUTABLE, OLD_SPACE, RO_SPACE, compaction_space_kind, kDoubleAligned, kDoubleSize, kMaxRegularHeapObjectSize,
    kTaggedAligned, kTaggedSize,
};
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpGTImpl_i32_usize, CmpLTImpl_i32_usize};
use crate::src::copies::base::macros::{IsAligned_i32_i32, RoundUp_i32, RoundUp_u32};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_OldLargeObjectSpace_0, make_unique_OldSpace_0, make_unique_PagedNewSpace_0,
    make_unique_SemiSpaceNewSpace_0,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::allocation_observer::{AllocationObserver, PauseAllocationObserversScope};
use crate::src::heap::allocation_result::allocation_origin;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::code_range::CodeRangeAddressHint;
use crate::src::heap::free_list::{
    FreeList, FreeList_categories_min, FreeList_kLastCategory_, free_list_small_blocks_mode, kFirstCategory,
};
use crate::src::heap::heap::{AlwaysAllocateScopeForTesting, Heap};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::large_spaces::{LargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::list::List;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::memory_allocator::{MemoryAllocator, memory_allocator_allocation_mode, memory_allocator_free_mode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, PagedNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{
    CompactionSpace, OldSpace, PagedSpace, PagedSpaceBase, compaction_space_destination_heap,
};
use crate::src::heap::read_only_spaces::{ReadOnlyPage, ReadOnlySpace, read_only_space_seal_mode};
use crate::src::heap::safepoint::IsolateSafepointScope;
use crate::src::heap::spaces::{PageIteratorImpl, Space, SpaceWithLinearArea};
use crate::src::heap::sweeper::Sweeper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::allocation::{GetPlatformPageAllocator, VirtualMemoryCage};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_CompactionSpace_0, make_unique_MemoryAllocator_0,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_u8_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_u32_usize, CmpHelperLE_u32_usize, CmpHelperLT_u32_usize, CmpHelperLT_usize_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithHeapInternals, GetTypeId_eeaa,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap, WithHeapInternals_c91d};
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_42f9,
    WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

// The two scopes below must live in v8::internal::heap because Heap and
// MemoryAllocator befriend them under that name (see heap.h and
// memory-allocator.h).

/// Temporarily sets a given allocator in an isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMemoryAllocatorScope {
    pub isolate_: *mut Isolate,
    pub old_allocator_: unique_ptr_MemoryAllocator,
    pub code_pages_: vector_MemoryRange,
}

impl rt::Destroy for TestMemoryAllocatorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestMemoryAllocatorScope) { TestMemoryAllocatorScope::dtor(this) }
}

impl TestMemoryAllocatorScope {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        max_capacity: usize,
        page_allocator: *mut PageAllocator,
    ) {
        (*this).isolate_ = isolate;
        (*this).old_allocator_ = unique_ptr_MemoryAllocator::new(&raw mut (*Isolate::heap(isolate)).memory_allocator_);
        (*this).code_pages_ = vector_MemoryRange::new();
        // Save the code pages for restoring them later on because the constructor
        // of MemoryAllocator will change them.
        vector_MemoryRange::swap(Isolate::GetCodePages(isolate), &raw mut (*this).code_pages_);
        let effective_allocator: *mut PageAllocator =
            if !page_allocator.is_null() { page_allocator } else { Isolate::page_allocator(isolate) };
        {
            rt::temp!(t_2, unique_ptr_MemoryAllocator);
            *t_2.p() = make_unique_MemoryAllocator_0(
                isolate,
                effective_allocator,
                effective_allocator,
                IsolateGroup::memory_pool(Isolate::isolate_group(isolate)),
                max_capacity,
            );
            let a_1 = t_2.live();
            unique_ptr_MemoryAllocator::op_assign_unique_ptr_MemoryAllocator_ref(
                &raw mut (*Isolate::heap(isolate)).memory_allocator_,
                a_1,
            );
        }
        if !page_allocator.is_null() {
            (*(*Isolate::heap(isolate)).memory_allocator_.op_arrow()).data_page_allocator_ = page_allocator;
        }
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut MemoryAllocator {
        Heap::memory_allocator(Isolate::heap((*this).isolate_))
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MemoryAllocator::ReleasePooledChunksImmediately(Heap::memory_allocator(Isolate::heap((*this).isolate_)));
        MemoryAllocator::TearDown(Heap::memory_allocator(Isolate::heap((*this).isolate_)));
        unique_ptr_MemoryAllocator::swap(
            &raw mut (*Isolate::heap((*this).isolate_)).memory_allocator_,
            &raw mut (*this).old_allocator_,
        );
        vector_MemoryRange::swap(Isolate::GetCodePages((*this).isolate_), &raw mut (*this).code_pages_);
        vector_MemoryRange::__Cr_dtor_6810b(&raw mut (*this).code_pages_);
        unique_ptr_MemoryAllocator::__Cr_dtor_e009f(&raw mut (*this).old_allocator_);
    }
}

/// Temporarily sets a given code page allocator in an isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodePageAllocatorScope {
    pub isolate_: *mut Isolate,
    pub old_code_page_allocator_: *mut PageAllocator,
}

impl rt::Destroy for TestCodePageAllocatorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCodePageAllocatorScope) { TestCodePageAllocatorScope::dtor(this) }
}

impl TestCodePageAllocatorScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, code_page_allocator: *mut PageAllocator) -> Self {
        let this = Self {
            isolate_: isolate,
            old_code_page_allocator_: MemoryAllocator::code_page_allocator(Heap::memory_allocator(Isolate::heap(
                isolate,
            ))),
        };
        (*Heap::memory_allocator(Isolate::heap(isolate))).code_page_allocator_ = code_page_allocator;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*Heap::memory_allocator(Isolate::heap((*this).isolate_))).code_page_allocator_ =
            (*this).old_code_page_allocator_;
    }
}

pub unsafe fn AllocateUnaligned(
    allocator: *mut MainAllocator,
    space: *mut SpaceWithLinearArea,
    size: i32,
) -> Tagged_HeapObject {
    let allocation = MainAllocator::AllocateRaw(
        allocator,
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(size as u32),
        kTaggedAligned,
        allocation_origin::kRuntime,
        AllocationHint::new(),
    );
    rt::check!(!allocation.IsFailure(), V8_Fatal, c"!allocation.IsFailure()");
    let mut filler = Tagged_HeapObject::new();
    rt::check!(allocation.To_HeapObject(&raw mut filler), V8_Fatal, c"allocation.To(&filler)");
    Heap::CreateFillerObjectAt(
        BaseSpace::heap(&raw const (*space).base.base),
        filler.address(),
        size,
        StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
        __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
    );
    filler
}

pub unsafe fn AllocateUnaligned_OldLargeObjectSpace_ptr(
    allocator: *mut OldLargeObjectSpace,
    space: *mut OldLargeObjectSpace,
    size: i32,
) -> Tagged_HeapObject {
    let allocation = OldLargeObjectSpace::AllocateRaw(
        allocator,
        Heap::main_thread_local_heap(BaseSpace::heap(space as *const BaseSpace)),
        size,
        AllocationHint::new(),
    );
    rt::check!(!allocation.IsFailure(), V8_Fatal, c"!allocation.IsFailure()");
    let mut filler = Tagged_HeapObject::new();
    rt::check!(allocation.To_HeapObject(&raw mut filler), V8_Fatal, c"allocation.To(&filler)");
    Heap::CreateFillerObjectAt(
        BaseSpace::heap(space as *const BaseSpace),
        filler.address(),
        size,
        StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
        __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
    );
    filler
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Observer {
    pub base: AllocationObserver,
    pub count_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Observer_vtable {
    pub destroy: unsafe fn(*mut Observer),
    pub delete: unsafe fn(*mut Observer),
    pub Step: unsafe fn(*mut Observer, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut Observer) -> isize,
}

pub static Observer_VTABLE: rt::Const<(rt::VTable<Observer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Observer_vtable {
        destroy: Observer::dtor,
        delete: |p0| unsafe {
            Observer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Step: Observer::Step,
        GetNextStepSize: |p0| unsafe { AllocationObserver::GetNextStepSize(p0 as *mut AllocationObserver) },
    },
},));

impl Observer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationObserver::dtor(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(step_size: isize) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size), count_: 0 };
        this.base.vptr = &raw const Observer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Step(this: *mut Self, bytes_allocated: i32, addr: usize, p3: usize) {
        (*this).count_ = (*this).count_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn count(this: *const Self) -> i32 { (*this).count_ }
}

pub unsafe fn TestAllocationObserver<T: Copy>(i_isolate: *mut Isolate, space: *mut T, allocator: *mut MainAllocator) {
    let mut observer1 = Observer::new(128);
    Heap::FreeMainThreadLinearAllocationAreas(Isolate::heap(i_isolate));
    MainAllocator::AddAllocationObserver(allocator, &raw mut observer1 as *mut AllocationObserver);
    // The observer should not get notified if we have only allocated less than
    // 128 bytes.
    AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 64);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 0);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 0");
    // The observer should get called when we have allocated exactly 128 bytes.
    AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 64);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 1);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 1");
    // Another >128 bytes should get another notification.
    AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 136);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 2);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 2");
    // Allocating a large object should get only one notification.
    AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 1024);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 3);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 3");
    // Allocating another 2048 bytes in small objects should get 16
    // notifications.
    for _ in 0..64i32 {
        AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 32);
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 19);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 19");
    // Multiple observers should work.
    let mut observer2 = Observer::new(96);
    Heap::FreeMainThreadLinearAllocationAreas(Isolate::heap(i_isolate));
    MainAllocator::AddAllocationObserver(allocator, &raw mut observer2 as *mut AllocationObserver);
    AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 2048);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 20);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 20");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 1);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 1");
    AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 104);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 20);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 20");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 2);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 2");
    // Callback should stop getting called after an observer is removed.
    MainAllocator::RemoveAllocationObserver(allocator, &raw mut observer1 as *mut AllocationObserver);
    AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 384);
    // no more notifications.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 20);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 20");
    // this one is still active.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 3);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 3");
    // Ensure that PauseInlineAllocationObserversScope work correctly.
    AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 48);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 3);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 3");
    {
        Heap::FreeMainThreadLinearAllocationAreas(Isolate::heap(i_isolate));
        rt::local!(pause_observers, PauseAllocationObserversScope);
        PauseAllocationObserversScope::ctor(pause_observers, Isolate::heap(i_isolate));
        let _pause_observers = rt::guard(pause_observers);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 3);
        rt::check!(_cmp, V8_Fatal, c"observer2.count() == 3");
        AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 384);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 3);
        rt::check!(_cmp, V8_Fatal, c"observer2.count() == 3");
        Heap::FreeMainThreadLinearAllocationAreas(Isolate::heap(i_isolate));
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 3);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 3");
    // Coupled with the 48 bytes allocated before the pause, another 48 bytes
    // allocated here should trigger a notification.
    AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 48);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 4);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 4");
    MainAllocator::RemoveAllocationObserver(allocator, &raw mut observer2 as *mut AllocationObserver);
    AllocateUnaligned(allocator, space as *mut SpaceWithLinearArea, 384);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 20);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 20");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 4);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 4");
}

pub unsafe fn TestAllocationObserver_498f(
    i_isolate: *mut Isolate,
    space: *mut OldLargeObjectSpace,
    allocator: *mut OldLargeObjectSpace,
) {
    let mut observer1 = Observer::new(128);
    Heap::FreeMainThreadLinearAllocationAreas(Isolate::heap(i_isolate));
    LargeObjectSpace::AddAllocationObserver(
        allocator as *mut LargeObjectSpace,
        &raw mut observer1 as *mut AllocationObserver,
    );
    // The observer should not get notified if we have only allocated less than
    // 128 bytes.
    AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 64);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 0);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 0");
    // The observer should get called when we have allocated exactly 128 bytes.
    AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 64);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 1);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 1");
    // Another >128 bytes should get another notification.
    AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 136);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 2);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 2");
    // Allocating a large object should get only one notification.
    AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 1024);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 3);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 3");
    // Allocating another 2048 bytes in small objects should get 16
    // notifications.
    for _ in 0..64i32 {
        AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 32);
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 19);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 19");
    // Multiple observers should work.
    let mut observer2 = Observer::new(96);
    Heap::FreeMainThreadLinearAllocationAreas(Isolate::heap(i_isolate));
    LargeObjectSpace::AddAllocationObserver(
        allocator as *mut LargeObjectSpace,
        &raw mut observer2 as *mut AllocationObserver,
    );
    AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 2048);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 20);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 20");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 1);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 1");
    AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 104);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 20);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 20");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 2);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 2");
    // Callback should stop getting called after an observer is removed.
    LargeObjectSpace::RemoveAllocationObserver(
        allocator as *mut LargeObjectSpace,
        &raw mut observer1 as *mut AllocationObserver,
    );
    AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 384);
    // no more notifications.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 20);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 20");
    // this one is still active.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 3);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 3");
    // Ensure that PauseInlineAllocationObserversScope work correctly.
    AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 48);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 3);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 3");
    {
        Heap::FreeMainThreadLinearAllocationAreas(Isolate::heap(i_isolate));
        rt::local!(pause_observers, PauseAllocationObserversScope);
        PauseAllocationObserversScope::ctor(pause_observers, Isolate::heap(i_isolate));
        let _pause_observers = rt::guard(pause_observers);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 3);
        rt::check!(_cmp, V8_Fatal, c"observer2.count() == 3");
        AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 384);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 3);
        rt::check!(_cmp, V8_Fatal, c"observer2.count() == 3");
        Heap::FreeMainThreadLinearAllocationAreas(Isolate::heap(i_isolate));
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 3);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 3");
    // Coupled with the 48 bytes allocated before the pause, another 48 bytes
    // allocated here should trigger a notification.
    AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 48);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 4);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 4");
    LargeObjectSpace::RemoveAllocationObserver(
        allocator as *mut LargeObjectSpace,
        &raw mut observer2 as *mut AllocationObserver,
    );
    AllocateUnaligned_OldLargeObjectSpace_ptr(allocator, space, 384);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 20);
    rt::check!(_cmp, V8_Fatal, c"observer1.count() == 20");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 4);
    rt::check!(_cmp, V8_Fatal, c"observer2.count() == 4");
}

pub unsafe fn VerifyMemoryChunk(
    isolate: *mut Isolate,
    code_page_allocator: *mut PageAllocator,
    area_size: usize,
    executable: Executability,
    space: *mut LargeObjectSpace,
) {
    let heap = Isolate::heap(isolate);
    rt::local!(test_allocator_scope, TestMemoryAllocatorScope);
    TestMemoryAllocatorScope::ctor(
        test_allocator_scope,
        isolate,
        Heap::MaxReserved(heap),
        std::ptr::null_mut::<PageAllocator>(),
    );
    let _test_allocator_scope = rt::guard(test_allocator_scope);
    let memory_allocator = TestMemoryAllocatorScope::allocator(test_allocator_scope);
    let _test_code_page_allocator_scope = rt::scoped(TestCodePageAllocatorScope::new(isolate, code_page_allocator));
    let page_allocator =
        MemoryAllocator::page_allocator(memory_allocator, BaseSpace::identity(space as *const BaseSpace));
    let allocatable_memory_area_offset =
        MemoryChunkLayout::ObjectStartOffsetInMemoryChunk(BaseSpace::identity(space as *const BaseSpace));
    let memory_chunk =
        MemoryAllocator::AllocateLargePage(memory_allocator, space, area_size, executable, AllocationHint::new())
            as *mut MutablePage;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<MutablePage>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"memory_chunk".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const memory_chunk,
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
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                    252,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
    }
    let reserved_size: usize = if executable == EXECUTABLE {
        RoundUp_usize(
            allocatable_memory_area_offset.wrapping_add(RoundUp_usize(
                area_size,
                ((**(page_allocator as *const *const PageAllocator_vtable)).CommitPageSize)(page_allocator) as isize,
            )),
            ((**(page_allocator as *const *const PageAllocator_vtable)).CommitPageSize)(page_allocator) as isize,
        )
    } else {
        RoundUp_usize(
            allocatable_memory_area_offset.wrapping_add(area_size),
            ((**(page_allocator as *const *const PageAllocator_vtable)).CommitPageSize)(page_allocator) as isize,
        )
    };
    let _cmp = CmpEQImpl_usize_usize(BasePage::size(memory_chunk as *const BasePage), reserved_size);
    rt::check!(_cmp, V8_Fatal, c"memory_chunk->size() == reserved_size");
    let _cmp = CmpLTImpl_usize_usize(
        BasePage::area_start(memory_chunk as *const BasePage),
        BasePage::ChunkAddress(memory_chunk as *const BasePage)
            .wrapping_add(BasePage::size(memory_chunk as *const BasePage)),
    );
    rt::check!(_cmp, V8_Fatal, c"memory_chunk->area_start() < memory_chunk->ChunkAddress() + memory_chunk->size()");
    let _cmp = CmpLEImpl_usize_usize(
        BasePage::area_end(memory_chunk as *const BasePage),
        BasePage::ChunkAddress(memory_chunk as *const BasePage)
            .wrapping_add(BasePage::size(memory_chunk as *const BasePage)),
    );
    rt::check!(_cmp, V8_Fatal, c"memory_chunk->area_end() <= memory_chunk->ChunkAddress() + memory_chunk->size()");
    let _cmp = CmpEQImpl_usize_usize(BasePage::area_size(memory_chunk as *const BasePage), area_size);
    rt::check!(_cmp, V8_Fatal, c"static_cast<size_t>(memory_chunk->area_size()) == area_size");
    MemoryAllocator::Free(memory_allocator, memory_allocator_free_mode::kImmediately, memory_chunk);
}

pub unsafe fn PseudorandomAreaSize() -> u32 {
    *PseudorandomAreaSize_lo.p() =
        18273u32.wrapping_mul(*PseudorandomAreaSize_lo.p() & 0xFFFFF).wrapping_add(*PseudorandomAreaSize_lo.p() >> 16);
    *PseudorandomAreaSize_lo.p() & 0xFFFFF
}

pub static PseudorandomAreaSize_lo: rt::Global<u32> = rt::Global::new(2345);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSmallHeapFlagsMixin_Test {
    pub base: Test,
    pub save_flags_: SaveFlags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSmallHeapFlagsMixin_Test_vtable {
    pub destroy: unsafe fn(*mut WithSmallHeapFlagsMixin_Test),
    pub delete: unsafe fn(*mut WithSmallHeapFlagsMixin_Test),
    pub SetUp: unsafe fn(*mut WithSmallHeapFlagsMixin_Test),
    pub TearDown: unsafe fn(*mut WithSmallHeapFlagsMixin_Test),
    pub TestBody: unsafe fn(*mut WithSmallHeapFlagsMixin_Test),
    pub Setup: unsafe fn(*mut WithSmallHeapFlagsMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithSmallHeapFlagsMixin_Test_VTABLE: rt::Const<(rt::VTable<WithSmallHeapFlagsMixin_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithSmallHeapFlagsMixin_Test_vtable {
            destroy: WithSmallHeapFlagsMixin_Test::dtor,
            delete: |p0| unsafe {
                WithSmallHeapFlagsMixin_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithSmallHeapFlagsMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const WithSmallHeapFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::dtor(&raw mut (*this).save_flags_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WithSmallHeapFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::ctor(&raw mut (*this).save_flags_);
        FlagValue::<usize>::Set_usize(&raw mut (*v8_flags.p()).max_heap_size, 20);
        // These tests use their own old/large object space, which confuses the
        // incremental marker.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).incremental_marking, false);
        // These tests don't expect GCs caused by concurrent allocations in the
        // background thread.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
    }
}

/// PageAllocator that always fails.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailingPageAllocator {
    pub base: PageAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailingPageAllocator_vtable {
    pub destroy: unsafe fn(*mut FailingPageAllocator),
    pub delete: unsafe fn(*mut FailingPageAllocator),
    pub AllocatePageSize: unsafe fn(*mut FailingPageAllocator) -> usize,
    pub CommitPageSize: unsafe fn(*mut FailingPageAllocator) -> usize,
    pub SetRandomMmapSeed: unsafe fn(*mut FailingPageAllocator, isize),
    pub GetRandomMmapAddr: unsafe fn(*mut FailingPageAllocator) -> *mut rt::c_void,
    pub AllocatePages: unsafe fn(
        *mut FailingPageAllocator,
        *mut rt::c_void,
        usize,
        usize,
        PageAllocator_Permission,
    ) -> *mut rt::c_void,
    pub AllocatePages_2: unsafe fn(
        *mut FailingPageAllocator,
        usize,
        usize,
        PageAllocator_Permission,
        PageAllocator_AllocationHint,
    ) -> *mut rt::c_void,
    pub ResizeAllocationAt:
        unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize, usize, PageAllocator_Permission) -> bool,
    pub FreePages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReleasePages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub SetPermissions: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub RecommitPages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize) -> bool,
    pub SealPages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReserveForSharedMemoryMapping: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize) -> bool,
    pub AllocateSharedPages:
        unsafe fn(*mut FailingPageAllocator, usize, *const rt::c_void) -> __Cr_unique_ptr_SharedMemory_2ba76,
    pub CanAllocateSharedPages: unsafe fn(*mut FailingPageAllocator) -> bool,
}

pub static FailingPageAllocator_VTABLE: rt::Const<(rt::VTable<FailingPageAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FailingPageAllocator_vtable {
            destroy: FailingPageAllocator::dtor,
            delete: |p0| unsafe {
                FailingPageAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AllocatePageSize: FailingPageAllocator::AllocatePageSize,
            CommitPageSize: FailingPageAllocator::CommitPageSize,
            SetRandomMmapSeed: FailingPageAllocator::SetRandomMmapSeed,
            GetRandomMmapAddr: FailingPageAllocator::GetRandomMmapAddr,
            AllocatePages: FailingPageAllocator::AllocatePages,
            AllocatePages_2: |p0, p1, p2, p3, p4| unsafe {
                PageAllocator::AllocatePages(p0 as *mut PageAllocator, p1, p2, p3, p4)
            },
            ResizeAllocationAt: |p0, p1, p2, p3, p4| unsafe {
                PageAllocator::ResizeAllocationAt(p0 as *mut PageAllocator, p1, p2, p3, p4)
            },
            FreePages: FailingPageAllocator::FreePages,
            ReleasePages: FailingPageAllocator::ReleasePages,
            SetPermissions: FailingPageAllocator::SetPermissions,
            RecommitPages: FailingPageAllocator::RecommitPages,
            DiscardSystemPages: |p0, p1, p2| unsafe {
                PageAllocator::DiscardSystemPages(p0 as *mut PageAllocator, p1, p2)
            },
            DecommitPages: FailingPageAllocator::DecommitPages,
            SealPages: FailingPageAllocator::SealPages,
            ReserveForSharedMemoryMapping: |p0, p1, p2| unsafe {
                PageAllocator::ReserveForSharedMemoryMapping(p0 as *mut PageAllocator, p1, p2)
            },
            AllocateSharedPages: |p0, p1, p2| unsafe {
                PageAllocator::AllocateSharedPages(p0 as *mut PageAllocator, p1, p2)
            },
            CanAllocateSharedPages: |p0| unsafe { PageAllocator::CanAllocateSharedPages(p0 as *mut PageAllocator) },
        },
    },));

impl FailingPageAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: PageAllocator::new() };
        this.base.vptr = &raw const FailingPageAllocator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PageAllocator::dtor(this as *mut PageAllocator); }

    #[inline]
    pub unsafe fn AllocatePageSize(this: *mut Self) -> usize { 1024 }

    #[inline]
    pub unsafe fn CommitPageSize(this: *mut Self) -> usize { 1024 }

    #[inline]
    pub unsafe fn SetRandomMmapSeed(this: *mut Self, seed: isize) {}

    #[inline]
    pub unsafe fn GetRandomMmapAddr(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }

    #[inline]
    pub unsafe fn AllocatePages(
        this: *mut Self,
        address: *mut rt::c_void,
        length: usize,
        alignment: usize,
        permissions: PageAllocator_Permission,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn FreePages(this: *mut Self, address: *mut rt::c_void, length: usize) -> bool { false }

    #[inline]
    pub unsafe fn ReleasePages(this: *mut Self, address: *mut rt::c_void, length: usize, new_length: usize) -> bool {
        false
    }

    #[inline]
    pub unsafe fn SetPermissions(
        this: *mut Self,
        address: *mut rt::c_void,
        length: usize,
        permissions: PageAllocator_Permission,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn RecommitPages(
        this: *mut Self,
        address: *mut rt::c_void,
        length: usize,
        permissions: PageAllocator_Permission,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn DecommitPages(this: *mut Self, address: *mut rt::c_void, length: usize) -> bool { false }

    #[inline]
    pub unsafe fn SealPages(this: *mut Self, address: *mut rt::c_void, length: usize) -> bool { false }
}

/// ReadOnlySpace cannot be torn down by a destructor because the destructor
/// cannot take an argument. Since these tests create ReadOnlySpaces not attached
/// to the Heap directly, they need to be destroyed to ensure the
/// MemoryAllocator's stats are all 0 at exit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySpaceScope {
    pub heap_: *mut Heap,
    pub ro_space_: ReadOnlySpace,
}

impl rt::Destroy for ReadOnlySpaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlySpaceScope) { ReadOnlySpaceScope::dtor(this) }
}

impl ReadOnlySpaceScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        ReadOnlySpace::ctor(&raw mut (*this).ro_space_, heap);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ReadOnlySpace::TearDown(&raw mut (*this).ro_space_, Heap::memory_allocator((*this).heap_));
        ReadOnlySpace::dtor(&raw mut (*this).ro_space_);
    }

    #[inline]
    pub unsafe fn space(this: *mut Self) -> *mut ReadOnlySpace { &raw mut (*this).ro_space_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_CompactionSpaceMerge_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_CompactionSpaceMerge_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_CompactionSpaceMerge_Test),
    pub delete: unsafe fn(*mut SpacesTest_CompactionSpaceMerge_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_CompactionSpaceMerge_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_CompactionSpaceMerge_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_CompactionSpaceMerge_Test),
    pub Setup: unsafe fn(*mut SpacesTest_CompactionSpaceMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_CompactionSpaceMerge_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_CompactionSpaceMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_CompactionSpaceMerge_Test_vtable {
        destroy: SpacesTest_CompactionSpaceMerge_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_CompactionSpaceMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_CompactionSpaceMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_CompactionSpaceMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_CompactionSpaceMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        ));
        let old_space = Heap::old_space(heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<OldSpace>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"old_space".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const old_space,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        353,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        Heap::SetGCState(heap, Heap::MARK_COMPACT);
        let mut compaction_space = make_unique_CompactionSpace_0(
            heap,
            OLD_SPACE,
            NOT_EXECUTABLE,
            compaction_space_kind::kCompactionSpaceForMarkCompact,
            compaction_space_destination_heap::kSameHeap,
        );
        let _compaction_space = rt::guard(&raw mut compaction_space);
        rt::local!(allocator, MainAllocator);
        MainAllocator::ctor(allocator, heap, compaction_space.get() as *mut SpaceWithLinearArea, MainAllocator::kInGC);
        let _allocator = rt::guard(allocator);
        let mut begin_1 = PagedSpaceBase::begin(old_space as *mut PagedSpaceBase);
        let end_1 = PagedSpaceBase::end(old_space as *mut PagedSpaceBase);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            // Unlink free lists from the main space to avoid reusing the memory for
            // compaction spaces.
            FreeList::EvictFreeListItems(Space::free_list(old_space as *mut Space), p);
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
        // Cannot loop until "Available()" since we initially have 0 bytes available
        // and would thus neither grow, nor be able to allocate an object.
        let kNumObjects: i32 = 10;
        let kNumObjectsPerPage =
            PagedSpaceBase::AreaSize(compaction_space.op_arrow() as *const PagedSpaceBase) / kMaxRegularHeapObjectSize;
        let kExpectedPages: i32 =
            rt::div(kNumObjects.wrapping_add(kNumObjectsPerPage).wrapping_sub(1), kNumObjectsPerPage);
        for _ in 0..kNumObjects {
            let object = MainAllocator::AllocateRaw(
                allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(kMaxRegularHeapObjectSize as u32),
                kTaggedAligned,
                allocation_origin::kGC,
                AllocationHint::new(),
            )
            .ToObjectChecked();
            Heap::CreateFillerObjectAt(
                heap,
                object.address(),
                kMaxRegularHeapObjectSize,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
        }
        let pages_in_old_space = PagedSpaceBase::CountTotalPages(old_space as *const PagedSpaceBase);
        let pages_in_compaction_space =
            PagedSpaceBase::CountTotalPages(compaction_space.op_arrow() as *const PagedSpaceBase);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kExpectedPages".as_ptr(),
                c"pages_in_compaction_space".as_ptr(),
                &raw const kExpectedPages,
                &raw const pages_in_compaction_space,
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
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        MainAllocator::FreeLinearAllocationArea(allocator);
        PagedSpaceBase::MergeCompactionSpace(old_space as *mut PagedSpaceBase, compaction_space.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"pages_in_old_space + pages_in_compaction_space".as_ptr(),
                c"old_space->CountTotalPages()".as_ptr(),
                &pages_in_old_space.wrapping_add(pages_in_compaction_space),
                &PagedSpaceBase::CountTotalPages(old_space as *const PagedSpaceBase),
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
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        391,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        unique_ptr_CompactionSpace::reset_CompactionSpace_ptr(
            &raw mut compaction_space,
            std::ptr::null_mut::<CompactionSpace>(),
        );
        Heap::SetGCState(heap, Heap::NOT_IN_GC);
    }
}

pub static SpacesTest_CompactionSpaceMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_CompactionSpaceMerge_Test_test_info_() {
    *SpacesTest_CompactionSpaceMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1409);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompactionSpaceMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    350,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                350,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                350,
            ),
            unique_ptr_1409::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SpacesTest_CompactionSpaceMerge_Test>>(TestFactoryImpl::<
                        SpacesTest_CompactionSpaceMerge_Test,
                    >::internal_new_4ffe7(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_CompactionSpaceMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_WriteBarriers_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_WriteBarriers_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_WriteBarriers_Test),
    pub delete: unsafe fn(*mut SpacesTest_WriteBarriers_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_WriteBarriers_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_WriteBarriers_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_WriteBarriers_Test),
    pub Setup: unsafe fn(*mut SpacesTest_WriteBarriers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_WriteBarriers_Test_VTABLE: rt::Const<(rt::VTable<SpacesTest_WriteBarriers_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTest_WriteBarriers_Test_vtable {
            destroy: SpacesTest_WriteBarriers_Test::dtor,
            delete: |p0| unsafe {
                SpacesTest_WriteBarriers_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpacesTest_WriteBarriers_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SpacesTest_WriteBarriers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_WriteBarriers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test allocates a real page in OLD_SPACE to check various flag combinaton.
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        ));
        let old_space = Heap::old_space(heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<OldSpace>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"old_space".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const old_space,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut begin_1 = PagedSpaceBase::begin(old_space as *mut PagedSpaceBase);
        let end_1 = PagedSpaceBase::end(old_space as *mut PagedSpaceBase);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            // Unlink free lists from the main space to avoid reusing the memory for
            // compaction spaces.
            FreeList::EvictFreeListItems(Space::free_list(old_space as *mut Space), p);
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
        Heap::SetGCState(heap, Heap::MARK_COMPACT);
        {
            let mut compaction_space = make_unique_CompactionSpace_0(
                heap,
                OLD_SPACE,
                NOT_EXECUTABLE,
                compaction_space_kind::kCompactionSpaceForMarkCompact,
                compaction_space_destination_heap::kSameHeap,
            );
            let _compaction_space = rt::guard(&raw mut compaction_space);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_ac0b3::<CompactionSpace>(compaction_space),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            416,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"compaction_space".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            rt::local!(allocator, MainAllocator);
            MainAllocator::ctor(
                allocator,
                heap,
                compaction_space.get() as *mut SpaceWithLinearArea,
                MainAllocator::kInGC,
            );
            let _allocator = rt::guard(allocator);
            let object = MainAllocator::AllocateRaw(
                allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(kMaxRegularHeapObjectSize as u32),
                kTaggedAligned,
                allocation_origin::kGC,
                AllocationHint::new(),
            )
            .ToObjectChecked();
            Heap::CreateFillerObjectAt(
                heap,
                object.address(),
                kMaxRegularHeapObjectSize,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"1".as_ptr(),
                    c"compaction_space->CountTotalPages()".as_ptr(),
                    &1,
                    &PagedSpaceBase::CountTotalPages(compaction_space.op_arrow() as *const PagedSpaceBase),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            426,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
            let metadata = MutablePage::FromHeapObject(
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
                object,
            );
            // Marking states.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(MemoryChunk::IsMarking(chunk)),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, basic_string<i8>);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            432,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->IsMarking()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            MutablePage::SetFlagNonExecutable(metadata, MemoryChunk::INCREMENTAL_MARKING);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(MemoryChunk::IsMarking(chunk)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_18, basic_string<i8>);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            434,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_18.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->IsMarking()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_18.live()
                            }),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
            MutablePage::ClearFlagNonExecutable(metadata, MemoryChunk::INCREMENTAL_MARKING);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(MemoryChunk::IsMarking(chunk)),
                    expected_result: false,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_22, basic_string<i8>);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            436,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_22.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->IsMarking()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_22.live()
                            }),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            // In young generation for TO space.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0((*chunk).InYoungGeneration()),
                    expected_result: false,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_23, Message);
                        rt::temp!(t_26, basic_string<i8>);
                        rt::temp!(t_25, AssertHelper);
                        Message::ctor(t_23.p());
                        let a_24 = t_23.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_25.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            439,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_26.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_26.live()
                            }),
                        );
                        AssertHelper::op_assign(t_25.live(), a_24);
                    }
                }
            }
            MutablePage::SetFlagNonExecutable(metadata, MemoryChunk::TO_PAGE);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0((*chunk).InYoungGeneration()),
                    expected_result: true,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_30, basic_string<i8>);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_29.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            441,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_30.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_30.live()
                            }),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                }
            }
            MutablePage::ClearFlagNonExecutable(metadata, MemoryChunk::TO_PAGE);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0((*chunk).InYoungGeneration()),
                    expected_result: false,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_34, basic_string<i8>);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            443,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_34.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_34.live()
                            }),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
            // In young generation for FROM space.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0((*chunk).InYoungGeneration()),
                    expected_result: false,
                };
                let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_35, Message);
                        rt::temp!(t_38, basic_string<i8>);
                        rt::temp!(t_37, AssertHelper);
                        Message::ctor(t_35.p());
                        let a_36 = t_35.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_37.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            446,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_38.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_38.live()
                            }),
                        );
                        AssertHelper::op_assign(t_37.live(), a_36);
                    }
                }
            }
            MutablePage::SetFlagNonExecutable(metadata, MemoryChunk::FROM_PAGE);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0((*chunk).InYoungGeneration()),
                    expected_result: true,
                };
                let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_39, Message);
                        rt::temp!(t_42, basic_string<i8>);
                        rt::temp!(t_41, AssertHelper);
                        Message::ctor(t_39.p());
                        let a_40 = t_39.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_41.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            448,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_42.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_42.live()
                            }),
                        );
                        AssertHelper::op_assign(t_41.live(), a_40);
                    }
                }
            }
            MutablePage::ClearFlagNonExecutable(metadata, MemoryChunk::FROM_PAGE);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0((*chunk).InYoungGeneration()),
                    expected_result: false,
                };
                let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_46, basic_string<i8>);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = t_43.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_45.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            450,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_46.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_46.live()
                            }),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                }
            }
        }
        Heap::SetGCState(heap, Heap::NOT_IN_GC);
    }
}

pub static SpacesTest_WriteBarriers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_WriteBarriers_Test_test_info_() {
    *SpacesTest_WriteBarriers_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f0b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarriers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    398,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                398,
            ),
            unique_ptr_5f0b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_WriteBarriers_Test>>(TestFactoryImpl::<
                    SpacesTest_WriteBarriers_Test,
                >::internal_new_344ea(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_WriteBarriers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_CodeRangeAddressReuse_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_CodeRangeAddressReuse_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_CodeRangeAddressReuse_Test),
    pub delete: unsafe fn(*mut SpacesTest_CodeRangeAddressReuse_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_CodeRangeAddressReuse_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_CodeRangeAddressReuse_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_CodeRangeAddressReuse_Test),
    pub Setup: unsafe fn(*mut SpacesTest_CodeRangeAddressReuse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_CodeRangeAddressReuse_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_CodeRangeAddressReuse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_CodeRangeAddressReuse_Test_vtable {
        destroy: SpacesTest_CodeRangeAddressReuse_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_CodeRangeAddressReuse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_CodeRangeAddressReuse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_CodeRangeAddressReuse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_CodeRangeAddressReuse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(hint, CodeRangeAddressHint);
        CodeRangeAddressHint::ctor(hint);
        let _hint = rt::guard(hint);
        let base_alignment = NormalPage::kPageSize as usize;
        // Create code ranges.
        let code_range1 = CodeRangeAddressHint::GetAddressHint(hint, 100, base_alignment);
        rt::check!(
            IsAligned_usize_usize(code_range1, base_alignment),
            V8_Fatal,
            c"IsAligned(code_range1, base_alignment)"
        );
        let code_range2 = CodeRangeAddressHint::GetAddressHint(hint, 200, base_alignment);
        rt::check!(
            IsAligned_usize_usize(code_range2, base_alignment),
            V8_Fatal,
            c"IsAligned(code_range2, base_alignment)"
        );
        let code_range3 = CodeRangeAddressHint::GetAddressHint(hint, 100, base_alignment);
        rt::check!(
            IsAligned_usize_usize(code_range3, base_alignment),
            V8_Fatal,
            c"IsAligned(code_range3, base_alignment)"
        );
        // Since the addresses are random, we cannot check that they are different.

        // Free two code ranges.
        CodeRangeAddressHint::NotifyFreedCodeRange(hint, code_range1, 100);
        CodeRangeAddressHint::NotifyFreedCodeRange(hint, code_range2, 200);
        // The next two code ranges should reuse the freed addresses.
        let code_range4 = CodeRangeAddressHint::GetAddressHint(hint, 100, base_alignment);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"code_range4".as_ptr(),
                c"code_range1".as_ptr(),
                &raw const code_range4,
                &raw const code_range1,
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
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        474,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let code_range5 = CodeRangeAddressHint::GetAddressHint(hint, 200, base_alignment);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"code_range5".as_ptr(),
                c"code_range2".as_ptr(),
                &raw const code_range5,
                &raw const code_range2,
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
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        476,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Free the third code range and check address reuse.
        CodeRangeAddressHint::NotifyFreedCodeRange(hint, code_range3, 100);
        let code_range6 = CodeRangeAddressHint::GetAddressHint(hint, 100, base_alignment);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"code_range6".as_ptr(),
                c"code_range3".as_ptr(),
                &raw const code_range6,
                &raw const code_range3,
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
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static SpacesTest_CodeRangeAddressReuse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_CodeRangeAddressReuse_Test_test_info_() {
    *SpacesTest_CodeRangeAddressReuse_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d5f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeRangeAddressReuse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    455,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                455,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                455,
            ),
            unique_ptr_1d5f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SpacesTest_CodeRangeAddressReuse_Test>>(TestFactoryImpl::<
                        SpacesTest_CodeRangeAddressReuse_Test,
                    >::internal_new_4c773(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_CodeRangeAddressReuse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

/// Tests that FreeList::SelectFreeListCategoryType returns what it should.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_FreeListSelectFreeListCategoryType_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_FreeListSelectFreeListCategoryType_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_FreeListSelectFreeListCategoryType_Test),
    pub delete: unsafe fn(*mut SpacesTest_FreeListSelectFreeListCategoryType_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_FreeListSelectFreeListCategoryType_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_FreeListSelectFreeListCategoryType_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_FreeListSelectFreeListCategoryType_Test),
    pub Setup:
        unsafe fn(*mut SpacesTest_FreeListSelectFreeListCategoryType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_FreeListSelectFreeListCategoryType_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_FreeListSelectFreeListCategoryType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_FreeListSelectFreeListCategoryType_Test_vtable {
        destroy: SpacesTest_FreeListSelectFreeListCategoryType_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_FreeListSelectFreeListCategoryType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_FreeListSelectFreeListCategoryType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_FreeListSelectFreeListCategoryType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_FreeListSelectFreeListCategoryType_Test_VTABLE.0.0.slots as *const rt::Table;
        // Tests that FreeList::SelectFreeListCategoryType returns what it should.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(free_list, FreeList);
        FreeList::ctor(free_list, free_list_small_blocks_mode::kAllow);
        // Testing that all sizes below 256 bytes get assigned the correct category
        let mut size: usize = 0;
        while size <= FreeList::kPreciseCategoryMaxSize {
            let mut cat = FreeList::SelectFreeListCategoryType(free_list, size);
            if cat == 0 {
                // If cat == 0, then we make sure that |size| doesn't fit in the 2nd
                // category.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperLT_usize_u32(
                        &raw mut gtest_ar,
                        c"size".as_ptr(),
                        c"free_list.categories_min[1]".as_ptr(),
                        &raw const size,
                        &raw const (*FreeList_categories_min.p())[1],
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
                                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                494,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            } else {
                // Otherwise, size should fit in |cat|, but not in |cat+1|.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperLE_u32_usize(
                        &raw mut gtest_ar,
                        c"free_list.categories_min[cat]".as_ptr(),
                        c"size".as_ptr(),
                        (FreeList_categories_min.p() as *const u32).offset(cat as isize),
                        &raw const size,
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
                                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                497,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperLT_usize_u32(
                        &raw mut gtest_ar,
                        c"size".as_ptr(),
                        c"free_list.categories_min[cat + 1]".as_ptr(),
                        &raw const size,
                        (FreeList_categories_min.p() as *const u32).offset(cat.wrapping_add(1) as isize),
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
                                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                498,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
            }
            size = size.wrapping_add(1);
        }
        // Testing every size above 256 would take long time, so test only some
        // "interesting cases": picking some number in the middle of the categories,
        // as well as at the categories' bounds.
        let mut cat = kFirstCategory + 1;
        while cat <= FreeList::kLastCategory {
            {
                let mut sizes = vector_ElementOfImplCorpusType::new();
                let _sizes = rt::guard(&raw mut sizes);
                // Adding size less than this category's minimum
                vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                    &raw mut sizes,
                    (*(FreeList_categories_min.p() as *const u32).offset(cat as isize)).wrapping_sub(8) as usize,
                );
                // Adding size equal to this category's minimum
                vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                    &raw mut sizes,
                    *(FreeList_categories_min.p() as *const u32).offset(cat as isize) as usize,
                );
                // Adding size greater than this category's minimum
                vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                    &raw mut sizes,
                    (*(FreeList_categories_min.p() as *const u32).offset(cat as isize)).wrapping_add(8) as usize,
                );
                // Adding size between this category's minimum and the next category
                if cat != FreeList::kLastCategory {
                    vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                        &raw mut sizes,
                        ((*(FreeList_categories_min.p() as *const u32).offset(cat as isize)).wrapping_add(
                            *(FreeList_categories_min.p() as *const u32).offset(cat.wrapping_add(1) as isize),
                        ) / 2) as usize,
                    );
                }
                for size in rt::values(
                    vector_ElementOfImplCorpusType::begin(&raw mut sizes).__i_,
                    vector_ElementOfImplCorpusType::end(&raw mut sizes).__i_,
                ) {
                    let selected = FreeList::SelectFreeListCategoryType(free_list, size);
                    if selected == FreeList::kLastCategory {
                        // If selected == last_category, then we make sure that |size| indeeds
                        // fits in the last category.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            CmpHelperLE_u32_usize(
                                &raw mut gtest_ar,
                                c"free_list.categories_min[selected]".as_ptr(),
                                c"size".as_ptr(),
                                (FreeList_categories_min.p() as *const u32).offset(selected as isize),
                                &raw const size,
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
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        526,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_12.live(), a_11);
                                }
                            }
                        }
                    } else {
                        // Otherwise, size should fit in |selected|, but not in |selected+1|.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            CmpHelperLE_u32_usize(
                                &raw mut gtest_ar,
                                c"free_list.categories_min[selected]".as_ptr(),
                                c"size".as_ptr(),
                                (FreeList_categories_min.p() as *const u32).offset(selected as isize),
                                &raw const size,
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
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        529,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_15.live(), a_14);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            CmpHelperLT_usize_u32(
                                &raw mut gtest_ar,
                                c"size".as_ptr(),
                                c"free_list.categories_min[selected + 1]".as_ptr(),
                                &raw const size,
                                (FreeList_categories_min.p() as *const u32).offset(selected.wrapping_add(1) as isize),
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
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        530,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_18.live(), a_17);
                                }
                            }
                        }
                    }
                }
            }
            cat = cat.wrapping_add(1);
        }
    }
}

pub static SpacesTest_FreeListSelectFreeListCategoryType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_FreeListSelectFreeListCategoryType_Test_test_info_() {
    *SpacesTest_FreeListSelectFreeListCategoryType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae16);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreeListSelectFreeListCategoryType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    485,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                485,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                485,
            ),
            unique_ptr_ae16::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_FreeListSelectFreeListCategoryType_Test>>(
                    TestFactoryImpl::<SpacesTest_FreeListSelectFreeListCategoryType_Test>::internal_new_55ae1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_FreeListSelectFreeListCategoryType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

/// Tests that
/// FreeList::SelectFastAllocationFreeListCategoryType returns
/// what it should.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test),
    pub delete: unsafe fn(*mut SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test),
    pub Setup: unsafe fn(
        *mut SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test_vtable {
        destroy: SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests that
        // FreeList::SelectFastAllocationFreeListCategoryType returns
        // what it should.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(free_list, FreeList);
        FreeList::ctor(free_list, free_list_small_blocks_mode::kAllow);
        let mut cat = kFirstCategory;
        while cat <= FreeList::kLastCategory {
            {
                let mut sizes = vector_ElementOfImplCorpusType::new();
                let _sizes = rt::guard(&raw mut sizes);
                // Adding size less than this category's minimum
                vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                    &raw mut sizes,
                    (*(FreeList_categories_min.p() as *const u32).offset(cat as isize)).wrapping_sub(8) as usize,
                );
                // Adding size equal to this category's minimum
                vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                    &raw mut sizes,
                    *(FreeList_categories_min.p() as *const u32).offset(cat as isize) as usize,
                );
                // Adding size greater than this category's minimum
                vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                    &raw mut sizes,
                    (*(FreeList_categories_min.p() as *const u32).offset(cat as isize)).wrapping_add(8) as usize,
                );
                // Adding size between this category's minimum and the next category
                if cat != FreeList::kLastCategory {
                    vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                        &raw mut sizes,
                        ((*(FreeList_categories_min.p() as *const u32).offset(cat as isize)).wrapping_add(
                            *(FreeList_categories_min.p() as *const u32).offset(cat.wrapping_add(1) as isize),
                        ) / 2) as usize,
                    );
                }
                for size in rt::values(
                    vector_ElementOfImplCorpusType::begin(&raw mut sizes).__i_,
                    vector_ElementOfImplCorpusType::end(&raw mut sizes).__i_,
                ) {
                    let selected = FreeList::SelectFastAllocationFreeListCategoryType(free_list, size);
                    if size <= FreeList::kTinyObjectMaxSize {
                        // For tiny objects, the first category of the fast path should be
                        // chosen.
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(
                                    selected == FreeList::kFastPathFirstCategory,
                                ),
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
                                            __data_: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                            __size_: 44,
                                            _of: std::marker::PhantomData,
                                        },
                                        563,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_4.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"selected == FreeList::kFastPathFirstCategory".as_ptr(),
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
                    } else if size
                        >= ((*FreeList_categories_min.p())[23] as usize).wrapping_sub(FreeList::kFastPathOffset)
                    {
                        // For objects close to the minimum of the last category, the last
                        // category is chosen.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"selected".as_ptr(),
                                c"FreeList::kLastCategory".as_ptr(),
                                &raw const selected,
                                FreeList_kLastCategory_.p(),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_5, Message);
                                    rt::temp!(t_7, AssertHelper);
                                    Message::ctor(t_5.p());
                                    let a_6 = t_5.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_7.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        568,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_7.live(), a_6);
                                }
                            }
                        }
                    } else {
                        // For other objects, the chosen category must satisfy that its minimum
                        // is at least |size|+1.85k.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            CmpHelperGE_u32_usize(
                                &raw mut gtest_ar,
                                c"free_list.categories_min[selected]".as_ptr(),
                                c"size + FreeList::kFastPathOffset".as_ptr(),
                                (FreeList_categories_min.p() as *const u32).offset(selected as isize),
                                &size.wrapping_add(FreeList::kFastPathOffset),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_8, Message);
                                    rt::temp!(t_10, AssertHelper);
                                    Message::ctor(t_8.p());
                                    let a_9 = t_8.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_10.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        573,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_10.live(), a_9);
                                }
                            }
                        }
                        // And the smaller categoriy's minimum is less than |size|+1.85k
                        // (otherwise it would have been chosen instead).
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            CmpHelperLT_u32_usize(
                                &raw mut gtest_ar,
                                c"free_list.categories_min[selected - 1]".as_ptr(),
                                c"size + FreeList::kFastPathOffset".as_ptr(),
                                (FreeList_categories_min.p() as *const u32).offset(selected.wrapping_sub(1) as isize),
                                &size.wrapping_add(FreeList::kFastPathOffset),
                            );
                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_11, Message);
                                    rt::temp!(t_13, AssertHelper);
                                    Message::ctor(t_11.p());
                                    let a_12 = t_11.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_13.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        577,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_13.live(), a_12);
                                }
                            }
                        }
                    }
                }
            }
            cat = cat.wrapping_add(1);
        }
    }
}

pub static SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test_test_info_() {
    *SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7521);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FreeListSelectFastAllocationFreeListCategoryType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    539,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                539,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                539,
            ),
            unique_ptr_7521::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test>,
                >(TestFactoryImpl::<
                    SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test,
                >::internal_new_ff8f0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_FreeListSelectFastAllocationFreeListCategoryType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_AllocationObserver_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_AllocationObserver_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_AllocationObserver_Test),
    pub delete: unsafe fn(*mut SpacesTest_AllocationObserver_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_AllocationObserver_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_AllocationObserver_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_AllocationObserver_Test),
    pub Setup: unsafe fn(*mut SpacesTest_AllocationObserver_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_AllocationObserver_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_AllocationObserver_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_AllocationObserver_Test_vtable {
        destroy: SpacesTest_AllocationObserver_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_AllocationObserver_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_AllocationObserver_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_AllocationObserver_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_AllocationObserver_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(
            context_scope,
            Context::New(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            ),
        );
        let _context_scope = rt::guard(context_scope);
        TestAllocationObserver::<NewSpace>(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
            Heap::new_space(Isolate::heap(
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            )),
            HeapAllocator::new_space_allocator(Heap::allocator(Isolate::heap(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )))),
        );
        // Old space is used but the code path is shared for all
        // classes inheriting from PagedSpace.
        TestAllocationObserver::<PagedSpace>(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
            Heap::old_space(Isolate::heap(
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            )) as *mut PagedSpace,
            HeapAllocator::old_space_allocator(Heap::allocator(Isolate::heap(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )))),
        );
        TestAllocationObserver_498f(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
            Heap::lo_space(Isolate::heap(
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            )),
            Heap::lo_space(Isolate::heap(
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            )),
        );
    }
}

pub static SpacesTest_AllocationObserver_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_AllocationObserver_Test_test_info_() {
    *SpacesTest_AllocationObserver_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c24);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocationObserver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    583,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                583,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                583,
            ),
            unique_ptr_1c24::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_AllocationObserver_Test>>(TestFactoryImpl::<
                    SpacesTest_AllocationObserver_Test,
                >::internal_new_403be(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_AllocationObserver_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_InlineAllocationObserverCadence_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_InlineAllocationObserverCadence_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_InlineAllocationObserverCadence_Test),
    pub delete: unsafe fn(*mut SpacesTest_InlineAllocationObserverCadence_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_InlineAllocationObserverCadence_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_InlineAllocationObserverCadence_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_InlineAllocationObserverCadence_Test),
    pub Setup:
        unsafe fn(*mut SpacesTest_InlineAllocationObserverCadence_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_InlineAllocationObserverCadence_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_InlineAllocationObserverCadence_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_InlineAllocationObserverCadence_Test_vtable {
        destroy: SpacesTest_InlineAllocationObserverCadence_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_InlineAllocationObserverCadence_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_InlineAllocationObserverCadence_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_InlineAllocationObserverCadence_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_InlineAllocationObserverCadence_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(
            context_scope,
            Context::New(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            ),
        );
        let _context_scope = rt::guard(context_scope);
        // Clear out any pre-existing garbage to make the test consistent
        // across snapshot/no-snapshot builds.
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        let new_space_allocator =
            HeapAllocator::new_space_allocator(Heap::allocator(Isolate::heap(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ))));
        let mut observer1 = Observer::new(512);
        MainAllocator::AddAllocationObserver(new_space_allocator, &raw mut observer1 as *mut AllocationObserver);
        let mut observer2 = Observer::new(576);
        MainAllocator::AddAllocationObserver(new_space_allocator, &raw mut observer2 as *mut AllocationObserver);
        for _ in 0..512i32 {
            AllocateUnaligned(
                new_space_allocator,
                Heap::new_space(Isolate::heap(
                    WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    ),
                )) as *mut SpaceWithLinearArea,
                32,
            );
        }
        MainAllocator::RemoveAllocationObserver(new_space_allocator, &raw mut observer1 as *mut AllocationObserver);
        MainAllocator::RemoveAllocationObserver(new_space_allocator, &raw mut observer2 as *mut AllocationObserver);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer1), 32);
        rt::check!(_cmp, V8_Fatal, c"observer1.count() == 32");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(Observer::count(&raw const observer2), 28);
        rt::check!(_cmp, V8_Fatal, c"observer2.count() == 28");
    }
}

pub static SpacesTest_InlineAllocationObserverCadence_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_InlineAllocationObserverCadence_Test_test_info_() {
    *SpacesTest_InlineAllocationObserverCadence_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_63fb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InlineAllocationObserverCadence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    600,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                600,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                600,
            ),
            unique_ptr_63fb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_InlineAllocationObserverCadence_Test>>(
                    TestFactoryImpl::<SpacesTest_InlineAllocationObserverCadence_Test>::internal_new_4781e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_InlineAllocationObserverCadence_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_TrustedSpaceNullPage_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_TrustedSpaceNullPage_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_TrustedSpaceNullPage_Test),
    pub delete: unsafe fn(*mut SpacesTest_TrustedSpaceNullPage_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_TrustedSpaceNullPage_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_TrustedSpaceNullPage_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_TrustedSpaceNullPage_Test),
    pub Setup: unsafe fn(*mut SpacesTest_TrustedSpaceNullPage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_TrustedSpaceNullPage_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_TrustedSpaceNullPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_TrustedSpaceNullPage_Test_vtable {
        destroy: SpacesTest_TrustedSpaceNullPage_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_TrustedSpaceNullPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_TrustedSpaceNullPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_TrustedSpaceNullPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_TrustedSpaceNullPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        // Trusted space should have a reserved, inaccessible area at the start to
        // mitigate (compressed) nullptr dereference bugs.

        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(
            context_scope,
            Context::New(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            ),
        );
        let _context_scope = rt::guard(context_scope);
        let trusted_space_base =
            IsolateGroup::GetTrustedPtrComprCageBase(Isolate::isolate_group(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )));
        let size_of_reserved_area = (1 * MB) as usize;
        // Test that no objects are allocated in the reserved area.
        let trusted_space_allocator =
            HeapAllocator::trusted_space_allocator(Heap::allocator(Isolate::heap(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ))));
        for _ in 0..64i32 {
            let allocation = AllocateUnaligned(
                trusted_space_allocator,
                Heap::trusted_space(Isolate::heap(
                    WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    ),
                )) as *mut SpaceWithLinearArea,
                32,
            );
            let _cmp = CmpGEImpl_usize_usize(allocation.address(), trusted_space_base);
            rt::check!(_cmp, V8_Fatal, c"allocation.address() >= trusted_space_base");
            let offset = allocation.address().wrapping_sub(trusted_space_base);
            let _cmp = CmpGTImpl_usize_usize(offset, size_of_reserved_area);
            rt::check!(_cmp, V8_Fatal, c"offset > size_of_reserved_area");
        }
        // Test that the reserved area is inaccessible.
        let ReadByteAt = SpacesTest_TrustedSpaceNullPage_Test_TestBody_Lambda { _empty: 0 };
        let mut buf: u8 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"buf += ReadByteAt(trusted_space_base)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        655,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                buf = buf.wrapping_add(SpacesTest_TrustedSpaceNullPage_Test_TestBody_Lambda::call(
                                    &raw const ReadByteAt,
                                    trusted_space_base,
                                ));
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        655,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_5, Matcher_string_ref);
                    !DeathTest::Create(
                        c"buf += ReadByteAt(trusted_space_base + size_of_reserved_area - 1)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_5.p(), rt::EMPTY.as_ptr());
                            t_5.live()
                        },
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        657,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                buf = buf.wrapping_add(SpacesTest_TrustedSpaceNullPage_Test_TestBody_Lambda::call(
                                    &raw const ReadByteAt,
                                    trusted_space_base.wrapping_add(size_of_reserved_area).wrapping_sub(1),
                                ));
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        657,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
            break;
        }
        // Mostly just to prevent the compiler from optimizing away the memory loads.
        let _cmp = CmpEQImpl_u8_i32(buf, 0);
        rt::check!(_cmp, V8_Fatal, c"buf == 0");
    }
}

pub static SpacesTest_TrustedSpaceNullPage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_TrustedSpaceNullPage_Test_test_info_() {
    *SpacesTest_TrustedSpaceNullPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8319);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrustedSpaceNullPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    629,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                629,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                629,
            ),
            unique_ptr_8319::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SpacesTest_TrustedSpaceNullPage_Test>>(TestFactoryImpl::<
                        SpacesTest_TrustedSpaceNullPage_Test,
                    >::internal_new_9199a(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_TrustedSpaceNullPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_TrustedSpaceNullPage_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SpacesTest_TrustedSpaceNullPage_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, address: usize) -> u8 { rt::load_volatile(address as *mut u8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_MutablePage_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_MutablePage_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_MutablePage_Test),
    pub delete: unsafe fn(*mut SpacesTest_MutablePage_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_MutablePage_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_MutablePage_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_MutablePage_Test),
    pub Setup: unsafe fn(*mut SpacesTest_MutablePage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_MutablePage_Test_VTABLE: rt::Const<(rt::VTable<SpacesTest_MutablePage_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTest_MutablePage_Test_vtable {
            destroy: SpacesTest_MutablePage_Test::dtor,
            delete: |p0| unsafe {
                SpacesTest_MutablePage_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpacesTest_MutablePage_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SpacesTest_MutablePage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = &raw const SpacesTest_MutablePage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        rt::local!(safepoint, IsolateSafepointScope);
        IsolateSafepointScope::ctor(safepoint, heap);
        let _safepoint = rt::guard(safepoint);
        let page_allocator = GetPlatformPageAllocator();
        let mut area_size: usize = 0;
        for _ in 0..100i32 {
            area_size = RoundUp_u32(
                PseudorandomAreaSize(),
                ((**(page_allocator as *const *const PageAllocator_vtable)).CommitPageSize)(page_allocator) as isize,
            ) as usize;
            let code_range_size = (32 * MB) as usize;
            // When the sandbox is enabled, the code assumes that there's only a single
            // code range for easy metadata lookup, so use the process wide code range
            // in this case.
            let code_range = IsolateGroup::EnsureCodeRange(IsolateGroup::current(), code_range_size);
            let bounded_page_allocator = VirtualMemoryCage::page_allocator(code_range as *const VirtualMemoryCage);
            VerifyMemoryChunk(
                isolate,
                bounded_page_allocator as *mut PageAllocator,
                area_size,
                EXECUTABLE,
                Heap::code_lo_space(heap) as *mut LargeObjectSpace,
            );
            VerifyMemoryChunk(
                isolate,
                bounded_page_allocator as *mut PageAllocator,
                area_size,
                NOT_EXECUTABLE,
                Heap::lo_space(heap) as *mut LargeObjectSpace,
            );
        }
    }
}

pub static SpacesTest_MutablePage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_MutablePage_Test_test_info_() {
    *SpacesTest_MutablePage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b485);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MutablePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    663,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                663,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                663,
            ),
            unique_ptr_b485::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_MutablePage_Test>>(TestFactoryImpl::<
                    SpacesTest_MutablePage_Test,
                >::internal_new_27ceb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_MutablePage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_MemoryAllocator_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_MemoryAllocator_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_MemoryAllocator_Test),
    pub delete: unsafe fn(*mut SpacesTest_MemoryAllocator_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_MemoryAllocator_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_MemoryAllocator_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_MemoryAllocator_Test),
    pub Setup: unsafe fn(*mut SpacesTest_MemoryAllocator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_MemoryAllocator_Test_VTABLE: rt::Const<(rt::VTable<SpacesTest_MemoryAllocator_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTest_MemoryAllocator_Test_vtable {
            destroy: SpacesTest_MemoryAllocator_Test::dtor,
            delete: |p0| unsafe {
                SpacesTest_MemoryAllocator_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpacesTest_MemoryAllocator_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SpacesTest_MemoryAllocator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_MemoryAllocator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        rt::local!(test_allocator_scope, TestMemoryAllocatorScope);
        TestMemoryAllocatorScope::ctor(
            test_allocator_scope,
            isolate,
            Heap::MaxReserved(heap),
            std::ptr::null_mut::<PageAllocator>(),
        );
        let _test_allocator_scope = rt::guard(test_allocator_scope);
        let memory_allocator = TestMemoryAllocatorScope::allocator(test_allocator_scope);
        let mut total_pages: i32 = 0;
        rt::local!(faked_space, OldSpace);
        OldSpace::ctor(faked_space, heap);
        let _faked_space = rt::guard(faked_space);
        rt::check!(
            PagedSpaceBase::first_page(faked_space as *mut PagedSpaceBase).is_null(),
            V8_Fatal,
            c"!faked_space.first_page()"
        );
        rt::check!(
            PagedSpaceBase::last_page(faked_space as *mut PagedSpaceBase).is_null(),
            V8_Fatal,
            c"!faked_space.last_page()"
        );
        let first_page = MemoryAllocator::AllocatePage(
            memory_allocator,
            memory_allocator_allocation_mode::kRegular,
            faked_space as *mut Space,
            NOT_EXECUTABLE,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<NormalPage>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"first_page".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const first_page,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        737,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        List::<MutablePage>::PushBack_MutablePage_ptr(
            Space::memory_chunk_list(faked_space as *mut Space),
            first_page as *mut MutablePage,
        );
        rt::check!(NormalPage::next_page(first_page).is_null(), V8_Fatal, c"(first_page->next_page()) == nullptr");
        total_pages = total_pages.wrapping_add(1);
        let mut p = first_page;
        while !p.is_null() {
            let _cmp = base_CmpEQImpl_T_T_424_acb25::<Space, OldSpace>(
                MutablePage::owner(p as *const MutablePage),
                faked_space,
            );
            rt::check!(_cmp, V8_Fatal, c"p->owner() == &faked_space");
            p = NormalPage::next_page(p);
        }
        // Again, we should get n or n - 1 pages.
        let other = MemoryAllocator::AllocatePage(
            memory_allocator,
            memory_allocator_allocation_mode::kRegular,
            faked_space as *mut Space,
            NOT_EXECUTABLE,
        );
        total_pages = total_pages.wrapping_add(1);
        List::<MutablePage>::PushBack_MutablePage_ptr(
            Space::memory_chunk_list(faked_space as *mut Space),
            other as *mut MutablePage,
        );
        let mut page_count: i32 = 0;
        let mut p = first_page;
        while !p.is_null() {
            let _cmp = base_CmpEQImpl_T_T_424_acb25::<Space, OldSpace>(
                MutablePage::owner(p as *const MutablePage),
                faked_space,
            );
            rt::check!(_cmp, V8_Fatal, c"p->owner() == &faked_space");
            page_count = page_count.wrapping_add(1);
            p = NormalPage::next_page(p);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(total_pages, page_count);
        rt::check!(_cmp, V8_Fatal, c"total_pages == page_count");
        let second_page = NormalPage::next_page(first_page);
        rt::check!(!second_page.is_null(), V8_Fatal, c"(second_page) != nullptr");
        // OldSpace's destructor will tear down the space and free up all pages.
    }
}

pub static SpacesTest_MemoryAllocator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_MemoryAllocator_Test_test_info_() {
    *SpacesTest_MemoryAllocator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d07);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemoryAllocator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    724,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                724,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                724,
            ),
            unique_ptr_0d07::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_MemoryAllocator_Test>>(TestFactoryImpl::<
                    SpacesTest_MemoryAllocator_Test,
                >::internal_new_27b25(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_MemoryAllocator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_ComputeDiscardMemoryAreas_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_ComputeDiscardMemoryAreas_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_ComputeDiscardMemoryAreas_Test),
    pub delete: unsafe fn(*mut SpacesTest_ComputeDiscardMemoryAreas_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_ComputeDiscardMemoryAreas_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_ComputeDiscardMemoryAreas_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_ComputeDiscardMemoryAreas_Test),
    pub Setup: unsafe fn(*mut SpacesTest_ComputeDiscardMemoryAreas_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_ComputeDiscardMemoryAreas_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_ComputeDiscardMemoryAreas_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_ComputeDiscardMemoryAreas_Test_vtable {
        destroy: SpacesTest_ComputeDiscardMemoryAreas_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_ComputeDiscardMemoryAreas_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_ComputeDiscardMemoryAreas_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_ComputeDiscardMemoryAreas_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_ComputeDiscardMemoryAreas_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let page_size = MemoryAllocator::GetCommitPageSize() as usize;
        let mut discard_area = Sweeper::ComputeDiscardMemoryArea(0, 0);
        rt::check!(
            !__Cr_optional_15d95::<AddressRegion>::__Cr_to_bool_const_7821f(&raw const discard_area),
            V8_Fatal,
            c"!discard_area"
        );
        discard_area = Sweeper::ComputeDiscardMemoryArea(0, page_size);
        let _cmp = CmpEQImpl_usize_i32(
            (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_35013(&raw mut discard_area)).begin(),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"discard_area->begin() == 0");
        let _cmp = CmpEQImpl_usize_usize(
            (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_35013(&raw mut discard_area)).size(),
            page_size,
        );
        rt::check!(_cmp, V8_Fatal, c"discard_area->size() == page_size");
        discard_area = Sweeper::ComputeDiscardMemoryArea(page_size, 2usize.wrapping_mul(page_size));
        let _cmp = CmpEQImpl_usize_usize(
            (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_35013(&raw mut discard_area)).begin(),
            page_size,
        );
        rt::check!(_cmp, V8_Fatal, c"discard_area->begin() == page_size");
        let _cmp = CmpEQImpl_usize_usize(
            (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_35013(&raw mut discard_area)).size(),
            page_size,
        );
        rt::check!(_cmp, V8_Fatal, c"discard_area->size() == page_size");
        discard_area = Sweeper::ComputeDiscardMemoryArea(
            page_size.wrapping_sub(kTaggedSize as usize),
            2usize.wrapping_mul(page_size),
        );
        let _cmp = CmpEQImpl_usize_usize(
            (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_35013(&raw mut discard_area)).begin(),
            page_size,
        );
        rt::check!(_cmp, V8_Fatal, c"discard_area->begin() == page_size");
        let _cmp = CmpEQImpl_usize_usize(
            (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_35013(&raw mut discard_area)).size(),
            page_size,
        );
        rt::check!(_cmp, V8_Fatal, c"discard_area->size() == page_size");
        discard_area = Sweeper::ComputeDiscardMemoryArea(
            page_size,
            2usize.wrapping_mul(page_size).wrapping_add(kTaggedSize as usize),
        );
        let _cmp = CmpEQImpl_usize_usize(
            (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_35013(&raw mut discard_area)).begin(),
            page_size,
        );
        rt::check!(_cmp, V8_Fatal, c"discard_area->begin() == page_size");
        let _cmp = CmpEQImpl_usize_usize(
            (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_35013(&raw mut discard_area)).size(),
            page_size,
        );
        rt::check!(_cmp, V8_Fatal, c"discard_area->size() == page_size");
        discard_area = Sweeper::ComputeDiscardMemoryArea(page_size, page_size);
        rt::check!(
            !__Cr_optional_15d95::<AddressRegion>::__Cr_to_bool_const_7821f(&raw const discard_area),
            V8_Fatal,
            c"!discard_area"
        );
        discard_area = Sweeper::ComputeDiscardMemoryArea(page_size / 2, page_size.wrapping_add(page_size / 2));
        rt::check!(
            !__Cr_optional_15d95::<AddressRegion>::__Cr_to_bool_const_7821f(&raw const discard_area),
            V8_Fatal,
            c"!discard_area"
        );
        discard_area = Sweeper::ComputeDiscardMemoryArea(page_size / 2, page_size.wrapping_add(page_size / 4));
        rt::check!(
            !__Cr_optional_15d95::<AddressRegion>::__Cr_to_bool_const_7821f(&raw const discard_area),
            V8_Fatal,
            c"!discard_area"
        );
        discard_area = Sweeper::ComputeDiscardMemoryArea(page_size / 2, page_size.wrapping_mul(3));
        let _cmp = CmpEQImpl_usize_usize(
            (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_35013(&raw mut discard_area)).begin(),
            page_size,
        );
        rt::check!(_cmp, V8_Fatal, c"discard_area->begin() == page_size");
        let _cmp = CmpEQImpl_usize_usize(
            (*__Cr_optional_15d95::<AddressRegion>::__Cr_op_arrow_35013(&raw mut discard_area)).size(),
            page_size.wrapping_mul(2),
        );
        rt::check!(_cmp, V8_Fatal, c"discard_area->size() == page_size * 2");
    }
}

pub static SpacesTest_ComputeDiscardMemoryAreas_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_ComputeDiscardMemoryAreas_Test_test_info_() {
    *SpacesTest_ComputeDiscardMemoryAreas_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_f187_df187);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ComputeDiscardMemoryAreas".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        765,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithHeapInternals(),
                SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                    765,
                ),
                SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                    765,
                ),
                __Cr_unique_ptr_f187_df187::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_ComputeDiscardMemoryAreas_Test>>(
                        TestFactoryImpl::<SpacesTest_ComputeDiscardMemoryAreas_Test>::internal_new_05538(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SpacesTest_ComputeDiscardMemoryAreas_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_SemiSpaceNewSpace_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_SemiSpaceNewSpace_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_SemiSpaceNewSpace_Test),
    pub delete: unsafe fn(*mut SpacesTest_SemiSpaceNewSpace_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_SemiSpaceNewSpace_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_SemiSpaceNewSpace_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_SemiSpaceNewSpace_Test),
    pub Setup: unsafe fn(*mut SpacesTest_SemiSpaceNewSpace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_SemiSpaceNewSpace_Test_VTABLE: rt::Const<
    (rt::VTable<SpacesTest_SemiSpaceNewSpace_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_SemiSpaceNewSpace_Test_vtable {
        destroy: SpacesTest_SemiSpaceNewSpace_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_SemiSpaceNewSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_SemiSpaceNewSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_SemiSpaceNewSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_SemiSpaceNewSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        rt::local!(test_allocator_scope, TestMemoryAllocatorScope);
        TestMemoryAllocatorScope::ctor(
            test_allocator_scope,
            isolate,
            Heap::MaxReserved(heap),
            std::ptr::null_mut::<PageAllocator>(),
        );
        let _test_allocator_scope = rt::guard(test_allocator_scope);
        let memory_allocator = TestMemoryAllocatorScope::allocator(test_allocator_scope);
        let mut allocation_info = LinearAllocationArea::new();
        let mut new_space = make_unique_SemiSpaceNewSpace_0(
            heap,
            Heap::InitialSemiSpaceSize(heap),
            Heap::InitialSemiSpaceSize(heap),
            Heap::InitialSemiSpaceSize(heap),
        );
        let _new_space = rt::guard(&raw mut new_space);
        rt::local!(allocator, MainAllocator);
        MainAllocator::ctor_LocalHeap_ptr(
            allocator,
            Heap::main_thread_local_heap(heap),
            new_space.get() as *mut SpaceWithLinearArea,
            MainAllocator::kNewGeneration,
            &raw mut allocation_info,
        );
        let _allocator = rt::guard(allocator);
        rt::check!(
            SemiSpaceNewSpace::MaximumCapacity(new_space.op_arrow()) != 0,
            V8_Fatal,
            c"new_space->MaximumCapacity()"
        );
        let mut successful_allocations: usize = 0;
        while SemiSpaceNewSpace::Available(new_space.op_arrow()) >= kMaxRegularHeapObjectSize as usize {
            let allocation = MainAllocator::AllocateRaw(
                allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(kMaxRegularHeapObjectSize as u32),
                kTaggedAligned,
                allocation_origin::kRuntime,
                AllocationHint::new(),
            );
            if allocation.IsFailure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = Tagged_Object::new_TaggedImpl_1_usize(allocation.ToObjectChecked().base);
            let ho = Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
            rt::check!(SemiSpaceNewSpace::Contains(new_space.op_arrow(), ho), V8_Fatal, c"new_space->Contains(ho)");
        }
        let _cmp = CmpLTImpl_i32_usize(0, successful_allocations);
        rt::check!(_cmp, V8_Fatal, c"0 < successful_allocations");
        unique_ptr_SemiSpaceNewSpace::reset_SemiSpaceNewSpace_ptr(
            &raw mut new_space,
            std::ptr::null_mut::<SemiSpaceNewSpace>(),
        );
        MemoryAllocator::ReleasePooledChunksImmediately(memory_allocator);
    }
}

pub static SpacesTest_SemiSpaceNewSpace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_SemiSpaceNewSpace_Test_test_info_() {
    *SpacesTest_SemiSpaceNewSpace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c279);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SemiSpaceNewSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    807,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                807,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                807,
            ),
            unique_ptr_c279::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_SemiSpaceNewSpace_Test>>(TestFactoryImpl::<
                    SpacesTest_SemiSpaceNewSpace_Test,
                >::internal_new_e7cb5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_SemiSpaceNewSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_PagedNewSpace_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_PagedNewSpace_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_PagedNewSpace_Test),
    pub delete: unsafe fn(*mut SpacesTest_PagedNewSpace_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_PagedNewSpace_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_PagedNewSpace_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_PagedNewSpace_Test),
    pub Setup: unsafe fn(*mut SpacesTest_PagedNewSpace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_PagedNewSpace_Test_VTABLE: rt::Const<(rt::VTable<SpacesTest_PagedNewSpace_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTest_PagedNewSpace_Test_vtable {
            destroy: SpacesTest_PagedNewSpace_Test::dtor,
            delete: |p0| unsafe {
                SpacesTest_PagedNewSpace_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpacesTest_PagedNewSpace_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SpacesTest_PagedNewSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_PagedNewSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        rt::local!(test_allocator_scope, TestMemoryAllocatorScope);
        TestMemoryAllocatorScope::ctor(
            test_allocator_scope,
            isolate,
            Heap::MaxReserved(heap),
            std::ptr::null_mut::<PageAllocator>(),
        );
        let _test_allocator_scope = rt::guard(test_allocator_scope);
        let memory_allocator = TestMemoryAllocatorScope::allocator(test_allocator_scope);
        let mut allocation_info = LinearAllocationArea::new();
        let mut new_space = make_unique_PagedNewSpace_0(
            heap,
            Heap::InitialSemiSpaceSize(heap),
            Heap::InitialSemiSpaceSize(heap),
            Heap::InitialSemiSpaceSize(heap),
        );
        let _new_space = rt::guard(&raw mut new_space);
        rt::local!(allocator, MainAllocator);
        MainAllocator::ctor_LocalHeap_ptr(
            allocator,
            Heap::main_thread_local_heap(heap),
            new_space.get() as *mut SpaceWithLinearArea,
            MainAllocator::kNewGeneration,
            &raw mut allocation_info,
        );
        let _allocator = rt::guard(allocator);
        TestWithHeapInternals::GrowNewSpaceToMaximumCapacity(this as *mut TestWithHeapInternals);
        let mut successful_allocations: usize = 0;
        loop {
            let allocation = MainAllocator::AllocateRaw(
                allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(kMaxRegularHeapObjectSize as u32),
                kTaggedAligned,
                allocation_origin::kRuntime,
                AllocationHint::new(),
            );
            if allocation.IsFailure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = Tagged_Object::new_TaggedImpl_1_usize(allocation.ToObjectChecked().base);
            let ho = Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
            rt::check!(PagedNewSpace::Contains(new_space.op_arrow(), ho), V8_Fatal, c"new_space->Contains(ho)");
        }
        let _cmp = CmpLTImpl_i32_usize(0, successful_allocations);
        rt::check!(_cmp, V8_Fatal, c"0 < successful_allocations");
        unique_ptr_PagedNewSpace::reset_PagedNewSpace_ptr(&raw mut new_space, std::ptr::null_mut::<PagedNewSpace>());
        MemoryAllocator::ReleasePooledChunksImmediately(memory_allocator);
    }
}

pub static SpacesTest_PagedNewSpace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_PagedNewSpace_Test_test_info_() {
    *SpacesTest_PagedNewSpace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d3aa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PagedNewSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    839,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                839,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                839,
            ),
            unique_ptr_d3aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_PagedNewSpace_Test>>(TestFactoryImpl::<
                    SpacesTest_PagedNewSpace_Test,
                >::internal_new_ae35a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_PagedNewSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWithSmallHeap_OldSpace_Test {
    pub base: WithHeapInternals_c91d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWithSmallHeap_OldSpace_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTestWithSmallHeap_OldSpace_Test),
    pub delete: unsafe fn(*mut SpacesTestWithSmallHeap_OldSpace_Test),
    pub SetUp: unsafe fn(*mut SpacesTestWithSmallHeap_OldSpace_Test),
    pub TearDown: unsafe fn(*mut SpacesTestWithSmallHeap_OldSpace_Test),
    pub TestBody: unsafe fn(*mut SpacesTestWithSmallHeap_OldSpace_Test),
    pub Setup: unsafe fn(*mut SpacesTestWithSmallHeap_OldSpace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTestWithSmallHeap_OldSpace_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTestWithSmallHeap_OldSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestWithSmallHeap_OldSpace_Test_vtable {
        destroy: SpacesTestWithSmallHeap_OldSpace_Test::dtor,
        delete: |p0| unsafe {
            SpacesTestWithSmallHeap_OldSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTestWithSmallHeap_OldSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTestWithSmallHeap_OldSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithHeapInternals_c91d::internal_ctor_beb99(this as *mut WithHeapInternals_c91d);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTestWithSmallHeap_OldSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_42f9>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_42f9>,
        );
        let heap = Isolate::heap(isolate);
        rt::local!(test_allocator_scope, TestMemoryAllocatorScope);
        TestMemoryAllocatorScope::ctor(
            test_allocator_scope,
            isolate,
            Heap::MaxReserved(heap),
            std::ptr::null_mut::<PageAllocator>(),
        );
        let _test_allocator_scope = rt::guard(test_allocator_scope);
        let mut allocation_info = LinearAllocationArea::new();
        let mut old_space = make_unique_OldSpace_0(heap);
        let _old_space = rt::guard(&raw mut old_space);
        rt::local!(allocator, MainAllocator);
        MainAllocator::ctor_LocalHeap_ptr(
            allocator,
            Heap::main_thread_local_heap(heap),
            old_space.get() as *mut SpaceWithLinearArea,
            MainAllocator::kOldGeneration,
            &raw mut allocation_info,
        );
        let _allocator = rt::guard(allocator);
        let obj_size = kMaxRegularHeapObjectSize;
        let mut successful_allocations: usize = 0;
        loop {
            let allocation = MainAllocator::AllocateRaw(
                allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(obj_size as u32),
                kTaggedAligned,
                allocation_origin::kRuntime,
                AllocationHint::new(),
            );
            if allocation.IsFailure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = Tagged_Object::new_TaggedImpl_1_usize(allocation.ToObjectChecked().base);
            let ho = Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
            rt::check!(
                PagedSpaceBase::Contains(
                    old_space.op_arrow() as *const PagedSpaceBase,
                    Tagged_Object::new_TaggedImpl_1_usize(ho.base)
                ),
                V8_Fatal,
                c"old_space->Contains(ho)"
            );
        }
        let _cmp = CmpLTImpl_i32_usize(0, successful_allocations);
        rt::check!(_cmp, V8_Fatal, c"0 < successful_allocations");
    }
}

pub static SpacesTestWithSmallHeap_OldSpace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTestWithSmallHeap_OldSpace_Test_test_info_() {
    *SpacesTestWithSmallHeap_OldSpace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ce2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTestWithSmallHeap".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OldSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            GetTypeId_eeaa(),
            SuiteApiResolver::<WithHeapInternals_c91d>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver::<WithHeapInternals_c91d>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                872,
            ),
            unique_ptr_2ce2::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SpacesTestWithSmallHeap_OldSpace_Test>>(TestFactoryImpl::<
                        SpacesTestWithSmallHeap_OldSpace_Test,
                    >::internal_new_bf4a8(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTestWithSmallHeap_OldSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithHeapInternals_c91d::internal_dtor_65b96(this as *mut WithHeapInternals_c91d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWithSmallHeap_OldLargeObjectSpace_Test {
    pub base: WithHeapInternals_c91d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWithSmallHeap_OldLargeObjectSpace_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTestWithSmallHeap_OldLargeObjectSpace_Test),
    pub delete: unsafe fn(*mut SpacesTestWithSmallHeap_OldLargeObjectSpace_Test),
    pub SetUp: unsafe fn(*mut SpacesTestWithSmallHeap_OldLargeObjectSpace_Test),
    pub TearDown: unsafe fn(*mut SpacesTestWithSmallHeap_OldLargeObjectSpace_Test),
    pub TestBody: unsafe fn(*mut SpacesTestWithSmallHeap_OldLargeObjectSpace_Test),
    pub Setup:
        unsafe fn(*mut SpacesTestWithSmallHeap_OldLargeObjectSpace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTestWithSmallHeap_OldLargeObjectSpace_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTestWithSmallHeap_OldLargeObjectSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestWithSmallHeap_OldLargeObjectSpace_Test_vtable {
        destroy: SpacesTestWithSmallHeap_OldLargeObjectSpace_Test::dtor,
        delete: |p0| unsafe {
            SpacesTestWithSmallHeap_OldLargeObjectSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTestWithSmallHeap_OldLargeObjectSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTestWithSmallHeap_OldLargeObjectSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithHeapInternals_c91d::internal_ctor_beb99(this as *mut WithHeapInternals_c91d);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTestWithSmallHeap_OldLargeObjectSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_42f9>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_42f9>,
        );
        let heap = Isolate::heap(isolate);
        let mut lo = make_unique_OldLargeObjectSpace_0(heap);
        let _lo = rt::guard(&raw mut lo);
        // Handles must not outlive the detached space they point into.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let lo_size = NormalPage::kPageSize;
        let map = <internal_Tagged_c3d49<Map>>::internal_new_T_768_ad19d::<Map>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_double_array_map(),
        );
        let mut successful_allocations: usize = 0;
        loop {
            let allocation = OldLargeObjectSpace::AllocateRaw(
                lo.op_arrow(),
                Heap::main_thread_local_heap(heap),
                lo_size,
                AllocationHint::new(),
            );
            if allocation.IsFailure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = Tagged_Object::new_TaggedImpl_1_usize(allocation.ToObjectChecked().base);
            rt::check!(IsHeapObject(obj), V8_Fatal, c"IsHeapObject(obj)");
            let ho = Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
            rt::check!(
                LargeObjectSpace::Contains(lo.op_arrow() as *const LargeObjectSpace, ho),
                V8_Fatal,
                c"lo->Contains(ho)"
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, MainAllocator::GetFillToAlign(ho.address(), kTaggedAligned));
            rt::check!(_cmp, V8_Fatal, c"0 == MainAllocator::GetFillToAlign(ho.address(), kTaggedAligned)");
            // All large objects have the same alignment because they start at the
            // same offset within a page. Fixed double arrays have the most strict
            // alignment requirements.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                MainAllocator::GetFillToAlign(
                    ho.address(),
                    HeapObject::RequiredAlignment_AllocationSpace(
                        BaseSpace::identity(lo.op_arrow() as *const BaseSpace),
                        map,
                    ),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == MainAllocator::GetFillToAlign( ho.address(), HeapObject::RequiredAlignment(lo->identity(), map))");
            DirectHandle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(ho, isolate);
        }
        let _cmp = CmpLTImpl_i32_usize(0, successful_allocations);
        rt::check!(_cmp, V8_Fatal, c"0 < successful_allocations");
        rt::check!(!LargeObjectSpace::IsEmpty(lo.op_arrow() as *const LargeObjectSpace), V8_Fatal, c"!lo->IsEmpty()");
        rt::check!(
            OldLargeObjectSpace::AllocateRaw(
                lo.op_arrow(),
                Heap::main_thread_local_heap(heap),
                lo_size,
                AllocationHint::new()
            )
            .IsFailure(),
            V8_Fatal,
            c"lo->AllocateRaw(heap->main_thread_local_heap(), lo_size, AllocationHint()) .IsFailure()"
        );
    }
}

pub static SpacesTestWithSmallHeap_OldLargeObjectSpace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTestWithSmallHeap_OldLargeObjectSpace_Test_test_info_() {
    *SpacesTestWithSmallHeap_OldLargeObjectSpace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_356b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTestWithSmallHeap".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OldLargeObjectSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    898,
                );
                t_2.live()
            },
            GetTypeId_eeaa(),
            SuiteApiResolver::<WithHeapInternals_c91d>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                898,
            ),
            SuiteApiResolver::<WithHeapInternals_c91d>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                898,
            ),
            unique_ptr_356b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTestWithSmallHeap_OldLargeObjectSpace_Test>>(
                    TestFactoryImpl::<SpacesTestWithSmallHeap_OldLargeObjectSpace_Test>::internal_new_ee410(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTestWithSmallHeap_OldLargeObjectSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithHeapInternals_c91d::internal_dtor_65b96(this as *mut WithHeapInternals_c91d);
    }
}

/// The test verifies that committed size of a space is less then some threshold.
/// Debug builds pull in all sorts of additional instrumentation that increases
/// heap sizes. E.g. CSA_DCHECK creates on-heap strings for error messages. These
/// messages are also not stable if files are moved and modified during the build
/// process (jumbo builds).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_SizeOfInitialHeap_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_SizeOfInitialHeap_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_SizeOfInitialHeap_Test),
    pub delete: unsafe fn(*mut SpacesTest_SizeOfInitialHeap_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_SizeOfInitialHeap_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_SizeOfInitialHeap_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_SizeOfInitialHeap_Test),
    pub Setup: unsafe fn(*mut SpacesTest_SizeOfInitialHeap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_SizeOfInitialHeap_Test_VTABLE: rt::Const<
    (rt::VTable<SpacesTest_SizeOfInitialHeap_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_SizeOfInitialHeap_Test_vtable {
        destroy: SpacesTest_SizeOfInitialHeap_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_SizeOfInitialHeap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_SizeOfInitialHeap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_SizeOfInitialHeap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_SizeOfInitialHeap_Test_VTABLE.0.0.slots as *const rt::Table;
        // The test verifies that committed size of a space is less then some threshold.
        // Debug builds pull in all sorts of additional instrumentation that increases
        // heap sizes. E.g. CSA_DCHECK creates on-heap strings for error messages. These
        // messages are also not stable if files are moved and modified during the build
        // process (jumbo builds).
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        // Bootstrapping without a snapshot causes more allocations.
        if !Isolate::snapshot_available(isolate) {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Skip this test on the custom snapshot builder.
        if !Value::IsUndefined(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                context,
                Local::<Value>::new_T_373::<String_>(WithIsolateScopeMixin::<
                    WithIsolateMixin_WithCppHeap_TestWithPlatform,
                >::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    c"assertEquals".as_ptr(),
                )),
            ),
        ))) {
            return;
        }
        // Initial size of LO_SPACE
        let this_1 = Heap::lo_space(Isolate::heap(isolate)) as *const LargeObjectSpace;
        let initial_lo_space: usize = LargeObjectSpace::Size(this_1);
        let kMaxInitialSizePerSpace = (2 * MB) as usize;
        // Freshly initialized VM gets by with the snapshot size (which is below
        // kMaxInitialSizePerSpace per space).
        let heap = Isolate::heap(isolate);
        let mut i = FIRST_GROWABLE_PAGED_SPACE as i32;
        while i <= LAST_GROWABLE_PAGED_SPACE as i32 {
            'next: {
                if Heap::paged_space(heap, i).is_null() {
                    break 'next;
                }
                // Debug code can be very large, so skip CODE_SPACE if we are generating it.
                if i == CODE_SPACE as i32 && FlagValues::debug_code.to_bool() {
                    break 'next;
                }
                // Check that the initial heap is also below the limit.
                let this_2 = Heap::paged_space(heap, i) as *const BaseSpace;
                let _cmp = CmpLEImpl_usize_usize(BaseSpace::CommittedMemory(this_2), kMaxInitialSizePerSpace);
                rt::check!(_cmp, V8_Fatal, c"heap->paged_space(i)->CommittedMemory() <= kMaxInitialSizePerSpace");
            }
            i = i.wrapping_add(1);
        }
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::RunJS::<
            crate::src::objects::objects::Object,
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>,
            c"/*empty*/".as_ptr(),
        );
        // No large objects required to perform the above steps.
        let this_3 = Heap::lo_space(Isolate::heap(isolate)) as *const LargeObjectSpace;
        let _cmp = CmpEQImpl_usize_usize(initial_lo_space, LargeObjectSpace::Size(this_3));
        rt::check!(_cmp, V8_Fatal, c"initial_lo_space == static_cast<size_t>(isolate->heap()->lo_space()->Size())");
    }
}

pub static SpacesTest_SizeOfInitialHeap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_SizeOfInitialHeap_Test_test_info_() {
    *SpacesTest_SizeOfInitialHeap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a92a_5a92a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SizeOfInitialHeap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    942,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                942,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                942,
            ),
            __Cr_unique_ptr_a92a_5a92a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_SizeOfInitialHeap_Test>>(TestFactoryImpl::<
                    SpacesTest_SizeOfInitialHeap_Test,
                >::internal_new_79988(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_SizeOfInitialHeap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_Regress777177_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_Regress777177_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_Regress777177_Test),
    pub delete: unsafe fn(*mut SpacesTest_Regress777177_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_Regress777177_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_Regress777177_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_Regress777177_Test),
    pub Setup: unsafe fn(*mut SpacesTest_Regress777177_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_Regress777177_Test_VTABLE: rt::Const<(rt::VTable<SpacesTest_Regress777177_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTest_Regress777177_Test_vtable {
            destroy: SpacesTest_Regress777177_Test::dtor,
            delete: |p0| unsafe {
                SpacesTest_Regress777177_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpacesTest_Regress777177_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SpacesTest_Regress777177_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_Regress777177_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(save_flags, SaveFlags);
        SaveFlags::ctor(save_flags);
        let _save_flags = rt::guard(save_flags);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false); // For SimulateFullSpace.
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(
            context_scope,
            Context::New(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            ),
        );
        let _context_scope = rt::guard(context_scope);
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        ));
        let old_space = Heap::old_space(heap);
        let old_space_allocator = HeapAllocator::old_space_allocator(Heap::allocator(heap));
        let mut observer = Observer::new(128);
        MainAllocator::FreeLinearAllocationArea(old_space_allocator);
        MainAllocator::AddAllocationObserver(old_space_allocator, &raw mut observer as *mut AllocationObserver);
        let area_size = PagedSpaceBase::AreaSize(old_space as *const PagedSpaceBase);
        let max_object_size = kMaxRegularHeapObjectSize;
        let filler_size = area_size.wrapping_sub(max_object_size);
        {
            // Ensure a new linear allocation area on a fresh page.
            let _always_allocate = rt::scoped(AlwaysAllocateScopeForTesting::new(heap));
            TestWithHeapInternals::SimulateFullSpace(old_space as *mut PagedSpace);
            let result = MainAllocator::AllocateRaw(
                old_space_allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(filler_size as u32),
                kTaggedAligned,
                allocation_origin::kRuntime,
                AllocationHint::new(),
            );
            let obj = result.ToObjectChecked();
            Heap::CreateFillerObjectAt(
                heap,
                obj.address(),
                filler_size,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
        }
        // Allocate all bytes of the linear allocation area. This moves top_ and
        // top_on_previous_step_ to the next page.
        let result = MainAllocator::AllocateRaw(
            old_space_allocator,
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(max_object_size as u32),
            kTaggedAligned,
            allocation_origin::kRuntime,
            AllocationHint::new(),
        );
        let obj = result.ToObjectChecked();
        // Simulate allocation folding moving the top pointer back.
        MainAllocator::ResetLab(
            old_space_allocator,
            obj.address(),
            MainAllocator::limit(HeapAllocator::old_space_allocator(Heap::allocator(heap))),
            MainAllocator::limit(HeapAllocator::old_space_allocator(Heap::allocator(heap))),
        );
        // This triggers assert in crbug.com/777177.
        let result = MainAllocator::AllocateRaw(
            old_space_allocator,
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(filler_size as u32),
            kTaggedAligned,
            allocation_origin::kRuntime,
            AllocationHint::new(),
        );
        let obj = result.ToObjectChecked();
        Heap::CreateFillerObjectAt(
            heap,
            obj.address(),
            filler_size,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        MainAllocator::RemoveAllocationObserver(old_space_allocator, &raw mut observer as *mut AllocationObserver);
    }
}

pub static SpacesTest_Regress777177_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_Regress777177_Test_test_info_() {
    *SpacesTest_Regress777177_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_abfc_1abfc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress777177".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    991,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                991,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                991,
            ),
            __Cr_unique_ptr_abfc_1abfc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_Regress777177_Test>>(TestFactoryImpl::<
                    SpacesTest_Regress777177_Test,
                >::internal_new_454e1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_Regress777177_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_Regress791582_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_Regress791582_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_Regress791582_Test),
    pub delete: unsafe fn(*mut SpacesTest_Regress791582_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_Regress791582_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_Regress791582_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_Regress791582_Test),
    pub Setup: unsafe fn(*mut SpacesTest_Regress791582_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_Regress791582_Test_VTABLE: rt::Const<(rt::VTable<SpacesTest_Regress791582_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTest_Regress791582_Test_vtable {
            destroy: SpacesTest_Regress791582_Test::dtor,
            delete: |p0| unsafe {
                SpacesTest_Regress791582_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SpacesTest_Regress791582_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SpacesTest_Regress791582_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_Regress791582_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(
            context_scope,
            Context::New(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            ),
        );
        let _context_scope = rt::guard(context_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        let new_space_allocator = HeapAllocator::new_space_allocator(Heap::allocator(heap));
        TestWithHeapInternals::GrowNewSpaceToMaximumCapacity(this as *mut TestWithHeapInternals);
        let until_page_end = Heap::NewSpaceLimit(heap).wrapping_sub(Heap::NewSpaceTop(heap)) as i32;
        if !IsAligned_i32_i32(until_page_end, kTaggedSize) {
            // The test works if the size of allocation area size is a multiple of
            // pointer size. This is usually the case unless some allocation observer
            // is already active (e.g. incremental marking observer).
            return;
        }
        let mut observer = Observer::new(128);
        MainAllocator::FreeLinearAllocationArea(new_space_allocator);
        MainAllocator::AddAllocationObserver(new_space_allocator, &raw mut observer as *mut AllocationObserver);
        let result = MainAllocator::AllocateRaw(
            new_space_allocator,
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(until_page_end as u32),
            kTaggedAligned,
            allocation_origin::kRuntime,
            AllocationHint::new(),
        );
        let obj = result.ToObjectChecked();
        Heap::CreateFillerObjectAt(
            heap,
            obj.address(),
            until_page_end,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        // Simulate allocation folding moving the top pointer back.
        let new_space = IsolateData::new_allocation_info(Isolate::isolate_data(isolate));
        *LinearAllocationArea::top_address(new_space) = obj.address();
        // This triggers assert in crbug.com/791582
        let result = MainAllocator::AllocateRaw(
            new_space_allocator,
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(256),
            kTaggedAligned,
            allocation_origin::kRuntime,
            AllocationHint::new(),
        );
        let obj = result.ToObjectChecked();
        Heap::CreateFillerObjectAt(
            heap,
            obj.address(),
            256,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        MainAllocator::RemoveAllocationObserver(new_space_allocator, &raw mut observer as *mut AllocationObserver);
    }
}

pub static SpacesTest_Regress791582_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_Regress791582_Test_test_info_() {
    *SpacesTest_Regress791582_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c54);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress791582".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1041,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1041,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1041,
            ),
            unique_ptr_9c54::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_Regress791582_Test>>(TestFactoryImpl::<
                    SpacesTest_Regress791582_Test,
                >::internal_new_5b11d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_Regress791582_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_NoMemoryForNewPage_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_NoMemoryForNewPage_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_NoMemoryForNewPage_Test),
    pub delete: unsafe fn(*mut SpacesTest_NoMemoryForNewPage_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_NoMemoryForNewPage_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_NoMemoryForNewPage_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_NoMemoryForNewPage_Test),
    pub Setup: unsafe fn(*mut SpacesTest_NoMemoryForNewPage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_NoMemoryForNewPage_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_NoMemoryForNewPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_NoMemoryForNewPage_Test_vtable {
        destroy: SpacesTest_NoMemoryForNewPage_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_NoMemoryForNewPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_NoMemoryForNewPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_NoMemoryForNewPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_NoMemoryForNewPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        // Memory allocator that will fail to allocate any pages.
        let mut failing_allocator = FailingPageAllocator::new();
        rt::local!(test_allocator_scope, TestMemoryAllocatorScope);
        TestMemoryAllocatorScope::ctor(
            test_allocator_scope,
            isolate,
            0,
            &raw mut failing_allocator as *mut PageAllocator,
        );
        let _test_allocator_scope = rt::guard(test_allocator_scope);
        let memory_allocator = TestMemoryAllocatorScope::allocator(test_allocator_scope);
        rt::local!(faked_space, OldSpace);
        OldSpace::ctor(faked_space, heap);
        let _faked_space = rt::guard(faked_space);
        let page = MemoryAllocator::AllocatePage(
            memory_allocator,
            memory_allocator_allocation_mode::kRegular,
            faked_space as *mut Space,
            NOT_EXECUTABLE,
        );
        rt::check!(page.is_null(), V8_Fatal, c"(page) == nullptr");
    }
}

pub static SpacesTest_NoMemoryForNewPage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_NoMemoryForNewPage_Test_test_info_() {
    *SpacesTest_NoMemoryForNewPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07f1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoMemoryForNewPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1086,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1086,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1086,
            ),
            unique_ptr_07f1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_NoMemoryForNewPage_Test>>(TestFactoryImpl::<
                    SpacesTest_NoMemoryForNewPage_Test,
                >::internal_new_edbde(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_NoMemoryForNewPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_ReadOnlySpaceMetrics_OnePage_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_ReadOnlySpaceMetrics_OnePage_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_OnePage_Test),
    pub delete: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_OnePage_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_OnePage_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_OnePage_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_OnePage_Test),
    pub Setup: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_OnePage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_ReadOnlySpaceMetrics_OnePage_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_ReadOnlySpaceMetrics_OnePage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_ReadOnlySpaceMetrics_OnePage_Test_vtable {
        destroy: SpacesTest_ReadOnlySpaceMetrics_OnePage_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_ReadOnlySpaceMetrics_OnePage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_ReadOnlySpaceMetrics_OnePage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_ReadOnlySpaceMetrics_OnePage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_ReadOnlySpaceMetrics_OnePage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Create a read-only space and allocate some memory, shrink the pages and
        // check the allocated object size is as expected.

        rt::local!(scope, ReadOnlySpaceScope);
        ReadOnlySpaceScope::ctor(scope, TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let _scope = rt::guard(scope);
        let faked_space = ReadOnlySpaceScope::space(scope);
        // Initially no memory.
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::Size(faked_space), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->Size() == 0");
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::Capacity(faked_space), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->Capacity() == 0");
        let _cmp = CmpEQImpl_usize_i32(BaseSpace::CommittedMemory(faked_space as *const BaseSpace), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedMemory() == 0");
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::CommittedPhysicalMemory(faked_space), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedPhysicalMemory() == 0");
        ReadOnlySpace::AllocateRaw(faked_space, 16, kTaggedAligned);
        ReadOnlySpace::ShrinkPages(faked_space);
        ReadOnlySpace::Seal(faked_space, read_only_space_seal_mode::kDoNotDetachFromHeap);
        // Allocated objects size.
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::Size(faked_space), 16);
        rt::check!(_cmp, V8_Fatal, c"faked_space->Size() == 16");
        let committed_memory = RoundUp_usize(
            MemoryChunkLayout::ObjectStartOffsetInDataPage().wrapping_add(ReadOnlySpace::Size(faked_space)),
            MemoryAllocator::GetCommitPageSize(),
        );
        // Amount of OS allocated memory.
        let _cmp = CmpEQImpl_usize_usize(BaseSpace::CommittedMemory(faked_space as *const BaseSpace), committed_memory);
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedMemory() == committed_memory");
        let _cmp = CmpEQImpl_usize_usize(ReadOnlySpace::CommittedPhysicalMemory(faked_space), committed_memory);
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedPhysicalMemory() == committed_memory");
        // Capacity will be one OS page minus the page header.
        let _cmp = CmpEQImpl_usize_usize(
            ReadOnlySpace::Capacity(faked_space),
            committed_memory.wrapping_sub(MemoryChunkLayout::ObjectStartOffsetInDataPage()),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"faked_space->Capacity() == committed_memory - MemoryChunkLayout::ObjectStartOffsetInDataPage()"
        );
    }
}

pub static SpacesTest_ReadOnlySpaceMetrics_OnePage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_ReadOnlySpaceMetrics_OnePage_Test_test_info_() {
    *SpacesTest_ReadOnlySpaceMetrics_OnePage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be3c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReadOnlySpaceMetrics_OnePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1101,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1101,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1101,
            ),
            unique_ptr_be3c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_ReadOnlySpaceMetrics_OnePage_Test>>(
                    TestFactoryImpl::<SpacesTest_ReadOnlySpaceMetrics_OnePage_Test>::internal_new_2eb3f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_ReadOnlySpaceMetrics_OnePage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test),
    pub delete: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test),
    pub Setup: unsafe fn(
        *mut SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test_vtable {
        destroy: SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Create a read-only space and allocate some memory, shrink the pages and
        // check the allocated object size is as expected.

        rt::local!(scope, ReadOnlySpaceScope);
        ReadOnlySpaceScope::ctor(scope, TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let _scope = rt::guard(scope);
        let faked_space = ReadOnlySpaceScope::space(scope);
        // Initially no memory.
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::Size(faked_space), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->Size() == 0");
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::Capacity(faked_space), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->Capacity() == 0");
        let _cmp = CmpEQImpl_usize_i32(BaseSpace::CommittedMemory(faked_space as *const BaseSpace), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedMemory() == 0");
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::CommittedPhysicalMemory(faked_space), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedPhysicalMemory() == 0");
        // Allocate an object just under an OS page in size.
        let object_size = (MemoryAllocator::GetCommitPageSize() as i32).wrapping_sub(kApiTaggedSize);
        let kExpectedAlignment = kDoubleSize;
        let mut object = ReadOnlySpace::AllocateRaw(faked_space, object_size, kDoubleAligned).ToObjectChecked();
        let _cmp = CmpEQImpl_usize_i32(object.address() % kExpectedAlignment as usize, 0);
        rt::check!(_cmp, V8_Fatal, c"object.address() % kExpectedAlignment == 0");
        object = ReadOnlySpace::AllocateRaw(faked_space, object_size, kDoubleAligned).ToObjectChecked();
        let _cmp = CmpEQImpl_usize_i32(object.address() % kExpectedAlignment as usize, 0);
        rt::check!(_cmp, V8_Fatal, c"object.address() % kExpectedAlignment == 0");
        // Calculate size of allocations based on area_start.
        let area_start =
            ReadOnlyPage::GetAreaStart(*vector_ReadOnlyPage_ptr::back_const(ReadOnlySpace::pages(faked_space)));
        let mut top = RoundUp_usize(area_start, kExpectedAlignment as isize).wrapping_add(object_size as usize);
        top = RoundUp_usize(top, kExpectedAlignment as isize).wrapping_add(object_size as usize);
        let expected_size = top.wrapping_sub(area_start);
        ReadOnlySpace::ShrinkPages(faked_space);
        ReadOnlySpace::Seal(faked_space, read_only_space_seal_mode::kDoNotDetachFromHeap);
        // Allocated objects size may will contain 4 bytes of padding on 32-bit or
        // with pointer compression.
        let _cmp = CmpEQImpl_usize_usize(ReadOnlySpace::Size(faked_space), expected_size);
        rt::check!(_cmp, V8_Fatal, c"faked_space->Size() == expected_size");
        let committed_memory = RoundUp_usize(
            MemoryChunkLayout::ObjectStartOffsetInDataPage().wrapping_add(ReadOnlySpace::Size(faked_space)),
            MemoryAllocator::GetCommitPageSize(),
        );
        let _cmp = CmpEQImpl_usize_usize(BaseSpace::CommittedMemory(faked_space as *const BaseSpace), committed_memory);
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedMemory() == committed_memory");
        let _cmp = CmpEQImpl_usize_usize(ReadOnlySpace::CommittedPhysicalMemory(faked_space), committed_memory);
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedPhysicalMemory() == committed_memory");
        // Capacity will be 3 OS pages minus the page header.
        let _cmp = CmpEQImpl_usize_usize(
            ReadOnlySpace::Capacity(faked_space),
            committed_memory.wrapping_sub(MemoryChunkLayout::ObjectStartOffsetInDataPage()),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"faked_space->Capacity() == committed_memory - MemoryChunkLayout::ObjectStartOffsetInDataPage()"
        );
    }
}

pub static SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test_test_info_() {
    *SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a48);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReadOnlySpaceMetrics_AlignedAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1135,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1135,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1135,
            ),
            unique_ptr_0a48::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test>>(
                    TestFactoryImpl::<SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test>::internal_new_be753(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_ReadOnlySpaceMetrics_AlignedAllocations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test),
    pub delete: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test),
    pub Setup: unsafe fn(*mut SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test_vtable {
        destroy: SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Create a read-only space and allocate some memory, shrink the pages and
        // check the allocated object size is as expected.

        rt::local!(scope, ReadOnlySpaceScope);
        ReadOnlySpaceScope::ctor(scope, TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let _scope = rt::guard(scope);
        let faked_space = ReadOnlySpaceScope::space(scope);
        // Initially no memory.
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::Size(faked_space), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->Size() == 0");
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::Capacity(faked_space), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->Capacity() == 0");
        let _cmp = CmpEQImpl_usize_i32(BaseSpace::CommittedMemory(faked_space as *const BaseSpace), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedMemory() == 0");
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::CommittedPhysicalMemory(faked_space), 0);
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedPhysicalMemory() == 0");
        // Allocate an object that's too big to have more than one on a page.

        let object_size = RoundUp_i32(
            (MemoryChunkLayout::AllocatableMemoryInMemoryChunk(RO_SPACE) / 2).wrapping_add(16) as i32,
            kTaggedSize as isize,
        );
        let _cmp = CmpGTImpl_i32_usize(
            object_size.wrapping_mul(2),
            MemoryChunkLayout::AllocatableMemoryInMemoryChunk(RO_SPACE),
        );
        rt::check!(_cmp, V8_Fatal, c"object_size * 2 > MemoryChunkLayout::AllocatableMemoryInMemoryChunk(RO_SPACE)");
        ReadOnlySpace::AllocateRaw(faked_space, object_size, kTaggedAligned);
        // Then allocate another so it expands the space to two pages.
        ReadOnlySpace::AllocateRaw(faked_space, object_size, kTaggedAligned);
        ReadOnlySpace::ShrinkPages(faked_space);
        ReadOnlySpace::Seal(faked_space, read_only_space_seal_mode::kDoNotDetachFromHeap);
        // Allocated objects size.
        let _cmp = CmpEQImpl_usize_i32(ReadOnlySpace::Size(faked_space), object_size.wrapping_mul(2));
        rt::check!(_cmp, V8_Fatal, c"faked_space->Size() == object_size * 2");
        // Amount of OS allocated memory.
        let committed_memory_per_page = RoundUp_usize(
            MemoryChunkLayout::ObjectStartOffsetInDataPage().wrapping_add(object_size as usize),
            MemoryAllocator::GetCommitPageSize(),
        );
        let _cmp = CmpEQImpl_usize_usize(
            BaseSpace::CommittedMemory(faked_space as *const BaseSpace),
            2usize.wrapping_mul(committed_memory_per_page),
        );
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedMemory() == 2 * committed_memory_per_page");
        let _cmp = CmpEQImpl_usize_usize(
            ReadOnlySpace::CommittedPhysicalMemory(faked_space),
            2usize.wrapping_mul(committed_memory_per_page),
        );
        rt::check!(_cmp, V8_Fatal, c"faked_space->CommittedPhysicalMemory() == 2 * committed_memory_per_page");
        // Capacity will be the space up to the amount of committed memory minus the
        // page headers.
        let capacity_per_page = RoundUp_usize(
            MemoryChunkLayout::ObjectStartOffsetInDataPage().wrapping_add(object_size as usize),
            MemoryAllocator::GetCommitPageSize(),
        )
        .wrapping_sub(MemoryChunkLayout::ObjectStartOffsetInDataPage());
        let _cmp = CmpEQImpl_usize_usize(ReadOnlySpace::Capacity(faked_space), 2usize.wrapping_mul(capacity_per_page));
        rt::check!(_cmp, V8_Fatal, c"faked_space->Capacity() == 2 * capacity_per_page");
    }
}

pub static SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test_test_info_() {
    *SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba53);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReadOnlySpaceMetrics_TwoPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1186,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1186,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1186,
            ),
            unique_ptr_ba53::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test>>(
                    TestFactoryImpl::<SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test>::internal_new_b9418(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_ReadOnlySpaceMetrics_TwoPages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test_vtable {
    pub destroy: unsafe fn(*mut SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test),
    pub delete: unsafe fn(*mut SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test),
    pub SetUp: unsafe fn(*mut SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test),
    pub TearDown: unsafe fn(*mut SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test),
    pub TestBody: unsafe fn(*mut SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test),
    pub Setup: unsafe fn(
        *mut SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test_VTABLE: rt::Const<(
    rt::VTable<SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test_vtable {
        destroy: SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test::dtor,
        delete: |p0| unsafe {
            SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // --stress-concurrent-allocation is re-checked by the heap's allocation
        // observer on every step, so disabling it on the already created isolate is
        // sufficient for SimulateFullSpace.
        rt::local!(scope_stress_concurrent_allocation0, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            scope_stress_concurrent_allocation0,
            &raw mut (*v8_flags.p()).stress_concurrent_allocation,
            false,
        );
        let _scope_stress_concurrent_allocation0 = rt::guard(scope_stress_concurrent_allocation0);
        TestWithHeapInternals::SimulateFullSpace(Heap::old_space(TestWithHeapInternals::heap(
            this as *const TestWithHeapInternals,
        )) as *mut PagedSpace);
        TestWithHeapInternals::InvokeMemoryReducingMajorGCs(this as *mut TestWithHeapInternals);
        // The pooled chunk count is IsolateGroup-wide, so this relies on the fixture
        // isolate being the only isolate in the group.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"heap()->memory_allocator()->GetPooledChunksCount()".as_ptr(),
                &0,
                &MemoryAllocator::GetPooledChunksCount(Heap::memory_allocator(TestWithHeapInternals::heap(
                    this as *const TestWithHeapInternals,
                ))),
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
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        1623,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test_test_info_() {
    *SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_683c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EagerDiscardingInCollectAllAvailableGarbage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1614,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1614,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                1614,
            ),
            unique_ptr_683c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test>,
                >(TestFactoryImpl::<
                    SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test,
                >::internal_new_f8a89());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTest_EagerDiscardingInCollectAllAvailableGarbage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}
