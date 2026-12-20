// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-barrier-inl.h, src/heap/marking-barrier.cc, src/heap/marking-barrier.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::hash_table::{HashNodeTypedSlots, __hash_iterator};
use crate::lib::memory::{
    UniquePtrMarkingWorklistsLocal, UniquePtrTypedSlots, make_unique_with_args_marking_worklists_local,
};
use crate::lib::optional::{
    OptionalMoveBaseMarkingWorklistsLocal, OptionalStorageBaseMarkingWorklistsLocal, __optional_destruct_base,
    optional, optional_2,
};
use crate::lib::unordered_map::{UnorderedMapTypedSlots, __hash_map_iterator, eq};
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{AccessMode, RecordYoungSlot};
use crate::src::common::ptr_compr::{TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::stats_collector::ConstructCopy;
use crate::src::heap::heap::{Call, Call_2, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_page::{LargePage, NextPage};
use crate::src::heap::large_spaces::{
    Begin, CodeLargeObjectSpace, End, LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace,
    SharedLargeObjectSpace, SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::{MarkingHelper, WorklistTarget};
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase};
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::{MarkingMode, MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::{NewSpace, NewSpaceVtable};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{CodeSpace, OldSpace, PagedSpaceBase, SharedSpace, SharedTrustedSpace, TrustedSpace};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::safepoint::{GlobalSafepoint, IsolateSafepoint};
use crate::src::heap::slot_set::TypedSlots;
use crate::src::heap::spaces::PageIteratorImpl;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, OffHeapCompressedObjectSlot};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, ArrayBufferExtensionAge, JSArrayBuffer};
use crate::src::objects::objects::Object;
use crate::src::objects::slots::TrustedPointerSlot;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::sandbox::isolate::IsolateForSandbox;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier {
    pub heap: *mut Heap,
    pub major_collector: *mut MarkCompactCollector,
    pub minor_collector: *mut MinorMarkSweepCollector,
    pub incremental_marking: *mut IncrementalMarking,
    pub current_worklists: UniquePtrMarkingWorklistsLocal,
    pub shared_heap_worklists: optional_2<MarkingWorklistsLocal, OptionalMoveBaseMarkingWorklistsLocal>,
    pub marking_state: MarkingState,
    pub typed_slots_map: UnorderedMapTypedSlots,
    pub is_compacting: bool,
    pub is_activated: bool,
    pub is_main_thread_barrier: bool,
    pub uses_shared_heap: bool,
    pub is_shared_space_isolate: bool,
    pub marking_mode: MarkingMode,
}

impl MarkingBarrier {
    #[inline]
    pub unsafe fn is_activated(this: *const Self) -> bool { (*this).is_activated }

    #[inline]
    pub unsafe fn is_minor(this: *const Self) -> bool { matches!((*this).marking_mode, MarkingMode::MinorMarking) }

    #[inline]
    pub unsafe fn is_not_major(this: *const Self) -> bool {
        match (*this).marking_mode {
            MarkingMode::MajorMarking => false,
            MarkingMode::NoMarking | MarkingMode::MinorMarking => true,
        }
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap }

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn write_slot<const N: bool, const RECORD_YOUNG: u8>(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
    ) {
        Self::mark_value(this, host, value);
        // When recording slots to young pointers, we need to call RecordSlot even if
        // is_compacting() returns true. This is because is_compacting() simply returns
        // false when there are no evacuation candidates. New space pages are not
        // considered evacuation candidates and may still be relocated.
        if slot.base.address() != 0
            && (!matches!(RecordYoungSlot::record_young_slot(N as u8), RecordYoungSlot::No)
                || Self::is_compacting(this, host))
        {
            MarkCompactCollector::record_slot::<CompressedHeapObjectSlot, RECORD_YOUNG, N>(host, slot, value);
        }
    }

    pub unsafe fn write_slot_protected_pointer_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
        value: TaggedHeapObject,
    ) {
        Self::mark_value(this, host, value);
        // When recording slots to young pointers, we need to call RecordSlot even if
        // is_compacting() returns true. This is because is_compacting() simply returns
        // false when there are no evacuation candidates. New space pages are not
        // considered evacuation candidates and may still be relocated.
        if slot.base.base.address() != 0
            && (!matches!(RecordYoungSlot::record_young_slot(false as u8), RecordYoungSlot::No)
                || Self::is_compacting(this, host))
        {
            MarkCompactCollector::record_slot::<
                OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
                { RecordYoungSlot::No as u8 },
                false,
            >(host, slot, value);
        }
    }

    #[inline]
    pub unsafe fn mark_value(this: *mut Self, host: TaggedHeapObject, value: TaggedHeapObject) {
        if HeapLayout::in_read_only_space(value) {
            return;
        }
        // When shared heap isn't enabled all objects are local, we can just run the
        // local marking barrier. Also from the point-of-view of the shared space
        // isolate (= main isolate) also shared objects are considered local.
        if (*this).uses_shared_heap && !(*this).is_shared_space_isolate {
            let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
            // Check whether incremental marking is enabled for that object's space.
            if !MemoryChunk::is_marking(host_chunk) {
                return;
            }
            let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
            if MemoryChunk::is_black_allocated(value_chunk) {
                return;
            }
            if MemoryChunk::in_writable_shared_space(host_chunk) {
                // Invoking shared marking barrier when storing into shared objects.
                Self::mark_value_shared(this, value);
                return;
            } else if MemoryChunk::in_writable_shared_space(value_chunk) {
                // No marking needed when storing shared objects in local objects.
                return;
            }
        }
        Self::mark_value_local(this, value);
    }

    #[inline]
    pub unsafe fn mark_value_shared(this: *mut Self, value: TaggedHeapObject) {
        // Value is either in read-only space or shared heap.
        // We should only reach this on client isolates (= worker isolates).
        // Mark shared object and push it onto shared heap worklist.
        if MarkingStateBase::<MarkingState, { AccessMode::ATOMIC as i32 }>::try_mark(
            &raw mut (*this).marking_state.base,
            value,
        ) {
            MarkingWorklistsLocal::push(
                optional_2::<MarkingWorklistsLocal, OptionalMoveBaseMarkingWorklistsLocal>::arrow_mut(
                    &raw mut (*this).shared_heap_worklists,
                ),
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn mark_value_local(this: *mut Self, value: TaggedHeapObject) {
        if Self::is_minor(this) {
            // We do not need to insert into RememberedSet<OLD_TO_NEW> here because the
            // C++ marking barrier already does this for us.
            // TODO(v8:13012): Consider updating C++ barriers to respect
            // POINTERS_TO_HERE_ARE_INTERESTING and POINTERS_FROM_HERE_ARE_INTERESTING
            // page flags and make the following branch a DCHECK.
            if HeapLayout::in_young_generation_heap_object(value) {
                MarkingHelper::try_mark_and_push(
                    (*this).heap,
                    (*this).current_worklists.get(),
                    &raw mut (*this).marking_state,
                    WorklistTarget::Regular,
                    value,
                );
            }
        } else {
            // At this point `should_mark_object()` should always succeed here because
            // value has gone through all the necessary filters. However, we do want to
            // push to the right target worklist immediately.
            let target_worklist = MarkingHelper::should_mark_object((*this).heap, value);
            if !target_worklist.to_bool() {
                return;
            }
            MarkingHelper::try_mark_and_push(
                (*this).heap,
                (*this).current_worklists.get(),
                &raw mut (*this).marking_state,
                *optional::<WorklistTarget>::value(&raw const target_worklist),
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn is_compacting(this: *const Self, object: TaggedHeapObject) -> bool {
        if (*this).is_compacting {
            return true;
        }
        OptionalStorageBaseMarkingWorklistsLocal::has_value_2(
            &raw const (*this).shared_heap_worklists.base.base.base.base.base,
        ) && HeapLayout::in_writable_shared_space(object)
    }

    pub unsafe fn construct(this: *mut Self, local_heap: *mut LocalHeap) {
        (*this).heap = LocalHeap::heap(local_heap);
        (*this).major_collector = Heap::mark_compact_collector((*this).heap);
        (*this).minor_collector = Heap::minor_mark_sweep_collector((*this).heap);
        (*this).incremental_marking = Heap::incremental_marking((*this).heap);
        (*this).current_worklists = UniquePtrMarkingWorklistsLocal::new();
        optional_2::<MarkingWorklistsLocal, OptionalMoveBaseMarkingWorklistsLocal>::construct(
            &raw mut (*this).shared_heap_worklists,
        );
        (*this).marking_state = MarkingState::new(Self::isolate(this));
        (*this).typed_slots_map = UnorderedMapTypedSlots::new();
        (*this).is_compacting = false;
        (*this).is_activated = false;
        (*this).is_main_thread_barrier = LocalHeap::is_main_thread(local_heap);
        (*this).uses_shared_heap = Isolate::has_shared_space(Self::isolate(this));
        (*this).is_shared_space_isolate = Isolate::is_shared_space_isolate(Self::isolate(this));
        (*this).marking_mode = MarkingMode::NoMarking;
    }
}

impl ConstructCopy<*mut LocalHeap> for MarkingBarrier {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::construct(this, local_heap)
    }
}

impl MarkingBarrier {
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapTypedSlots::destroy_2(&raw mut (*this).typed_slots_map);
        optional_2::<MarkingWorklistsLocal, OptionalMoveBaseMarkingWorklistsLocal>::destroy(
            &raw mut (*this).shared_heap_worklists,
        );
        UniquePtrMarkingWorklistsLocal::destroy_2::<()>(&raw mut (*this).current_worklists);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MarkingBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MarkingBarrier::destroy(this) }
}

impl MarkingBarrier {
    pub unsafe fn write(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        // An indirect pointer slot can only contain a Smi if it is uninitialized (in
        // which case the vaue will be Smi::zero()). However, at this point the slot
        // must have been initialized because it was just written to.
        // During deserialization, the referenced object may not yet have been
        // published. We can still mark it here.
        let value = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            TrustedPointerSlot::relaxed_load_allow_unpublished(
                &raw const slot,
                IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
            ),
        );
        // If the host is in shared space, the target must be in the shared trusted
        // space. No other edges indirect pointers are currently possible in shared
        // space.
        if HeapLayout::in_read_only_space(value) {
            return;
        }
        if (*this).uses_shared_heap && !(*this).is_shared_space_isolate {
            if HeapLayout::in_writable_shared_space(value) {
                // References to the shared trusted space may only originate from the
                // shared space.
                check!(HeapLayout::in_writable_shared_space(host), c"HeapLayout::InWritableSharedSpace(host)");
                Self::mark_value_shared(this, value);
            } else {
                Self::mark_value_local(this, value);
            }
        } else {
            Self::mark_value_local(this, value);
        }
        // We don't need to record a slot here because the entries in the pointer
        // tables are not compacted and because the pointers stored in the table
        // entries are updated after compacting GC.
    }

    /// Only usable when there's no valid JS host object for this write, e.g., when
    /// value is held alive from a global handle.
    pub unsafe fn write_without_host(this: *mut Self, value: TaggedHeapObject) {
        // Without a shared heap and on the shared space isolate (= main isolate) all
        // objects are considered local.
        if (*this).uses_shared_heap && !(*this).is_shared_space_isolate {
            // On client isolates (= worker isolates) shared values can be ignored.
            if HeapLayout::in_writable_shared_space(value) {
                return;
            }
        }
        if HeapLayout::in_read_only_space(value) {
            return;
        }
        Self::mark_value_local(this, value);
    }

    pub unsafe fn write_instruction_stream(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        reloc_info: *mut RelocInfo,
        value: TaggedHeapObject,
    ) {
        Self::mark_value(this, host.base, value);
        if (*this).is_compacting {
            if (*this).is_main_thread_barrier {
                // An optimization to avoid allocating additional typed slots for the
                // main thread.
                MarkCompactCollector::record_reloc_slot(host, reloc_info, value);
            } else {
                Self::record_reloc_slot(this, host, reloc_info, value);
            }
        }
    }

    pub unsafe fn write_js_array_buffer(
        this: *mut Self,
        host: Tagged<JSArrayBuffer>,
        extension: *mut ArrayBufferExtension,
    ) {
        if Self::is_minor(this) {
            if matches!(ArrayBufferExtension::age(extension), ArrayBufferExtensionAge::Young) {
                ArrayBufferExtension::young_mark(extension);
            }
        } else {
            ArrayBufferExtension::mark(extension);
        }
    }

    pub unsafe fn record_reloc_slot(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        target: TaggedHeapObject,
    ) {
        if !MarkCompactCollector::should_record_reloc_slot(host, rinfo, target) {
            return;
        }
        let info = MarkCompactCollector::process_reloc_info(host, rinfo, target);
        let typed_slots =
            UnorderedMapTypedSlots::index(&raw mut (*this).typed_slots_map, &raw const info.page_metadata);
        if !(*typed_slots).to_bool() {
            UniquePtrTypedSlots::reset_typed_slots(
                typed_slots,
                rt::new_at(rt::operator_new(size_of::<TypedSlots>()) as *mut TypedSlots, TypedSlots::new()),
            );
        }
        TypedSlots::insert((*typed_slots).arrow(), info.slot_type, info.offset);
    }
}

pub unsafe fn set_generation_page_flags<Space: Copy, T: Copy, U: Copy>(space: *mut Space, marking_mode: MarkingMode)
where
    T: Begin<U> + End<U>,
    U: NextPage<*mut U>,
{
    let mut begin = <T as Begin<U>>::begin(space as *mut T);
    let end = <T as End<U>>::end(space as *mut T);
    while begin.ne(end) {
        let p = PageIteratorImpl::<U, *mut U>::deref(&raw mut begin);
        MutablePage::set_old_generation_page_flags(p as *mut MutablePage, marking_mode);
        PageIteratorImpl::<U, *mut U>::inc(&raw mut begin);
    }
}

pub unsafe fn set_generation_page_flags_new_large_object_space(
    space: *mut NewLargeObjectSpace,
    marking_mode: MarkingMode,
) {
    let mut begin = LargeObjectSpace::begin(space as *mut LargeObjectSpace);
    let end = LargeObjectSpace::end(space as *mut LargeObjectSpace);
    while begin.ne(end) {
        let p = PageIteratorImpl::<LargePage, *mut LargePage>::deref(&raw mut begin);
        MutablePage::set_young_generation_page_flags(p as *mut MutablePage, marking_mode);
        PageIteratorImpl::<LargePage, *mut LargePage>::inc(&raw mut begin);
    }
}

pub unsafe fn set_generation_page_flags_new_space(space: *mut NewSpace, marking_mode: MarkingMode) {
    let mut begin: PageIteratorImpl<NormalPage, *mut NormalPage> =
        ((**(space as *const *const NewSpaceVtable)).begin)(space);
    let end: PageIteratorImpl<NormalPage, *mut NormalPage> = ((**(space as *const *const NewSpaceVtable)).end)(space);
    while begin.ne(end) {
        let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin);
        MutablePage::set_young_generation_page_flags(p as *mut MutablePage, marking_mode);
        PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
    }
}

pub unsafe fn activate_space<Space: Copy, T: Copy, U: Copy>(space: *mut Space, marking_mode: MarkingMode)
where
    T: Begin<U> + End<U>,
    U: NextPage<*mut U>,
{
    set_generation_page_flags::<Space, T, U>(space, marking_mode);
}

pub unsafe fn activate_space_new_large_object_space(space: *mut NewLargeObjectSpace, marking_mode: MarkingMode) {
    set_generation_page_flags_new_large_object_space(space, marking_mode);
}

pub unsafe fn activate_space_new_space(space: *mut NewSpace, marking_mode: MarkingMode) {
    set_generation_page_flags_new_space(space, marking_mode);
}

pub unsafe fn deactivate_space<Space: Copy, T: Copy, U: Copy>(space: *mut Space)
where
    T: Begin<U> + End<U>,
    U: NextPage<*mut U>,
{
    set_generation_page_flags::<Space, T, U>(space, MarkingMode::NoMarking);
}

pub unsafe fn deactivate_space_new_large_object_space(space: *mut NewLargeObjectSpace) {
    set_generation_page_flags_new_large_object_space(space, MarkingMode::NoMarking);
}

pub unsafe fn deactivate_space_new_space(space: *mut NewSpace) {
    set_generation_page_flags_new_space(space, MarkingMode::NoMarking);
}

pub unsafe fn activate_spaces(heap: *mut Heap, marking_mode: MarkingMode) {
    activate_space::<OldSpace, PagedSpaceBase, NormalPage>(Heap::old_space(heap), marking_mode);
    activate_space::<OldLargeObjectSpace, LargeObjectSpace, LargePage>(Heap::lo_space(heap), marking_mode);
    if !Heap::new_space(heap).is_null() {
        activate_space_new_space(Heap::new_space(heap), marking_mode);
    }
    activate_space_new_large_object_space(Heap::new_lo_space(heap), marking_mode);
    {
        let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
        activate_space::<CodeSpace, PagedSpaceBase, NormalPage>(Heap::code_space(heap), marking_mode);
        activate_space::<CodeLargeObjectSpace, LargeObjectSpace, LargePage>(Heap::code_lo_space(heap), marking_mode);
    }
    if matches!(marking_mode, MarkingMode::MajorMarking) {
        if !Heap::shared_space(heap).is_null() {
            activate_space::<SharedSpace, PagedSpaceBase, NormalPage>(Heap::shared_space(heap), marking_mode);
        }
        if !Heap::shared_lo_space(heap).is_null() {
            activate_space::<SharedLargeObjectSpace, LargeObjectSpace, LargePage>(
                Heap::shared_lo_space(heap),
                marking_mode,
            );
        }
        if !Heap::shared_trusted_space(heap).is_null() {
            activate_space::<SharedTrustedSpace, PagedSpaceBase, NormalPage>(
                Heap::shared_trusted_space(heap),
                marking_mode,
            );
        }
        if !Heap::shared_trusted_lo_space(heap).is_null() {
            activate_space::<SharedTrustedLargeObjectSpace, LargeObjectSpace, LargePage>(
                Heap::shared_trusted_lo_space(heap),
                marking_mode,
            );
        }
    }
    activate_space::<TrustedSpace, PagedSpaceBase, NormalPage>(Heap::trusted_space(heap), marking_mode);
    activate_space::<TrustedLargeObjectSpace, LargeObjectSpace, LargePage>(Heap::trusted_lo_space(heap), marking_mode);
}

pub unsafe fn deactivate_spaces(heap: *mut Heap, marking_mode: MarkingMode) {
    deactivate_space::<OldSpace, PagedSpaceBase, NormalPage>(Heap::old_space(heap));
    deactivate_space::<OldLargeObjectSpace, LargeObjectSpace, LargePage>(Heap::lo_space(heap));
    if !Heap::new_space(heap).is_null() {
        deactivate_space_new_space(Heap::new_space(heap));
    }
    deactivate_space_new_large_object_space(Heap::new_lo_space(heap));
    {
        let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
        deactivate_space::<CodeSpace, PagedSpaceBase, NormalPage>(Heap::code_space(heap));
        deactivate_space::<CodeLargeObjectSpace, LargeObjectSpace, LargePage>(Heap::code_lo_space(heap));
    }
    if matches!(marking_mode, MarkingMode::MajorMarking) {
        if !Heap::shared_space(heap).is_null() {
            deactivate_space::<SharedSpace, PagedSpaceBase, NormalPage>(Heap::shared_space(heap));
        }
        if !Heap::shared_lo_space(heap).is_null() {
            deactivate_space::<SharedLargeObjectSpace, LargeObjectSpace, LargePage>(Heap::shared_lo_space(heap));
        }
        if !Heap::shared_trusted_space(heap).is_null() {
            deactivate_space::<SharedTrustedSpace, PagedSpaceBase, NormalPage>(Heap::shared_trusted_space(heap));
        }
        if !Heap::shared_trusted_lo_space(heap).is_null() {
            deactivate_space::<SharedTrustedLargeObjectSpace, LargeObjectSpace, LargePage>(
                Heap::shared_trusted_lo_space(heap),
            );
        }
    }
    deactivate_space::<TrustedSpace, PagedSpaceBase, NormalPage>(Heap::trusted_space(heap));
    deactivate_space::<TrustedLargeObjectSpace, LargeObjectSpace, LargePage>(Heap::trusted_lo_space(heap));
}

impl MarkingBarrier {
    pub unsafe fn activate_all(heap: *mut Heap, is_compacting: bool) {
        activate_spaces(heap, MarkingMode::MajorMarking);
        IsolateSafepoint::iterate_local_heaps::<MarkingBarrierActivateAllClosure>(
            Heap::safepoint(heap),
            MarkingBarrierActivateAllClosure { is_compacting },
        );
        if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
            GlobalSafepoint::iterate_client_isolates::<MarkingBarrierActivateAllClosure_3>(
                Isolate::global_safepoint(Heap::isolate(heap)),
                MarkingBarrierActivateAllClosure_3 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrierActivateAllClosure {
    pub is_compacting: bool,
}

impl MarkingBarrierActivateAllClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::activate(
            LocalHeap::marking_barrier(local_heap),
            (*this).is_compacting,
            MarkingMode::MajorMarking,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrierActivateAllClosure_3 {
    pub _empty: u8,
}

impl MarkingBarrierActivateAllClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        // Force the record_write builtin into the incremental marking code
        // path.
        Heap::set_is_shared_marking_flag(Isolate::heap(client), true);
        IsolateSafepoint::iterate_local_heaps::<MarkingBarrierActivateAllClosure_2>(
            Heap::safepoint(Isolate::heap(client)),
            MarkingBarrierActivateAllClosure_2 { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrierActivateAllClosure_2 {
    pub _empty: u8,
}

impl MarkingBarrierActivateAllClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::activate_shared(LocalHeap::marking_barrier(local_heap));
    }
}

impl Call_2 for MarkingBarrierActivateAllClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrierActivateAllClosure::call(this, local_heap)
    }
}

impl Call for MarkingBarrierActivateAllClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) { MarkingBarrierActivateAllClosure_3::call(this, client) }
}

impl Call_2 for MarkingBarrierActivateAllClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrierActivateAllClosure_2::call(this, local_heap)
    }
}

impl MarkingBarrier {
    pub unsafe fn activate_young(heap: *mut Heap) {
        activate_spaces(heap, MarkingMode::MinorMarking);
        IsolateSafepoint::iterate_local_heaps::<ActivateYoungClosure>(
            Heap::safepoint(heap),
            ActivateYoungClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivateYoungClosure {
    pub _empty: u8,
}

impl ActivateYoungClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::activate(LocalHeap::marking_barrier(local_heap), false, MarkingMode::MinorMarking);
    }
}

impl Call_2 for ActivateYoungClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) { ActivateYoungClosure::call(this, local_heap) }
}

impl MarkingBarrier {
    pub unsafe fn activate(this: *mut Self, is_compacting: bool, marking_mode: MarkingMode) {
        (*this).is_compacting = is_compacting;
        (*this).marking_mode = marking_mode;
        UniquePtrMarkingWorklistsLocal::assign_move_unique_ptr_move(
            &raw mut (*this).current_worklists,
            &mut rt::scoped(make_unique_with_args_marking_worklists_local(if Self::is_minor(this) {
                MinorMarkSweepCollector::marking_worklists((*this).minor_collector)
            } else {
                MarkCompactCollector::marking_worklists((*this).major_collector)
            }))
            .0,
        );
        (*this).is_activated = true;
    }

    pub unsafe fn activate_shared(this: *mut Self) {
        let shared_isolate = Isolate::shared_space_isolate(Self::isolate(this));
        optional_2::<MarkingWorklistsLocal, OptionalMoveBaseMarkingWorklistsLocal>::emplace_marking_worklists(
            &raw mut (*this).shared_heap_worklists,
            &mut MarkCompactCollector::marking_worklists(Heap::mark_compact_collector(Isolate::heap(shared_isolate))),
        );
    }

    pub unsafe fn deactivate_all(heap: *mut Heap) {
        deactivate_spaces(heap, MarkingMode::MajorMarking);
        IsolateSafepoint::iterate_local_heaps::<MarkingBarrierDeactivateAllClosure>(
            Heap::safepoint(heap),
            MarkingBarrierDeactivateAllClosure { _empty: 0 },
        );
        if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
            GlobalSafepoint::iterate_client_isolates::<MarkingBarrierDeactivateAllClosure_3>(
                Isolate::global_safepoint(Heap::isolate(heap)),
                MarkingBarrierDeactivateAllClosure_3 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrierDeactivateAllClosure {
    pub _empty: u8,
}

impl MarkingBarrierDeactivateAllClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::deactivate(LocalHeap::marking_barrier(local_heap));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrierDeactivateAllClosure_3 {
    pub _empty: u8,
}

impl MarkingBarrierDeactivateAllClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::set_is_shared_marking_flag(Isolate::heap(client), false);
        IsolateSafepoint::iterate_local_heaps::<MarkingBarrierDeactivateAllClosure_2>(
            Heap::safepoint(Isolate::heap(client)),
            MarkingBarrierDeactivateAllClosure_2 { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrierDeactivateAllClosure_2 {
    pub _empty: u8,
}

impl MarkingBarrierDeactivateAllClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::deactivate_shared(LocalHeap::marking_barrier(local_heap));
    }
}

impl Call_2 for MarkingBarrierDeactivateAllClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrierDeactivateAllClosure::call(this, local_heap)
    }
}

impl Call for MarkingBarrierDeactivateAllClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) { MarkingBarrierDeactivateAllClosure_3::call(this, client) }
}

impl Call_2 for MarkingBarrierDeactivateAllClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrierDeactivateAllClosure_2::call(this, local_heap)
    }
}

impl MarkingBarrier {
    pub unsafe fn deactivate_young(heap: *mut Heap) {
        deactivate_spaces(heap, MarkingMode::MinorMarking);
        IsolateSafepoint::iterate_local_heaps::<DeactivateYoungClosure>(
            Heap::safepoint(heap),
            DeactivateYoungClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeactivateYoungClosure {
    pub _empty: u8,
}

impl DeactivateYoungClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::deactivate(LocalHeap::marking_barrier(local_heap));
    }
}

impl Call_2 for DeactivateYoungClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) { DeactivateYoungClosure::call(this, local_heap) }
}

impl MarkingBarrier {
    pub unsafe fn deactivate(this: *mut Self) {
        (*this).is_activated = false;
        (*this).is_compacting = false;
        (*this).marking_mode = MarkingMode::NoMarking;
        UniquePtrMarkingWorklistsLocal::reset::<()>(
            &raw mut (*this).current_worklists,
            std::ptr::null_mut::<MarkingWorklistsLocal>(),
        );
    }

    pub unsafe fn deactivate_shared(this: *mut Self) {
        __optional_destruct_base::<MarkingWorklistsLocal>::reset(
            &raw mut (*this).shared_heap_worklists.base.base.base.base.base.base,
        );
    }

    pub unsafe fn publish_all(heap: *mut Heap) {
        IsolateSafepoint::iterate_local_heaps::<MarkingBarrierPublishAllClosure>(
            Heap::safepoint(heap),
            MarkingBarrierPublishAllClosure { _empty: 0 },
        );
        if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
            GlobalSafepoint::iterate_client_isolates::<MarkingBarrierPublishAllClosure_3>(
                Isolate::global_safepoint(Heap::isolate(heap)),
                MarkingBarrierPublishAllClosure_3 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrierPublishAllClosure {
    pub _empty: u8,
}

impl MarkingBarrierPublishAllClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::publish_if_needed(LocalHeap::marking_barrier(local_heap));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrierPublishAllClosure_3 {
    pub _empty: u8,
}

impl MarkingBarrierPublishAllClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        IsolateSafepoint::iterate_local_heaps::<MarkingBarrierPublishAllClosure_2>(
            Heap::safepoint(Isolate::heap(client)),
            MarkingBarrierPublishAllClosure_2 { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrierPublishAllClosure_2 {
    pub _empty: u8,
}

impl MarkingBarrierPublishAllClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::publish_shared_if_needed(LocalHeap::marking_barrier(local_heap));
    }
}

impl Call_2 for MarkingBarrierPublishAllClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrierPublishAllClosure::call(this, local_heap)
    }
}

impl Call for MarkingBarrierPublishAllClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) { MarkingBarrierPublishAllClosure_3::call(this, client) }
}

impl Call_2 for MarkingBarrierPublishAllClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrierPublishAllClosure_2::call(this, local_heap)
    }
}

impl MarkingBarrier {
    pub unsafe fn publish_young(heap: *mut Heap) {
        IsolateSafepoint::iterate_local_heaps::<PublishYoungClosure>(
            Heap::safepoint(heap),
            PublishYoungClosure { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublishYoungClosure {
    pub _empty: u8,
}

impl PublishYoungClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        MarkingBarrier::publish_if_needed(LocalHeap::marking_barrier(local_heap));
    }
}

impl Call_2 for PublishYoungClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) { PublishYoungClosure::call(this, local_heap) }
}

impl MarkingBarrier {
    pub unsafe fn publish_if_needed(this: *mut Self) {
        if (*this).is_activated {
            MarkingWorklistsLocal::publish((*this).current_worklists.arrow());
            let mut begin = UnorderedMapTypedSlots::begin(&raw mut (*this).typed_slots_map);
            let end = UnorderedMapTypedSlots::end(&raw mut (*this).typed_slots_map);
            while !eq::<*mut MutablePage, UniquePtrTypedSlots>(begin, end) {
                {
                    let it = begin.deref();
                    let memory_chunk = (*it).first;
                    // Access to TypeSlots need to be protected, since LocalHeaps might
                    // publish code in the background thread.
                    let _guard = rt::scoped(LockGuard::<Mutex>::from_mutex(MutablePage::mutex(memory_chunk)));
                    let typed_slots = &raw mut (*it).second;
                    RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::merge_typed(
                        memory_chunk,
                        UniquePtrTypedSlots::new_move(typed_slots),
                    );
                }
                __hash_map_iterator::<__hash_iterator<*mut HashNodeTypedSlots>>::inc(&raw mut begin);
            }
            UnorderedMapTypedSlots::clear(&raw mut (*this).typed_slots_map);
        }
    }

    pub unsafe fn publish_shared_if_needed(this: *mut Self) {
        if optional_2::<MarkingWorklistsLocal, OptionalMoveBaseMarkingWorklistsLocal>::to_bool_2(
            &raw const (*this).shared_heap_worklists,
        ) {
            MarkingWorklistsLocal::publish(
                optional_2::<MarkingWorklistsLocal, OptionalMoveBaseMarkingWorklistsLocal>::arrow_mut(
                    &raw mut (*this).shared_heap_worklists,
                ),
            );
        }
    }

    pub unsafe fn is_current_marking_barrier(this: *mut Self, verification_candidate: TaggedHeapObject) -> bool {
        WriteBarrier::current_marking_barrier(verification_candidate) == this
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { Heap::isolate((*this).heap) }
}
