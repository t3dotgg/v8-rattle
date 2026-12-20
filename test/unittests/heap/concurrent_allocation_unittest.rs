// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/concurrent-allocation-unittest.cc

use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_2c8b, unique_ptr_2e61, unique_ptr_812d, unique_ptr_842c, unique_ptr_8d06,
    unique_ptr_95ab, unique_ptr_PersistentHandles, unique_ptr_b55d, unique_ptr_ce79, unique_ptr_e683,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_0051, vector_ElementOfImplCorpusType, vector_e4cb};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::assembler::{AssemblerBase, ExternalAssemblerBuffer};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::reloc_info::{
    FLUSH_ICACHE_IF_NEEDED, RelocInfo, RelocIteratorBase, WritableRelocInfo, WritableRelocIterator,
};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, thread_isolation_jit_allocation_type};
use crate::src::common::globals::{
    AllocationHint, allocation_type, garbage_collection_reason, garbage_collector, kMaxRegularHeapObjectSize,
    kTaggedAligned, kTaggedSize, requested_gc_kind, thread_kind,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagList, FlagValue, FlagValues, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::allocation_result::allocation_origin;
use crate::src::heap::factory::{Factory, Factory_CodeBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::PumpMessageLoop;
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_0fbf, make_unique_80b6, make_unique_ConcurrentAllocationThread_0,
    make_unique_ConcurrentWriteBarrierThread_0, make_unique_ddae,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_e7aa;
use crate::test_::unittests::heap::heap_utils::{
    AbandonCurrentlyFreeMemory, ForceEvacuationCandidate, InvokeMajorGC, ManualEvacuationCandidatesSelectionScope,
    ManualGCScope,
};
use crate::test_::unittests::test_utils::{IsolateWrapper, WithDefaultPlatformMixin, kNoCounters};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest {
    pub base: WithDefaultPlatformMixin<Test>,
    pub save_flags_: SaveFlags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_vtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTest),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTest),
    pub SetUp: unsafe fn(*mut ConcurrentAllocationUninitializedTest),
    pub TearDown: unsafe fn(*mut ConcurrentAllocationUninitializedTest),
    pub TestBody: unsafe fn(*mut ConcurrentAllocationUninitializedTest),
    pub Setup: unsafe fn(*mut ConcurrentAllocationUninitializedTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentAllocationUninitializedTest_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTest_vtable {
        destroy: ConcurrentAllocationUninitializedTest::dtor,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentAllocationUninitializedTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const ConcurrentAllocationUninitializedTest_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::ctor(&raw mut (*this).save_flags_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ConcurrentAllocationUninitializedTest_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::dtor(&raw mut (*this).save_flags_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

pub unsafe fn CreateFixedArray(heap: *mut Heap, start: usize, size: u32) {
    let object = HeapObject::FromAddress(start);
    HeapObject::set_map_after_allocation::<Isolate>(
        object.op_arrow(),
        Heap::isolate(heap),
        <internal_Tagged_c3d49<Map>>::internal_new_T_768_ad19d::<Map>(ReadOnlyRoots::new(heap).fixed_array_map()),
        SKIP_WRITE_BARRIER,
    );
    let array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
        object,
        SourceLocation::CurrentIfDebug(),
    );
    let length = size.wrapping_sub(FixedArray::OffsetOfDataStart_FixedArray() as u32) / kTaggedSize as u32;
    FixedArrayBase::set_length(array.op_arrow() as *mut FixedArrayBase, length);
    MemsetTagged_T::<CompressedObjectSlot>(
        <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfFirstElement_const_04709(
            array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>
        )
        .base,
        Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(ReadOnlyRoots::new(heap).undefined_value()),
        length as usize,
    );
}

pub const kNumIterations: u32 = 2000;

pub const kWhiteIterations: u32 = 1000;

pub const kSmallObjectSize: u32 = (10 * kTaggedSize) as u32;

pub const kMediumObjectSize: u32 = (8 * KB) as u32;

pub unsafe fn AllocateSomeObjects(local_heap: *mut LocalHeap) {
    for i in 0..kNumIterations {
        let mut result = LocalHeap::AllocateRaw(
            local_heap,
            kSmallObjectSize as i32,
            allocation_type::kOld,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        if !result.IsFailure() {
            CreateFixedArray(LocalHeap::heap(local_heap), result.ToAddress(), kSmallObjectSize);
        }
        result = LocalHeap::AllocateRaw(
            local_heap,
            kMediumObjectSize as i32,
            allocation_type::kOld,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        if !result.IsFailure() {
            CreateFixedArray(LocalHeap::heap(local_heap), result.ToAddress(), kMediumObjectSize);
        }
        if i % 10 == 0 {
            LocalHeap::Safepoint(local_heap);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub pending_: *mut atomic_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationThread_vtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationThread),
    pub delete: unsafe fn(*mut ConcurrentAllocationThread),
    pub Run: unsafe fn(*mut ConcurrentAllocationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentAllocationThread),
    pub Dispatch: unsafe fn(*mut ConcurrentAllocationThread),
}

pub static ConcurrentAllocationThread_VTABLE: rt::Const<(rt::VTable<ConcurrentAllocationThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentAllocationThread_vtable {
            destroy: ConcurrentAllocationThread::dtor,
            delete: |p0| unsafe {
                ConcurrentAllocationThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentAllocationThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ConcurrentAllocationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, pending: *mut atomic_i32) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const ConcurrentAllocationThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).pending_ = pending;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        AllocateSomeObjects(local_heap);
        if !(*this).pending_.is_null() {
            __Cr___atomic_base_b8bb1::<i32>::fetch_sub(
                (*this).pending_ as *mut __Cr___atomic_base_b8bb1<i32>,
                1,
                memory_order_seq_cst,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectConcurrentAllocationThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub pending_: *mut atomic_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectConcurrentAllocationThread_vtable {
    pub destroy: unsafe fn(*mut LargeObjectConcurrentAllocationThread),
    pub delete: unsafe fn(*mut LargeObjectConcurrentAllocationThread),
    pub Run: unsafe fn(*mut LargeObjectConcurrentAllocationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut LargeObjectConcurrentAllocationThread),
    pub Dispatch: unsafe fn(*mut LargeObjectConcurrentAllocationThread),
}

pub static LargeObjectConcurrentAllocationThread_VTABLE: rt::Const<(
    rt::VTable<LargeObjectConcurrentAllocationThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LargeObjectConcurrentAllocationThread_vtable {
        destroy: LargeObjectConcurrentAllocationThread::dtor,
        delete: |p0| unsafe {
            LargeObjectConcurrentAllocationThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: LargeObjectConcurrentAllocationThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl LargeObjectConcurrentAllocationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, pending: *mut atomic_i32) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const LargeObjectConcurrentAllocationThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).pending_ = pending;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        let kLargeObjectSize = (kMaxRegularHeapObjectSize * 2) as usize;
        for _ in 0..kNumIterations {
            let result = LocalHeap::AllocateRaw(
                local_heap,
                kLargeObjectSize as i32,
                allocation_type::kOld,
                allocation_origin::kRuntime,
                kTaggedAligned,
                AllocationHint::new(),
            );
            if result.IsFailure() {
                Heap::TriggerAndWaitForGCFromBackgroundThread((*this).heap_, local_heap, requested_gc_kind::kMajor);
            } else {
                let address = result.ToAddress();
                CreateFixedArray((*this).heap_, address, kLargeObjectSize as u32);
            }
            LocalHeap::Safepoint(local_heap);
        }
        __Cr___atomic_base_b8bb1::<i32>::fetch_sub(
            (*this).pending_ as *mut __Cr___atomic_base_b8bb1<i32>,
            1,
            memory_order_seq_cst,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBlackAllocationThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub objects_: *mut vector_ElementOfImplCorpusType,
    pub sema_white_: *mut Semaphore,
    pub sema_marking_started_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBlackAllocationThread_vtable {
    pub destroy: unsafe fn(*mut ConcurrentBlackAllocationThread),
    pub delete: unsafe fn(*mut ConcurrentBlackAllocationThread),
    pub Run: unsafe fn(*mut ConcurrentBlackAllocationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentBlackAllocationThread),
    pub Dispatch: unsafe fn(*mut ConcurrentBlackAllocationThread),
}

pub static ConcurrentBlackAllocationThread_VTABLE: rt::Const<(rt::VTable<ConcurrentBlackAllocationThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentBlackAllocationThread_vtable {
            destroy: ConcurrentBlackAllocationThread::dtor,
            delete: |p0| unsafe {
                ConcurrentBlackAllocationThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentBlackAllocationThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ConcurrentBlackAllocationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        objects: *mut vector_ElementOfImplCorpusType,
        sema_white: *mut Semaphore,
        sema_marking_started: *mut Semaphore,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const ConcurrentBlackAllocationThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).objects_ = objects;
        (*this).sema_white_ = sema_white;
        (*this).sema_marking_started_ = sema_marking_started;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        for i in 0..kNumIterations {
            if i == kWhiteIterations {
                LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_7a520(
                    local_heap,
                    ConcurrentBlackAllocationThread_Run_Lambda { this_: this },
                );
            }
            let mut address = LocalHeap::AllocateRawOrFail(
                local_heap,
                kSmallObjectSize as i32,
                allocation_type::kOld,
                allocation_origin::kRuntime,
                kTaggedAligned,
                AllocationHint::new(),
            );
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770((*this).objects_, address);
            CreateFixedArray((*this).heap_, address, kSmallObjectSize);
            address = LocalHeap::AllocateRawOrFail(
                local_heap,
                kMediumObjectSize as i32,
                allocation_type::kOld,
                allocation_origin::kRuntime,
                kTaggedAligned,
                AllocationHint::new(),
            );
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770((*this).objects_, address);
            CreateFixedArray((*this).heap_, address, kMediumObjectSize);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentBlackAllocationThread_Run_Lambda {
    pub this_: *mut ConcurrentBlackAllocationThread,
}

impl ConcurrentBlackAllocationThread_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        Semaphore::Signal((*(*this).this_).sema_white_);
        Semaphore::Wait((*(*this).this_).sema_marking_started_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentWriteBarrierThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub fixed_array_: internal_Tagged_c3d49<FixedArray>,
    pub value_: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentWriteBarrierThread_vtable {
    pub destroy: unsafe fn(*mut ConcurrentWriteBarrierThread),
    pub delete: unsafe fn(*mut ConcurrentWriteBarrierThread),
    pub Run: unsafe fn(*mut ConcurrentWriteBarrierThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentWriteBarrierThread),
    pub Dispatch: unsafe fn(*mut ConcurrentWriteBarrierThread),
}

pub static ConcurrentWriteBarrierThread_VTABLE: rt::Const<(rt::VTable<ConcurrentWriteBarrierThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentWriteBarrierThread_vtable {
            destroy: ConcurrentWriteBarrierThread::dtor,
            delete: |p0| unsafe {
                ConcurrentWriteBarrierThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentWriteBarrierThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ConcurrentWriteBarrierThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        fixed_array: internal_Tagged_c3d49<FixedArray>,
        value: Tagged_HeapObject,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const ConcurrentWriteBarrierThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).fixed_array_ = fixed_array;
        (*this).value_ = value;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            (*this).fixed_array_.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            Tagged_Object::new_TaggedImpl_1_usize((*this).value_.base),
            kDefaultMode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentRecordRelocSlotThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub code_: internal_Tagged_c3d49<Code>,
    pub value_: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentRecordRelocSlotThread_vtable {
    pub destroy: unsafe fn(*mut ConcurrentRecordRelocSlotThread),
    pub delete: unsafe fn(*mut ConcurrentRecordRelocSlotThread),
    pub Run: unsafe fn(*mut ConcurrentRecordRelocSlotThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentRecordRelocSlotThread),
    pub Dispatch: unsafe fn(*mut ConcurrentRecordRelocSlotThread),
}

pub static ConcurrentRecordRelocSlotThread_VTABLE: rt::Const<(rt::VTable<ConcurrentRecordRelocSlotThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentRecordRelocSlotThread_vtable {
            destroy: ConcurrentRecordRelocSlotThread::dtor,
            delete: |p0| unsafe {
                ConcurrentRecordRelocSlotThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentRecordRelocSlotThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ConcurrentRecordRelocSlotThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, code: internal_Tagged_c3d49<Code>, value: Tagged_HeapObject) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const ConcurrentRecordRelocSlotThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).code_ = code;
        (*this).value_ = value;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        let istream = Code::instruction_stream((*this).code_.op_arrow());
        let mode_mask = RelocInfo::EmbeddedObjectModeMask();
        rt::local!(jit_allocation, WritableJitAllocation);
        ThreadIsolation::LookupJitAllocation(
            jit_allocation,
            HeapObject::address(istream.op_arrow() as *const HeapObject),
            InstructionStream::Size(istream.op_arrow()) as usize,
            thread_isolation_jit_allocation_type::kInstructionStream,
            true,
        );
        let _jit_allocation = rt::guard(jit_allocation);
        {
            rt::local!(it, WritableRelocIterator);
            WritableRelocIterator::ctor(
                it,
                jit_allocation,
                istream,
                Code::constant_pool((*this).code_.op_arrow()),
                mode_mask,
            );
            while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                WritableRelocInfo::set_target_object_Tagged_InstructionStream(
                    RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                    istream,
                    (*this).value_,
                    UPDATE_WRITE_BARRIER,
                    FLUSH_ICACHE_IF_NEEDED,
                );
                RelocIteratorBase::<WritableRelocInfo>::internal_next_5a58e(
                    it as *mut RelocIteratorBase<WritableRelocInfo>,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test {
    pub base: ConcurrentAllocationUninitializedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test),
    pub SetUp: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test),
    pub TearDown: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test),
    pub TestBody: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test_vtable {
        destroy: ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::ctor(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).detect_ineffective_gcs_near_heap_limit, false);
        FlagValue::<usize>::Set_usize(&raw mut (*v8_flags.p()).max_old_space_size, 64);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let mut threads = vector_e4cb::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        let mut pending = atomic_i32::__Cr_new_T_c444d(kThreads);
        for _ in 0..kThreads {
            let mut thread = make_unique_ConcurrentAllocationThread_0(Isolate::heap(i_isolate), &raw mut pending);
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
            vector_e4cb::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        while <__Cr___atomic_base_65f19<i32>>::to_i32(&raw const pending.base.base) > 0 {
            PumpMessageLoop(V8::GetCurrentPlatform(), isolate, message_loop_behavior::kDoNotWait);
        }
        for thread in rt::each(vector_e4cb::begin(&raw mut threads).__i_, vector_e4cb::end(&raw mut threads).__i_) {
            Thread::Join((*thread).op_arrow() as *mut Thread);
        }
    }
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test_test_info_() {
    *ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8d06);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationInOldSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_e7aa(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                237,
            ),
            unique_ptr_8d06::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test>,
                >(TestFactoryImpl::<
                    ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test,
                >::internal_new_e1046());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::dtor(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test {
    pub base: ConcurrentAllocationUninitializedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test_vtable {
    pub destroy:
        unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test),
    pub SetUp: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test),
    pub TearDown:
        unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test),
    pub TestBody:
        unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test_VTABLE: rt::Const<
    (rt::VTable<ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test_vtable {
        destroy: ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::ctor(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<usize>::Set_usize(&raw mut (*v8_flags.p()).max_old_space_size, 4);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        AllocateSomeObjects(Isolate::main_thread_local_heap(i_isolate));
    }
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test_test_info_()
{
    *ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b55d);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationInOldSpaceFromMainThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_e7aa(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_b55d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test,
                    >,
                >(TestFactoryImpl::<
                    ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test,
                >::internal_new_e5f5c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationInOldSpaceFromMainThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::dtor(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test {
    pub base: ConcurrentAllocationUninitializedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test),
    pub SetUp: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test),
    pub TearDown:
        unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test),
    pub TestBody:
        unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_vtable {
        destroy: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::ctor(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // With CSS, it is expected that the GCs triggered by concurrent allocation
        // will reclaim less memory. If this test fails, this limit should probably
        // be further increased.
        FlagValue::<usize>::Set_usize(
            &raw mut (*v8_flags.p()).max_old_space_size,
            if (*v8_flags.p()).conservative_stack_scanning.to_bool() { 10i32 } else { 4i32 } as usize,
        );
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let mut threads = vector_e4cb::new();
        let _threads = rt::guard(&raw mut threads);
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_3a409(
            Isolate::main_thread_local_isolate(i_isolate),
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda {
                i_isolate,
                threads: &raw mut threads,
            },
        );
    }
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_test_info_()
{
    *ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_842c);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationWhileMainThreadIsParked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_e7aa(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                280,
            ),
            unique_ptr_842c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test,
                    >,
                >(TestFactoryImpl::<
                    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test,
                >::internal_new_aa1e9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::dtor(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda {
    pub i_isolate: *mut Isolate,
    pub threads: *mut vector_e4cb,
}

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadIsParked_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        for _ in 0..4i32 {
            let mut thread = make_unique_ConcurrentAllocationThread_0(
                Isolate::heap((*this).i_isolate),
                std::ptr::null_mut::<atomic_i32>(),
            );
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
            vector_e4cb::__Cr_push_back_T_73067((*this).threads, &raw mut thread);
        }
        for thread in rt::each(vector_e4cb::begin((*this).threads).__i_, vector_e4cb::end((*this).threads).__i_) {
            Thread::Join((*thread).op_arrow() as *mut Thread);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test {
    pub base: ConcurrentAllocationUninitializedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_vtable {
    pub destroy:
        unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test),
    pub delete:
        unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test),
    pub SetUp:
        unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test),
    pub TearDown:
        unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test),
    pub TestBody:
        unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_VTABLE:
    rt::Const<(
        rt::VTable<
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_vtable,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_vtable {
        destroy: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::ctor(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) = &raw const ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // With CSS, it is expected that the GCs triggered by concurrent allocation
        // will reclaim less memory. If this test fails, this limit should probably
        // be further increased.
        FlagValue::<usize>::Set_usize(
            &raw mut (*v8_flags.p()).max_old_space_size,
            if (*v8_flags.p()).conservative_stack_scanning.to_bool() { 10i32 } else { 4i32 } as usize,
        );
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).incremental_marking, false);
        FlagList::EnforceFlagImplications();
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let mut threads = vector_e4cb::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        for _ in 0..kThreads {
            let mut thread =
                make_unique_ConcurrentAllocationThread_0(Isolate::heap(i_isolate), std::ptr::null_mut::<atomic_i32>());
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
            vector_e4cb::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        for _ in 0..300_000i32 {
            LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_0c317(Isolate::main_thread_local_isolate(i_isolate), ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335 { _empty: 0 });
        }
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_69c54(Isolate::main_thread_local_isolate(i_isolate), ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339 { threads: &raw mut threads });
    }
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_test_info_()
 {
    *ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_812d);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationWhileMainThreadParksAndUnparks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    310,
                );
                t_2.live()
            },
            GetTypeId_e7aa(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                310,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                310,
            ),
            unique_ptr_812d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test,
                    >,
                >(TestFactoryImpl::<
                    ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test,
                >::internal_new_cb0e6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::dtor(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_335
{
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339
{
    pub threads: *mut vector_e4cb,
}

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadParksAndUnparks_Test_TestBody_Lambda_339 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        for thread in rt::each(vector_e4cb::begin((*this).threads).__i_, vector_e4cb::end((*this).threads).__i_) {
            Thread::Join((*thread).op_arrow() as *mut Thread);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test {
    pub base: ConcurrentAllocationUninitializedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_vtable {
    pub destroy: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test,
    ),
    pub delete: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test,
    ),
    pub SetUp: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test,
    ),
    pub TearDown: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test,
    ),
    pub TestBody: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test,
    ),
    pub Setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_VTABLE:
    rt::Const<(
        rt::VTable<
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_vtable,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_vtable {
        destroy: ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::ctor(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) = &raw const ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // With CSS, it is expected that the GCs triggered by concurrent allocation
        // will reclaim less memory. If this test fails, this limit should probably
        // be further increased.
        FlagValue::<usize>::Set_usize(
            &raw mut (*v8_flags.p()).max_old_space_size,
            if (*v8_flags.p()).conservative_stack_scanning.to_bool() { 10i32 } else { 4i32 } as usize,
        );
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).incremental_marking, false);
        FlagList::EnforceFlagImplications();
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let mut threads = vector_e4cb::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        for _ in 0..kThreads {
            let mut thread =
                make_unique_ConcurrentAllocationThread_0(Isolate::heap(i_isolate), std::ptr::null_mut::<atomic_i32>());
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
            vector_e4cb::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        // Some of the following Safepoint() invocations are supposed to perform a
        // GC.
        for _ in 0..1_000_000i32 {
            LocalHeap::Safepoint(Isolate::main_thread_local_heap(i_isolate));
        }
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_71124(Isolate::main_thread_local_isolate(i_isolate), ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda { threads: &raw mut threads });
        LocalHeap::Safepoint(Isolate::main_thread_local_heap(i_isolate));
    }
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_test_info_()
 {
    *ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_test_info_
        .start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_95ab);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationWhileMainThreadRunsWithSafepoints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_e7aa(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_95ab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test>>(TestFactoryImpl::<ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test>::internal_new_17abf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::dtor(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda
{
    pub threads: *mut vector_e4cb,
}

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationWhileMainThreadRunsWithSafepoints_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        for thread in rt::each(vector_e4cb::begin((*this).threads).__i_, vector_e4cb::end((*this).threads).__i_) {
            Thread::Join((*thread).op_arrow() as *mut Thread);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test {
    pub base: ConcurrentAllocationUninitializedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test),
    pub SetUp: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test),
    pub TearDown: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test),
    pub TestBody: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test_vtable {
        destroy: ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::ctor(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).detect_ineffective_gcs_near_heap_limit, false);
        FlagValue::<usize>::Set_usize(&raw mut (*v8_flags.p()).max_old_space_size, 32);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let mut threads = vector_0051::new();
        let _threads = rt::guard(&raw mut threads);
        let kThreads: i32 = 4;
        let mut pending = atomic_i32::__Cr_new_T_c444d(kThreads);
        for _ in 0..kThreads {
            let mut thread = make_unique_80b6(Isolate::heap(i_isolate), &raw mut pending);
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
            vector_0051::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        while <__Cr___atomic_base_65f19<i32>>::to_i32(&raw const pending.base.base) > 0 {
            PumpMessageLoop(V8::GetCurrentPlatform(), isolate, message_loop_behavior::kDoNotWait);
        }
        for thread in rt::each(vector_0051::begin(&raw mut threads).__i_, vector_0051::end(&raw mut threads).__i_) {
            Thread::Join((*thread).op_arrow() as *mut Thread);
        }
    }
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test_test_info_() {
    *ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e683);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentAllocationInLargeSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_e7aa(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                387,
            ),
            unique_ptr_e683::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test>,
                >(TestFactoryImpl::<
                    ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test,
                >::internal_new_94d97());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTest_ConcurrentAllocationInLargeSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::dtor(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test {
    pub base: ConcurrentAllocationUninitializedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test),
    pub SetUp: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test),
    pub TearDown: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test),
    pub TestBody: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test_vtable {
        destroy: ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::ctor(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let heap = Isolate::heap(i_isolate);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let mut objects = vector_ElementOfImplCorpusType::new();
        let _objects = rt::guard(&raw mut objects);
        rt::local!(sema_white, Semaphore);
        Semaphore::ctor(sema_white, 0);
        let _sema_white = rt::guard(sema_white);
        rt::local!(sema_marking_started, Semaphore);
        Semaphore::ctor(sema_marking_started, 0);
        let _sema_marking_started = rt::guard(sema_marking_started);
        let mut thread = make_unique_0fbf(heap, &raw mut objects, sema_white, sema_marking_started);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(sema_white);
        Heap::StartIncrementalMarking(
            heap,
            <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            garbage_collector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        Semaphore::Signal(sema_marking_started);
        Thread::Join(thread.op_arrow() as *mut Thread);
        for i in 0..kNumIterations * 2 {
            let address = *vector_ElementOfImplCorpusType::op_index(&raw mut objects, i as usize);
            let object = HeapObject::FromAddress(address);
            if FlagValues::black_allocated_pages.to_bool() {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*Heap::marking_state(heap)).base.internal_IsUnmarked_Tagged_HeapObject_const_18954(object),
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
                                    __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                                    __size_: 59,
                                    _of: std::marker::PhantomData,
                                },
                                449,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"heap->marking_state()->IsUnmarked(object)".as_ptr(),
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
                if i < kWhiteIterations * 2 {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(TrustedHeapLayout::InBlackAllocatedPage(
                                object,
                            )),
                            expected_result: false,
                        };
                        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_5, Message);
                                rt::temp!(t_8, basic_string<i8>);
                                rt::temp!(t_7, AssertHelper);
                                Message::ctor(t_5.p());
                                let a_6 = t_5.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_7.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc"
                                            .as_ptr(),
                                        __size_: 59,
                                        _of: std::marker::PhantomData,
                                    },
                                    451,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_8.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"TrustedHeapLayout::InBlackAllocatedPage(object)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_8.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_7.live(), a_6);
                            }
                        }
                    }
                } else {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(TrustedHeapLayout::InBlackAllocatedPage(
                                object,
                            )),
                            expected_result: true,
                        };
                        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_9, Message);
                                rt::temp!(t_12, basic_string<i8>);
                                rt::temp!(t_11, AssertHelper);
                                Message::ctor(t_9.p());
                                let a_10 = t_9.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_11.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc"
                                            .as_ptr(),
                                        __size_: 59,
                                        _of: std::marker::PhantomData,
                                    },
                                    453,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_12.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"TrustedHeapLayout::InBlackAllocatedPage(object)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_12.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_11.live(), a_10);
                            }
                        }
                    }
                }
            } else if i < kWhiteIterations * 2 {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*Heap::marking_state(heap)).base.internal_IsUnmarked_Tagged_HeapObject_const_18954(object),
                        ),
                        expected_result: true,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_13, Message);
                            rt::temp!(t_16, basic_string<i8>);
                            rt::temp!(t_15, AssertHelper);
                            Message::ctor(t_13.p());
                            let a_14 = t_13.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_15.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                                    __size_: 59,
                                    _of: std::marker::PhantomData,
                                },
                                457,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_16.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"heap->marking_state()->IsUnmarked(object)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_16.live()
                                }),
                            );
                            AssertHelper::op_assign(t_15.live(), a_14);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*Heap::marking_state(heap)).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(object),
                        ),
                        expected_result: true,
                    };
                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_17, Message);
                            rt::temp!(t_20, basic_string<i8>);
                            rt::temp!(t_19, AssertHelper);
                            Message::ctor(t_17.p());
                            let a_18 = t_17.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_19.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                                    __size_: 59,
                                    _of: std::marker::PhantomData,
                                },
                                459,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_20.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"heap->marking_state()->IsMarked(object)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_20.live()
                                }),
                            );
                            AssertHelper::op_assign(t_19.live(), a_18);
                        }
                    }
                }
            }
        }
    }
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test_test_info_() {
    *ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce79);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentBlackAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_e7aa(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                416,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                416,
            ),
            unique_ptr_ce79::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test>,
                >(TestFactoryImpl::<
                    ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test,
                >::internal_new_0b584());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTest_ConcurrentBlackAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::dtor(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test {
    pub base: ConcurrentAllocationUninitializedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test),
    pub SetUp: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test),
    pub TearDown: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test),
    pub TestBody: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test_vtable {
        destroy: ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::ctor(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        if !(*v8_flags.p()).concurrent_marking.to_bool() {
            // The test requires concurrent marking barrier.
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, std::ptr::null_mut::<Isolate>());
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let heap = Isolate::heap(i_isolate);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let fixed_array: internal_Tagged_c3d49<FixedArray>;
        let value: Tagged_HeapObject;
        {
            let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
            let fixed_array_handle = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    1,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            let value_handle =
                DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewHeapNumber::<1>(
                    Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    1.1,
                ));
            fixed_array = fixed_array_handle.internal_op_deref_const_6bcd5();
            value = value_handle.internal_op_deref_const_6bcd5().base;
        }
        Heap::StartIncrementalMarking(
            heap,
            <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            garbage_collector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(heap)).base.internal_IsUnmarked_Tagged_HeapObject_const_18954(value),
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
                            __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        493,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsUnmarked(value)".as_ptr(),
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
        // Mark host |fixed_array| to trigger the barrier.
        MarkingStateBase::<MarkingState, 0>::TryMarkAndAccountLiveBytes(
            Heap::marking_state(heap) as *mut MarkingStateBase<MarkingState, 0>,
            fixed_array.base,
        );
        let mut thread = make_unique_ConcurrentWriteBarrierThread_0(heap, fixed_array, value);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Thread::Join(thread.op_arrow() as *mut Thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(heap)).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(value),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsMarked(value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        InvokeMajorGC(i_isolate);
    }
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test_test_info_() {
    *ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c8b);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentWriteBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_e7aa(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                465,
            ),
            unique_ptr_2c8b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test>,
                >(TestFactoryImpl::<
                    ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test,
                >::internal_new_293b2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTest_ConcurrentWriteBarrier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::dtor(this as *mut ConcurrentAllocationUninitializedTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test {
    pub base: ConcurrentAllocationUninitializedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test),
    pub delete: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test),
    pub SetUp: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test),
    pub TearDown: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test),
    pub TestBody: unsafe fn(*mut ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test_vtable {
        destroy: ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::ctor(this as *mut ConcurrentAllocationUninitializedTest);
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        if !(*v8_flags.p()).concurrent_marking.to_bool() {
            // The test requires concurrent marking barrier.
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, std::ptr::null_mut::<Isolate>());
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let heap = Isolate::heap(i_isolate);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let code: internal_Tagged_c3d49<Code>;
        let value: Tagged_HeapObject;
        {
            let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
            rt::local!(buffer, [u8; AssemblerBase::kDefaultBufferSize as usize]);
            rt::local!(masm, MacroAssembler);
            MacroAssembler::ctor(
                masm,
                i_isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
                ExternalAssemblerBuffer(
                    buffer as *mut rt::c_void,
                    size_of::<[u8; AssemblerBase::kDefaultBufferSize as usize]>() as i32,
                ),
            );
            let _masm = rt::guard(masm);
            MacroAssembler::Push_Handle_HeapObject(
                masm,
                Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                )),
            );
            let mut desc = CodeDesc::new();
            Assembler::GetCode(masm as *mut Assembler, i_isolate, &raw mut desc);
            let code_handle: DirectHandle<Code> = {
                rt::local!(t_1, Factory_CodeBuilder);
                Factory_CodeBuilder::ctor(t_1, i_isolate, &raw const desc, code_kind::FOR_TESTING);
                DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_1))
            };
            // Globalize the handle for |code| for the incremental marker to mark it.
            GlobalHandles::internal_Create_T_19_d469b::<Code>(
                Isolate::global_handles(i_isolate),
                code_handle.internal_op_deref_const_6bcd5(),
            );
            AbandonCurrentlyFreeMemory(Heap::old_space(heap) as *mut PagedSpace);
            let value_handle =
                DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewHeapNumber::<1>(
                    Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    1.1,
                ));
            ForceEvacuationCandidate(NormalPage::FromHeapObject(value_handle.internal_op_deref_const_6bcd5().base));
            code = code_handle.internal_op_deref_const_6bcd5();
            value = value_handle.internal_op_deref_const_6bcd5().base;
        }
        Heap::StartIncrementalMarking(
            heap,
            <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            garbage_collector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(heap)).base.internal_IsUnmarked_Tagged_HeapObject_const_18954(value),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        556,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsUnmarked(value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        // Advance marking to make sure |code| is marked.
        IncrementalMarking::AdvanceForTesting(Heap::incremental_marking(heap), TimeDelta::Max(), usize::MAX);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(heap)).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(code.base),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        561,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsMarked(code)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(heap)).base.internal_IsUnmarked_Tagged_HeapObject_const_18954(value),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        562,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsUnmarked(value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let mut thread = make_unique_ddae(heap, code, value);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Thread::Join(thread.op_arrow() as *mut Thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(heap)).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(value),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        570,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->marking_state()->IsMarked(value)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        InvokeMajorGC(i_isolate);
    }
}

pub static ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test_test_info_() {
    *ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2e61);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"ConcurrentAllocationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentRecordRelocSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_e7aa(),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver::<ConcurrentAllocationUninitializedTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/concurrent-allocation-unittest.cc".as_ptr(),
                508,
            ),
            unique_ptr_2e61::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test>,
                >(TestFactoryImpl::<
                    ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test,
                >::internal_new_46fe7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentAllocationUninitializedTest_ConcurrentRecordRelocSlot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentAllocationUninitializedTest::dtor(this as *mut ConcurrentAllocationUninitializedTest);
    }
}
