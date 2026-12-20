// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/concurrent-allocation-unittest.cc

use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::IsolateScope;
use crate::lib::atomic::{AtomicBaseI32, AtomicBaseTrue, AtomicI32, MEMORY_ORDER_SEQ_CST};
use crate::lib::memory::{
    UniquePtrConcurrentAllocationThread,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest, UniquePtrConcurrentBlackAllocationThread,
    UniquePtrConcurrentRecordRelocSlotThread, UniquePtrConcurrentWriteBarrierThread,
    UniquePtrLargeObjectConcurrentAllocationThread, UniquePtrPersistentHandles, allocator, make_unique,
    make_unique_heap_i32,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorConcurrentAllocationThread, VectorElementOfImplCorpusTypeAllocator,
    VectorLargeObjectConcurrentAllocationThread,
};
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::assembler::{AssemblerBase, external_assembler_buffer};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::reloc_info::{
    ICacheFlushMode, RelocInfo, RelocIteratorBase, WritableRelocInfo, WritableRelocIterator,
};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableJitAllocation};
use crate::src::common::globals::{
    AccessMode, AllocationAlignment, AllocationHint, AllocationType, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE, ThreadKind, requested_gc_kind,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagList, FlagValue, FlagValues, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory::{CodeBuilder, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::lib::memory::{
    make_unique_0_concurrent_black_allocation_thread, make_unique_0_concurrent_record_reloc_slot_thread,
    make_unique_0_concurrent_write_barrier_thread,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_concurrent_allocation_uninitialized_test;
use crate::test_::unittests::heap::heap_utils::{
    ManualEvacuationCandidatesSelectionScope, ManualGCScope, abandon_currently_free_memory, force_evacuation_candidate,
    invoke_major_gc,
};
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper, WithDefaultPlatformMixinVtable};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct ConcurrentAllocationUninitializedTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
    pub save_flags: SaveFlags,
}

impl ConcurrentAllocationUninitializedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::construct(&raw mut (*this).save_flags);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::destroy(&raw mut (*this).save_flags);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTest),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTest),
    pub set_up: unsafe fn(*mut ConcurrentAllocationUninitializedTest),
    pub tear_down: unsafe fn(*mut ConcurrentAllocationUninitializedTest),
    pub test_body: unsafe fn(*mut ConcurrentAllocationUninitializedTest),
    pub setup: unsafe fn(*mut ConcurrentAllocationUninitializedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTestVtable {
        destroy: ConcurrentAllocationUninitializedTest::destroy,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_fixed_array(heap: *mut Heap, start: usize, size: u32) {
    let object = HeapObject::from_address(start);
    HeapObject::set_map_after_allocation::<Isolate>(
        object.arrow(),
        Heap::isolate(heap),
        <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).fixed_array_map()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    let array = cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(object);
    let length = size.wrapping_sub(FixedArray::offset_of_data_start_fixed_array() as u32) / TAGGED_SIZE as u32;
    FixedArrayBase::set_length(array.arrow() as *mut FixedArrayBase, length);
    memset_tagged_slot_base::<CompressedObjectSlot>(
        <TaggedArrayBase<FixedArray, Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
            array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
        )
        .base,
        TaggedMaybeObject::from_tagged_read_only::<Undefined>(ReadOnlyRoots::from_heap(heap).undefined_value()),
        length as usize,
    );
}

pub const NUM_ITERATIONS: u32 = 2000;

pub const WHITE_ITERATIONS: u32 = 1000;

pub const SMALL_OBJECT_SIZE: u32 = (10 * TAGGED_SIZE) as u32;

pub const MEDIUM_OBJECT_SIZE: u32 = (8 * KB) as u32;

pub unsafe fn allocate_some_objects(local_heap: *mut LocalHeap) {
    for i in 0..NUM_ITERATIONS {
        let mut result = LocalHeap::allocate_raw(
            local_heap,
            SMALL_OBJECT_SIZE as i32,
            AllocationType::Old,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        if !result.is_failure() {
            create_fixed_array(LocalHeap::heap(local_heap), result.to_address(), SMALL_OBJECT_SIZE);
        }
        result = LocalHeap::allocate_raw(
            local_heap,
            MEDIUM_OBJECT_SIZE as i32,
            AllocationType::Old,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        if !result.is_failure() {
            create_fixed_array(LocalHeap::heap(local_heap), result.to_address(), MEDIUM_OBJECT_SIZE);
        }
        if i % 10 == 0 {
            LocalHeap::safepoint(local_heap);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub pending: *mut AtomicI32,
}

impl ConcurrentAllocationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, pending: *mut AtomicI32) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const CONCURRENT_ALLOCATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).pending = pending;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        allocate_some_objects(local_heap);
        if !(*this).pending.is_null() {
            AtomicBaseTrue::<i32>::fetch_sub((*this).pending as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_SEQ_CST);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationThread),
    pub delete: unsafe fn(*mut ConcurrentAllocationThread),
    pub run: unsafe fn(*mut ConcurrentAllocationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentAllocationThread),
    pub dispatch: unsafe fn(*mut ConcurrentAllocationThread),
}

pub static CONCURRENT_ALLOCATION_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentAllocationThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentAllocationThreadVtable {
            destroy: ConcurrentAllocationThread::destroy,
            delete: |p0| unsafe {
                ConcurrentAllocationThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentAllocationThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, heap: *mut Heap, pending: *mut AtomicI32);
}

impl Construct for ConcurrentAllocationThread {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap, pending: *mut AtomicI32) {
        ConcurrentAllocationThread::construct(this, heap, pending)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectConcurrentAllocationThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub pending: *mut AtomicI32,
}

impl LargeObjectConcurrentAllocationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, pending: *mut AtomicI32) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const LARGE_OBJECT_CONCURRENT_ALLOCATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).pending = pending;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        let large_object_size = (MAX_REGULAR_HEAP_OBJECT_SIZE * 2) as usize;
        for _ in 0..NUM_ITERATIONS {
            let result = LocalHeap::allocate_raw(
                local_heap,
                large_object_size as i32,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            if result.is_failure() {
                Heap::trigger_and_wait_for_gc_from_background_thread(
                    (*this).heap,
                    local_heap,
                    requested_gc_kind::MAJOR,
                );
            } else {
                let address = result.to_address();
                create_fixed_array((*this).heap, address, large_object_size as u32);
            }
            LocalHeap::safepoint(local_heap);
        }
        AtomicBaseTrue::<i32>::fetch_sub((*this).pending as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_SEQ_CST);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectConcurrentAllocationThreadVtable {
    pub destroy: unsafe fn(*mut LargeObjectConcurrentAllocationThread),
    pub delete: unsafe fn(*mut LargeObjectConcurrentAllocationThread),
    pub run: unsafe fn(*mut LargeObjectConcurrentAllocationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut LargeObjectConcurrentAllocationThread),
    pub dispatch: unsafe fn(*mut LargeObjectConcurrentAllocationThread),
}

pub static LARGE_OBJECT_CONCURRENT_ALLOCATION_THREAD_VTABLE: rt::Const<(
    rt::VTable<LargeObjectConcurrentAllocationThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LargeObjectConcurrentAllocationThreadVtable {
        destroy: LargeObjectConcurrentAllocationThread::destroy,
        delete: |p0| unsafe {
            LargeObjectConcurrentAllocationThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: LargeObjectConcurrentAllocationThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

impl Construct for LargeObjectConcurrentAllocationThread {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap, pending: *mut AtomicI32) {
        LargeObjectConcurrentAllocationThread::construct(this, heap, pending)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBlackAllocationThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub objects: *mut VectorElementOfImplCorpusTypeAllocator,
    pub sema_white: *mut Semaphore,
    pub sema_marking_started: *mut Semaphore,
}

impl ConcurrentBlackAllocationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        objects: *mut VectorElementOfImplCorpusTypeAllocator,
        sema_white: *mut Semaphore,
        sema_marking_started: *mut Semaphore,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const CONCURRENT_BLACK_ALLOCATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).objects = objects;
        (*this).sema_white = sema_white;
        (*this).sema_marking_started = sema_marking_started;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        for i in 0..NUM_ITERATIONS {
            if i == WHITE_ITERATIONS {
                LocalHeap::execute_while_parked::<ConcurrentBlackAllocationThreadRunClosure>(
                    local_heap,
                    ConcurrentBlackAllocationThreadRunClosure { this_: this },
                );
            }
            let mut address = LocalHeap::allocate_raw_or_fail(
                local_heap,
                SMALL_OBJECT_SIZE as i32,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2((*this).objects, address);
            create_fixed_array((*this).heap, address, SMALL_OBJECT_SIZE);
            address = LocalHeap::allocate_raw_or_fail(
                local_heap,
                MEDIUM_OBJECT_SIZE as i32,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2((*this).objects, address);
            create_fixed_array((*this).heap, address, MEDIUM_OBJECT_SIZE);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBlackAllocationThreadRunClosure {
    pub this_: *mut ConcurrentBlackAllocationThread,
}

impl ConcurrentBlackAllocationThreadRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        Semaphore::signal((*(*this).this_).sema_white);
        Semaphore::wait((*(*this).this_).sema_marking_started);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBlackAllocationThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentBlackAllocationThread),
    pub delete: unsafe fn(*mut ConcurrentBlackAllocationThread),
    pub run: unsafe fn(*mut ConcurrentBlackAllocationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentBlackAllocationThread),
    pub dispatch: unsafe fn(*mut ConcurrentBlackAllocationThread),
}

pub static CONCURRENT_BLACK_ALLOCATION_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentBlackAllocationThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentBlackAllocationThreadVtable {
            destroy: ConcurrentBlackAllocationThread::destroy,
            delete: |p0| unsafe {
                ConcurrentBlackAllocationThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentBlackAllocationThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

impl Call_2 for ConcurrentBlackAllocationThreadRunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ConcurrentBlackAllocationThreadRunClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentWriteBarrierThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub fixed_array: Tagged<FixedArray>,
    pub value: TaggedHeapObject,
}

impl ConcurrentWriteBarrierThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        fixed_array: Tagged<FixedArray>,
        value: TaggedHeapObject,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const CONCURRENT_WRITE_BARRIER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).fixed_array = fixed_array;
        (*this).value = value;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            (*this).fixed_array.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl((*this).value.base),
            DEFAULT_MODE,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentWriteBarrierThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentWriteBarrierThread),
    pub delete: unsafe fn(*mut ConcurrentWriteBarrierThread),
    pub run: unsafe fn(*mut ConcurrentWriteBarrierThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentWriteBarrierThread),
    pub dispatch: unsafe fn(*mut ConcurrentWriteBarrierThread),
}

pub static CONCURRENT_WRITE_BARRIER_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentWriteBarrierThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentWriteBarrierThreadVtable {
            destroy: ConcurrentWriteBarrierThread::destroy,
            delete: |p0| unsafe {
                ConcurrentWriteBarrierThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentWriteBarrierThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentRecordRelocSlotThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub code: Tagged<Code>,
    pub value: TaggedHeapObject,
}

impl ConcurrentRecordRelocSlotThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, code: Tagged<Code>, value: TaggedHeapObject) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const CONCURRENT_RECORD_RELOC_SLOT_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).code = code;
        (*this).value = value;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        let istream = Code::instruction_stream((*this).code.arrow());
        let mode_mask = RelocInfo::embedded_object_mode_mask();
        rt::object!(
            WritableJitAllocation,
            jit_allocation = ThreadIsolation::lookup_jit_allocation(
                HeapObject::address(istream.arrow() as *const HeapObject),
                InstructionStream::size(istream.arrow()) as usize,
                JitAllocationType::InstructionStream,
                true
            )
        );
        {
            rt::local!(
                it = WritableRelocIterator::construct(
                    jit_allocation,
                    istream,
                    Code::constant_pool((*this).code.arrow()),
                    mode_mask
                )
            );
            while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                WritableRelocInfo::set_target_object_instruction_stream(
                    RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                    istream,
                    (*this).value,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
                );
                RelocIteratorBase::<WritableRelocInfo>::next(it as *mut RelocIteratorBase<WritableRelocInfo>);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentRecordRelocSlotThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentRecordRelocSlotThread),
    pub delete: unsafe fn(*mut ConcurrentRecordRelocSlotThread),
    pub run: unsafe fn(*mut ConcurrentRecordRelocSlotThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentRecordRelocSlotThread),
    pub dispatch: unsafe fn(*mut ConcurrentRecordRelocSlotThread),
}

pub static CONCURRENT_RECORD_RELOC_SLOT_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentRecordRelocSlotThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentRecordRelocSlotThreadVtable {
            destroy: ConcurrentRecordRelocSlotThread::destroy,
            delete: |p0| unsafe {
                ConcurrentRecordRelocSlotThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentRecordRelocSlotThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit, false);
        FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).max_old_space_size, 64);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        rt::scoped!(VectorConcurrentAllocationThread, threads = VectorConcurrentAllocationThread::new());
        let threads_2: i32 = 4;
        let mut pending = AtomicI32::from_d(threads_2);
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrConcurrentAllocationThread,
                thread = make_unique_heap_i32::<ConcurrentAllocationThread>(Isolate::heap(i_isolate), &raw mut pending)
            );
            check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
            VectorConcurrentAllocationThread::push_back_move(&raw mut threads, &raw mut thread);
        }
        while AtomicBaseI32::to_i32(&raw const pending.base.base) > 0 {
            pump_message_loop(V8::get_current_platform(), isolate, MessageLoopBehavior::DoNotWait);
        }
        for thread in rt::each(
            VectorConcurrentAllocationThread::begin(&raw mut threads).__i,
            VectorConcurrentAllocationThread::end(&raw mut threads).__i,
        ) {
            Thread::join((*thread).arrow() as *mut Thread);
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ConcurrentAllocationInOldSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            get_type_id_concurrent_allocation_uninitialized_test(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                237,
            ),
            UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest>>(TestFactoryImplVtable::<ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_in_old_space_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::construct(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_OLD_SPACE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::destroy(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest),
    pub set_up: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest),
    pub tear_down: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest),
    pub test_body: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest),
    pub setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_OLD_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTestVtable {
        destroy: ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest::destroy,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).max_old_space_size, 4);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        allocate_some_objects(Isolate::main_thread_local_heap(i_isolate));
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_OLD_SPACE_FROM_MAIN_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_allocation_in_old_space_from_main_thread_test_test_info()
 {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_OLD_SPACE_FROM_MAIN_THREAD_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ConcurrentAllocationInOldSpaceFromMainThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            get_type_id_concurrent_allocation_uninitialized_test(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest>>(TestFactoryImplVtable::<ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_in_old_space_from_main_thread_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::construct(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) = &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_OLD_SPACE_FROM_MAIN_THREAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::destroy(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest),
    pub set_up: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest),
    pub tear_down:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest),
    pub test_body:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest),
    pub setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_OLD_SPACE_FROM_MAIN_THREAD_TEST_VTABLE:
    rt::Const<
        (rt::VTable<ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTestVtable>,),
    > = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTestVtable {
        destroy: ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest::destroy,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // With CSS, it is expected that the GCs triggered by concurrent allocation
        // will reclaim less memory. If this test fails, this limit should probably
        // be further increased.
        FlagValue::<usize>::set(
            &raw mut (*V8_FLAGS.p()).max_old_space_size,
            if (*V8_FLAGS.p()).conservative_stack_scanning.to_bool() { 10i32 } else { 4i32 } as usize,
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        rt::scoped!(VectorConcurrentAllocationThread, threads = VectorConcurrentAllocationThread::new());
        LocalIsolate::execute_main_thread_while_parked::<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(i_isolate),
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure {
                i_isolate,
                threads: &raw mut threads,
            },
        );
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_IS_PARKED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_is_parked_test_test_info()
 {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_IS_PARKED_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ConcurrentAllocationWhileMainThreadIsParked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    280,
                );
                t_2.live()
            },
            get_type_id_concurrent_allocation_uninitialized_test(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                280,
            ),
            UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest>>(TestFactoryImplVtable::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_is_parked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure {
    pub i_isolate: *mut Isolate,
    pub threads: *mut VectorConcurrentAllocationThread,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        for _ in 0..4i32 {
            rt::scoped!(
                UniquePtrConcurrentAllocationThread,
                thread = make_unique_heap_i32::<ConcurrentAllocationThread>(
                    Isolate::heap((*this).i_isolate),
                    std::ptr::null_mut::<AtomicI32>()
                )
            );
            check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
            VectorConcurrentAllocationThread::push_back_move((*this).threads, &raw mut thread);
        }
        for thread in rt::each(
            VectorConcurrentAllocationThread::begin((*this).threads).__i,
            VectorConcurrentAllocationThread::end((*this).threads).__i,
        ) {
            Thread::join((*thread).arrow() as *mut Thread);
        }
    }
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::construct(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) = &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_IS_PARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::destroy(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest),
    pub set_up: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest),
    pub tear_down: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest),
    pub test_body: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest),
    pub setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_IS_PARKED_TEST_VTABLE:
    rt::Const<(rt::VTable<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestVtable {
            destroy: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest::destroy,
            delete: |p0| unsafe {
                ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call_2 for ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest {
    pub unsafe fn test_body(this: *mut Self) {
        // With CSS, it is expected that the GCs triggered by concurrent allocation
        // will reclaim less memory. If this test fails, this limit should probably
        // be further increased.
        FlagValue::<usize>::set(
            &raw mut (*V8_FLAGS.p()).max_old_space_size,
            if (*V8_FLAGS.p()).conservative_stack_scanning.to_bool() { 10i32 } else { 4i32 } as usize,
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).incremental_marking, false);
        FlagList::enforce_flag_implications();
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        rt::scoped!(VectorConcurrentAllocationThread, threads = VectorConcurrentAllocationThread::new());
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrConcurrentAllocationThread,
                thread = make_unique_heap_i32::<ConcurrentAllocationThread>(
                    Isolate::heap(i_isolate),
                    std::ptr::null_mut::<AtomicI32>()
                )
            );
            check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
            VectorConcurrentAllocationThread::push_back_move(&raw mut threads, &raw mut thread);
        }
        for _ in 0..300_000i32 {
            LocalIsolate::execute_main_thread_while_parked::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>(Isolate::main_thread_local_isolate(i_isolate), ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2 { _empty: 0 });
        }
        LocalIsolate::execute_main_thread_while_parked::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>(Isolate::main_thread_local_isolate(i_isolate), ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure { threads: &raw mut threads });
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_PARKS_AND_UNPARKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_parks_and_unparks_test_test_info()
 {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_PARKS_AND_UNPARKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentAllocationUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ConcurrentAllocationWhileMainThreadParksAndUnparks".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 310);
            t_2.live()
        }, get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(), 310), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(), 310), UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest>>(TestFactoryImplVtable::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_parks_and_unparks_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2
{
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure {
    pub threads: *mut VectorConcurrentAllocationThread,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        for thread in rt::each(
            VectorConcurrentAllocationThread::begin((*this).threads).__i,
            VectorConcurrentAllocationThread::end((*this).threads).__i,
        ) {
            Thread::join((*thread).arrow() as *mut Thread);
        }
    }
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::construct(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) = &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_PARKS_AND_UNPARKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::destroy(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestVtable {
    pub destroy:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest),
    pub delete:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest),
    pub set_up:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest),
    pub tear_down:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest),
    pub test_body:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest),
    pub setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_PARKS_AND_UNPARKS_TEST_VTABLE: rt::Const<(rt::VTable<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestVtable { destroy: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest::destroy, delete: |p0| unsafe {
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl Call_2
    for ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure::call(
            this,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // With CSS, it is expected that the GCs triggered by concurrent allocation
        // will reclaim less memory. If this test fails, this limit should probably
        // be further increased.
        FlagValue::<usize>::set(
            &raw mut (*V8_FLAGS.p()).max_old_space_size,
            if (*V8_FLAGS.p()).conservative_stack_scanning.to_bool() { 10i32 } else { 4i32 } as usize,
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).incremental_marking, false);
        FlagList::enforce_flag_implications();
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        rt::scoped!(VectorConcurrentAllocationThread, threads = VectorConcurrentAllocationThread::new());
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrConcurrentAllocationThread,
                thread = make_unique_heap_i32::<ConcurrentAllocationThread>(
                    Isolate::heap(i_isolate),
                    std::ptr::null_mut::<AtomicI32>()
                )
            );
            check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
            VectorConcurrentAllocationThread::push_back_move(&raw mut threads, &raw mut thread);
        }
        // Some of the following Safepoint() invocations are supposed to perform a
        // GC.
        for _ in 0..1_000_000i32 {
            LocalHeap::safepoint(Isolate::main_thread_local_heap(i_isolate));
        }
        LocalIsolate::execute_main_thread_while_parked::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>(Isolate::main_thread_local_isolate(i_isolate), ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure { threads: &raw mut threads });
        LocalHeap::safepoint(Isolate::main_thread_local_heap(i_isolate));
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_RUNS_WITH_SAFEPOINTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_runs_with_safepoints_test_test_info()
 {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_RUNS_WITH_SAFEPOINTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentAllocationUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ConcurrentAllocationWhileMainThreadRunsWithSafepoints".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 347);
            t_2.live()
        }, get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(), 347), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(), 347), UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest>>(TestFactoryImplVtable::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_runs_with_safepoints_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure
{
    pub threads: *mut VectorConcurrentAllocationThread,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        for thread in rt::each(
            VectorConcurrentAllocationThread::begin((*this).threads).__i,
            VectorConcurrentAllocationThread::end((*this).threads).__i,
        ) {
            Thread::join((*thread).arrow() as *mut Thread);
        }
    }
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::construct(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) = &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_RUNS_WITH_SAFEPOINTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::destroy(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestVtable {
    pub destroy:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest),
    pub delete:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest),
    pub set_up:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest),
    pub tear_down:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest),
    pub test_body:
        unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest),
    pub setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_RUNS_WITH_SAFEPOINTS_TEST_VTABLE: rt::Const<(rt::VTable<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestVtable { destroy: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest::destroy, delete: |p0| unsafe {
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl Call_2
    for ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit, false);
        FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).max_old_space_size, 32);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        rt::scoped!(
            VectorLargeObjectConcurrentAllocationThread,
            threads = VectorLargeObjectConcurrentAllocationThread::new()
        );
        let threads_2: i32 = 4;
        let mut pending = AtomicI32::from_d(threads_2);
        for _ in 0..threads_2 {
            rt::scoped!(
                UniquePtrLargeObjectConcurrentAllocationThread,
                thread = make_unique_heap_i32::<LargeObjectConcurrentAllocationThread>(
                    Isolate::heap(i_isolate),
                    &raw mut pending
                )
            );
            check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
            VectorLargeObjectConcurrentAllocationThread::push_back_move(&raw mut threads, &raw mut thread);
        }
        while AtomicBaseI32::to_i32(&raw const pending.base.base) > 0 {
            pump_message_loop(V8::get_current_platform(), isolate, MessageLoopBehavior::DoNotWait);
        }
        for thread in rt::each(
            VectorLargeObjectConcurrentAllocationThread::begin(&raw mut threads).__i,
            VectorLargeObjectConcurrentAllocationThread::end(&raw mut threads).__i,
        ) {
            Thread::join((*thread).arrow() as *mut Thread);
        }
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_LARGE_SPACE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_allocation_in_large_space_test_test_info() {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_LARGE_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ConcurrentAllocationInLargeSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    387,
                );
                t_2.live()
            },
            get_type_id_concurrent_allocation_uninitialized_test(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                387,
            ),
            UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest,
                        >::new_concurrent_allocation_uninitialized_test_concurrent_allocation_in_large_space_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::construct(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_LARGE_SPACE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::destroy(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest),
    pub set_up: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest),
    pub tear_down: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest),
    pub test_body: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest),
    pub setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_LARGE_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTestVtable {
        destroy: ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest::destroy,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

impl ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let heap = Isolate::heap(i_isolate);
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        rt::scoped!(VectorElementOfImplCorpusTypeAllocator, objects = VectorElementOfImplCorpusTypeAllocator::new());
        rt::object!(sema_white = Semaphore::construct(0));
        rt::object!(sema_marking_started = Semaphore::construct(0));
        rt::scoped!(
            UniquePtrConcurrentBlackAllocationThread,
            thread = make_unique_0_concurrent_black_allocation_thread(
                heap,
                &raw mut objects,
                sema_white,
                sema_marking_started
            )
        );
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(sema_white);
        Heap::start_incremental_marking(
            heap,
            <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        Semaphore::signal(sema_marking_started);
        Thread::join(thread.arrow() as *mut Thread);
        for i in 0..NUM_ITERATIONS * 2 {
            let address = *VectorElementOfImplCorpusTypeAllocator::index(&raw mut objects, i as usize);
            let object = HeapObject::from_address(address);
            if FlagValues::BLACK_ALLOCATED_PAGES.to_bool() {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*Heap::marking_state(heap)).base.is_unmarked(object)
                            ),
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
                                    __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                                    __size: 59,
                                    _of: std::marker::PhantomData,
                                },
                                449,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"heap->marking_state()->IsUnmarked(object)".as_ptr(),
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
                if i < WHITE_ITERATIONS * 2 {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(
                                    TrustedHeapLayout::in_black_allocated_page(object)
                                ),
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
                                        __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                                        __size: 59,
                                        _of: std::marker::PhantomData,
                                    },
                                    451,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"TrustedHeapLayout::InBlackAllocatedPage(object)".as_ptr(),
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
                } else {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(
                                    TrustedHeapLayout::in_black_allocated_page(object)
                                ),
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
                                        __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                                        __size: 59,
                                        _of: std::marker::PhantomData,
                                    },
                                    453,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"TrustedHeapLayout::InBlackAllocatedPage(object)".as_ptr(),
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
            } else if i < WHITE_ITERATIONS * 2 {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*Heap::marking_state(heap)).base.is_unmarked(object)
                            ),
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
                                    __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                                    __size: 59,
                                    _of: std::marker::PhantomData,
                                },
                                457,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"heap->marking_state()->IsUnmarked(object)".as_ptr(),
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
            } else {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                (*Heap::marking_state(heap)).base.is_marked(object)
                            ),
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
                                    __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                                    __size: 59,
                                    _of: std::marker::PhantomData,
                                },
                                459,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"heap->marking_state()->IsMarked(object)".as_ptr(),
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
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_BLACK_ALLOCATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_black_allocation_test_test_info() {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_BLACK_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ConcurrentBlackAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    416,
                );
                t_2.live()
            },
            get_type_id_concurrent_allocation_uninitialized_test(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                416,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                416,
            ),
            UniquePtrConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest>>(TestFactoryImplVtable::<ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest>::new_concurrent_allocation_uninitialized_test_concurrent_black_allocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::construct(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_BLACK_ALLOCATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::destroy(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest),
    pub set_up: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest),
    pub tear_down: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest),
    pub test_body: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest),
    pub setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_BLACK_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTestVtable {
        destroy: ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest::destroy,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

impl ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        if !(*V8_FLAGS.p()).concurrent_marking.to_bool() {
            // The test requires concurrent marking barrier.
            return;
        }
        rt::object!(manual_gc_scope = ManualGCScope::construct(std::ptr::null_mut::<Isolate>()));
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let heap = Isolate::heap(i_isolate);
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let fixed_array: Tagged<FixedArray>;
        let value: TaggedHeapObject;
        {
            let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
            let fixed_array_handle = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let value_handle = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_old(
                Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                1.1,
            ));
            fixed_array = fixed_array_handle.deref();
            value = value_handle.deref().base;
        }
        Heap::start_incremental_marking(
            heap,
            <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*Heap::marking_state(heap)).base.is_unmarked(value)),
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
                            __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        493,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsUnmarked(value)".as_ptr(),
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
        // Mark host |fixed_array| to trigger the barrier.
        MarkingStateBase::<MarkingState, { AccessMode::ATOMIC as i32 }>::try_mark_and_account_live_bytes(
            Heap::marking_state(heap) as *mut MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }>,
            fixed_array.base,
        );
        rt::scoped!(
            UniquePtrConcurrentWriteBarrierThread,
            thread = make_unique_0_concurrent_write_barrier_thread(heap, fixed_array, value)
        );
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Thread::join(thread.arrow() as *mut Thread);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*Heap::marking_state(heap)).base.is_marked(value)),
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
                            __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsMarked(value)".as_ptr(),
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
        invoke_major_gc(i_isolate);
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_WRITE_BARRIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_write_barrier_test_test_info() {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_WRITE_BARRIER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ConcurrentWriteBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            get_type_id_concurrent_allocation_uninitialized_test(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                465,
            ),
            UniquePtrConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest>>(TestFactoryImplVtable::<ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest>::new_concurrent_allocation_uninitialized_test_concurrent_write_barrier_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::construct(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_WRITE_BARRIER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::destroy(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest),
    pub set_up: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest),
    pub tear_down: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest),
    pub test_body: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest),
    pub setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_WRITE_BARRIER_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTestVtable {
        destroy: ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest::destroy,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

impl ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        if !(*V8_FLAGS.p()).concurrent_marking.to_bool() {
            // The test requires concurrent marking barrier.
            return;
        }
        rt::object!(manual_gc_scope = ManualGCScope::construct(std::ptr::null_mut::<Isolate>()));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let heap = Isolate::heap(i_isolate);
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let code: Tagged<Code>;
        let value: TaggedHeapObject;
        {
            let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
            rt::local!(buffer, [u8; AssemblerBase::DEFAULT_BUFFER_SIZE as usize]);
            rt::object!(
                masm = MacroAssembler::construct(
                    i_isolate,
                    StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                    external_assembler_buffer(
                        buffer as *mut rt::c_void,
                        size_of::<[u8; AssemblerBase::DEFAULT_BUFFER_SIZE as usize]>() as i32
                    )
                )
            );
            MacroAssembler::push_heap_object(
                masm,
                Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                )),
            );
            let mut desc = CodeDesc::new();
            Assembler::get_code_isolate(masm as *mut Assembler, i_isolate, &raw mut desc);
            let code_handle: DirectHandle<Code> = {
                rt::local!(t = CodeBuilder::construct(i_isolate, &raw const desc, CodeKind::FOR_TESTING));
                DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
            };
            // Globalize the handle for |code| for the incremental marker to mark it.
            GlobalHandles::create_2::<Code>(Isolate::global_handles(i_isolate), code_handle.deref());
            abandon_currently_free_memory(Heap::old_space(heap) as *mut PagedSpace);
            let value_handle = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_old(
                Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                1.1,
            ));
            force_evacuation_candidate(NormalPage::from_heap_object(value_handle.deref().base));
            code = code_handle.deref();
            value = value_handle.deref().base;
        }
        Heap::start_incremental_marking(
            heap,
            <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*Heap::marking_state(heap)).base.is_unmarked(value)),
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
                            __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        556,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsUnmarked(value)".as_ptr(),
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
        // Advance marking to make sure |code| is marked.
        IncrementalMarking::advance_for_testing(Heap::incremental_marking(heap), TimeDelta::max(), usize::MAX);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(heap)).base.is_marked(code.base)
                    ),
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
                            __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        561,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsMarked(code)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool((*Heap::marking_state(heap)).base.is_unmarked(value)),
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
                            __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        562,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsUnmarked(value)".as_ptr(),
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
        rt::scoped!(
            UniquePtrConcurrentRecordRelocSlotThread,
            thread = make_unique_0_concurrent_record_reloc_slot_thread(heap, code, value)
        );
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Thread::join(thread.arrow() as *mut Thread);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*Heap::marking_state(heap)).base.is_marked(value)),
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
                            __data: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        570,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsMarked(value)".as_ptr(),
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
        invoke_major_gc(i_isolate);
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_RECORD_RELOC_SLOT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_record_reloc_slot_test_test_info() {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_RECORD_RELOC_SLOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ConcurrentRecordRelocSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    508,
                );
                t_2.live()
            },
            get_type_id_concurrent_allocation_uninitialized_test(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                508,
            ),
            UniquePtrConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest>>(TestFactoryImplVtable::<ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest>::new_concurrent_allocation_uninitialized_test_concurrent_record_reloc_slot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::construct(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_RECORD_RELOC_SLOT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::destroy(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest),
    pub set_up: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest),
    pub tear_down: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest),
    pub test_body: unsafe fn(*mut ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest),
    pub setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_RECORD_RELOC_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTestVtable {
        destroy: ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest::destroy,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
