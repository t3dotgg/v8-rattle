// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/deserializer.cc, src/snapshot/deserializer.h
// What libv8.so has in another form than src/snapshot/deserializer.rs, or alone.

use super::*;
use crate::src::base::logging::unreachable;

impl<IsolateT: Copy> Deserializer<IsolateT> {
    /// This is called on the roots.  It is the driver of the deserialization
    /// process.  It is also called on the body of each function.
    pub unsafe fn visit_root_pointers<const N: u8>(
        this: *mut Self,
        root: visitors::Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForRootSlots>
            + ReadRootArray<SlotAccessorForRootSlots>
            + Allocate
            + PostProcessNewJsReceiver
            + LogScriptEvents
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForRootSlots>
            + ReadAllocateJsDispatchEntry<SlotAccessorForRootSlots>
            + ReadTrustedExternalRef<SlotAccessorForRootSlots>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + Root,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        Self::read_data::<N>(
            this,
            FullMaybeObjectSlot::from_full_object_slot(start.base),
            FullMaybeObjectSlot::from_full_object_slot(end.base),
        );
    }

    /// For code caches. The untrusted section has the root and is read first.
    pub unsafe fn deserialize_untrusted_section<const N: u8>(this: *mut Self) -> DirectHandle<HeapObject>
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArray<SlotAccessorForHandle<IsolateT>>
            + Allocate
            + PostProcessNewJsReceiver
            + LogScriptEvents
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHandle<IsolateT>>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHandle<IsolateT>>
            + ReadTrustedExternalRef<SlotAccessorForHandle<IsolateT>>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + Root,
        TaggedHeapObject: ast::DirectHandle<IsolateT, HeapObject> + modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        Self::deserialize_fixed_trusted_section(this);
        let result = Self::read_object::<N>(this);
        Self::deserialize_deferred_objects(this);
        result
    }

    pub unsafe fn deserialize_trusted_section<const N: u8>(this: *mut Self)
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArray<SlotAccessorForHandle<IsolateT>>
            + Allocate
            + PostProcessNewJsReceiver
            + LogScriptEvents
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHandle<IsolateT>>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHandle<IsolateT>>
            + ReadTrustedExternalRef<SlotAccessorForHandle<IsolateT>>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + Root,
        TaggedHeapObject: ast::DirectHandle<IsolateT, HeapObject> + modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
        DirectHandleVector<HeapObject>: api::New<*mut IsolateT, IsolateT>,
    {
        while SnapshotByteSource::peek(&raw const (*this).source) != SerializerDeserializer::SYNCHRONIZE {
            Self::read_object::<N>(this);
            Self::deserialize_deferred_objects(this);
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"-- Trusted section\n".as_ptr(), rt::va!());
        }
        SnapshotByteSource::reset(&raw mut (*this).source, (*this).trusted_payload);
        (*this).section = N;
        {
            rt::temp!(t, VectorHeapObjectHandle);
            rt::temp!(t_2, VectorHeapObjectHandle);
            exchange_vector(t_2.p(), &raw mut (*this).back_refs, {
                *t.p() = VectorHeapObjectHandle::new();
                t.live()
            });
            VectorHeapObjectHandle::assign_move(&raw mut (*this).untrusted_back_refs, t_2.live());
        }
        (*this).num_fixed_back_refs = 0;
        rt::scoped!(
            DirectHandleVector<HeapObject>,
            trusted_exports =
                <DirectHandleVector<HeapObject> as api::New<*mut IsolateT, IsolateT>>::new(Self::isolate(this))
        );
        while SnapshotByteSource::peek(&raw const (*this).source) != SerializerDeserializer::SYNCHRONIZE {
            DirectHandleVector::push_back(&raw mut trusted_exports, Self::read_object::<N>(this));
        }
        let mut begin = vector::begin_mut(&raw mut (*this).trusted_export_refs);
        let end = vector::end_mut(&raw mut (*this).trusted_export_refs);
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref() as *const pair<u32, UnresolvedForwardRef<IsolateT>>;
            let index = &raw const (*parts).first;
            let ref_ = &raw const (*parts).second;
            Self::write_heap_pointer(
                this,
                SlotAccessorForHeapObject::for_slot_offset((*ref_).object, (*ref_).offset),
                (*DirectHandleVector::index_mut(&raw mut trusted_exports, *index as usize)).deref_heap_object(),
                (*ref_).descr,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            __wrap_iter::<*mut pair<u32, UnresolvedForwardRef<IsolateT>>>::inc(&raw mut begin);
        }
    }

    pub unsafe fn read_object<const N: u8>(this: *mut Self) -> DirectHandle<HeapObject>
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHandle<IsolateT>>
            + ReadRootArray<SlotAccessorForHandle<IsolateT>>
            + Allocate
            + PostProcessNewJsReceiver
            + LogScriptEvents
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHandle<IsolateT>>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHandle<IsolateT>>
            + ReadTrustedExternalRef<SlotAccessorForHandle<IsolateT>>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + Root,
        TaggedHeapObject: ast::DirectHandle<IsolateT, HeapObject> + modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let mut ret_ = DirectHandle::<HeapObject>::new();
        check_eq!(
            Self::read_single_bytecode_data::<SlotAccessorForHandle<IsolateT>, N>(
                this,
                SnapshotByteSource::get(&raw mut (*this).source),
                SlotAccessorForHandle::new(&raw mut ret_, Self::isolate(this))
            ),
            1,
            c"ReadSingleBytecodeData( source_.Get(), SlotAccessorForHandle<IsolateT>(&ret, isolate())) == 1"
        );
        ret_
    }

    pub unsafe fn read_meta_map<const N: u8>(this: *mut Self, space: SnapshotSpace) -> Handle<HeapObject>
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: Allocate
            + PostProcessNewJsReceiver
            + LogScriptEvents
            + ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        IsolateT: StringTable + AsIsolate + GetAndIncNextUniqueSfiId + Root,
        String: MakeThin<IsolateT>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let size_in_bytes = Map::SIZE as u32;
        let size_in_tagged = size_in_bytes / TAGGED_SIZE as u32;
        let instance_type = SnapshotByteSource::get_uint30(&raw mut (*this).source) as InstanceType;
        let raw_obj = <Self as Allocate>::allocate(
            this,
            space_to_allocation(space),
            size_in_bytes,
            AllocationAlignment::TaggedAligned,
        );
        HeapObject::set_map_after_allocation(
            raw_obj.arrow(),
            (*this).isolate,
            unchecked_cast_heap_object(raw_obj),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        memset_tagged_slot_base(
            HeapObject::raw_field(raw_obj.arrow(), TAGGED_SIZE).base,
            TaggedUnion::from_tagged_smi(Smi::uninitialized_deserialization_value()),
            (size_in_tagged - 1) as usize,
        );
        let obj = <TaggedHeapObject as modules::Handle<IsolateT, HeapObject>>::handle(raw_obj, Self::isolate(this));
        VectorHeapObjectHandle::push_back_copy(&raw mut (*this).back_refs, obj);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"   %*s(set obj backref %u)\n".as_ptr(),
                rt::va!(
                    (*this).depth,
                    rt::EMPTY.as_ptr(),
                    VectorHeapObjectHandle::size(&raw const (*this).back_refs).wrapping_sub(1) as i32
                ),
            );
        }
        // Set the instance-type manually, to allow backrefs to read it.
        Map::set_instance_type(
            unchecked_cast_heap_object::<Tagged<Map>>(obj.deref_heap_object()).arrow(),
            instance_type,
        );
        Self::read_data_heap_object::<N>(this, obj, 1, size_in_tagged as i32);
        Self::post_process_new_object(
            this,
            DirectHandle::from_handle(cast::<Map, HeapObject, _, Handle<Map>>(obj)),
            obj,
            space,
        );
        obj
    }

    /// Fills in a heap object's data from start to end (exclusive). Start and end
    /// are slot indices within the object.
    pub unsafe fn read_data_heap_object<const N: u8>(
        this: *mut Self,
        object: Handle<HeapObject>,
        start_slot_index: i32,
        end_slot_index: i32,
    ) where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + Allocate
            + PostProcessNewJsReceiver
            + LogScriptEvents
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + Root,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let mut current = start_slot_index;
        while current < end_slot_index {
            let data = SnapshotByteSource::get(&raw mut (*this).source);
            current = current.wrapping_add(Self::read_single_bytecode_data::<SlotAccessorForHeapObject, N>(
                this,
                data,
                SlotAccessorForHeapObject::for_slot_index(object, current),
            ));
        }
        check_eq!(current, end_slot_index, c"current == end_slot_index");
    }

    /// Fills in a contiguous range of full object slots (e.g. root pointers) from
    /// start to end (exclusive).
    pub unsafe fn read_data<const N: u8>(this: *mut Self, start: FullMaybeObjectSlot, end: FullMaybeObjectSlot)
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForRootSlots>
            + ReadRootArray<SlotAccessorForRootSlots>
            + Allocate
            + PostProcessNewJsReceiver
            + LogScriptEvents
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForRootSlots>
            + ReadAllocateJsDispatchEntry<SlotAccessorForRootSlots>
            + ReadTrustedExternalRef<SlotAccessorForRootSlots>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + Root,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let mut current = start;
        while current.base.lt(end.base) {
            let data = SnapshotByteSource::get(&raw mut (*this).source);
            SlotBase::add_assign::<{ SLOT_DATA_SIZE_USIZE }>(
                &raw mut current.base,
                Self::read_single_bytecode_data::<SlotAccessorForRootSlots, N>(
                    this,
                    data,
                    SlotAccessorForRootSlots::new(current),
                ) as u32,
            );
        }
        let _cmp = cmp_eq_impl_full_maybe_object_slot(current, end);
        rt::check!(_cmp, v8_fatal, c"current == end");
    }

    /// Helper for read_data which reads the given bytecode and fills in some heap
    /// data into the given slot. May fill in zero or multiple slots, so it returns
    /// the number of slots filled.
    pub unsafe fn read_single_bytecode_data<SlotAccessor: Copy, const N: u8>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: ReadObject
            + ReadReadOnlyHeapRef<SlotAccessor>
            + ReadRootArray<SlotAccessor>
            + Allocate
            + PostProcessNewJsReceiver
            + LogScriptEvents
            + ReadExtendedMapBitfieldEx<SlotAccessor>
            + ReadVariableRawData<SlotAccessor>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessor>
            + ReadAllocateJsDispatchEntry<SlotAccessor>
            + ReadTrustedExternalRef<SlotAccessor>
            + ReadFixedRawData<SlotAccessor>
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        SlotAccessor: WriteTrustedPointerTo
            + WriteProtectedPointerTo
            + WriteHeapObjectDirectHandle
            + WriteHeapObject
            + Object
            + ExternalPointerSlot
            + Offset
            + Write,
        IsolateT: AsIsolate + StringTable + GetAndIncNextUniqueSfiId + Root,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        String: MakeThin<IsolateT>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::read_new_object::<SlotAccessor>(this, data, slot_accessor),
            SerializerDeserializer::BACKREF => return Self::read_backref(this, data, slot_accessor),
            SerializerDeserializer::READ_ONLY_HEAP_REF => {
                return <Self as ReadReadOnlyHeapRef<SlotAccessor>>::read_read_only_heap_ref(this, data, slot_accessor);
            }
            SerializerDeserializer::ROOT_ARRAY => {
                return <Self as ReadRootArray<SlotAccessor>>::read_root_array(this, data, slot_accessor);
            }
            SerializerDeserializer::STARTUP_OBJECT_CACHE => {
                return Self::read_startup_object_cache::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::SHARED_HEAP_OBJECT_CACHE => {
                return Self::read_shared_heap_object_cache::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::NEW_CONTEXTLESS_META_MAP | SerializerDeserializer::NEW_CONTEXTFUL_META_MAP => {
                return Self::read_new_meta_map::<SlotAccessor, N>(this, data, slot_accessor);
            }
            SerializerDeserializer::EXTENDED_MAP_BIT_FIELD_EX => {
                return <Self as ReadExtendedMapBitfieldEx<SlotAccessor>>::read_extended_map_bitfield_ex(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE | SerializerDeserializer::EXTERNAL_REFERENCE => {
                return Self::read_external_reference::<SlotAccessor, N>(this, data, slot_accessor);
            }
            SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE => {
                return Self::read_raw_external_reference::<SlotAccessor, N>(this, data, slot_accessor);
            }
            SerializerDeserializer::ATTACHED_REFERENCE => {
                return Self::read_attached_reference(this, data, slot_accessor);
            }
            SerializerDeserializer::NOP => return 0,
            SerializerDeserializer::REGISTER_PENDING_FORWARD_REF => {
                return Self::read_register_pending_forward_ref(this, data, slot_accessor);
            }
            SerializerDeserializer::RESOLVE_PENDING_FORWARD_REF => {
                return Self::read_resolve_pending_forward_ref(this, data, slot_accessor);
            }
            SerializerDeserializer::SYNCHRONIZE => {
                //  If we get here then that indicates that you have a mismatch between
                //  the number of GC roots when serializing and deserializing.
                unreachable!();
            }
            SerializerDeserializer::VARIABLE_RAW_DATA => {
                return <Self as ReadVariableRawData<SlotAccessor>>::read_variable_raw_data(this, data, slot_accessor);
            }
            SerializerDeserializer::VARIABLE_REPEAT_ROOT => {
                return Self::read_variable_repeat_root::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::OFF_HEAP_BACKING_STORE
            | SerializerDeserializer::OFF_HEAP_RESIZABLE_BACKING_STORE => {
                return Self::read_off_heap_backing_store::<SlotAccessor>(this, data, slot_accessor);
            }
            SerializerDeserializer::SANDBOXED_API_REFERENCE | SerializerDeserializer::API_REFERENCE => {
                return Self::read_api_reference::<SlotAccessor, N>(this, data, slot_accessor);
            }
            SerializerDeserializer::EXTERNAL_STRING_RESOURCE => {
                return Self::read_external_string_resource::<SlotAccessor, N>(this, data, slot_accessor);
            }
            SerializerDeserializer::CLEARED_WEAK_REFERENCE => {
                return Self::read_cleared_weak_reference(this, data, slot_accessor);
            }
            SerializerDeserializer::WEAK_PREFIX => return Self::read_weak_prefix(this, data, slot_accessor),
            SerializerDeserializer::TRUSTED_POINTER_PREFIX => {
                return Self::read_trusted_pointer_prefix(this, data, slot_accessor);
            }
            SerializerDeserializer::INITIALIZE_SELF_TRUSTED_POINTER => {
                return Self::read_initialize_self_trusted_pointer::<SlotAccessor, N>(this, data, slot_accessor);
            }
            SerializerDeserializer::ALLOCATE_JS_DISPATCH_ENTRY => {
                return <Self as ReadAllocateJsDispatchEntry<SlotAccessor>>::read_allocate_js_dispatch_entry(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::JS_DISPATCH_ENTRY => {
                return Self::read_js_dispatch_entry::<_, N>(this, data, slot_accessor);
            }
            SerializerDeserializer::PROTECTED_POINTER_PREFIX => {
                return Self::read_protected_pointer_prefix::<_, N>(this, data, slot_accessor);
            }
            SerializerDeserializer::TRUSTED_EXPORT_REF => {
                return Self::read_trusted_export_ref(this, data, slot_accessor);
            }
            SerializerDeserializer::UNTRUSTED_REF => return Self::read_untrusted_ref(this, data, slot_accessor),
            SerializerDeserializer::TRUSTED_EXTERNAL_REF => {
                return <Self as ReadTrustedExternalRef<SlotAccessor>>::read_trusted_external_ref(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::REGISTER_FIXED_BACKREF => {
                return Self::read_register_fixed_backref(this, data, slot_accessor);
            }
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84
            | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => {
                return Self::read_root_array_constants::<SlotAccessor>(this, data, slot_accessor);
            }
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113
            | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => {
                return <Self as ReadFixedRawData<SlotAccessor>>::read_fixed_raw_data(this, data, slot_accessor);
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => {
                return Self::read_fixed_repeat_root::<SlotAccessor>(this, data, slot_accessor);
            }
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144
            | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161
            | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178
            | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195
            | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212
            | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229
            | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246
            | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => {
                return Self::read_fixed_backref(this, data, slot_accessor);
            }
            _ => {}
        }
        // The above switch, including UNUSED_SERIALIZER_BYTE_CODES, covers all
        // possible bytecodes; but, clang doesn't realize this, so we have an explicit
        // UNREACHABLE here too.
        unreachable!()
    }

    pub unsafe fn read_new_meta_map<SlotAccessor: Copy, const N: u8>(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessor,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
        Self: Allocate
            + PostProcessNewJsReceiver
            + LogScriptEvents
            + ReadObject
            + ReadReadOnlyHeapRef<SlotAccessorForHeapObject>
            + ReadRootArray<SlotAccessorForHeapObject>
            + GetApiReferenceAddress
            + WriteExternalStringResource<SlotAccessorForHeapObject>
            + ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>
            + ReadTrustedExternalRef<SlotAccessorForHeapObject>,
        TaggedHeapObject: modules::Handle<IsolateT, HeapObject>,
        StringTableInsertionKey: Construct<IsolateT> + IsMatch<IsolateT>,
        PtrComprCageBase: New<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        IsolateT: StringTable + AsIsolate + GetAndIncNextUniqueSfiId + Root,
        String: MakeThin<IsolateT>,
        SlotAccessor: WriteHeapObjectDirectHandle,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        let space: SnapshotSpace = if data == SerializerDeserializer::NEW_CONTEXTLESS_META_MAP {
            SnapshotSpace::ReadOnlyHeap
        } else {
            SnapshotSpace::Old
        };
        let heap_object = DirectHandle::from_handle(Self::read_meta_map::<N>(this, space));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sNewMetaMap [%s]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), snapshot_space_name(space)),
            );
        }
        <SlotAccessor as WriteHeapObjectDirectHandle>::write(
            &raw mut slot_accessor,
            heap_object,
            HeapObjectReferenceType::STRONG,
            0,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_api_reference<SlotAccessor: Copy, const N: u8>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        Self: GetApiReferenceAddress,
        IsolateT: AsIsolate,
        SlotAccessor: Object + ExternalPointerSlot,
    {
        sbxcheck!(Self::in_trusted_section::<N>(this), c"InTrustedSection()");
        let address = <Self as GetApiReferenceAddress>::get_api_reference_address(
            this,
            SnapshotByteSource::get_uint30(&raw mut (*this).source),
        );
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_API_REFERENCE {
            tag = Self::read_external_pointer_tag(this);
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::write_external_pointer(
            this,
            <SlotAccessor as Object>::object(slot_accessor).deref_heap_object(),
            <SlotAccessor as ExternalPointerSlot>::external_pointer_slot(slot_accessor, tag),
            address,
            tag,
        )
    }
}

impl Deserializer<Isolate> {
    pub unsafe fn get_api_reference_address(this: *mut Self, reference_id: u32) -> usize {
        if !Isolate::api_external_references(Self::main_thread_isolate(this)).is_null() {
            return *Isolate::api_external_references(Self::main_thread_isolate(this)).offset(reference_id as isize)
                as usize;
        }
        rt::fn_address(no_external_references_callback_c as unsafe extern "C" fn())
    }
}

impl Deserializer<LocalIsolate> {
    pub unsafe fn get_api_reference_address(this: *mut Self, reference_id: u32) -> usize {
        if !Isolate::api_external_references(Self::main_thread_isolate(this)).is_null() {
            return *Isolate::api_external_references(Self::main_thread_isolate(this)).offset(reference_id as isize)
                as usize;
        }
        rt::fn_address(no_external_references_callback_c as unsafe extern "C" fn())
    }
}

pub unsafe extern "C" fn no_external_references_callback_c() { no_external_references_callback() }

impl Deserializer<Isolate> {
    pub unsafe fn read_trusted_external_ref<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        SlotAccessor: Object + ExternalPointerSlot + Offset,
    {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let mut entry = *vector::index_mut(&raw mut (*this).external_references, index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedExternalPointer>(&raw mut entry)
                    as *const EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Deserializer::<Isolate>::get_api_reference_address(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                Self::write_external_pointer(
                    this,
                    <SlotAccessor as Object>::object(slot_accessor).deref_heap_object(),
                    <SlotAccessor as ExternalPointerSlot>::external_pointer_slot(slot_accessor, tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedCppHeapPointer>(&raw mut entry)
                    as *const EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                Self::write_external_string_resource(this, slot_accessor, (*pointer).index().read_unaligned())
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = DiscriminatedUnionExternalReferenceKind::get::<EncodedJSDispatchEntry>(&raw mut entry)
                    as *const EncodedJSDispatchEntry;
                let host = DirectHandle::from_handle(<SlotAccessor as Object>::object(slot_accessor));
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle = vector::index_mut(&raw mut (*this).trusted_dispatch_handles, index as usize);
                if eq_2(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged::<Code, Tagged<Code>>(
                        Builtins::code(Isolate::builtins(Self::main_thread_isolate(this)), builtin),
                        Self::isolate(this),
                    );
                    *handle = Factory::new_js_dispatch_handle(
                        Isolate::factory(Self::isolate(this)),
                        parameter_count,
                        code,
                        Isolate::get_js_dispatch_table_space_for(
                            Self::isolate(this),
                            HeapObject::address(host.arrow().arrow_heap_object().arrow()),
                        ),
                    );
                }
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".as_ptr(),
                        rt::va!(
                            (*this).depth,
                            rt::EMPTY.as_ptr(),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                HeapObject::relaxed_write_field_u32(
                    host.arrow().arrow_heap_object().arrow(),
                    <SlotAccessor as Offset>::offset(slot_accessor) as usize,
                    *JSDispatchHandle::value_mut(handle),
                );
                WriteBarrier::for_js_dispatch_handle(
                    host.deref_heap_object(),
                    *handle,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                1
            }
        }
    }
}

impl Deserializer<LocalIsolate> {
    pub unsafe fn read_trusted_external_ref<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32
    where
        SlotAccessor: Object + ExternalPointerSlot + Offset,
    {
        let index = SnapshotByteSource::get_uint30(&raw mut (*this).source);
        let mut entry = *vector::index_mut(&raw mut (*this).external_references, index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedExternalPointer>(&raw mut entry)
                    as *const EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Deserializer::<LocalIsolate>::get_api_reference_address(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                Self::write_external_pointer(
                    this,
                    <SlotAccessor as Object>::object(slot_accessor).deref_heap_object(),
                    <SlotAccessor as ExternalPointerSlot>::external_pointer_slot(slot_accessor, tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = DiscriminatedUnionExternalReferenceKind::get::<EncodedCppHeapPointer>(&raw mut entry)
                    as *const EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                Self::write_external_string_resource(this, slot_accessor, (*pointer).index().read_unaligned())
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = DiscriminatedUnionExternalReferenceKind::get::<EncodedJSDispatchEntry>(&raw mut entry)
                    as *const EncodedJSDispatchEntry;
                let host = DirectHandle::from_handle(<SlotAccessor as Object>::object(slot_accessor));
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle = vector::index_mut(&raw mut (*this).trusted_dispatch_handles, index as usize);
                if eq_2(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged_local_isolate::<Code, Tagged<Code>>(
                        Builtins::code(Isolate::builtins(Self::main_thread_isolate(this)), builtin),
                        Self::isolate(this),
                    );
                    *handle = FactoryBase::<LocalFactory>::new_js_dispatch_handle(
                        LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
                        parameter_count,
                        code,
                        LocalIsolate::get_js_dispatch_table_space_for(
                            Self::isolate(this),
                            HeapObject::address(host.arrow().arrow_heap_object().arrow()),
                        ),
                    );
                }
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".as_ptr(),
                        rt::va!(
                            (*this).depth,
                            rt::EMPTY.as_ptr(),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                HeapObject::relaxed_write_field_u32(
                    host.arrow().arrow_heap_object().arrow(),
                    <SlotAccessor as Offset>::offset(slot_accessor) as usize,
                    *JSDispatchHandle::value_mut(handle),
                );
                WriteBarrier::for_js_dispatch_handle(
                    host.deref_heap_object(),
                    *handle,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                1
            }
        }
    }
}

pub trait GetApiReferenceAddress: Sized {
    unsafe fn get_api_reference_address(this: *mut Self, reference_id: u32) -> usize;
}

rt::forward!(Deserializer<Isolate> as GetApiReferenceAddress: get_api_reference_address(this: *mut Self, reference_id: u32) -> usize = Self::get_api_reference_address);

rt::forward!(Deserializer<LocalIsolate> as GetApiReferenceAddress: get_api_reference_address(this: *mut Self, reference_id: u32) -> usize = Self::get_api_reference_address);
