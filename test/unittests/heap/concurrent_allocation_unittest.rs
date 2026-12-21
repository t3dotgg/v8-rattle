// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/concurrent-allocation-unittest.cc

use std::ptr;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::IsolateScope;
use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::memory::{
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest,
    UniquePtrConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::{VectorConcurrentAllocationThread, VectorLargeObjectConcurrentAllocationThread, vector};
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::codegen::assembler::{AssemblerBase, external_assembler_buffer};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::reloc_info::{ICacheFlushMode, RelocInfo, WritableRelocIterator};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableJitAllocation};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE, ThreadKind, requested_gc_kind,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, FlagValues, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory::CodeBuilder;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::lib::memory::{
    make_unique_concurrent_allocation_thread, make_unique_concurrent_black_allocation_thread,
    make_unique_concurrent_record_reloc_slot_thread, make_unique_concurrent_write_barrier_thread,
    make_unique_large_object_concurrent_allocation_thread,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_concurrent_allocation_uninitialized_test;
use crate::test_::unittests::heap::heap_utils::{
    ManualEvacuationCandidatesSelectionScope, ManualGCScope, abandon_currently_free_memory, force_evacuation_candidate,
    invoke_major_gc,
};
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest {
    pub base: TestWithPlatform,
    pub save_flags: SaveFlags,
}

rt::derives!(ConcurrentAllocationUninitializedTest, base: TestWithPlatform);

impl ConcurrentAllocationUninitializedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_VTABLE));
        self.save_flags.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_VTABLE));
        self.save_flags.destroy();
        TestWithPlatform::destroy(self);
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
    type_info: ptr::null(),
    slots: ConcurrentAllocationUninitializedTestVtable {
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

pub unsafe fn create_fixed_array(heap: Ptr<Heap>, start: usize, size: u32) {
    let object = HeapObject::from_address(start);
    object.set_map_after_allocation(
        heap.isolate(),
        Tagged::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).fixed_array_map()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    let array = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(object);
    let length = size.wrapping_sub(FixedArray::offset_of_data_start_fixed_array() as u32) / TAGGED_SIZE as u32;
    array.set_length(length);
    memset_tagged_slot_base(
        array.raw_field_of_first_element().base,
        TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).undefined_value()),
        length as usize,
    );
}

pub const NUM_ITERATIONS: u32 = 2000;

pub const WHITE_ITERATIONS: u32 = 1000;

pub const SMALL_OBJECT_SIZE: u32 = (10 * TAGGED_SIZE) as u32;

pub const MEDIUM_OBJECT_SIZE: u32 = (8 * KB) as u32;

pub unsafe fn allocate_some_objects(local_heap: Ptr<LocalHeap>) {
    for i in 0..NUM_ITERATIONS {
        let mut result = local_heap.allocate_raw(
            SMALL_OBJECT_SIZE as i32,
            AllocationType::Old,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        if !result.is_failure() {
            create_fixed_array(local_heap.heap(), result.to_address(), SMALL_OBJECT_SIZE);
        }
        result = local_heap.allocate_raw(
            MEDIUM_OBJECT_SIZE as i32,
            AllocationType::Old,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        if !result.is_failure() {
            create_fixed_array(local_heap.heap(), result.to_address(), MEDIUM_OBJECT_SIZE);
        }
        if i % 10 == 0 {
            local_heap.safepoint();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub pending: Ptr<atomic<i32, __atomic_base<i32>>>,
}

rt::derives!(ConcurrentAllocationThread, base: Thread);

impl ConcurrentAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConcurrentAllocationThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>, pending: Ptr<atomic<i32, __atomic_base<i32>>>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_ALLOCATION_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().pending = pending;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        allocate_some_objects(local_heap);
        if !self.pending.is_null() {
            self.pending.fetch_sub(1, MEMORY_ORDER_SEQ_CST);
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
        type_info: ptr::null(),
        slots: ConcurrentAllocationThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectConcurrentAllocationThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub pending: Ptr<atomic<i32, __atomic_base<i32>>>,
}

rt::derives!(LargeObjectConcurrentAllocationThread, base: Thread);

impl LargeObjectConcurrentAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<LargeObjectConcurrentAllocationThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>, pending: Ptr<atomic<i32, __atomic_base<i32>>>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(LARGE_OBJECT_CONCURRENT_ALLOCATION_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().pending = pending;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        let large_object_size = (MAX_REGULAR_HEAP_OBJECT_SIZE * 2) as usize;
        for _ in 0..NUM_ITERATIONS {
            let result = local_heap.allocate_raw(
                large_object_size as i32,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            if result.is_failure() {
                self.heap.trigger_and_wait_for_gc_from_background_thread(local_heap, requested_gc_kind::MAJOR);
            } else {
                let address = result.to_address();
                create_fixed_array(self.heap, address, large_object_size as u32);
            }
            local_heap.safepoint();
        }
        self.pending.fetch_sub(1, MEMORY_ORDER_SEQ_CST);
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
    type_info: ptr::null(),
    slots: LargeObjectConcurrentAllocationThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBlackAllocationThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub objects: Ptr<vector<usize, allocator<usize>>>,
    pub sema_white: Ptr<Semaphore>,
    pub sema_marking_started: Ptr<Semaphore>,
}

rt::derives!(ConcurrentBlackAllocationThread, base: Thread);

impl ConcurrentBlackAllocationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ConcurrentBlackAllocationThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        objects: Ptr<vector<usize, allocator<usize>>>,
        sema_white: Ptr<Semaphore>,
        sema_marking_started: Ptr<Semaphore>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_BLACK_ALLOCATION_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().objects = objects;
        self.m().sema_white = sema_white;
        self.m().sema_marking_started = sema_marking_started;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        for i in 0..NUM_ITERATIONS {
            if i == WHITE_ITERATIONS {
                local_heap.execute_while_parked(ConcurrentBlackAllocationThreadRunClosure { this_: self.p() });
            }
            let mut address = local_heap.allocate_raw_or_fail(
                SMALL_OBJECT_SIZE as i32,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            self.objects.push_back_copy_usize_2(address);
            create_fixed_array(self.heap, address, SMALL_OBJECT_SIZE);
            address = local_heap.allocate_raw_or_fail(
                MEDIUM_OBJECT_SIZE as i32,
                AllocationType::Old,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            self.objects.push_back_copy_usize_2(address);
            create_fixed_array(self.heap, address, MEDIUM_OBJECT_SIZE);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBlackAllocationThreadRunClosure {
    pub this_: Ptr<ConcurrentBlackAllocationThread>,
}

impl ConcurrentBlackAllocationThreadRunClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.this_.sema_white.signal();
        self.this_.sema_marking_started.wait();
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
        type_info: ptr::null(),
        slots: ConcurrentBlackAllocationThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentWriteBarrierThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub fixed_array: Tagged<FixedArray>,
    pub value: TaggedHeapObject,
}

rt::derives!(ConcurrentWriteBarrierThread, base: Thread);

impl ConcurrentWriteBarrierThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ConcurrentWriteBarrierThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>, fixed_array: Tagged<FixedArray>, value: TaggedHeapObject) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_WRITE_BARRIER_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().fixed_array = fixed_array;
        self.m().value = value;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        self.fixed_array.set_value(0, TaggedObject::from_tagged_impl(self.value.base), DEFAULT_MODE);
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
        type_info: ptr::null(),
        slots: ConcurrentWriteBarrierThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentRecordRelocSlotThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub code: Tagged<Code>,
    pub value: TaggedHeapObject,
}

rt::derives!(ConcurrentRecordRelocSlotThread, base: Thread);

impl ConcurrentRecordRelocSlotThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ConcurrentRecordRelocSlotThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>, code: Tagged<Code>, value: TaggedHeapObject) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_RECORD_RELOC_SLOT_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().code = code;
        self.m().value = value;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        let istream = self.code.instruction_stream();
        let mode_mask = RelocInfo::embedded_object_mode_mask();
        rt::object!(
            WritableJitAllocation,
            jit_allocation = ThreadIsolation::lookup_jit_allocation(
                istream.address(),
                istream.size() as usize,
                JitAllocationType::InstructionStream,
                true
            )
        );
        rt::local!(
            it = WritableRelocIterator::construct(jit_allocation, istream, self.code.constant_pool(), mode_mask)
        );
        while !it.done() {
            // DCHECK(RelocInfo::is_embedded_object_mode(it.rinfo()->rmode()));
            it.rinfo().set_target_object_instruction_stream(
                istream,
                self.value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
            );
            it.next();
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
        type_info: ptr::null(),
        slots: ConcurrentRecordRelocSlotThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

rt::derives!(ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest, base: ConcurrentAllocationUninitializedTest);

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.detect_ineffective_gcs_near_heap_limit.set(false);
        V8_FLAGS.max_old_space_size.set(64);
        V8_FLAGS.stress_concurrent_allocation.set(false);
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = isolate_wrapper.isolate();
        let i_isolate = isolate_wrapper.i_isolate();
        rt::scoped!(VectorConcurrentAllocationThread, threads = VectorConcurrentAllocationThread::new());
        let threads_2: i32 = 4;
        let mut pending = atomic::<i32, __atomic_base<i32>>::from_value(threads_2);
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>, thread = make_unique_concurrent_allocation_thread(i_isolate.heap_mut(), pending.p()));
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        while pending.to_value() > 0 {
            pump_message_loop(V8::get_current_platform(), isolate, MessageLoopBehavior::DoNotWait);
        }
        for thread in rt::each(threads.begin_mut().__i, threads.end_mut().__i) {
            thread.join();
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentAllocationUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationInOldSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 237)).0), get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 237), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 237), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest>(TestFactoryImpl::<ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_in_old_space_test())).0).release().cast())
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentAllocationUninitializedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_OLD_SPACE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentAllocationUninitializedTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceTestVtable {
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
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

rt::derives!(ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest, base: ConcurrentAllocationUninitializedTest);

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.max_old_space_size.set(4);
        V8_FLAGS.stress_concurrent_allocation.set(false);
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = isolate_wrapper.isolate();
        let i_isolate = isolate_wrapper.i_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        allocate_some_objects(i_isolate.main_thread_local_heap());
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_OLD_SPACE_FROM_MAIN_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_allocation_in_old_space_from_main_thread_test_test_info()
 {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_OLD_SPACE_FROM_MAIN_THREAD_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentAllocationUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationInOldSpaceFromMainThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 267)).0), get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 267), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 267), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest>(TestFactoryImpl::<ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_in_old_space_from_main_thread_test())).0).release().cast())
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentAllocationUninitializedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_OLD_SPACE_FROM_MAIN_THREAD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentAllocationUninitializedTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentAllocationInOldSpaceFromMainThreadTestVtable {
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
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

rt::derives!(ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest, base: ConcurrentAllocationUninitializedTest);

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest {
    pub unsafe fn test_body(&self) {
        // With CSS, it is expected that the GCs triggered by concurrent allocation
        // will reclaim less memory. If this test fails, this limit should probably
        // be further increased.
        V8_FLAGS
            .max_old_space_size
            .set(if V8_FLAGS.conservative_stack_scanning.to_value() { 10i32 } else { 4i32 } as usize);
        V8_FLAGS.stress_concurrent_allocation.set(false);
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let i_isolate = isolate_wrapper.i_isolate();
        rt::scoped!(VectorConcurrentAllocationThread, threads = VectorConcurrentAllocationThread::new());
        i_isolate.main_thread_local_isolate().execute_main_thread_while_parked(
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure {
                i_isolate,
                threads: threads.p(),
            },
        );
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_IS_PARKED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_is_parked_test_test_info()
 {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_IS_PARKED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentAllocationUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationWhileMainThreadIsParked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 280)).0), get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 280), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 280), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest>(TestFactoryImpl::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_is_parked_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure {
    pub i_isolate: Ptr<Isolate>,
    pub threads: Ptr<VectorConcurrentAllocationThread>,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        for _ in 0..4i32 {
            rt::scoped!(unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>, thread = make_unique_concurrent_allocation_thread(self.i_isolate.heap_mut(), Ptr::null()));
            check!(thread.start(), c"thread->Start()");
            self.threads.push_back(thread.p());
        }
        for thread in rt::each(self.threads.begin_mut().__i, self.threads.end_mut().__i) {
            thread.join();
        }
    }
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentAllocationUninitializedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_IS_PARKED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentAllocationUninitializedTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestVtable {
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
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

rt::derives!(ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest, base: ConcurrentAllocationUninitializedTest);

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest {
    pub unsafe fn test_body(&self) {
        // With CSS, it is expected that the GCs triggered by concurrent allocation
        // will reclaim less memory. If this test fails, this limit should probably
        // be further increased.
        V8_FLAGS
            .max_old_space_size
            .set(if V8_FLAGS.conservative_stack_scanning.to_value() { 10i32 } else { 4i32 } as usize);
        V8_FLAGS.stress_concurrent_allocation.set(false);
        V8_FLAGS.incremental_marking.set(false);
        FlagList::enforce_flag_implications();
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let i_isolate = isolate_wrapper.i_isolate();
        rt::scoped!(VectorConcurrentAllocationThread, threads = VectorConcurrentAllocationThread::new());
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>, thread = make_unique_concurrent_allocation_thread(i_isolate.heap_mut(), Ptr::null()));
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        for _ in 0..300_000i32 {
            i_isolate.main_thread_local_isolate().execute_main_thread_while_parked(ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure { _empty: 0 });
        }
        i_isolate.main_thread_local_isolate().execute_main_thread_while_parked(ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2 { threads: threads.p() });
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_PARKS_AND_UNPARKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_parks_and_unparks_test_test_info()
 {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_PARKS_AND_UNPARKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentAllocationUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationWhileMainThreadParksAndUnparks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 310)).0), get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 310), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 310), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest>(TestFactoryImpl::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_parks_and_unparks_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2
{
    pub threads: Ptr<VectorConcurrentAllocationThread>,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        for thread in rt::each(self.threads.begin_mut().__i, self.threads.end_mut().__i) {
            thread.join();
        }
    }
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentAllocationUninitializedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_PARKS_AND_UNPARKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentAllocationUninitializedTest::destroy(self); }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

rt::derives!(ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest, base: ConcurrentAllocationUninitializedTest);

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest {
    pub unsafe fn test_body(&self) {
        // With CSS, it is expected that the GCs triggered by concurrent allocation
        // will reclaim less memory. If this test fails, this limit should probably
        // be further increased.
        V8_FLAGS
            .max_old_space_size
            .set(if V8_FLAGS.conservative_stack_scanning.to_value() { 10i32 } else { 4i32 } as usize);
        V8_FLAGS.stress_concurrent_allocation.set(false);
        V8_FLAGS.incremental_marking.set(false);
        FlagList::enforce_flag_implications();
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let i_isolate = isolate_wrapper.i_isolate();
        rt::scoped!(VectorConcurrentAllocationThread, threads = VectorConcurrentAllocationThread::new());
        let threads_2: i32 = 4;
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>, thread = make_unique_concurrent_allocation_thread(i_isolate.heap_mut(), Ptr::null()));
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        // Some of the following Safepoint() invocations are supposed to perform a
        // GC.
        for _ in 0..1_000_000i32 {
            i_isolate.main_thread_local_heap().safepoint();
        }
        i_isolate.main_thread_local_isolate().execute_main_thread_while_parked(ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure { threads: threads.p() });
        i_isolate.main_thread_local_heap().safepoint();
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_RUNS_WITH_SAFEPOINTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_runs_with_safepoints_test_test_info()
 {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_RUNS_WITH_SAFEPOINTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentAllocationUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationWhileMainThreadRunsWithSafepoints".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 347)).0), get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 347), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest>(TestFactoryImpl::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_while_main_thread_runs_with_safepoints_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure
{
    pub threads: Ptr<VectorConcurrentAllocationThread>,
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        for thread in rt::each(self.threads.begin_mut().__i, self.threads.end_mut().__i) {
            thread.join();
        }
    }
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentAllocationUninitializedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_WHILE_MAIN_THREAD_RUNS_WITH_SAFEPOINTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentAllocationUninitializedTest::destroy(self); }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

rt::derives!(ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest, base: ConcurrentAllocationUninitializedTest);

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.detect_ineffective_gcs_near_heap_limit.set(false);
        V8_FLAGS.max_old_space_size.set(32);
        V8_FLAGS.stress_concurrent_allocation.set(false);
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = isolate_wrapper.isolate();
        let i_isolate = isolate_wrapper.i_isolate();
        rt::scoped!(
            VectorLargeObjectConcurrentAllocationThread,
            threads = VectorLargeObjectConcurrentAllocationThread::new()
        );
        let threads_2: i32 = 4;
        let mut pending = atomic::<i32, __atomic_base<i32>>::from_value(threads_2);
        for _ in 0..threads_2 {
            rt::scoped!(unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>, thread = make_unique_large_object_concurrent_allocation_thread(i_isolate.heap_mut(), pending.p()));
            check!(thread.start(), c"thread->Start()");
            threads.push_back(thread.p());
        }
        while pending.to_value() > 0 {
            pump_message_loop(V8::get_current_platform(), isolate, MessageLoopBehavior::DoNotWait);
        }
        for thread in rt::each(threads.begin_mut().__i, threads.end_mut().__i) {
            thread.join();
        }
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_LARGE_SPACE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_allocation_in_large_space_test_test_info() {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_LARGE_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentAllocationUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentAllocationInLargeSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 387)).0), get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 387), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 387), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest>(TestFactoryImpl::<ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest>::new_concurrent_allocation_uninitialized_test_concurrent_allocation_in_large_space_test())).0).release().cast())
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentAllocationUninitializedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_ALLOCATION_IN_LARGE_SPACE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentAllocationUninitializedTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentAllocationInLargeSpaceTestVtable {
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
pub struct ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

rt::derives!(ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest, base: ConcurrentAllocationUninitializedTest);

impl ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = isolate_wrapper.isolate();
        let i_isolate = isolate_wrapper.i_isolate();
        let heap = i_isolate.heap_mut();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        rt::scoped!(vector<usize, allocator<usize>>, objects = vector::<usize, allocator<usize>>::new());
        rt::object!(sema_white = Semaphore::construct(0));
        rt::object!(sema_marking_started = Semaphore::construct(0));
        rt::scoped!(unique_ptr<ConcurrentBlackAllocationThread, default_delete<ConcurrentBlackAllocationThread>>, thread = make_unique_concurrent_black_allocation_thread(heap, objects.p(), sema_white, sema_marking_started));
        check!(thread.start(), c"thread->Start()");
        sema_white.wait();
        heap.start_incremental_marking(
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".p(),
        );
        sema_marking_started.signal();
        thread.join();
        for i in 0..NUM_ITERATIONS * 2 {
            let address = *objects.index_mut(i as usize);
            let object = HeapObject::from_address(address);
            if FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
                expect_true!(
                    heap.marking_state().is_unmarked(object),
                    c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
                    c"heap->marking_state()->IsUnmarked(object)",
                    449
                );
                if i < WHITE_ITERATIONS * 2 {
                    expect_false_2!(
                        TrustedHeapLayout::in_black_allocated_page(object),
                        c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
                        c"TrustedHeapLayout::InBlackAllocatedPage(object)",
                        451
                    );
                } else {
                    expect_true_2!(
                        TrustedHeapLayout::in_black_allocated_page(object),
                        c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
                        c"TrustedHeapLayout::InBlackAllocatedPage(object)",
                        453
                    );
                }
            } else if i < WHITE_ITERATIONS * 2 {
                expect_true_2!(
                    heap.marking_state().is_unmarked(object),
                    c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
                    c"heap->marking_state()->IsUnmarked(object)",
                    457
                );
            } else {
                expect_true_2!(
                    heap.marking_state().is_marked(object),
                    c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
                    c"heap->marking_state()->IsMarked(object)",
                    459
                );
            }
        }
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_BLACK_ALLOCATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_black_allocation_test_test_info() {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_BLACK_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentAllocationUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentBlackAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 416)).0), get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 416), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 416), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest>(TestFactoryImpl::<ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest>::new_concurrent_allocation_uninitialized_test_concurrent_black_allocation_test())).0).release().cast())
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentAllocationUninitializedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_BLACK_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentAllocationUninitializedTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentBlackAllocationTestVtable {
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
pub struct ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

rt::derives!(ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest, base: ConcurrentAllocationUninitializedTest);

impl ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        if !V8_FLAGS.concurrent_marking.to_value() {
            // The test requires concurrent marking barrier.
            return;
        }
        rt::object!(manual_gc_scope = ManualGCScope::construct(Ptr::null()));
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = isolate_wrapper.isolate();
        let i_isolate = isolate_wrapper.i_isolate();
        let heap = i_isolate.heap_mut();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let fixed_array: Tagged<FixedArray>;
        let value: TaggedHeapObject;
        {
            let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
            let fixed_array_handle = <DirectHandle<FixedArray>>::from_handle(i_isolate.factory().new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let value_handle = <DirectHandle<HeapNumber>>::from_handle(i_isolate.factory().new_heap_number_old(1.1));
            fixed_array = fixed_array_handle.deref();
            value = value_handle.deref().base;
        }
        heap.start_incremental_marking(
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".p(),
        );
        expect_true!(
            heap.marking_state().is_unmarked(value),
            c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
            c"heap->marking_state()->IsUnmarked(value)",
            493
        );
        // Mark host |fixed_array| to trigger the barrier.
        heap.marking_state().try_mark_and_account_live_bytes(fixed_array.base);
        rt::scoped!(unique_ptr<ConcurrentWriteBarrierThread, default_delete<ConcurrentWriteBarrierThread>>, thread = make_unique_concurrent_write_barrier_thread(heap, fixed_array, value));
        check!(thread.start(), c"thread->Start()");
        thread.join();
        expect_true!(
            heap.marking_state().is_marked(value),
            c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
            c"heap->marking_state()->IsMarked(value)",
            504
        );
        invoke_major_gc(i_isolate);
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_WRITE_BARRIER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_write_barrier_test_test_info() {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_WRITE_BARRIER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentAllocationUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentWriteBarrier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 465)).0), get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 465), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 465), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest>(TestFactoryImpl::<ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest>::new_concurrent_allocation_uninitialized_test_concurrent_write_barrier_test())).0).release().cast())
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentAllocationUninitializedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_WRITE_BARRIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentAllocationUninitializedTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentWriteBarrierTestVtable {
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
pub struct ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest {
    pub base: ConcurrentAllocationUninitializedTest,
}

rt::derives!(ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest, base: ConcurrentAllocationUninitializedTest);

impl ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        if !V8_FLAGS.concurrent_marking.to_value() {
            // The test requires concurrent marking barrier.
            return;
        }
        rt::object!(manual_gc_scope = ManualGCScope::construct(Ptr::null()));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let isolate = isolate_wrapper.isolate();
        let i_isolate = isolate_wrapper.i_isolate();
        let heap = i_isolate.heap_mut();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let code: Tagged<Code>;
        let value: TaggedHeapObject;
        {
            let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
            rt::local!(buffer, [u8; AssemblerBase::DEFAULT_BUFFER_SIZE as usize]);
            rt::object!(
                masm = MacroAssembler::construct(
                    i_isolate,
                    CodeObjectRequired::new(true),
                    external_assembler_buffer(
                        buffer.cast(),
                        size_of::<[u8; AssemblerBase::DEFAULT_BUFFER_SIZE as usize]>() as i32
                    )
                )
            );
            masm.push_heap_object(Handle_2::from_handle(i_isolate.factory().undefined_value()));
            let mut desc = CodeDesc::new();
            masm.get_code_isolate(i_isolate, desc.p());
            let code_handle: DirectHandle<Code> = {
                rt::local!(t = CodeBuilder::construct(i_isolate, desc.p(), CodeKind::FOR_TESTING));
                <DirectHandle<Code>>::from_handle(t.build())
            };
            // Globalize the handle for |code| for the incremental marker to mark it.
            i_isolate.global_handles().create_2(code_handle.deref());
            abandon_currently_free_memory(heap.old_space().cast());
            let value_handle = <DirectHandle<HeapNumber>>::from_handle(i_isolate.factory().new_heap_number_old(1.1));
            force_evacuation_candidate(NormalPage::from_heap_object(value_handle.deref().base));
            code = code_handle.deref();
            value = value_handle.deref().base;
        }
        heap.start_incremental_marking(
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".p(),
        );
        expect_true!(
            heap.marking_state().is_unmarked(value),
            c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
            c"heap->marking_state()->IsUnmarked(value)",
            556
        );
        // Advance marking to make sure |code| is marked.
        heap.incremental_marking().advance_for_testing(TimeDelta::max(), usize::MAX);
        expect_true!(
            heap.marking_state().is_marked(code.base),
            c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
            c"heap->marking_state()->IsMarked(code)",
            561
        );
        expect_true!(
            heap.marking_state().is_unmarked(value),
            c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
            c"heap->marking_state()->IsUnmarked(value)",
            562
        );
        rt::scoped!(unique_ptr<ConcurrentRecordRelocSlotThread, default_delete<ConcurrentRecordRelocSlotThread>>, thread = make_unique_concurrent_record_reloc_slot_thread(heap, code, value));
        check!(thread.start(), c"thread->Start()");
        thread.join();
        expect_true!(
            heap.marking_state().is_marked(value),
            c"../../test/unittests/heap/concurrent-allocation-unittest.cc",
            c"heap->marking_state()->IsMarked(value)",
            570
        );
        invoke_major_gc(i_isolate);
    }
}

pub static CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_RECORD_RELOC_SLOT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_allocation_uninitialized_test_concurrent_record_reloc_slot_test_test_info() {
    *CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_RECORD_RELOC_SLOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentAllocationUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentRecordRelocSlot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 508)).0), get_type_id_concurrent_allocation_uninitialized_test(), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 508), SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/concurrent-allocation-unittest.cc".p(), 508), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest>(TestFactoryImpl::<ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest>::new_concurrent_allocation_uninitialized_test_concurrent_record_reloc_slot_test())).0).release().cast())
    };
}

impl ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentAllocationUninitializedTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_ALLOCATION_UNINITIALIZED_TEST_CONCURRENT_RECORD_RELOC_SLOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentAllocationUninitializedTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentAllocationUninitializedTestConcurrentRecordRelocSlotTestVtable {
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
