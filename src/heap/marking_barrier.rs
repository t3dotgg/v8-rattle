// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-barrier-inl.h, src/heap/marking-barrier.cc, src/heap/marking-barrier.h

use std::ptr;
use crate::include::v8_maybe::Dtor;
use crate::lib::memory::{Ctor, default_delete, make_unique_with_args_marking_worklists_local, unique_ptr};
use crate::lib::optional::{OptionalMarkingWorklistsLocal, __optional_destruct_base, __optional_storage_base, optional};
use crate::lib::unordered_map::{UnorderedMapTypedSlots, __hash_map_iterator, eq};
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{AccessMode, RecordYoungSlot};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::{Begin, End, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_spaces::{LargeObjectSpace, NewLargeObjectSpace};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::{MarkingHelper, WorklistTarget};
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase};
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::{MarkingMode, MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::safepoint::{GlobalSafepoint, IsolateSafepoint};
use crate::src::heap::slot_set::TypedSlots;
use crate::src::heap::spaces::{LargePageIterator, NextPage, PageIterator, PageIteratorImpl};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, ProtectedPointerSlot};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, ArrayBufferExtensionAge, JSArrayBuffer};
use crate::src::objects::objects::Object;
use crate::src::objects::slots::TrustedPointerSlot;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::sandbox::isolate::IsolateForSandbox;
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::AllocationSpace, src::heap::base_page::BasePage, src::heap::base_space::BaseSpace};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier {
    pub heap: *mut Heap,
    pub major_collector: *mut MarkCompactCollector,
    pub minor_collector: *mut MinorMarkSweepCollector,
    pub incremental_marking: *mut IncrementalMarking,
    pub current_worklists: unique_ptr<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>,
    pub shared_heap_worklists: OptionalMarkingWorklistsLocal,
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

    pub unsafe fn write_slot<const RECORD_YOUNG: u8, const N: bool>(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
    ) {
        // DCHECK(is_current_marking_barrier(host));
        // DCHECK(is_activated || shared_heap_worklists.has_value());
        // DCHECK(MemoryChunk::from_heap_object(host)->is_marking());
        Self::mark_value(this, host, value);
        // When recording slots to young pointers, we need to call RecordSlot even if
        // is_compacting() returns true. This is because is_compacting() simply returns
        // false when there are no evacuation candidates. New space pages are not
        // considered evacuation candidates and may still be relocated.
        if slot.base.address() != 0
            && (!matches!(RecordYoungSlot::from_raw(N as u8), RecordYoungSlot::No) || Self::is_compacting(this, host))
        {
            MarkCompactCollector::record_slot::<_, RECORD_YOUNG, N>(host, slot, value);
        }
    }

    pub unsafe fn write_slot_protected_pointer_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: ProtectedPointerSlot,
        value: TaggedHeapObject,
    ) {
        // DCHECK(is_current_marking_barrier(host));
        // DCHECK(is_activated || shared_heap_worklists.has_value());
        // DCHECK(MemoryChunk::from_heap_object(host)->is_marking());
        Self::mark_value(this, host, value);
        // When recording slots to young pointers, we need to call RecordSlot even if
        // is_compacting() returns true. This is because is_compacting() simply returns
        // false when there are no evacuation candidates. New space pages are not
        // considered evacuation candidates and may still be relocated.
        if slot.base.base.address() != 0
            && (!matches!(RecordYoungSlot::from_raw(false as u8), RecordYoungSlot::No)
                || Self::is_compacting(this, host))
        {
            MarkCompactCollector::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(host, slot, value);
        }
    }

    #[inline]
    pub unsafe fn mark_value(this: *mut Self, host: TaggedHeapObject, value: TaggedHeapObject) {
        if HeapLayout::in_read_only_space(value) {
            return;
        }
        rt::dcheck!(Self::is_current_marking_barrier(this, host));
        // DCHECK(is_activated || shared_heap_worklists.has_value());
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
        rt::dcheck!(!HeapLayout::in_writable_shared_space(host) || (*this).is_shared_space_isolate);
        rt::dcheck!(!HeapLayout::in_writable_shared_space(value) || (*this).is_shared_space_isolate);
        rt::dcheck!((*this).is_activated);
        Self::mark_value_local(this, value);
    }

    #[inline]
    pub unsafe fn mark_value_shared(this: *mut Self, value: TaggedHeapObject) {
        // Value is either in read-only space or shared heap.
        rt::dcheck!(HeapLayout::in_any_shared_space(value));
        // We should only reach this on client isolates (= worker isolates).
        rt::dcheck!(!(*this).is_shared_space_isolate);
        // DCHECK(shared_heap_worklists.has_value());
        // Mark shared object and push it onto shared heap worklist.
        if MarkingStateBase::<MarkingState, { AccessMode::ATOMIC as i32 }>::try_mark(
            &raw mut (*this).marking_state.base,
            value,
        ) {
            MarkingWorklistsLocal::push(
                OptionalMarkingWorklistsLocal::arrow_mut(&raw mut (*this).shared_heap_worklists),
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn mark_value_local(this: *mut Self, value: TaggedHeapObject) {
        rt::dcheck!(!HeapLayout::in_read_only_space(value));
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
                *optional::value(&raw const target_worklist),
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn is_compacting(this: *const Self, object: TaggedHeapObject) -> bool {
        if (*this).is_compacting {
            // DCHECK(is_major());
            return true;
        }
        __optional_storage_base::<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>::has_value(
            &raw const (*this).shared_heap_worklists.base.base.base.base.base,
        ) && HeapLayout::in_writable_shared_space(object)
    }

    pub unsafe fn construct(this: *mut Self, local_heap: *mut LocalHeap) {
        (*this).heap = LocalHeap::heap(local_heap);
        (*this).major_collector = Heap::mark_compact_collector((*this).heap);
        (*this).minor_collector = Heap::minor_mark_sweep_collector((*this).heap);
        (*this).incremental_marking = Heap::incremental_marking((*this).heap);
        (*this).current_worklists = unique_ptr::new();
        OptionalMarkingWorklistsLocal::construct(&raw mut (*this).shared_heap_worklists);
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

rt::forward!(MarkingBarrier as Ctor<*mut LocalHeap>: ctor(this: *mut Self, local_heap: *mut LocalHeap) = Self::construct);

impl MarkingBarrier {
    pub unsafe fn destroy(this: *mut Self) {
        // DCHECK(typed_slots_map.empty());
        UnorderedMapTypedSlots::destroy_2(&raw mut (*this).typed_slots_map);
        OptionalMarkingWorklistsLocal::destroy(&raw mut (*this).shared_heap_worklists);
        unique_ptr::<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>::destroy_2::<()>(
            &raw mut (*this).current_worklists,
        );
    }
}

rt::forward!(MarkingBarrier as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl MarkingBarrier {
    pub unsafe fn write(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        rt::dcheck!(Self::is_current_marking_barrier(this, host));
        // DCHECK(is_activated || shared_heap_worklists.has_value());
        rt::dcheck!(MemoryChunk::is_marking(MemoryChunk::from_heap_object_heap_object(host)));
        // An indirect pointer slot can only contain a Smi if it is uninitialized (in
        // which case the vaue will be Smi::zero()). However, at this point the slot
        // must have been initialized because it was just written to.
        // During deserialization, the referenced object may not yet have been
        // published. We can still mark it here.
        let value =
            cast::<HeapObject, Object, _, TaggedHeapObject>(TrustedPointerSlot::relaxed_load_allow_unpublished(
                &raw const slot,
                IsolateForSandbox::new(Self::isolate(this)),
            ));
        // If the host is in shared space, the target must be in the shared trusted
        // space. No other edges indirect pointers are currently possible in shared
        // space.
        rt::dcheck!(
            !HeapLayout::in_writable_shared_space(host)
                || matches!(
                    BaseSpace::identity(BasePage::owner(MemoryChunk::metadata(
                        MemoryChunk::from_heap_object_heap_object(value)
                    ))),
                    AllocationSpace::SHARED_TRUSTED_SPACE
                )
        );
        if HeapLayout::in_read_only_space(value) {
            return;
        }
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(value));
        if (*this).uses_shared_heap && !(*this).is_shared_space_isolate {
            if HeapLayout::in_writable_shared_space(value) {
                // References to the shared trusted space may only originate from the
                // shared space.
                check!(HeapLayout::in_writable_shared_space(host), c"HeapLayout::InWritableSharedSpace(host)");
                rt::dcheck!(BasePage::is_trusted(MemoryChunk::metadata(MemoryChunk::from_heap_object_heap_object(
                    value
                ))));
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
        rt::dcheck!((*this).is_main_thread_barrier);
        rt::dcheck!((*this).is_activated);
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
        rt::dcheck!(Self::is_current_marking_barrier(this, host.base));
        rt::dcheck!(!HeapLayout::in_writable_shared_space(host.base));
        // DCHECK(is_activated || shared_heap_worklists.has_value());
        // DCHECK(MemoryChunk::from_heap_object(host)->is_marking());
        Self::mark_value(this, host.base, value);
        if (*this).is_compacting {
            // DCHECK(is_major());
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
        rt::dcheck!(Self::is_current_marking_barrier(this, host.base));
        rt::dcheck!(!HeapLayout::in_writable_shared_space(host.base));
        rt::dcheck!((*this).is_activated);
        if Self::is_minor(this) {
            if matches!(ArrayBufferExtension::age(extension), ArrayBufferExtensionAge::Young) {
                rt::dcheck!(HeapLayout::in_young_generation_heap_object(host.base));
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
        rt::dcheck!(Self::is_current_marking_barrier(this, host.base));
        if !MarkCompactCollector::should_record_reloc_slot(host, rinfo, target) {
            return;
        }
        let info = MarkCompactCollector::process_reloc_info(host, rinfo, target);
        let typed_slots =
            UnorderedMapTypedSlots::index_copy_3(&raw mut (*this).typed_slots_map, &raw const info.page_metadata);
        if !(*typed_slots).to_bool() {
            unique_ptr::<TypedSlots, default_delete<TypedSlots>>::reset_ptr::<(), (), ()>(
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
        let p = PageIteratorImpl::deref(&raw mut begin);
        MutablePage::set_old_generation_page_flags(p as *mut MutablePage, marking_mode);
        PageIteratorImpl::<U, *mut U>::inc(&raw mut begin);
    }
}

pub unsafe fn set_generation_page_flags_new_large_object_space(
    space: *mut NewLargeObjectSpace,
    marking_mode: MarkingMode,
) {
    let mut begin = LargeObjectSpace::begin_mut(space as *mut LargeObjectSpace);
    let end = LargeObjectSpace::end_mut(space as *mut LargeObjectSpace);
    while begin.ne(end) {
        let p = LargePageIterator::deref(&raw mut begin);
        // DCHECK(p->is_large());
        MutablePage::set_young_generation_page_flags(p as *mut MutablePage, marking_mode);
        LargePageIterator::inc(&raw mut begin);
    }
}

pub unsafe fn set_generation_page_flags_new_space(space: *mut NewSpace, marking_mode: MarkingMode) {
    let mut begin = NewSpace::begin(space);
    let end = NewSpace::end(space);
    while begin.ne(end) {
        let p = PageIterator::deref(&raw mut begin);
        MutablePage::set_young_generation_page_flags(p as *mut MutablePage, marking_mode);
        PageIterator::inc(&raw mut begin);
    }
}

pub unsafe fn activate_space<Space: Copy, T: Copy, U: Copy>(space: *mut Space, marking_mode: MarkingMode)
where
    T: Begin<U> + End<U>,
    U: NextPage<*mut U>,
{
    set_generation_page_flags::<_, T, U>(space, marking_mode);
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
    set_generation_page_flags::<_, T, U>(space, MarkingMode::NoMarking);
}

pub unsafe fn deactivate_space_new_large_object_space(space: *mut NewLargeObjectSpace) {
    set_generation_page_flags_new_large_object_space(space, MarkingMode::NoMarking);
}

pub unsafe fn deactivate_space_new_space(space: *mut NewSpace) {
    set_generation_page_flags_new_space(space, MarkingMode::NoMarking);
}

pub unsafe fn activate_spaces(heap: *mut Heap, marking_mode: MarkingMode) {
    activate_space::<_, PagedSpaceBase, _>(Heap::old_space(heap), marking_mode);
    activate_space::<_, LargeObjectSpace, _>(Heap::lo_space(heap), marking_mode);
    if !Heap::new_space(heap).is_null() {
        // DCHECK(!v8_flags.sticky_mark_bits);
        activate_space_new_space(Heap::new_space(heap), marking_mode);
    }
    activate_space_new_large_object_space(Heap::new_lo_space(heap), marking_mode);
    {
        let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
        activate_space::<_, PagedSpaceBase, _>(Heap::code_space(heap), marking_mode);
        activate_space::<_, LargeObjectSpace, _>(Heap::code_lo_space(heap), marking_mode);
    }
    if matches!(marking_mode, MarkingMode::MajorMarking) {
        if !Heap::shared_space(heap).is_null() {
            activate_space::<_, PagedSpaceBase, _>(Heap::shared_space(heap), marking_mode);
        }
        if !Heap::shared_lo_space(heap).is_null() {
            activate_space::<_, LargeObjectSpace, _>(Heap::shared_lo_space(heap), marking_mode);
        }
        if !Heap::shared_trusted_space(heap).is_null() {
            activate_space::<_, PagedSpaceBase, _>(Heap::shared_trusted_space(heap), marking_mode);
        }
        if !Heap::shared_trusted_lo_space(heap).is_null() {
            activate_space::<_, LargeObjectSpace, _>(Heap::shared_trusted_lo_space(heap), marking_mode);
        }
    }
    activate_space::<_, PagedSpaceBase, _>(Heap::trusted_space(heap), marking_mode);
    activate_space::<_, LargeObjectSpace, _>(Heap::trusted_lo_space(heap), marking_mode);
}

pub unsafe fn deactivate_spaces(heap: *mut Heap, marking_mode: MarkingMode) {
    deactivate_space::<_, PagedSpaceBase, _>(Heap::old_space(heap));
    deactivate_space::<_, LargeObjectSpace, _>(Heap::lo_space(heap));
    if !Heap::new_space(heap).is_null() {
        // DCHECK(!v8_flags.sticky_mark_bits);
        deactivate_space_new_space(Heap::new_space(heap));
    }
    deactivate_space_new_large_object_space(Heap::new_lo_space(heap));
    {
        let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".as_ptr()));
        deactivate_space::<_, PagedSpaceBase, _>(Heap::code_space(heap));
        deactivate_space::<_, LargeObjectSpace, _>(Heap::code_lo_space(heap));
    }
    if matches!(marking_mode, MarkingMode::MajorMarking) {
        if !Heap::shared_space(heap).is_null() {
            deactivate_space::<_, PagedSpaceBase, _>(Heap::shared_space(heap));
        }
        if !Heap::shared_lo_space(heap).is_null() {
            deactivate_space::<_, LargeObjectSpace, _>(Heap::shared_lo_space(heap));
        }
        if !Heap::shared_trusted_space(heap).is_null() {
            deactivate_space::<_, PagedSpaceBase, _>(Heap::shared_trusted_space(heap));
        }
        if !Heap::shared_trusted_lo_space(heap).is_null() {
            deactivate_space::<_, LargeObjectSpace, _>(Heap::shared_trusted_lo_space(heap));
        }
    }
    deactivate_space::<_, PagedSpaceBase, _>(Heap::trusted_space(heap));
    deactivate_space::<_, LargeObjectSpace, _>(Heap::trusted_lo_space(heap));
}

impl MarkingBarrier {
    pub unsafe fn activate_all(heap: *mut Heap, is_compacting: bool) {
        activate_spaces(heap, MarkingMode::MajorMarking);
        IsolateSafepoint::iterate_local_heaps(Heap::safepoint(heap), move |local_heap: *mut LocalHeap| {
            Self::activate(LocalHeap::marking_barrier(local_heap), is_compacting, MarkingMode::MajorMarking);
        });
        if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
            GlobalSafepoint::iterate_client_isolates(
                Isolate::global_safepoint(Heap::isolate(heap)),
                |client: *mut Isolate| {
                    // Force the record_write builtin into the incremental marking code
                    // path.
                    Heap::set_is_shared_marking_flag(Isolate::heap_mut(client), true);
                    IsolateSafepoint::iterate_local_heaps(
                        Heap::safepoint(Isolate::heap_mut(client)),
                        |local_heap: *mut LocalHeap| {
                            Self::activate_shared(LocalHeap::marking_barrier(local_heap));
                        },
                    );
                },
            );
        }
    }

    pub unsafe fn activate_young(heap: *mut Heap) {
        activate_spaces(heap, MarkingMode::MinorMarking);
        IsolateSafepoint::iterate_local_heaps(Heap::safepoint(heap), |local_heap: *mut LocalHeap| {
            Self::activate(LocalHeap::marking_barrier(local_heap), false, MarkingMode::MinorMarking);
        });
    }

    pub unsafe fn activate(this: *mut Self, is_compacting: bool, marking_mode: MarkingMode) {
        rt::dcheck!(!(*this).is_activated);
        (*this).is_compacting = is_compacting;
        (*this).marking_mode = marking_mode;
        unique_ptr::assign_move_unique_ptr(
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
        // DCHECK(!shared_heap_worklists.has_value());
        let shared_isolate = Isolate::shared_space_isolate(Self::isolate(this));
        OptionalMarkingWorklistsLocal::emplace_marking_worklists(
            &raw mut (*this).shared_heap_worklists,
            &mut MarkCompactCollector::marking_worklists(Heap::mark_compact_collector(Isolate::heap_mut(
                shared_isolate,
            ))),
        );
    }

    pub unsafe fn deactivate_all(heap: *mut Heap) {
        deactivate_spaces(heap, MarkingMode::MajorMarking);
        IsolateSafepoint::iterate_local_heaps(Heap::safepoint(heap), |local_heap: *mut LocalHeap| {
            Self::deactivate(LocalHeap::marking_barrier(local_heap));
        });
        if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
            GlobalSafepoint::iterate_client_isolates(
                Isolate::global_safepoint(Heap::isolate(heap)),
                |client: *mut Isolate| {
                    Heap::set_is_shared_marking_flag(Isolate::heap_mut(client), false);
                    IsolateSafepoint::iterate_local_heaps(
                        Heap::safepoint(Isolate::heap_mut(client)),
                        |local_heap: *mut LocalHeap| {
                            Self::deactivate_shared(LocalHeap::marking_barrier(local_heap));
                        },
                    );
                },
            );
        }
    }

    pub unsafe fn deactivate_young(heap: *mut Heap) {
        deactivate_spaces(heap, MarkingMode::MinorMarking);
        IsolateSafepoint::iterate_local_heaps(Heap::safepoint(heap), |local_heap: *mut LocalHeap| {
            Self::deactivate(LocalHeap::marking_barrier(local_heap));
        });
    }

    pub unsafe fn deactivate(this: *mut Self) {
        rt::dcheck!((*this).is_activated);
        (*this).is_activated = false;
        (*this).is_compacting = false;
        (*this).marking_mode = MarkingMode::NoMarking;
        // DCHECK(typed_slots_map.empty());
        // DCHECK(current_worklists->IsEmpty());
        unique_ptr::<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>::reset::<()>(
            &raw mut (*this).current_worklists,
            ptr::null_mut(),
        );
    }

    pub unsafe fn deactivate_shared(this: *mut Self) {
        // DCHECK(shared_heap_worklists->IsEmpty());
        __optional_destruct_base::reset(&raw mut (*this).shared_heap_worklists.base.base.base.base.base.base);
    }

    pub unsafe fn publish_all(heap: *mut Heap) {
        IsolateSafepoint::iterate_local_heaps(Heap::safepoint(heap), |local_heap: *mut LocalHeap| {
            Self::publish_if_needed(LocalHeap::marking_barrier(local_heap));
        });
        if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
            GlobalSafepoint::iterate_client_isolates(
                Isolate::global_safepoint(Heap::isolate(heap)),
                |client: *mut Isolate| {
                    IsolateSafepoint::iterate_local_heaps(
                        Heap::safepoint(Isolate::heap_mut(client)),
                        |local_heap: *mut LocalHeap| {
                            Self::publish_shared_if_needed(LocalHeap::marking_barrier(local_heap));
                        },
                    );
                },
            );
        }
    }

    pub unsafe fn publish_young(heap: *mut Heap) {
        IsolateSafepoint::iterate_local_heaps(Heap::safepoint(heap), |local_heap: *mut LocalHeap| {
            Self::publish_if_needed(LocalHeap::marking_barrier(local_heap));
        });
    }

    pub unsafe fn publish_if_needed(this: *mut Self) {
        if (*this).is_activated {
            MarkingWorklistsLocal::publish((*this).current_worklists.arrow());
            let mut begin = UnorderedMapTypedSlots::begin_mut(&raw mut (*this).typed_slots_map);
            let end = UnorderedMapTypedSlots::end_mut(&raw mut (*this).typed_slots_map);
            while !eq(begin, end) {
                {
                    let it = begin.deref();
                    let memory_chunk = (*it).first;
                    // Access to TypeSlots need to be protected, since LocalHeaps might
                    // publish code in the background thread.
                    let _guard = rt::scoped(MutexGuard::from_mutex(MutablePage::mutex(memory_chunk)));
                    let typed_slots = &raw mut (*it).second;
                    RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::merge_typed(
                        memory_chunk,
                        unique_ptr::new_move(typed_slots),
                    );
                }
                __hash_map_iterator::inc(&raw mut begin);
            }
            UnorderedMapTypedSlots::clear(&raw mut (*this).typed_slots_map);
        }
    }

    pub unsafe fn publish_shared_if_needed(this: *mut Self) {
        if OptionalMarkingWorklistsLocal::to_bool_2(&raw const (*this).shared_heap_worklists) {
            MarkingWorklistsLocal::publish(OptionalMarkingWorklistsLocal::arrow_mut(
                &raw mut (*this).shared_heap_worklists,
            ));
        }
    }

    pub unsafe fn is_current_marking_barrier(this: *mut Self, verification_candidate: TaggedHeapObject) -> bool {
        WriteBarrier::current_marking_barrier(verification_candidate) == this
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { Heap::isolate((*this).heap) }
}
