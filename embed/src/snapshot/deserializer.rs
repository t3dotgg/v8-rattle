// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/deserializer.cc, src/snapshot/deserializer.h
// What libv8.so has in another form than src/snapshot/deserializer.rs, or alone.

use super::*;

impl<IsolateT: Copy> Deserializer<IsolateT> {
    /// This is called on the roots.  It is the driver of the deserialization
    /// process.  It is also called on the body of each function.
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForRootSlots>
            + ReadRootArray<SlotAccessorForRootSlots>
            + MainThreadIsolate
            + Allocate
            + PostProcessNewObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + InTrustedSection
            + ReadRepeatedRoot<SlotAccessorForHeapObject>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>
            + ReadRootArrayConstants<SlotAccessorForHeapObject>
            + ReadRepeatedRoot<SlotAccessorForRootSlots>
            + WriteExternalStringResource<SlotAccessorForRootSlots>
            + ReadAllocateJsDispatchEntry<SlotAccessorForRootSlots>
            + ReadTrustedExternalRef<SlotAccessorForRootSlots>
            + ReadRootArrayConstants<SlotAccessorForRootSlots>,
        TaggedHeapObject: Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        self.read_data(
            FullMaybeObjectSlot::from_full_object_slot(start.base),
            FullMaybeObjectSlot::from_full_object_slot(end.base),
        );
    }

    /// For code caches. The untrusted section has the root and is read first.
    pub unsafe fn deserialize_untrusted_section(&self) -> DirectHandle<HeapObject>
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArray<SlotAccessorForHandle<IsolateT>>
            + MainThreadIsolate
            + Allocate
            + PostProcessNewObject
            + InTrustedSection
            + ReadRepeatedRoot<SlotAccessorForHandle<IsolateT>>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHandle<IsolateT>>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHandle<IsolateT>>
            + ReadTrustedExternalRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArrayConstants<SlotAccessorForHandle<IsolateT>>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + ReadRepeatedRoot<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>
            + ReadRootArrayConstants<SlotAccessorForHeapObject>,
        TaggedHeapObject: DirectHandleAbstractCode<IsolateT, HeapObject, Handle_2<HeapObject>>
            + Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        self.deserialize_fixed_trusted_section();
        let result = self.read_object();
        self.deserialize_deferred_objects();
        result
    }

    pub unsafe fn deserialize_trusted_section<const N: u8>(&self)
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArray<SlotAccessorForHandle<IsolateT>>
            + MainThreadIsolate
            + Allocate
            + PostProcessNewObject
            + InTrustedSection
            + ReadRepeatedRoot<SlotAccessorForHandle<IsolateT>>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHandle<IsolateT>>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHandle<IsolateT>>
            + ReadTrustedExternalRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArrayConstants<SlotAccessorForHandle<IsolateT>>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + ReadRepeatedRoot<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>
            + ReadRootArrayConstants<SlotAccessorForHeapObject>,
        TaggedHeapObject: DirectHandleAbstractCode<IsolateT, HeapObject, Handle_2<HeapObject>>
            + Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
        DirectHandleVector<HeapObject>: New<Ptr<IsolateT>, IsolateT>,
    {
        while self.source.peek() != SerializerDeserializer::SYNCHRONIZE {
            self.read_object();
            self.deserialize_deferred_objects();
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"-- Trusted section\n".p(), rt::va!());
        }
        self.source.reset(self.trusted_payload);
        self.m().section = N;
        {
            rt::scoped!(VectorHeapObjectHandle, t = VectorHeapObjectHandle::new());
            rt::object!(
                VectorHeapObjectHandle,
                t_2 = exchange_move::<VectorHeapObjectHandle>(self.back_refs.p(), t.p())
            );
            self.untrusted_back_refs.assign_move(t_2);
        }
        self.m().num_fixed_back_refs = 0;
        rt::scoped!(
            DirectHandleVector<HeapObject>,
            trusted_exports = <DirectHandleVector<HeapObject> as New<Ptr<IsolateT>, IsolateT>>::new(self.isolate())
        );
        while self.source.peek() != SerializerDeserializer::SYNCHRONIZE {
            DirectHandleVector::push_back(&trusted_exports, self.read_object());
        }
        let begin = self.trusted_export_refs.begin_mut();
        let end = self.trusted_export_refs.end_mut();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let index = parts.first.p();
            let ref_ = parts.second.p();
            self.write_heap_pointer(
                SlotAccessorForHeapObject::for_slot_offset(ref_.object, ref_.offset),
                (*trusted_exports.index_mut(*index as usize)).deref_heap_object(),
                ref_.descr,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            begin.inc();
        }
    }

    pub unsafe fn read_object(&self) -> DirectHandle<HeapObject>
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArray<SlotAccessorForHandle<IsolateT>>
            + MainThreadIsolate
            + Allocate
            + PostProcessNewObject
            + InTrustedSection
            + ReadRepeatedRoot<SlotAccessorForHandle<IsolateT>>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHandle<IsolateT>>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHandle<IsolateT>>
            + ReadTrustedExternalRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArrayConstants<SlotAccessorForHandle<IsolateT>>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + ReadRepeatedRoot<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>
            + ReadRootArrayConstants<SlotAccessorForHeapObject>,
        TaggedHeapObject: DirectHandleAbstractCode<IsolateT, HeapObject, Handle_2<HeapObject>>
            + Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let mut ret_ = <DirectHandle<HeapObject>>::new();
        check_eq!(
            self.read_single_bytecode_data::<SlotAccessorForHandle<IsolateT>>(
                self.source.get(),
                SlotAccessorForHandle::new(ret_.p(), self.isolate())
            ),
            1,
            c"ReadSingleBytecodeData( source_.Get(), SlotAccessorForHandle<IsolateT>(&ret, isolate())) == 1"
        );
        ret_
    }

    pub unsafe fn read_meta_map(&self, space: SnapshotSpace) -> Handle_2<HeapObject>
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: Allocate
            + PostProcessNewObject
            + ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + MainThreadIsolate
            + InTrustedSection
            + ReadRepeatedRoot<SlotAccessorForHeapObject>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>
            + ReadRootArrayConstants<SlotAccessorForHeapObject>,
        TaggedHeapObject: Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let size_in_bytes = Map::SIZE as u32;
        let size_in_tagged = size_in_bytes / TAGGED_SIZE as u32;
        let instance_type = self.source.get_uint30() as InstanceType;
        let raw_obj = <Self as Allocate>::allocate(
            self,
            space_to_allocation(space),
            size_in_bytes,
            AllocationAlignment::TaggedAligned,
        );
        raw_obj.set_map_after_allocation(
            self.isolate,
            unchecked_cast_heap_object(raw_obj),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        memset_tagged_slot_base(
            raw_obj.raw_field(TAGGED_SIZE).base,
            TaggedUnion::from_tagged_smi(Smi::uninitialized_deserialization_value()),
            (size_in_tagged - 1) as usize,
        );
        let obj =
            <TaggedHeapObject as Handle<IsolateT, Handle_2<HeapObject>, HeapObject>>::handle(raw_obj, self.isolate());
        VectorHeapObjectHandle::push_back_copy(&self.back_refs, obj);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"   %*s(set obj backref %u)\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), self.back_refs.size().wrapping_sub(1) as i32),
            );
        }
        // Set the instance-type manually, to allow backrefs to read it.
        unchecked_cast_heap_object::<Tagged<Map>>(obj.deref_heap_object()).set_instance_type(instance_type);
        self.read_data_heap_object(obj, 1, size_in_tagged as i32);
        <Self as PostProcessNewObject>::post_process_new_object(
            self,
            <DirectHandle<Map>>::from_handle(cast::<Map, HeapObject, _, Handle_2<Map>>(obj)),
            obj,
            space,
        );
        obj
    }

    /// Fills in a heap object's data from start to end (exclusive). Start and end
    /// are slot indices within the object.
    pub unsafe fn read_data_heap_object(&self, object: Handle_2<HeapObject>, start_slot_index: i32, end_slot_index: i32)
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + MainThreadIsolate
            + Allocate
            + PostProcessNewObject
            + InTrustedSection
            + ReadRepeatedRoot<SlotAccessorForHeapObject>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>
            + ReadRootArrayConstants<SlotAccessorForHeapObject>,
        TaggedHeapObject: Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let mut current = start_slot_index;
        while current < end_slot_index {
            let data = self.source.get();
            current = current.wrapping_add(self.read_single_bytecode_data::<SlotAccessorForHeapObject>(
                data,
                SlotAccessorForHeapObject::for_slot_index(object, current),
            ));
        }
        check_eq!(current, end_slot_index, c"current == end_slot_index");
    }

    /// Fills in a contiguous range of full object slots (e.g. root pointers) from
    /// start to end (exclusive).
    pub unsafe fn read_data(&self, start: FullMaybeObjectSlot, end: FullMaybeObjectSlot)
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForRootSlots>
            + ReadRootArray<SlotAccessorForRootSlots>
            + MainThreadIsolate
            + Allocate
            + PostProcessNewObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + InTrustedSection
            + ReadRepeatedRoot<SlotAccessorForHeapObject>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>
            + ReadRootArrayConstants<SlotAccessorForHeapObject>
            + ReadRepeatedRoot<SlotAccessorForRootSlots>
            + WriteExternalStringResource<SlotAccessorForRootSlots>
            + ReadAllocateJsDispatchEntry<SlotAccessorForRootSlots>
            + ReadTrustedExternalRef<SlotAccessorForRootSlots>
            + ReadRootArrayConstants<SlotAccessorForRootSlots>,
        TaggedHeapObject: Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let current = start;
        while current.lt(end.base) {
            let data = self.source.get();
            current.add_assign::<{ SLOT_DATA_SIZE_USIZE }>(
                self.read_single_bytecode_data::<SlotAccessorForRootSlots>(data, SlotAccessorForRootSlots::new(current))
                    as u32,
            );
        }
        let _cmp = cmp_eq_impl_lhs_full_maybe_object_slot(current, end);
        rt::check!(_cmp, v8_fatal, c"current == end");
    }

    pub unsafe fn read_new_meta_map(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: Allocate
            + PostProcessNewObject
            + ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + MainThreadIsolate
            + InTrustedSection
            + ReadRepeatedRoot<SlotAccessorForHeapObject>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>
            + ReadRootArrayConstants<SlotAccessorForHeapObject>,
        TaggedHeapObject: Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let space: SnapshotSpace = if data == SerializerDeserializer::NEW_CONTEXTLESS_META_MAP {
            SnapshotSpace::ReadOnlyHeap
        } else {
            SnapshotSpace::Old
        };
        let heap_object = <DirectHandle<HeapObject>>::from_handle(self.read_meta_map(space));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sNewMetaMap [%s]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), snapshot_space_name(space)),
            );
        }
        slot_accessor.write_heap_object_direct_handle(
            heap_object,
            HeapObjectReferenceType::STRONG,
            0,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_new_meta_map_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: Allocate
            + PostProcessNewObject
            + ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + MainThreadIsolate
            + InTrustedSection
            + ReadRepeatedRoot<SlotAccessorForHeapObject>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>
            + ReadRootArrayConstants<SlotAccessorForHeapObject>,
        TaggedHeapObject: Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let space: SnapshotSpace = if data == SerializerDeserializer::NEW_CONTEXTLESS_META_MAP {
            SnapshotSpace::ReadOnlyHeap
        } else {
            SnapshotSpace::Old
        };
        let heap_object = <DirectHandle<HeapObject>>::from_handle(self.read_meta_map(space));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sNewMetaMap [%s]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), snapshot_space_name(space)),
            );
        }
        slot_accessor.write_heap_object_direct_handle(
            heap_object,
            HeapObjectReferenceType::STRONG,
            0,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_new_meta_map_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: Allocate
            + PostProcessNewObject
            + ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + MainThreadIsolate
            + InTrustedSection
            + ReadRepeatedRoot<SlotAccessorForHeapObject>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>
            + ReadRootArrayConstants<SlotAccessorForHeapObject>,
        TaggedHeapObject: Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let space: SnapshotSpace = if data == SerializerDeserializer::NEW_CONTEXTLESS_META_MAP {
            SnapshotSpace::ReadOnlyHeap
        } else {
            SnapshotSpace::Old
        };
        let heap_object = <DirectHandle<HeapObject>>::from_handle(self.read_meta_map(space));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sNewMetaMap [%s]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), snapshot_space_name(space)),
            );
        }
        slot_accessor.write_heap_object_direct_handle(
            heap_object,
            HeapObjectReferenceType::STRONG,
            0,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_api_reference(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32
    where
        Self: InTrustedSection + GetApiReferenceAddress + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        let address = <Self as GetApiReferenceAddress>::get_api_reference_address(self, self.source.get_uint30());
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_API_REFERENCE {
            tag = self.read_external_pointer_tag();
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sApiReference [%lx, %i]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), address, tag as i32),
            );
        }
        self.write_external_pointer(
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn read_api_reference_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection + GetApiReferenceAddress + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        let address = <Self as GetApiReferenceAddress>::get_api_reference_address(self, self.source.get_uint30());
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_API_REFERENCE {
            tag = self.read_external_pointer_tag();
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sApiReference [%lx, %i]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), address, tag as i32),
            );
        }
        self.write_external_pointer(
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn read_api_reference_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection + GetApiReferenceAddress + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        let address = <Self as GetApiReferenceAddress>::get_api_reference_address(self, self.source.get_uint30());
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_API_REFERENCE {
            tag = self.read_external_pointer_tag();
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sApiReference [%lx, %i]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), address, tag as i32),
            );
        }
        self.write_external_pointer(
            slot_accessor.object().deref_heap_object(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }
}

impl Deserializer<Isolate> {
    pub unsafe fn get_api_reference_address(&self, reference_id: u32) -> usize {
        if !self.main_thread_isolate().api_external_references().is_null() {
            return *self.main_thread_isolate().api_external_references().offset(reference_id as isize) as usize;
        }
        rt::fn_address(no_external_references_callback_c as unsafe extern "C" fn())
    }
}

impl Deserializer<LocalIsolate> {
    pub unsafe fn get_api_reference_address(&self, reference_id: u32) -> usize {
        if !self.main_thread_isolate().api_external_references().is_null() {
            return *self.main_thread_isolate().api_external_references().offset(reference_id as isize) as usize;
        }
        rt::fn_address(no_external_references_callback_c as unsafe extern "C" fn())
    }
}

pub unsafe extern "C" fn no_external_references_callback_c() { no_external_references_callback() }

impl<IsolateT: Copy> ReadNewMetaMap<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    Self: Allocate
        + PostProcessNewObject
        + ReadObject
        + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
        + ReadRootArray<SlotAccessorForHeapObject>
        + MainThreadIsolate
        + InTrustedSection
        + ReadRepeatedRoot<SlotAccessorForHeapObject>
        + GetApiReferenceAddress
        + WriteExternalStringResource<SlotAccessorForHeapObject>
        + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
        + ReadTrustedExternalRef<SlotAccessorForHeapObject>
        + ReadRootArrayConstants<SlotAccessorForHeapObject>,
    TaggedHeapObject: Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
    ExposedTrustedObject: InitDontPublish<IsolateT>,
{
    #[inline(always)]
    unsafe fn read_new_meta_map(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_new_meta_map(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadNewMetaMap<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    Self: Allocate
        + PostProcessNewObject
        + ReadObject
        + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
        + ReadRootArray<SlotAccessorForHeapObject>
        + MainThreadIsolate
        + InTrustedSection
        + ReadRepeatedRoot<SlotAccessorForHeapObject>
        + GetApiReferenceAddress
        + WriteExternalStringResource<SlotAccessorForHeapObject>
        + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
        + ReadTrustedExternalRef<SlotAccessorForHeapObject>
        + ReadRootArrayConstants<SlotAccessorForHeapObject>,
    TaggedHeapObject: Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
    ExposedTrustedObject: InitDontPublish<IsolateT>,
{
    #[inline(always)]
    unsafe fn read_new_meta_map(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_new_meta_map_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadNewMetaMap<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    Self: Allocate
        + PostProcessNewObject
        + ReadObject
        + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
        + ReadRootArray<SlotAccessorForHeapObject>
        + MainThreadIsolate
        + InTrustedSection
        + ReadRepeatedRoot<SlotAccessorForHeapObject>
        + GetApiReferenceAddress
        + WriteExternalStringResource<SlotAccessorForHeapObject>
        + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
        + ReadTrustedExternalRef<SlotAccessorForHeapObject>
        + ReadRootArrayConstants<SlotAccessorForHeapObject>,
    TaggedHeapObject: Handle<IsolateT, Handle_2<HeapObject>, HeapObject>,
    ExposedTrustedObject: InitDontPublish<IsolateT>,
{
    #[inline(always)]
    unsafe fn read_new_meta_map(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_new_meta_map_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

pub trait GetApiReferenceAddress: Sized {
    unsafe fn get_api_reference_address(&self, reference_id: u32) -> usize;
}

impl<IsolateT: Copy> ReadApiReference<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection + GetApiReferenceAddress + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_api_reference(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_api_reference(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadApiReference<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection + GetApiReferenceAddress + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_api_reference(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_api_reference_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadApiReference<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    Self: InTrustedSection + GetApiReferenceAddress + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_api_reference(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_api_reference_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

rt::forward!(Deserializer<Isolate> as GetApiReferenceAddress: get_api_reference_address(&self, reference_id: u32) -> usize = Self::get_api_reference_address);

rt::forward!(Deserializer<LocalIsolate> as GetApiReferenceAddress: get_api_reference_address(&self, reference_id: u32) -> usize = Self::get_api_reference_address);
