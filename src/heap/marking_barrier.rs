// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-barrier-inl.h, src/heap/marking-barrier.cc, src/heap/marking-barrier.h

use crate::lib::memory::{default_delete, make_unique_with_args_marking_worklists_local, unique_ptr};
use crate::lib::optional::{OptionalMarkingWorklistsLocal, __optional_destruct_base, __optional_storage_base};
use crate::lib::unordered_map::{UnorderedMapTypedSlots, eq};
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::RecordYoungSlot;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_spaces::{LargeObjectSpace, NewLargeObjectSpace};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::{MarkingHelper, WorklistTarget};
use crate::src::heap::marking_state::MarkingState;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
use crate::src::heap::mutable_page::{MarkingMode, RememberedSetType};
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::slot_set::TypedSlots;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, ProtectedPointerSlot};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, ArrayBufferExtensionAge, JSArrayBuffer};
use crate::src::objects::objects::Object;
use crate::src::objects::slots::TrustedPointerSlot;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::AllocationSpace};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBarrier {
    pub heap: Ptr<Heap>,
    pub major_collector: Ptr<MarkCompactCollector>,
    pub minor_collector: Ptr<MinorMarkSweepCollector>,
    pub incremental_marking: Ptr<IncrementalMarking>,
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
    pub unsafe fn is_activated(&self) -> bool { self.is_activated }

    #[inline]
    pub unsafe fn is_minor(&self) -> bool { matches!(self.marking_mode, MarkingMode::MinorMarking) }

    #[inline]
    pub unsafe fn is_not_major(&self) -> bool {
        match self.marking_mode {
            MarkingMode::MajorMarking => false,
            MarkingMode::NoMarking | MarkingMode::MinorMarking => true,
        }
    }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn write_slot<const RECORD_YOUNG: u8, const N: bool>(
        &self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
    ) {
        // DCHECK(is_current_marking_barrier(host));
        // DCHECK(is_activated || shared_heap_worklists.has_value());
        // DCHECK(MemoryChunk::from_heap_object(host)->is_marking());
        self.mark_value(host, value);
        // When recording slots to young pointers, we need to call RecordSlot even if
        // is_compacting() returns true. This is because is_compacting() simply returns
        // false when there are no evacuation candidates. New space pages are not
        // considered evacuation candidates and may still be relocated.
        if slot.address() != 0
            && (!matches!(RecordYoungSlot::from_raw(N as u8), RecordYoungSlot::No) || self.is_compacting(host))
        {
            MarkCompactCollector::record_slot::<_, RECORD_YOUNG, N>(host, slot, value);
        }
    }

    pub unsafe fn write_slot_protected_pointer_slot(
        &self,
        host: TaggedHeapObject,
        slot: ProtectedPointerSlot,
        value: TaggedHeapObject,
    ) {
        // DCHECK(is_current_marking_barrier(host));
        // DCHECK(is_activated || shared_heap_worklists.has_value());
        // DCHECK(MemoryChunk::from_heap_object(host)->is_marking());
        self.mark_value(host, value);
        // When recording slots to young pointers, we need to call RecordSlot even if
        // is_compacting() returns true. This is because is_compacting() simply returns
        // false when there are no evacuation candidates. New space pages are not
        // considered evacuation candidates and may still be relocated.
        if slot.base.base.address() != 0
            && (!matches!(RecordYoungSlot::from_raw(false as u8), RecordYoungSlot::No) || self.is_compacting(host))
        {
            MarkCompactCollector::record_slot::<_, { RecordYoungSlot::No as u8 }, false>(host, slot, value);
        }
    }

    #[inline]
    pub unsafe fn mark_value(&self, host: TaggedHeapObject, value: TaggedHeapObject) {
        if HeapLayout::in_read_only_space(value) {
            return;
        }
        rt::dcheck!(self.is_current_marking_barrier(host));
        // DCHECK(is_activated || shared_heap_worklists.has_value());
        // When shared heap isn't enabled all objects are local, we can just run the
        // local marking barrier. Also from the point-of-view of the shared space
        // isolate (= main isolate) also shared objects are considered local.
        if self.uses_shared_heap && !self.is_shared_space_isolate {
            let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
            // Check whether incremental marking is enabled for that object's space.
            if !host_chunk.is_marking() {
                return;
            }
            let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
            if value_chunk.is_black_allocated() {
                return;
            }
            if host_chunk.in_writable_shared_space() {
                // Invoking shared marking barrier when storing into shared objects.
                self.mark_value_shared(value);
                return;
            } else if value_chunk.in_writable_shared_space() {
                // No marking needed when storing shared objects in local objects.
                return;
            }
        }
        rt::dcheck!(!HeapLayout::in_writable_shared_space(host) || self.is_shared_space_isolate);
        rt::dcheck!(!HeapLayout::in_writable_shared_space(value) || self.is_shared_space_isolate);
        rt::dcheck!(self.is_activated);
        self.mark_value_local(value);
    }

    #[inline]
    pub unsafe fn mark_value_shared(&self, value: TaggedHeapObject) {
        // Value is either in read-only space or shared heap.
        rt::dcheck!(HeapLayout::in_any_shared_space(value));
        // We should only reach this on client isolates (= worker isolates).
        rt::dcheck!(!self.is_shared_space_isolate);
        // DCHECK(shared_heap_worklists.has_value());
        // Mark shared object and push it onto shared heap worklist.
        if self.marking_state.try_mark(value) {
            self.shared_heap_worklists.arrow_mut().push(value);
        }
    }

    #[inline]
    pub unsafe fn mark_value_local(&self, value: TaggedHeapObject) {
        rt::dcheck!(!HeapLayout::in_read_only_space(value));
        if self.is_minor() {
            // We do not need to insert into RememberedSet<OLD_TO_NEW> here because the
            // C++ marking barrier already does this for us.
            // TODO(v8:13012): Consider updating C++ barriers to respect
            // POINTERS_TO_HERE_ARE_INTERESTING and POINTERS_FROM_HERE_ARE_INTERESTING
            // page flags and make the following branch a DCHECK.
            if HeapLayout::in_young_generation_heap_object(value) {
                MarkingHelper::try_mark_and_push(
                    self.heap,
                    self.current_worklists.get(),
                    self.marking_state.p(),
                    WorklistTarget::Regular,
                    value,
                );
            }
        } else {
            // At this point `should_mark_object()` should always succeed here because
            // value has gone through all the necessary filters. However, we do want to
            // push to the right target worklist immediately.
            let target_worklist = MarkingHelper::should_mark_object(self.heap, value);
            if !target_worklist.to_bool() {
                return;
            }
            MarkingHelper::try_mark_and_push(
                self.heap,
                self.current_worklists.get(),
                self.marking_state.p(),
                *target_worklist.value(),
                value,
            );
        }
    }

    #[inline]
    pub unsafe fn is_compacting(&self, object: TaggedHeapObject) -> bool {
        if self.is_compacting {
            // DCHECK(is_major());
            return true;
        }
        __optional_storage_base::<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>::has_value(
            &self.shared_heap_worklists.base,
        ) && HeapLayout::in_writable_shared_space(object)
    }

    pub unsafe fn construct(&self, local_heap: Ptr<LocalHeap>) {
        self.m().heap = local_heap.heap();
        self.m().major_collector = self.heap.mark_compact_collector();
        self.m().minor_collector = self.heap.minor_mark_sweep_collector();
        self.m().incremental_marking = self.heap.incremental_marking();
        self.m().current_worklists = unique_ptr::<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>::new();
        self.shared_heap_worklists.construct();
        self.m().marking_state = MarkingState::new(self.isolate());
        self.m().typed_slots_map = UnorderedMapTypedSlots::new();
        self.m().is_compacting = false;
        self.m().is_activated = false;
        self.m().is_main_thread_barrier = local_heap.is_main_thread();
        self.m().uses_shared_heap = self.isolate().has_shared_space();
        self.m().is_shared_space_isolate = self.isolate().is_shared_space_isolate();
        self.m().marking_mode = MarkingMode::NoMarking;
    }

    pub unsafe fn destroy(&self) {
        // DCHECK(typed_slots_map.empty());
        self.typed_slots_map.destroy();
        self.shared_heap_worklists.destroy();
        self.current_worklists.destroy::<(), (), (), ()>();
    }

    pub unsafe fn write(&self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        rt::dcheck!(self.is_current_marking_barrier(host));
        // DCHECK(is_activated || shared_heap_worklists.has_value());
        rt::dcheck!(MemoryChunk::from_heap_object_heap_object(host).is_marking());
        // An indirect pointer slot can only contain a Smi if it is uninitialized (in
        // which case the vaue will be Smi::zero()). However, at this point the slot
        // must have been initialized because it was just written to.
        // During deserialization, the referenced object may not yet have been
        // published. We can still mark it here.
        let value = cast::<HeapObject, Object, _, TaggedHeapObject>(
            slot.relaxed_load_allow_unpublished(IsolateForSandbox::from_isolate(self.isolate())),
        );
        // If the host is in shared space, the target must be in the shared trusted
        // space. No other edges indirect pointers are currently possible in shared
        // space.
        rt::dcheck!(
            !HeapLayout::in_writable_shared_space(host)
                || matches!(
                    MemoryChunk::from_heap_object_heap_object(value).metadata().owner().identity(),
                    AllocationSpace::SHARED_TRUSTED_SPACE
                )
        );
        if HeapLayout::in_read_only_space(value) {
            return;
        }
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(value));
        if self.uses_shared_heap && !self.is_shared_space_isolate {
            if HeapLayout::in_writable_shared_space(value) {
                // References to the shared trusted space may only originate from the
                // shared space.
                check!(HeapLayout::in_writable_shared_space(host), c"HeapLayout::InWritableSharedSpace(host)");
                rt::dcheck!(MemoryChunk::from_heap_object_heap_object(value).metadata().is_trusted());
                self.mark_value_shared(value);
            } else {
                self.mark_value_local(value);
            }
        } else {
            self.mark_value_local(value);
        }
        // We don't need to record a slot here because the entries in the pointer
        // tables are not compacted and because the pointers stored in the table
        // entries are updated after compacting GC.
    }

    /// Only usable when there's no valid JS host object for this write, e.g., when
    /// value is held alive from a global handle.
    pub unsafe fn write_without_host(&self, value: TaggedHeapObject) {
        rt::dcheck!(self.is_main_thread_barrier);
        rt::dcheck!(self.is_activated);
        // Without a shared heap and on the shared space isolate (= main isolate) all
        // objects are considered local.
        if self.uses_shared_heap && !self.is_shared_space_isolate {
            // On client isolates (= worker isolates) shared values can be ignored.
            if HeapLayout::in_writable_shared_space(value) {
                return;
            }
        }
        if HeapLayout::in_read_only_space(value) {
            return;
        }
        self.mark_value_local(value);
    }

    pub unsafe fn write_instruction_stream(
        &self,
        host: Tagged<InstructionStream>,
        reloc_info: Ptr<RelocInfo>,
        value: TaggedHeapObject,
    ) {
        rt::dcheck!(self.is_current_marking_barrier(host.base));
        rt::dcheck!(!HeapLayout::in_writable_shared_space(host.base));
        // DCHECK(is_activated || shared_heap_worklists.has_value());
        // DCHECK(MemoryChunk::from_heap_object(host)->is_marking());
        self.mark_value(host.base, value);
        if self.is_compacting {
            // DCHECK(is_major());
            if self.is_main_thread_barrier {
                // An optimization to avoid allocating additional typed slots for the
                // main thread.
                MarkCompactCollector::record_reloc_slot(host, reloc_info, value);
            } else {
                self.record_reloc_slot(host, reloc_info, value);
            }
        }
    }

    pub unsafe fn write_js_array_buffer(&self, host: Tagged<JSArrayBuffer>, extension: Ptr<ArrayBufferExtension>) {
        rt::dcheck!(self.is_current_marking_barrier(host.base));
        rt::dcheck!(!HeapLayout::in_writable_shared_space(host.base));
        rt::dcheck!(self.is_activated);
        if self.is_minor() {
            if matches!(extension.age(), ArrayBufferExtensionAge::Young) {
                rt::dcheck!(HeapLayout::in_young_generation_heap_object(host.base));
                extension.young_mark();
            }
        } else {
            extension.mark();
        }
    }

    pub unsafe fn record_reloc_slot(
        &self,
        host: Tagged<InstructionStream>,
        rinfo: Ptr<RelocInfo>,
        target: TaggedHeapObject,
    ) {
        rt::dcheck!(self.is_current_marking_barrier(host.base));
        if !MarkCompactCollector::should_record_reloc_slot(host, rinfo, target) {
            return;
        }
        let info = MarkCompactCollector::process_reloc_info(host, rinfo, target);
        let typed_slots = self.typed_slots_map.index_copy_3(info.page_metadata.p());
        if !typed_slots.to_bool() {
            typed_slots.reset::<(), (), (), ()>(rt::new_at(
                rt::operator_new(size_of::<TypedSlots>()).cast::<TypedSlots>(),
                TypedSlots::new(),
            ));
        }
        typed_slots.insert(info.slot_type, info.offset);
    }
}

pub unsafe fn set_generation_page_flags<Space: Copy>(space: Ptr<Space>, marking_mode: MarkingMode) {
    let begin = space.cast::<LargeObjectSpace>().begin_mut();
    let end = space.cast::<LargeObjectSpace>().end_mut();
    while begin.ne(end) {
        let p = begin.deref();
        // DCHECK(p->is_large());
        p.set_old_generation_page_flags(marking_mode);
        begin.inc_large_page();
    }
}

pub unsafe fn set_generation_page_flags_2<Space: Copy>(space: Ptr<Space>, marking_mode: MarkingMode) {
    let begin = space.cast::<PagedSpaceBase>().begin_mut();
    let end = space.cast::<PagedSpaceBase>().end_mut();
    while begin.ne(end) {
        let p = begin.deref();
        p.set_old_generation_page_flags(marking_mode);
        begin.inc_normal_page();
    }
}

pub unsafe fn set_generation_page_flags_new_large_object_space(
    space: Ptr<NewLargeObjectSpace>,
    marking_mode: MarkingMode,
) {
    let begin = space.begin_mut();
    let end = space.end_mut();
    while begin.ne(end) {
        let p = begin.deref();
        // DCHECK(p->is_large());
        p.set_young_generation_page_flags(marking_mode);
        begin.inc_large_page();
    }
}

pub unsafe fn set_generation_page_flags_new_space(space: Ptr<NewSpace>, marking_mode: MarkingMode) {
    let begin = space.begin();
    let end = space.end();
    while begin.ne(end) {
        let p = begin.deref();
        p.set_young_generation_page_flags(marking_mode);
        begin.inc_normal_page();
    }
}

pub unsafe fn activate_space<Space: Copy>(space: Ptr<Space>, marking_mode: MarkingMode) {
    set_generation_page_flags(space, marking_mode);
}

pub unsafe fn activate_space_2<Space: Copy>(space: Ptr<Space>, marking_mode: MarkingMode) {
    set_generation_page_flags_2(space, marking_mode);
}

pub unsafe fn activate_space_new_large_object_space(space: Ptr<NewLargeObjectSpace>, marking_mode: MarkingMode) {
    set_generation_page_flags_new_large_object_space(space, marking_mode);
}

pub unsafe fn activate_space_new_space(space: Ptr<NewSpace>, marking_mode: MarkingMode) {
    set_generation_page_flags_new_space(space, marking_mode);
}

pub unsafe fn deactivate_space<Space: Copy>(space: Ptr<Space>) {
    set_generation_page_flags(space, MarkingMode::NoMarking);
}

pub unsafe fn deactivate_space_2<Space: Copy>(space: Ptr<Space>) {
    set_generation_page_flags_2(space, MarkingMode::NoMarking);
}

pub unsafe fn deactivate_space_new_large_object_space(space: Ptr<NewLargeObjectSpace>) {
    set_generation_page_flags_new_large_object_space(space, MarkingMode::NoMarking);
}

pub unsafe fn deactivate_space_new_space(space: Ptr<NewSpace>) {
    set_generation_page_flags_new_space(space, MarkingMode::NoMarking);
}

pub unsafe fn activate_spaces(heap: Ptr<Heap>, marking_mode: MarkingMode) {
    activate_space_2(heap.old_space(), marking_mode);
    activate_space(heap.lo_space(), marking_mode);
    if !heap.new_space().is_null() {
        // DCHECK(!v8_flags.sticky_mark_bits);
        activate_space_new_space(heap.new_space(), marking_mode);
    }
    activate_space_new_large_object_space(heap.new_lo_space(), marking_mode);
    {
        let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".p()));
        activate_space_2(heap.code_space(), marking_mode);
        activate_space(heap.code_lo_space(), marking_mode);
    }
    if matches!(marking_mode, MarkingMode::MajorMarking) {
        if !heap.shared_space().is_null() {
            activate_space_2(heap.shared_space(), marking_mode);
        }
        if !heap.shared_lo_space().is_null() {
            activate_space(heap.shared_lo_space(), marking_mode);
        }
        if !heap.shared_trusted_space().is_null() {
            activate_space_2(heap.shared_trusted_space(), marking_mode);
        }
        if !heap.shared_trusted_lo_space().is_null() {
            activate_space(heap.shared_trusted_lo_space(), marking_mode);
        }
    }
    activate_space_2(heap.trusted_space(), marking_mode);
    activate_space(heap.trusted_lo_space(), marking_mode);
}

pub unsafe fn deactivate_spaces(heap: Ptr<Heap>, marking_mode: MarkingMode) {
    deactivate_space_2(heap.old_space());
    deactivate_space(heap.lo_space());
    if !heap.new_space().is_null() {
        // DCHECK(!v8_flags.sticky_mark_bits);
        deactivate_space_new_space(heap.new_space());
    }
    deactivate_space_new_large_object_space(heap.new_lo_space());
    {
        let _scope = rt::scoped(RwxMemoryWriteScope::new(c"For writing flags.".p()));
        deactivate_space_2(heap.code_space());
        deactivate_space(heap.code_lo_space());
    }
    if matches!(marking_mode, MarkingMode::MajorMarking) {
        if !heap.shared_space().is_null() {
            deactivate_space_2(heap.shared_space());
        }
        if !heap.shared_lo_space().is_null() {
            deactivate_space(heap.shared_lo_space());
        }
        if !heap.shared_trusted_space().is_null() {
            deactivate_space_2(heap.shared_trusted_space());
        }
        if !heap.shared_trusted_lo_space().is_null() {
            deactivate_space(heap.shared_trusted_lo_space());
        }
    }
    deactivate_space_2(heap.trusted_space());
    deactivate_space(heap.trusted_lo_space());
}

impl MarkingBarrier {
    pub unsafe fn activate_all(heap: Ptr<Heap>, is_compacting: bool) {
        activate_spaces(heap, MarkingMode::MajorMarking);
        heap.safepoint().iterate_local_heaps(move |local_heap: Ptr<LocalHeap>| {
            local_heap.marking_barrier().activate(is_compacting, MarkingMode::MajorMarking);
        });
        if heap.isolate().is_shared_space_isolate() {
            heap.isolate().global_safepoint().iterate_client_isolates(|client: Ptr<Isolate>| {
                // Force the record_write builtin into the incremental marking code
                // path.
                client.heap_mut().set_is_shared_marking_flag(true);
                client.heap_mut().safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
                    local_heap.marking_barrier().activate_shared();
                });
            });
        }
    }

    pub unsafe fn activate_young(heap: Ptr<Heap>) {
        activate_spaces(heap, MarkingMode::MinorMarking);
        heap.safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            local_heap.marking_barrier().activate(false, MarkingMode::MinorMarking);
        });
    }

    pub unsafe fn activate(&self, is_compacting: bool, marking_mode: MarkingMode) {
        rt::dcheck!(!self.is_activated);
        self.m().is_compacting = is_compacting;
        self.m().marking_mode = marking_mode;
        self.current_worklists.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_with_args_marking_worklists_local(if self.is_minor() {
                self.minor_collector.marking_worklists()
            } else {
                self.major_collector.marking_worklists()
            }))
            .0,
        ));
        self.m().is_activated = true;
    }

    pub unsafe fn activate_shared(&self) {
        // DCHECK(!shared_heap_worklists.has_value());
        let shared_isolate = self.isolate().shared_space_isolate();
        self.shared_heap_worklists
            .emplace(Ptr::to(&mut shared_isolate.heap_mut().mark_compact_collector().marking_worklists()));
    }

    pub unsafe fn deactivate_all(heap: Ptr<Heap>) {
        deactivate_spaces(heap, MarkingMode::MajorMarking);
        heap.safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            local_heap.marking_barrier().deactivate();
        });
        if heap.isolate().is_shared_space_isolate() {
            heap.isolate().global_safepoint().iterate_client_isolates(|client: Ptr<Isolate>| {
                client.heap_mut().set_is_shared_marking_flag(false);
                client.heap_mut().safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
                    local_heap.marking_barrier().deactivate_shared();
                });
            });
        }
    }

    pub unsafe fn deactivate_young(heap: Ptr<Heap>) {
        deactivate_spaces(heap, MarkingMode::MinorMarking);
        heap.safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            local_heap.marking_barrier().deactivate();
        });
    }

    pub unsafe fn deactivate(&self) {
        rt::dcheck!(self.is_activated);
        self.m().is_activated = false;
        self.m().is_compacting = false;
        self.m().marking_mode = MarkingMode::NoMarking;
        // DCHECK(typed_slots_map.empty());
        // DCHECK(current_worklists->is_empty());
        self.current_worklists.reset::<(), (), (), ()>(Ptr::null());
    }

    pub unsafe fn deactivate_shared(&self) {
        // DCHECK(shared_heap_worklists->is_empty());
        __optional_destruct_base::<MarkingWorklistsLocal>::reset_marking_worklists_local(
            &self.shared_heap_worklists.base,
        );
    }

    pub unsafe fn publish_all(heap: Ptr<Heap>) {
        heap.safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            local_heap.marking_barrier().publish_if_needed();
        });
        if heap.isolate().is_shared_space_isolate() {
            heap.isolate().global_safepoint().iterate_client_isolates(|client: Ptr<Isolate>| {
                client.heap_mut().safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
                    local_heap.marking_barrier().publish_shared_if_needed();
                });
            });
        }
    }

    pub unsafe fn publish_young(heap: Ptr<Heap>) {
        heap.safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            local_heap.marking_barrier().publish_if_needed();
        });
    }

    pub unsafe fn publish_if_needed(&self) {
        if self.is_activated {
            self.current_worklists.publish();
            let begin = self.typed_slots_map.begin_mut();
            let end = self.typed_slots_map.end_mut();
            while !eq(begin, end) {
                {
                    let it = begin.deref();
                    let memory_chunk = it.first;
                    // Access to TypeSlots need to be protected, since LocalHeaps might
                    // publish code in the background thread.
                    let _guard = rt::scoped(MutexGuard::from_mutex(memory_chunk.mutex()));
                    let typed_slots = it.second.p();
                    RememberedSet::<{ RememberedSetType::OLD_TO_OLD as u32 }>::merge_typed(
                        memory_chunk,
                        unique_ptr::new_move(typed_slots),
                    );
                }
                begin.inc();
            }
            self.typed_slots_map.clear();
        }
    }

    pub unsafe fn publish_shared_if_needed(&self) {
        if self.shared_heap_worklists.to_bool_2() {
            self.shared_heap_worklists.arrow_mut().publish();
        }
    }

    pub unsafe fn is_current_marking_barrier(&self, verification_candidate: TaggedHeapObject) -> bool {
        WriteBarrier::current_marking_barrier(verification_candidate) == self.p()
    }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.heap.isolate() }
}
