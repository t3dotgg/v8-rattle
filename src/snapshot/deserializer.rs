// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/deserializer.cc, src/snapshot/deserializer.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports::stdout;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, EXTERNAL_POINTER_NULL_TAG, ExternalPointerTag, NULL_ADDRESS, NULL_EXTERNAL_POINTER_HANDLE,
    is_managed_external_pointer_type,
};
use crate::include::v8_primitive::ExternalStringResourceBase;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{NewWith3Values, allocator, default_delete, eq_unique_ptr, shared_ptr, unique_ptr};
use crate::lib::span::span;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::utility::{exchange_move, pair};
use crate::lib::vector::{
    VectorBackingStore_2, VectorHeapObjectHandle, VectorU32PairUnresolvedForwardRef,
    VectorU32PairUnresolvedForwardRef_2, VectorUnresolvedForwardRef, VectorUnresolvedForwardRef_2, vector,
};
use crate::src::base::discriminated_union::DiscriminatedUnionExternalReferenceKind;
use crate::src::base::logging::{check_eq, check_le, check_with_msg, cmp_lt_impl, fatal, unreachable, v8_fatal};
use crate::src::base::small_vector::New;
use crate::src::base::strong_alias::{
    HasGuardRegions, InSharedSpace, InitializedFlag, JSDispatchHandle, ResizableFlag, SharedFlag, eq_2,
};
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, CPP_HEAP_POINTER_SLOT_SIZE, EXTERNAL_POINTER_SLOT_SIZE,
    HeapObjectReferenceType, NULL_JS_DISPATCH_HANDLE, NULL_JS_DISPATCH_HANDLE_STATIC, OBJECT_ALIGNMENT_BITS,
    SYSTEM_POINTER_SIZE, ScriptEventType, ShouldThrow, TAGGED_SIZE, is_shared_allocation_type,
};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_full_maybe_object_slot;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle_2, direct_handle_tagged, direct_handle_tagged_local_isolate, handle,
    handle_local_isolate, indirect_handle_with_isolate, indirect_handle_with_isolate_local_isolate,
};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory_base::{DirectHandleAbstractCode, Handle, InitDontPublish};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::logging::log::log;
use crate::src::logging::tracing_flags::GC_STATS;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::backing_store::{BackingStore, WasmMemoryFlag};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, is_2, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::hash_table::{ELEMENTS_START_OFFSET_STATIC, EphemeronHashTable};
use crate::src::objects::heap_object::{HeapObject, is_ephemeron_hash_table, is_shared_function_info_heap_object};
use crate::src::objects::instance_type::{
    InstanceType, is_accessor_info, is_code, is_external_string, is_function_template_info, is_instruction_stream,
    is_interceptor_info, is_internalized_string, is_js_array_buffer, is_js_data_view, is_js_date,
    is_js_rab_gsab_data_view, is_js_receiver, is_js_typed_array, is_map, is_native_context, is_script,
    is_shared_function_info, is_string,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_objects::{JSDate, JSReceiver};
use crate::src::objects::map::{BitsEx, ExtendedMap, Map};
use crate::src::objects::maybe_object::cleared_value;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CastTraitsBytecodeArray, Object, VARIABLE_SIZE_SENTINEL, WriteBarrierMode,
    fast_in_read_only_space_or_small_smi_maybe_object,
};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullMaybeObjectSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE,
    memset_tagged_slot_base,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ExternalString, ExternalStringResourceWrapper, InternalizedString, SharedStringAccessGuardIfNeeded, String,
};
use crate::src::objects::string_table::{IsMatch_2, StringTableKey};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::{TaggedImpl, short_print};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{HeapObjectReference, MaybeObject};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::bytecode_verifier::BytecodeVerifier;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_le, sbxcheck_lt};
use crate::src::sandbox::cppheap_pointer_tag::EXTERNAL_STRING_RESOURCE_TAG;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ManagedResource};
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::sandbox::empty_backing_store_buffer;
use crate::src::sandbox::trusted_pointer_tag::trusted_pointer_tag_from_instance_type;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::references::SnapshotSpace;
use crate::src::snapshot::serializer_deserializer::{
    BytecodeValueEncoder, EncodedCppHeapPointer, EncodedExternalPointer, EncodedJSDispatchEntry, ExternalReferenceKind,
    SerializerDeserializer, VariableRepeatRootCount,
};
use crate::src::snapshot::snapshot_data::SerializedData;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_exposed_trusted_object, src::objects::heap_object::is_trusted_object_heap_object,
};

/// A Deserializer reads a snapshot and reconstructs the Object graph it defines.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer<IsolateT> {
    pub base: SerializerDeserializer,
    /// Cached current isolate.
    pub isolate: Ptr<IsolateT>,
    /// Objects from the attached object descriptions in the serialized user code.
    pub attached_objects: DirectHandleVector<HeapObject>,
    pub source: SnapshotByteSource,
    pub magic_number: u32,
    pub new_maps: DirectHandleVector<Map>,
    pub new_instruction_stream_objects: DirectHandleVector<InstructionStream>,
    pub accessor_infos: DirectHandleVector<AccessorInfo>,
    pub interceptor_infos: DirectHandleVector<InterceptorInfo>,
    pub function_template_infos: DirectHandleVector<FunctionTemplateInfo>,
    pub new_scripts: DirectHandleVector<Script>,
    pub new_exposed_trusted_objects: DirectHandleVector<ExposedTrustedObject>,
    pub backing_stores: VectorBackingStore_2,
    /// Vector of allocated objects that can be accessed by a backref, by index.
    pub back_refs: VectorHeapObjectHandle,
    pub fixed_back_refs: [Ptr<usize>; SerializerDeserializer::FIXED_BACKREF_COUNT as usize],
    pub num_fixed_back_refs: u32,
    /// Vector of already allocated JSDispatchTable entries.
    pub js_dispatch_entries: vector<JSDispatchHandle, allocator<JSDispatchHandle>>,
    pub unresolved_forward_refs: vector<UnresolvedForwardRef<IsolateT>, allocator<UnresolvedForwardRef<IsolateT>>>,
    pub num_unresolved_forward_refs: i32,
    pub trusted_payload: Vector<u8>,
    pub external_references:
        vector<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>,
    pub trusted_dispatch_handles: vector<JSDispatchHandle, allocator<JSDispatchHandle>>,
    pub untrusted_back_refs: VectorHeapObjectHandle,
    pub trusted_export_refs:
        vector<pair<u32, UnresolvedForwardRef<IsolateT>>, allocator<pair<u32, UnresolvedForwardRef<IsolateT>>>>,
    pub section: u8,
    pub deserializing_user_code: bool,
    pub next_reference_is_weak: bool,
    pub next_reference_is_trusted_pointer: bool,
    pub next_reference_is_protected_pointer: bool,
    /// TODO(6593): generalize rehashing, and remove this flag.
    pub should_rehash: bool,
    pub to_rehash: DirectHandleVector<HeapObject>,
    pub no_gc_stats: DisableGCStats<IsolateT>,
    pub depth: i32,
}

rt::derives!([IsolateT: Copy] Deserializer<IsolateT>, base: SerializerDeserializer);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SnapshotTrustLevel {
    /// Fully trusted (e.g., read-only snapshot).
    Trusted,
    /// An untrusted section followed by a trusted section (e.g., code caches).
    UntrustedWithTrustedSection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReferenceDescriptor<IsolateT> {
    pub type_: HeapObjectReferenceType,
    pub is_trusted_pointer: bool,
    pub is_protected_pointer: bool,
    pub _of: PhantomData<IsolateT>,
}

/// Unresolved forward references (registered with REGISTER_PENDING_FORWARD_REF)
/// are collected in order as (object, field offset) pairs. The subsequent
/// forward ref resolution (with RESOLVE_PENDING_FORWARD_REF) accesses this
/// vector by index.
///
/// The vector is cleared when there are no more unresolved forward refs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnresolvedForwardRef<IsolateT> {
    pub object: Handle_2<HeapObject>,
    pub offset: i32,
    pub descr: ReferenceDescriptor<IsolateT>,
    pub _of: PhantomData<IsolateT>,
}

impl<IsolateT: Copy> UnresolvedForwardRef<IsolateT> {
    #[inline]
    pub unsafe fn new(object: Handle_2<HeapObject>, offset: i32, descr: ReferenceDescriptor<IsolateT>) -> Self {
        Self { object, offset, descr, _of: PhantomData }
    }
}

/// With the sandbox, the SnapshotTrustLevel decides which sections a snapshot
/// has. Without the sandbox, every snapshot has a single section that combines
/// both and is trusted as a whole.
pub type DeserializerSectionIsolate = u8;
pub mod deserializer_section_isolate {
    pub const UNTRUSTED: u8 = 1 << 0;
    pub const TRUSTED: u8 = 1 << 1;
    pub const COMBINED: u8 = UNTRUSTED | TRUSTED;
}

pub type DeserializerSectionLocalIsolate = u8;
pub mod deserializer_section_local_isolate {
    pub const UNTRUSTED: u8 = 1 << 0;
    pub const TRUSTED: u8 = 1 << 1;
    pub const COMBINED: u8 = UNTRUSTED | TRUSTED;
}

/// Do not collect any gc stats during deserialization since objects might
/// be in an invalid state
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableGCStats<IsolateT> {
    pub original_gc_stats: u32,
    pub _of: PhantomData<IsolateT>,
}

impl<IsolateT: Copy> DisableGCStats<IsolateT> {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { original_gc_stats: GC_STATS.p().to_value(), _of: PhantomData };
        GC_STATS.p().assign(0);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { GC_STATS.p().assign(self.original_gc_stats); }
}

impl<IsolateT: Copy> Deserializer<IsolateT> {
    #[inline]
    pub unsafe fn has_untrusted_section(trust_level: SnapshotTrustLevel) -> bool {
        !matches!(trust_level, SnapshotTrustLevel::Trusted)
    }

    /// Add an object to back an attached reference. The order to add objects must
    /// mirror the order they are added in the serializer.
    #[inline]
    pub unsafe fn add_attached_object(&self, attached_object: DirectHandle<HeapObject>) {
        self.attached_objects.push_back(attached_object);
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<IsolateT> { self.isolate }

    #[inline]
    pub unsafe fn source(&self) -> Ptr<SnapshotByteSource> { self.source.p() }

    #[inline]
    pub unsafe fn new_instruction_stream_objects(&self) -> Vector<DirectHandle<InstructionStream>> {
        Vector::with_data(self.new_instruction_stream_objects.data(), self.new_instruction_stream_objects.size())
    }

    #[inline]
    pub unsafe fn new_maps(&self) -> Vector<DirectHandle<Map>> {
        Vector::with_data(self.new_maps.data(), self.new_maps.size())
    }

    #[inline]
    pub unsafe fn accessor_infos(&self) -> Vector<DirectHandle<AccessorInfo>> {
        Vector::with_data(self.accessor_infos.data(), self.accessor_infos.size())
    }

    #[inline]
    pub unsafe fn interceptor_infos(&self) -> Vector<DirectHandle<InterceptorInfo>> {
        Vector::with_data(self.interceptor_infos.data(), self.interceptor_infos.size())
    }

    #[inline]
    pub unsafe fn function_template_infos(&self) -> Vector<DirectHandle<FunctionTemplateInfo>> {
        Vector::with_data(self.function_template_infos.data(), self.function_template_infos.size())
    }

    #[inline]
    pub unsafe fn new_scripts(&self) -> Vector<DirectHandle<Script>> {
        Vector::with_data(self.new_scripts.data(), self.new_scripts.size())
    }

    #[inline]
    pub unsafe fn new_exposed_trusted_objects(&self) -> Vector<DirectHandle<ExposedTrustedObject>> {
        Vector::with_data(self.new_exposed_trusted_objects.data(), self.new_exposed_trusted_objects.size())
    }

    #[inline]
    // DCHECK_LT(i, backing_stores.size());
    pub unsafe fn backing_store(&self, i: usize) -> shared_ptr<BackingStore> {
        shared_ptr::new_copy(*self.backing_stores.index_mut(i))
    }

    #[inline]
    pub unsafe fn deserializing_user_code(&self) -> bool { self.deserializing_user_code }

    #[inline]
    pub unsafe fn should_rehash(&self) -> bool { self.should_rehash }

    #[inline]
    pub unsafe fn push_object_to_rehash(&self, object: DirectHandle<HeapObject>) { self.to_rehash.push_back(object); }

    #[inline(always)]
    pub unsafe fn in_untrusted_section(&self) -> bool
    where
        Self: InTrustedSection,
    {
        !<Self as InTrustedSection>::in_trusted_section(self)
    }

    pub unsafe fn write_heap_pointer_slot_accessor_for_handle(
        &self,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
        heap_object: TaggedHeapObject,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32
    where
        TaggedHeapObject: DirectHandleAbstractCode<IsolateT, HeapObject, Handle_2<HeapObject>>,
    {
        if descr.is_trusted_pointer {
            slot_accessor.write_trusted_pointer_to(heap_object, mode)
        } else {
            slot_accessor.write_heap_object(heap_object, descr.type_, 0, mode)
        }
    }

    pub unsafe fn write_heap_pointer(
        &self,
        slot_accessor: SlotAccessorForHeapObject,
        heap_object: TaggedHeapObject,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            slot_accessor.write_trusted_pointer_to(heap_object, mode)
        } else {
            slot_accessor.write_heap_object(heap_object, descr.type_, 0, mode)
        }
    }

    pub unsafe fn write_heap_pointer_slot_accessor_for_root_slots(
        &self,
        slot_accessor: SlotAccessorForRootSlots,
        heap_object: TaggedHeapObject,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            slot_accessor.write_trusted_pointer_to(heap_object, mode)
        } else {
            slot_accessor.write_heap_object(heap_object, descr.type_, 0, mode)
        }
    }

    pub unsafe fn write_heap_pointer_direct_handle_slot_accessor_for_handle(
        &self,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
        heap_object: DirectHandle<HeapObject>,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            slot_accessor.write_trusted_pointer_to(heap_object.deref_heap_object(), mode)
        } else if descr.is_protected_pointer {
            slot_accessor.write_protected_pointer_to(
                trusted_cast::<TrustedObject, HeapObject, _, _>(heap_object.deref_heap_object()),
                mode,
            )
        } else {
            slot_accessor.write_heap_object_direct_handle(heap_object, descr.type_, 0, mode)
        }
    }

    pub unsafe fn write_heap_pointer_direct_handle(
        &self,
        slot_accessor: SlotAccessorForHeapObject,
        heap_object: DirectHandle<HeapObject>,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            slot_accessor.write_trusted_pointer_to(heap_object.deref_heap_object(), mode)
        } else if descr.is_protected_pointer {
            slot_accessor.write_protected_pointer_to(
                trusted_cast::<TrustedObject, HeapObject, _, _>(heap_object.deref_heap_object()),
                mode,
            )
        } else {
            slot_accessor.write_heap_object_direct_handle(heap_object, descr.type_, 0, mode)
        }
    }

    pub unsafe fn write_heap_pointer_direct_handle_slot_accessor_for_root_slots(
        &self,
        slot_accessor: SlotAccessorForRootSlots,
        heap_object: DirectHandle<HeapObject>,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            slot_accessor.write_trusted_pointer_to(heap_object.deref_heap_object(), mode)
        } else if descr.is_protected_pointer {
            slot_accessor.write_protected_pointer_to(
                trusted_cast::<TrustedObject, HeapObject, _, _>(heap_object.deref_heap_object()),
                mode,
            )
        } else {
            slot_accessor.write_heap_object_direct_handle(heap_object, descr.type_, 0, mode)
        }
    }

    #[inline]
    pub unsafe fn write_external_pointer(
        &self,
        host: TaggedHeapObject,
        dest: ExternalPointerSlot,
        value: usize,
        tag: ExternalPointerTag,
    ) -> i32
    where
        Self: MainThreadIsolate,
    {
        // DCHECK(!next_reference_is_weak && !next_reference_is_trusted_pointer &&
        //     !next_reference_is_protected_pointer);
        let mut managed_resource: Ptr<ManagedResource> = Ptr::null();
        let mut owning_table: Ptr<ExternalPointerTable> = Ptr::null();
        let mut original_handle = NULL_EXTERNAL_POINTER_HANDLE;
        if is_managed_external_pointer_type(CppHeapPointerTagRange::new(tag)) {
            // This can currently only happen during snapshot stress mode as we cannot
            // normally serialized managed resources. In snapshot stress mode, the new
            // isolate will be destroyed and the old isolate (really, the old isolate's
            // external pointer table) therefore effectively retains ownership of the
            // resource. As such, we need to save and restore the relevant fields of
            // the external resource. Once the external pointer table itself destroys
            // the managed resource when freeing the corresponding table entry, this
            // workaround can be removed again.
            // DCHECK(v8_flags.stress_snapshot);
            managed_resource = Ptr::new(value as *mut ManagedResource);
            owning_table = managed_resource.owning_table;
            original_handle = managed_resource.ept_entry;
            managed_resource.m().owning_table = Ptr::null();
            managed_resource.m().ept_entry = NULL_EXTERNAL_POINTER_HANDLE;
        }
        if tag == EXTERNAL_POINTER_NULL_TAG && value == NULL_ADDRESS {
            dest.init_lazily_initialized();
        } else {
            dest.init(
                IsolateForSandbox::from_isolate(<Self as MainThreadIsolate>::main_thread_isolate(self)),
                host,
                value,
                tag,
            );
        }
        if !managed_resource.is_null() {
            managed_resource.m().owning_table = owning_table;
            managed_resource.m().ept_entry = original_handle;
        }
        // ExternalPointers can only be written into HeapObject fields, therefore they
        // cover (EXTERNAL_POINTER_SLOT_SIZE / TAGGED_SIZE) slots.
        EXTERNAL_POINTER_SLOT_SIZE / TAGGED_SIZE
    }

    pub unsafe fn rehash(&self)
    where
        HeapObject: RehashBasedOnMap<IsolateT>,
    {
        // DCHECK(should_rehash());
        let begin = self.to_rehash.begin();
        let end = self.to_rehash.end();
        while !begin.eq(end.p()) {
            let item = *begin.deref();
            <HeapObject as RehashBasedOnMap<IsolateT>>::rehash_based_on_map(&item, self.isolate());
            begin.inc();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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

    pub unsafe fn synchronize(&self, tag: SyncTag) {
        let _cmp = SYNCHRONIZE_EXPECTED == self.source.get();
        rt::check!(_cmp, v8_fatal, c"expected == source_.Get()");
        if V8_FLAGS.trace_deserialization.to_value() {
            let name: Ptr<i8> = match tag {
                SyncTag::Bootstrapper => c"(Bootstrapper)".p(),
                SyncTag::Builtins => c"(Builtins)".p(),
                SyncTag::ClientHeap => c"(Client heap)".p(),
                SyncTag::CodeFlusher => c"(Code flusher)".p(),
                SyncTag::CompilationCache => c"(Compilation cache)".p(),
                SyncTag::Debug => c"(Debugger)".p(),
                SyncTag::Extensions => c"(Extensions)".p(),
                SyncTag::EternalHandles => c"(Eternal handles)".p(),
                SyncTag::ExternalStringsTable => c"(External strings)".p(),
                SyncTag::GlobalHandles => c"(Global handles)".p(),
                SyncTag::HandleScope => c"(Handle scope)".p(),
                SyncTag::IdentityMap => c"(Identity map)".p(),
                SyncTag::MicroTasks => c"(Micro tasks)".p(),
                SyncTag::ReadOnlyRootList => c"(Read-only roots)".p(),
                SyncTag::Relocatable => c"(Relocatable)".p(),
                SyncTag::RetainMaps => c"(Retain maps)".p(),
                SyncTag::SharedHeapObjectCache => c"(Shareable object cache)".p(),
                SyncTag::SmiRootList => c"(Smi roots)".p(),
                SyncTag::StackRoots => c"(Stack roots)".p(),
                SyncTag::StartupObjectCache => c"(Startup object cache)".p(),
                SyncTag::StringTable => c"(Internalized strings)".p(),
                SyncTag::StrongRootList => c"(Strong root list)".p(),
                SyncTag::StrongRoots => c"(Strong roots)".p(),
                SyncTag::ThreadManager => c"(Thread manager)".p(),
                SyncTag::TracedHandles => c"(Traced handles)".p(),
                SyncTag::WeakRoots => c"(Weak roots)".p(),
                SyncTag::WriteBarrier => c"(Write barrier)".p(),
                _ => c"(!unknown!)".p(),
            };
            printf(c"Synchronize %d %s\n".p(), rt::va!(tag as i32, name));
        }
    }

    pub unsafe fn deserialize_deferred_objects(&self)
    where
        Self: ReadObject,
    {
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"-- Deferred objects\n".p(), rt::va!());
        }
        let mut code = self.source.get();
        while code != SerializerDeserializer::SYNCHRONIZE {
            let space =
                BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::decode(code);
            <Self as ReadObject>::read_object(self, space);
            code = self.source.get();
        }
    }

    pub unsafe fn deserialize_fixed_trusted_section(&self) {
        // The trusted section starts with the external references that the untrusted
        // section refers to by index.
        let table = SnapshotByteSource::new(self.trusted_payload);
        let count = table.get_uint30();
        self.trusted_payload.add_assign(table.position());
        let entries = span::<DiscriminatedUnionExternalReferenceKind>::with_first(
            self.trusted_payload.begin().cast(),
            count as usize,
        );
        self.trusted_payload.add_assign(entries.size_bytes());
        self.external_references.assign_first::<_, ()>(entries.begin(), entries.end());
        self.trusted_dispatch_handles.resize_with_value(count as usize, NULL_JS_DISPATCH_HANDLE_STATIC.p());
    }

    #[cfg(not(feature = "libv8.so"))]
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

    #[cfg(not(feature = "libv8.so"))]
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
        // DCHECK_EQ(SYNCHRONIZE, source.Get());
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

    pub unsafe fn get_and_reset_next_reference_descriptor(&self) -> ReferenceDescriptor<IsolateT> {
        // DCHECK(!(next_reference_is_weak && next_reference_is_trusted_pointer));
        let mut desc = rt::room::<ReferenceDescriptor<IsolateT>>();
        desc.type_ =
            if self.next_reference_is_weak { HeapObjectReferenceType::WEAK } else { HeapObjectReferenceType::STRONG };
        self.m().next_reference_is_weak = false;
        desc.is_trusted_pointer = self.next_reference_is_trusted_pointer;
        self.m().next_reference_is_trusted_pointer = false;
        desc.is_protected_pointer = self.next_reference_is_protected_pointer;
        self.m().next_reference_is_protected_pointer = false;
        desc
    }

    /// This returns the address of an object that has been described in the
    /// snapshot by object vector index.
    pub unsafe fn get_back_referenced_object(&self) -> Handle_2<HeapObject> {
        self.get_back_referenced_object_with_index(self.source.get_uint30())
    }

    pub unsafe fn get_back_referenced_object_with_index(&self, index: u32) -> Handle_2<HeapObject> {
        let obj = *self.back_refs.index_mut(index as usize);
        // We don't allow ThinStrings in backreferences -- if internalization produces
        // a thin string, then it should also update the backref handle.
        // DCHECK(!is_thin_string(*obj));
        // DCHECK(!HasWeakHeapObjectTag(*obj));
        obj
    }

    #[cfg(not(feature = "libv8.so"))]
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

    #[cfg(not(feature = "libv8.so"))]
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
        // DCHECK(raw_obj->check_required_alignment());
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
        // DCHECK(InstanceTypeChecker::is_map(instance_type));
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

    // clang-format on

    #[cfg(not(feature = "libv8.so"))]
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

    #[cfg(not(feature = "libv8.so"))]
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

    /// Helper for read_data which reads the given bytecode and fills in some heap
    /// data into the given slot. May fill in zero or multiple slots, so it returns
    /// the number of slots filled.
    pub unsafe fn read_single_bytecode_data<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: ReadObject
            + WriteHeapPointer<SlotAccessor, IsolateT>
            + ReadReadOnlyHeapRef<SlotAccessor>
            + ReadRootArray<SlotAccessor>
            + MainThreadIsolate
            + WriteHeapPointerTagged<SlotAccessor, IsolateT>
            + ReadNewMetaMap<SlotAccessor>
            + ReadExtendedMapBitfieldEx<SlotAccessor>
            + ReadExternalReference<SlotAccessor>
            + ReadRawExternalReference<SlotAccessor>
            + ReadRegisterPendingForwardRef<SlotAccessor>
            + ReadResolvePendingForwardRef<SlotAccessor>
            + ReadVariableRawData<SlotAccessor>
            + ReadRepeatedRoot<SlotAccessor>
            + ReadApiReference<SlotAccessor>
            + InTrustedSection
            + WriteExternalStringResource<SlotAccessor>
            + ReadClearedWeakReference<SlotAccessor>
            + ReadInitializeSelfTrustedPointer<SlotAccessor>
            + ReadAllocateJsDispatchEntry<SlotAccessor>
            + ReadJsDispatchEntry<SlotAccessor>
            + ReadTrustedExportRef<SlotAccessor>
            + ReadTrustedExternalRef<SlotAccessor>
            + ReadRootArrayConstants<SlotAccessor>
            + ReadFixedRawData<SlotAccessor>,
    {
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%02x ".p(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return self.read_new_object::<SlotAccessor>(data, slot_accessor),
            SerializerDeserializer::BACKREF => return self.read_backref::<SlotAccessor>(data, slot_accessor),
            SerializerDeserializer::READ_ONLY_HEAP_REF => {
                return <Self as ReadReadOnlyHeapRef<SlotAccessor>>::read_read_only_heap_ref(self, data, slot_accessor);
            }
            SerializerDeserializer::ROOT_ARRAY => {
                return <Self as ReadRootArray<SlotAccessor>>::read_root_array(self, data, slot_accessor);
            }
            SerializerDeserializer::STARTUP_OBJECT_CACHE => {
                return self.read_startup_object_cache::<SlotAccessor>(data, slot_accessor);
            }
            SerializerDeserializer::SHARED_HEAP_OBJECT_CACHE => {
                return self.read_shared_heap_object_cache::<SlotAccessor>(data, slot_accessor);
            }
            SerializerDeserializer::NEW_CONTEXTLESS_META_MAP | SerializerDeserializer::NEW_CONTEXTFUL_META_MAP => {
                return <Self as ReadNewMetaMap<SlotAccessor>>::read_new_meta_map(self, data, slot_accessor);
            }
            SerializerDeserializer::EXTENDED_MAP_BIT_FIELD_EX => {
                return <Self as ReadExtendedMapBitfieldEx<SlotAccessor>>::read_extended_map_bitfield_ex(
                    self,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE | SerializerDeserializer::EXTERNAL_REFERENCE => {
                return <Self as ReadExternalReference<SlotAccessor>>::read_external_reference(
                    self,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE => {
                return <Self as ReadRawExternalReference<SlotAccessor>>::read_raw_external_reference(
                    self,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::ATTACHED_REFERENCE => {
                return self.read_attached_reference::<SlotAccessor>(data, slot_accessor);
            }
            SerializerDeserializer::NOP => return 0,
            SerializerDeserializer::REGISTER_PENDING_FORWARD_REF => {
                return <Self as ReadRegisterPendingForwardRef<SlotAccessor>>::read_register_pending_forward_ref(
                    self,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::RESOLVE_PENDING_FORWARD_REF => {
                return <Self as ReadResolvePendingForwardRef<SlotAccessor>>::read_resolve_pending_forward_ref(
                    self,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::SYNCHRONIZE => {
                //  If we get here then that indicates that you have a mismatch between
                //  the number of GC roots when serializing and deserializing.
                unreachable!();
            }
            SerializerDeserializer::VARIABLE_RAW_DATA => {
                return <Self as ReadVariableRawData<SlotAccessor>>::read_variable_raw_data(self, data, slot_accessor);
            }
            SerializerDeserializer::VARIABLE_REPEAT_ROOT => {
                return self.read_variable_repeat_root::<SlotAccessor>(data, slot_accessor);
            }
            SerializerDeserializer::OFF_HEAP_BACKING_STORE
            | SerializerDeserializer::OFF_HEAP_RESIZABLE_BACKING_STORE => {
                return self.read_off_heap_backing_store::<SlotAccessor>(data, slot_accessor);
            }
            SerializerDeserializer::SANDBOXED_API_REFERENCE | SerializerDeserializer::API_REFERENCE => {
                return <Self as ReadApiReference<SlotAccessor>>::read_api_reference(self, data, slot_accessor);
            }
            SerializerDeserializer::EXTERNAL_STRING_RESOURCE => {
                return self.read_external_string_resource::<SlotAccessor>(data, slot_accessor);
            }
            SerializerDeserializer::CLEARED_WEAK_REFERENCE => {
                return <Self as ReadClearedWeakReference<SlotAccessor>>::read_cleared_weak_reference(
                    self,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::WEAK_PREFIX => return self.read_weak_prefix(data, slot_accessor),
            SerializerDeserializer::TRUSTED_POINTER_PREFIX => {
                return self.read_trusted_pointer_prefix(data, slot_accessor);
            }
            SerializerDeserializer::INITIALIZE_SELF_TRUSTED_POINTER => {
                return <Self as ReadInitializeSelfTrustedPointer<SlotAccessor>>::read_initialize_self_trusted_pointer(
                    self,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::ALLOCATE_JS_DISPATCH_ENTRY => {
                return <Self as ReadAllocateJsDispatchEntry<SlotAccessor>>::read_allocate_js_dispatch_entry(
                    self,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::JS_DISPATCH_ENTRY => {
                return <Self as ReadJsDispatchEntry<SlotAccessor>>::read_js_dispatch_entry(self, data, slot_accessor);
            }
            SerializerDeserializer::PROTECTED_POINTER_PREFIX => {
                return self.read_protected_pointer_prefix::<SlotAccessor>(data, slot_accessor);
            }
            SerializerDeserializer::TRUSTED_EXPORT_REF => {
                return <Self as ReadTrustedExportRef<SlotAccessor>>::read_trusted_export_ref(self, data, slot_accessor);
            }
            SerializerDeserializer::UNTRUSTED_REF => {
                return self.read_untrusted_ref::<SlotAccessor>(data, slot_accessor);
            }
            SerializerDeserializer::TRUSTED_EXTERNAL_REF => {
                return <Self as ReadTrustedExternalRef<SlotAccessor>>::read_trusted_external_ref(
                    self,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::REGISTER_FIXED_BACKREF => {
                return self.read_register_fixed_backref::<SlotAccessor>(data, slot_accessor);
            }
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84
            | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => {
                return <Self as ReadRootArrayConstants<SlotAccessor>>::read_root_array_constants(
                    self,
                    data,
                    slot_accessor,
                );
            }
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113
            | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => {
                return <Self as ReadFixedRawData<SlotAccessor>>::read_fixed_raw_data(self, data, slot_accessor);
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => {
                return self.read_fixed_repeat_root::<SlotAccessor>(data, slot_accessor);
            }
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144
            | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161
            | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178
            | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195
            | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212
            | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229
            | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246
            | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => {
                return self.read_fixed_backref::<SlotAccessor>(data, slot_accessor);
            }
            _ => {}
        }
        // The above switch, including UNUSED_SERIALIZER_BYTE_CODES, covers all
        // possible bytecodes; but, clang doesn't realize this, so we have an explicit
        // UNREACHABLE here too.
        unreachable!()
    }

    pub unsafe fn read_new_object<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: ReadObject + WriteHeapPointer<SlotAccessor, IsolateT>,
    {
        let space = BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::decode(data);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sNewObject [%s]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), snapshot_space_name(space)),
            );
            self.m().depth = self.depth.wrapping_add(1);
        }
        // DCHECK_IMPLIES(V8_STATIC_ROOTS_BOOL, space != SnapshotSpace::ReadOnlyHeap);
        // Save the descriptor before recursing down into reading the object.
        let descr = self.get_and_reset_next_reference_descriptor();
        let heap_object = <DirectHandle<HeapObject>>::from_handle(<Self as ReadObject>::read_object(self, space));
        if V8_FLAGS.trace_deserialization.to_value() {
            self.m().depth = self.depth.wrapping_sub(1);
        }
        <Self as WriteHeapPointer<SlotAccessor, IsolateT>>::write_heap_pointer(
            self,
            slot_accessor,
            heap_object,
            descr,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_backref<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: WriteHeapPointer<SlotAccessor, IsolateT>,
    {
        let index = self.source.get_uint30();
        let heap_object = <DirectHandle<HeapObject>>::from_handle(self.get_back_referenced_object_with_index(index));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sBackref [%u]\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index));
            // Don't print the backref object, since it might still be being
            // initialized.
            // TODO(leszeks): Have some sort of initialization marker on backrefs to
            // allow them to be printed when valid.
        }
        <Self as WriteHeapPointer<SlotAccessor, IsolateT>>::write_heap_pointer(
            self,
            slot_accessor,
            heap_object,
            self.get_and_reset_next_reference_descriptor(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_register_fixed_backref<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: WriteHeapPointer<SlotAccessor, IsolateT>,
    {
        let index = self.source.get_uint30();
        let heap_object = self.get_back_referenced_object_with_index(index);
        let _cmp = cmp_lt_impl(self.num_fixed_back_refs, SerializerDeserializer::FIXED_BACKREF_COUNT);
        rt::check!(_cmp, v8_fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v = self.num_fixed_back_refs;
        self.m().num_fixed_back_refs = v.wrapping_add(1);
        *self.fixed_back_refs.p().cast::<Ptr<usize>>().offset(v as isize).m() = heap_object.base.location();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sRegisterFixedBackref [%u]\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index));
        }
        <Self as WriteHeapPointer<SlotAccessor, IsolateT>>::write_heap_pointer(
            self,
            slot_accessor,
            <DirectHandle<HeapObject>>::from_handle(heap_object),
            self.get_and_reset_next_reference_descriptor(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_startup_object_cache<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: MainThreadIsolate + WriteHeapPointerTagged<SlotAccessor, IsolateT>,
    {
        let cache_index = self.source.get_uint30();
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(
            *<Self as MainThreadIsolate>::main_thread_isolate(self).startup_object_cache().at_mut(cache_index as usize),
        );
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sStartupObjectCache [%u] : ".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), cache_index),
            );
            short_print(heap_object.base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        <Self as WriteHeapPointerTagged<SlotAccessor, IsolateT>>::write_heap_pointer(
            self,
            slot_accessor,
            heap_object,
            self.get_and_reset_next_reference_descriptor(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_shared_heap_object_cache<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: MainThreadIsolate + WriteHeapPointerTagged<SlotAccessor, IsolateT>,
    {
        let cache_index = self.source.get_uint30();
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(
            *<Self as MainThreadIsolate>::main_thread_isolate(self)
                .shared_heap_object_cache()
                .at_mut(cache_index as usize),
        );
        // DCHECK(SharedHeapSerializer::should_be_in_shared_heap_object_cache(heap_object));
        <Self as WriteHeapPointerTagged<SlotAccessor, IsolateT>>::write_heap_pointer(
            self,
            slot_accessor,
            heap_object,
            self.get_and_reset_next_reference_descriptor(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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

    #[cfg(not(feature = "libv8.so"))]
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

    #[cfg(not(feature = "libv8.so"))]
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

    pub unsafe fn read_external_reference(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32
    where
        Self: InTrustedSection + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_IMPLIES(data == SANDBOXED_EXTERNAL_REFERENCE, COMPRESS_POINTERS_BOOL);
        let address = self.read_external_reference_case();
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE {
            tag = self.read_external_pointer_tag();
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sExternalReference [%lx, %i]\n".p(),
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

    pub unsafe fn read_external_reference_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_IMPLIES(data == SANDBOXED_EXTERNAL_REFERENCE, COMPRESS_POINTERS_BOOL);
        let address = self.read_external_reference_case();
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE {
            tag = self.read_external_pointer_tag();
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sExternalReference [%lx, %i]\n".p(),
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

    pub unsafe fn read_external_reference_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_IMPLIES(data == SANDBOXED_EXTERNAL_REFERENCE, COMPRESS_POINTERS_BOOL);
        let address = self.read_external_reference_case();
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE {
            tag = self.read_external_pointer_tag();
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sExternalReference [%lx, %i]\n".p(),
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

    pub unsafe fn read_raw_external_reference(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32
    where
        Self: InTrustedSection + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_IMPLIES(data == SANDBOXED_EXTERNAL_REFERENCE, COMPRESS_POINTERS_BOOL);
        let mut address: usize = 0;
        self.source.copy_raw(address.p().cast(), SYSTEM_POINTER_SIZE as usize);
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE {
            tag = self.read_external_pointer_tag();
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRawExternalReference [%lx, %i]\n".p(),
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

    pub unsafe fn read_raw_external_reference_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_IMPLIES(data == SANDBOXED_EXTERNAL_REFERENCE, COMPRESS_POINTERS_BOOL);
        let mut address: usize = 0;
        self.source.copy_raw(address.p().cast(), SYSTEM_POINTER_SIZE as usize);
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE {
            tag = self.read_external_pointer_tag();
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRawExternalReference [%lx, %i]\n".p(),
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

    pub unsafe fn read_raw_external_reference_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_IMPLIES(data == SANDBOXED_EXTERNAL_REFERENCE, COMPRESS_POINTERS_BOOL);
        let mut address: usize = 0;
        self.source.copy_raw(address.p().cast(), SYSTEM_POINTER_SIZE as usize);
        let mut tag = EXTERNAL_POINTER_NULL_TAG;
        if data == SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE {
            tag = self.read_external_pointer_tag();
        }
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRawExternalReference [%lx, %i]\n".p(),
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

    pub unsafe fn read_attached_reference<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: WriteHeapPointer<SlotAccessor, IsolateT>,
    {
        let index = self.source.get_uint30();
        let heap_object = *self.attached_objects.index_mut(index as usize);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sAttachedReference [%u] : ".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index));
            short_print(heap_object.deref_heap_object().base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        <Self as WriteHeapPointer<SlotAccessor, IsolateT>>::write_heap_pointer(
            self,
            slot_accessor,
            heap_object,
            self.get_and_reset_next_reference_descriptor(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_register_pending_forward_ref(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    {
        let descr = self.get_and_reset_next_reference_descriptor();
        self.unresolved_forward_refs.emplace_back_with_3_args(slot_accessor.object(), slot_accessor.offset(), descr);
        self.m().num_unresolved_forward_refs = self.num_unresolved_forward_refs.wrapping_add(1);
        1
    }

    pub unsafe fn read_register_pending_forward_ref_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    {
        let descr = self.get_and_reset_next_reference_descriptor();
        self.unresolved_forward_refs.emplace_back_with_3_args(slot_accessor.object(), slot_accessor.offset(), descr);
        self.m().num_unresolved_forward_refs = self.num_unresolved_forward_refs.wrapping_add(1);
        1
    }

    pub unsafe fn read_register_pending_forward_ref_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    {
        let descr = self.get_and_reset_next_reference_descriptor();
        self.unresolved_forward_refs.emplace_back_with_3_args(slot_accessor.object(), slot_accessor.offset(), descr);
        self.m().num_unresolved_forward_refs = self.num_unresolved_forward_refs.wrapping_add(1);
        1
    }

    pub unsafe fn read_resolve_pending_forward_ref(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        // Pending forward refs can only be resolved after the heap object's map
        // field is deserialized; currently they only appear immediately after
        // the map field or after the 'self' indirect pointer for trusted objects.
        // DCHECK(slot_accessor.offset() == sizeof(HeapObject) || slot_accessor.offset() ==
        //     ExposedTrustedObject::HEADER_SIZE);
        let obj = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let index = self.source.get_uint30();
        let forward_ref = self.unresolved_forward_refs.index_mut(index as usize);
        let slot = SlotAccessorForHeapObject::for_slot_offset(forward_ref.object, forward_ref.offset);
        self.write_heap_pointer_direct_handle(slot, obj, forward_ref.descr, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.m().num_unresolved_forward_refs = self.num_unresolved_forward_refs.wrapping_sub(1);
        if self.num_unresolved_forward_refs == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            self.unresolved_forward_refs.clear();
        } else {
            // Otherwise, at least clear the pending field.
            forward_ref.m().object = Handle_2::<HeapObject>::new();
        }
        0
    }

    pub unsafe fn read_resolve_pending_forward_ref_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // Pending forward refs can only be resolved after the heap object's map
        // field is deserialized; currently they only appear immediately after
        // the map field or after the 'self' indirect pointer for trusted objects.
        // DCHECK(slot_accessor.offset() == sizeof(HeapObject) || slot_accessor.offset() ==
        //     ExposedTrustedObject::HEADER_SIZE);
        let obj = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let index = self.source.get_uint30();
        let forward_ref = self.unresolved_forward_refs.index_mut(index as usize);
        let slot = SlotAccessorForHeapObject::for_slot_offset(forward_ref.object, forward_ref.offset);
        self.write_heap_pointer_direct_handle(slot, obj, forward_ref.descr, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.m().num_unresolved_forward_refs = self.num_unresolved_forward_refs.wrapping_sub(1);
        if self.num_unresolved_forward_refs == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            self.unresolved_forward_refs.clear();
        } else {
            // Otherwise, at least clear the pending field.
            forward_ref.m().object = Handle_2::<HeapObject>::new();
        }
        0
    }

    pub unsafe fn read_resolve_pending_forward_ref_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // Pending forward refs can only be resolved after the heap object's map
        // field is deserialized; currently they only appear immediately after
        // the map field or after the 'self' indirect pointer for trusted objects.
        // DCHECK(slot_accessor.offset() == sizeof(HeapObject) || slot_accessor.offset() ==
        //     ExposedTrustedObject::HEADER_SIZE);
        let obj = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let index = self.source.get_uint30();
        let forward_ref = self.unresolved_forward_refs.index_mut(index as usize);
        let slot = SlotAccessorForHeapObject::for_slot_offset(forward_ref.object, forward_ref.offset);
        self.write_heap_pointer_direct_handle(slot, obj, forward_ref.descr, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.m().num_unresolved_forward_refs = self.num_unresolved_forward_refs.wrapping_sub(1);
        if self.num_unresolved_forward_refs == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            self.unresolved_forward_refs.clear();
        } else {
            // Otherwise, at least clear the pending field.
            forward_ref.m().object = Handle_2::<HeapObject>::new();
        }
        0
    }

    pub unsafe fn read_variable_raw_data(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        // This operation is only supported for tagged-size slots, else we might
        // become misaligned.
        // DCHECK_EQ(decltype(slot_accessor.slot())::kSlotDataSize, TAGGED_SIZE);
        let size_in_tagged = self.source.get_uint30();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sVariableRawData [%u] :".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), size_in_tagged));
            for i in 0..size_in_tagged {
                printf(c" %0*x".p(), rt::va!(TAGGED_SIZE / 2, *self.source.data().cast::<u32>().offset(i as isize)));
            }
            printf(c"\n".p(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        self.source.copy_slots_u32(slot_accessor.slot().location(), size_in_tagged);
        size_in_tagged as i32
    }

    pub unsafe fn read_variable_raw_data_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // This operation is only supported for tagged-size slots, else we might
        // become misaligned.
        // DCHECK_EQ(decltype(slot_accessor.slot())::kSlotDataSize, TAGGED_SIZE);
        let size_in_tagged = self.source.get_uint30();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sVariableRawData [%u] :".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), size_in_tagged));
            for i in 0..size_in_tagged {
                printf(c" %0*x".p(), rt::va!(TAGGED_SIZE / 2, *self.source.data().cast::<u32>().offset(i as isize)));
            }
            printf(c"\n".p(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        self.source.copy_slots_u32(slot_accessor.slot().location(), size_in_tagged);
        size_in_tagged as i32
    }

    pub unsafe fn read_variable_raw_data_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // This operation is only supported for tagged-size slots, else we might
        // become misaligned.
        // DCHECK_EQ(decltype(slot_accessor.slot())::kSlotDataSize, TAGGED_SIZE);
        let size_in_tagged = self.source.get_uint30();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sVariableRawData [%u] :".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), size_in_tagged));
            for i in 0..size_in_tagged {
                printf(c" %0*x".p(), rt::va!(TAGGED_SIZE / 2, *self.source.data().cast::<u32>().offset(i as isize)));
            }
            printf(c"\n".p(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        self.source.copy_slots(slot_accessor.slot().location(), size_in_tagged);
        size_in_tagged as i32
    }

    pub unsafe fn read_variable_repeat_root<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: ReadRepeatedRoot<SlotAccessor>,
    {
        let repeats = VariableRepeatRootCount::decode(self.source.get_uint30() as i32);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sVariableRepeat [%u] : ".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), repeats));
        }
        let ret_ = <Self as ReadRepeatedRoot<SlotAccessor>>::read_repeated_root(self, slot_accessor, repeats);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"\n".p(), rt::va!());
        }
        ret_
    }

    pub unsafe fn read_off_heap_backing_store<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: MainThreadIsolate,
    {
        let byte_length = self.source.get_uint32();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sOffHeapBackingStore [%u]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), byte_length),
            );
        }
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = unique_ptr::<BackingStore, default_delete<BackingStore>>::new());
        if data == SerializerDeserializer::OFF_HEAP_BACKING_STORE {
            backing_store.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(BackingStore::allocate(
                    <Self as MainThreadIsolate>::main_thread_isolate(self),
                    byte_length as usize,
                    SharedFlag::new(false),
                    InitializedFlag::new(false),
                ))
                .0,
            ));
        } else {
            let max_byte_length = self.source.get_uint32();
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            JSArrayBuffer::get_resizable_backing_store_page_configuration(
                Ptr::null(),
                byte_length as usize,
                max_byte_length as usize,
                ShouldThrow::DontThrow,
                page_size.p(),
                initial_pages.p(),
                max_pages.p(),
            );
            // DCHECK(result.from_just());
            backing_store.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(BackingStore::try_allocate_and_partially_commit_memory(
                    <Self as MainThreadIsolate>::main_thread_isolate(self),
                    byte_length as usize,
                    max_byte_length as usize,
                    page_size,
                    initial_pages,
                    max_pages,
                    WasmMemoryFlag::NotWasm,
                    SharedFlag::new(false),
                    HasGuardRegions::new(false),
                ))
                .0,
            ));
        }
        rt::check!(!eq_unique_ptr(backing_store, Ptr::null()), v8_fatal, c"(backing_store) != nullptr");
        sbxcheck_le!(
            self.source.position().wrapping_add(byte_length as usize),
            self.source.length(),
            c"source_.position() + byte_length <= source_.length()"
        );
        self.source.copy_raw(backing_store.buffer_start(), byte_length as usize);
        self.backing_stores.push_back(Ptr::to(&mut rt::scoped(shared_ptr::from_unique_ptr(backing_store.p())).0));
        0
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_api_reference(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32
    where
        Self: InTrustedSection + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_IMPLIES(data == SANDBOXED_API_REFERENCE, COMPRESS_POINTERS_BOOL);
        let address = self.get_api_reference_address(self.source.get_uint30());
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

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_api_reference_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_IMPLIES(data == SANDBOXED_API_REFERENCE, COMPRESS_POINTERS_BOOL);
        let address = self.get_api_reference_address(self.source.get_uint30());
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

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_api_reference_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection + MainThreadIsolate,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_IMPLIES(data == SANDBOXED_API_REFERENCE, COMPRESS_POINTERS_BOOL);
        let address = self.get_api_reference_address(self.source.get_uint30());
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

    pub unsafe fn read_external_string_resource<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: InTrustedSection + WriteExternalStringResource<SlotAccessor>,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        let reference_id = self.source.get_uint30();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sExternalStringResource [%u]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), reference_id),
            );
        }
        <Self as WriteExternalStringResource<SlotAccessor>>::write_external_string_resource(
            self,
            slot_accessor,
            reference_id,
        )
    }

    pub unsafe fn read_cleared_weak_reference(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sClearedWeakReference\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr())));
        }
        slot_accessor.write(
            TaggedUnion::from_tagged_cleared_weak_value(cleared_value()),
            0,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_cleared_weak_reference_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sClearedWeakReference\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr())));
        }
        slot_accessor.write(
            TaggedUnion::from_tagged_cleared_weak_value(cleared_value()),
            0,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_cleared_weak_reference_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sClearedWeakReference\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr())));
        }
        slot_accessor.write(
            TaggedUnion::from_tagged_cleared_weak_value(cleared_value()),
            0,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_weak_prefix<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sWeakPrefix\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr())));
        }
        // We shouldn't have two weak prefixes in a row.
        // DCHECK(!next_reference_is_weak);
        // We shouldn't have weak refs without a current object.
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        self.m().next_reference_is_weak = true;
        0
    }

    pub unsafe fn read_trusted_pointer_prefix<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sTrustedPointerPrefix\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr())));
        }
        // We shouldn't have two indirect pointer prefixes in a row.
        // DCHECK(!next_reference_is_trusted_pointer);
        // We shouldn't have a indirect pointer prefix without a current object.
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        self.m().next_reference_is_trusted_pointer = true;
        0
    }

    pub unsafe fn read_initialize_self_trusted_pointer(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32
    where
        Self: InTrustedSection,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        // DCHECK(is_exposed_trusted_object(*slot_accessor.object()));
        // DCHECK_EQ(slot_accessor.offset(), offsetof(ExposedTrustedObject, self_trusted_pointer));
        let host = trusted_cast::<ExposedTrustedObject, HeapObject, _, Tagged<ExposedTrustedObject>>(
            slot_accessor.object().deref_heap_object(),
        );
        <ExposedTrustedObject as InitDontPublish<IsolateT>>::init_dont_publish(&host, self.isolate());
        self.new_exposed_trusted_objects.push_back(<DirectHandle<ExposedTrustedObject>>::from_handle(trusted_cast::<
            ExposedTrustedObject,
            HeapObject,
            _,
            Handle_2<ExposedTrustedObject>,
        >(
            slot_accessor.object(),
        )));
        1
    }

    pub unsafe fn read_initialize_self_trusted_pointer_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        // DCHECK(is_exposed_trusted_object(*slot_accessor.object()));
        // DCHECK_EQ(slot_accessor.offset(), offsetof(ExposedTrustedObject, self_trusted_pointer));
        let host = trusted_cast::<ExposedTrustedObject, HeapObject, _, Tagged<ExposedTrustedObject>>(
            slot_accessor.object().deref_heap_object(),
        );
        <ExposedTrustedObject as InitDontPublish<IsolateT>>::init_dont_publish(&host, self.isolate());
        self.new_exposed_trusted_objects.push_back(<DirectHandle<ExposedTrustedObject>>::from_handle(trusted_cast::<
            ExposedTrustedObject,
            HeapObject,
            _,
            Handle_2<ExposedTrustedObject>,
        >(
            slot_accessor.object(),
        )));
        1
    }

    pub unsafe fn read_initialize_self_trusted_pointer_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        // DCHECK(is_exposed_trusted_object(*slot_accessor.object()));
        // DCHECK_EQ(slot_accessor.offset(), offsetof(ExposedTrustedObject, self_trusted_pointer));
        let host = trusted_cast::<ExposedTrustedObject, HeapObject, _, Tagged<ExposedTrustedObject>>(
            slot_accessor.object().deref_heap_object(),
        );
        <ExposedTrustedObject as InitDontPublish<IsolateT>>::init_dont_publish(&host, self.isolate());
        self.new_exposed_trusted_objects.push_back(<DirectHandle<ExposedTrustedObject>>::from_handle(trusted_cast::<
            ExposedTrustedObject,
            HeapObject,
            _,
            Handle_2<ExposedTrustedObject>,
        >(
            slot_accessor.object(),
        )));
        1
    }

    pub unsafe fn read_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32
    where
        Self: InTrustedSection,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let entry_id = self.source.get_uint30();
        // DCHECK_LT(entry_id, js_dispatch_entries.size());
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sJSDispatchEntry [%u]\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), entry_id));
        }
        let handle = *self.js_dispatch_entries.index_mut(entry_id as usize);
        // DCHECK_NE(handle, NULL_JS_DISPATCH_HANDLE);
        host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_js_dispatch_entry_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        Self: InTrustedSection,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let entry_id = self.source.get_uint30();
        // DCHECK_LT(entry_id, js_dispatch_entries.size());
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sJSDispatchEntry [%u]\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), entry_id));
        }
        let handle = *self.js_dispatch_entries.index_mut(entry_id as usize);
        // DCHECK_NE(handle, NULL_JS_DISPATCH_HANDLE);
        host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_js_dispatch_entry_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        Self: InTrustedSection,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let entry_id = self.source.get_uint30();
        // DCHECK_LT(entry_id, js_dispatch_entries.size());
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sJSDispatchEntry [%u]\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), entry_id));
        }
        let handle = *self.js_dispatch_entries.index_mut(entry_id as usize);
        // DCHECK_NE(handle, NULL_JS_DISPATCH_HANDLE);
        host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_protected_pointer_prefix<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: InTrustedSection,
    {
        sbxcheck!(<Self as InTrustedSection>::in_trusted_section(self), c"InTrustedSection()");
        // We shouldn't have two protected pointer prefixes in a row.
        // DCHECK(!next_reference_is_protected_pointer);
        // We shouldn't have a protected pointer prefix without a current object.
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        self.m().next_reference_is_protected_pointer = true;
        0
    }

    pub unsafe fn read_trusted_export_ref(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32
    where
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    {
        // DCHECK(in_untrusted_section());
        let index = self.source.get_uint30();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sTrustedExportRef [%u]\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index));
        }
        let descr = self.get_and_reset_next_reference_descriptor();
        // DCHECK(descr.is_trusted_pointer);
        self.trusted_export_refs.emplace_back_with_2_args::<Ptr<u32>, UnresolvedForwardRef<IsolateT>, _, Ptr<UnresolvedForwardRef<IsolateT>>>(index, Ptr::to(&mut UnresolvedForwardRef::new(slot_accessor.object(), slot_accessor.offset(), descr)));
        1
    }

    pub unsafe fn read_trusted_export_ref_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    {
        // DCHECK(in_untrusted_section());
        let index = self.source.get_uint30();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sTrustedExportRef [%u]\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index));
        }
        let descr = self.get_and_reset_next_reference_descriptor();
        // DCHECK(descr.is_trusted_pointer);
        self.trusted_export_refs.emplace_back_with_2_args::<Ptr<u32>, UnresolvedForwardRef<IsolateT>, _, Ptr<UnresolvedForwardRef<IsolateT>>>(index, Ptr::to(&mut UnresolvedForwardRef::new(slot_accessor.object(), slot_accessor.offset(), descr)));
        1
    }

    pub unsafe fn read_trusted_export_ref_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    {
        // DCHECK(in_untrusted_section());
        let index = self.source.get_uint30();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sTrustedExportRef [%u]\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index));
        }
        let descr = self.get_and_reset_next_reference_descriptor();
        // DCHECK(descr.is_trusted_pointer);
        self.trusted_export_refs.emplace_back_with_2_args::<Ptr<u32>, UnresolvedForwardRef<IsolateT>, _, Ptr<UnresolvedForwardRef<IsolateT>>>(index, Ptr::to(&mut UnresolvedForwardRef::new(slot_accessor.object(), slot_accessor.offset(), descr)));
        1
    }

    pub unsafe fn read_untrusted_ref<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: WriteHeapPointerTagged<SlotAccessor, IsolateT>,
    {
        // DCHECK(InTrustedSection());
        let index = self.source.get_uint30();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sUntrustedRef [%u]\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index));
        }
        <Self as WriteHeapPointerTagged<SlotAccessor, IsolateT>>::write_heap_pointer(
            self,
            slot_accessor,
            (*self.untrusted_back_refs.index_mut(index as usize)).deref_heap_object(),
            self.get_and_reset_next_reference_descriptor(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_fixed_raw_data(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times TAGGED_SIZE.
        let size_in_tagged =
            <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::decode(data) as u32;
        let size_in_slots = size_in_tagged;
        // FIXED_RAW_DATA can have TAGGED_SIZE != TSlot::kSlotDataSize when
        // serializing Smi roots in pointer-compressed builds. In this case, the
        // size in bytes is unconditionally the (full) slot size.
        // DCHECK_IMPLIES(TAGGED_SIZE != TSlot::kSlotDataSize, size_in_slots == 1);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sFixedRawData [%u] :".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), size_in_tagged));
            for i in 0..size_in_tagged {
                printf(c" %0*x".p(), rt::va!(TAGGED_SIZE / 2, *self.source.data().cast::<u32>().offset(i as isize)));
            }
            printf(c"\n".p(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        self.source.copy_slots_u32(slot_accessor.slot().location(), size_in_slots);
        size_in_slots as i32
    }

    pub unsafe fn read_fixed_raw_data_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times TAGGED_SIZE.
        let size_in_tagged =
            <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::decode(data) as u32;
        let size_in_slots = size_in_tagged;
        // FIXED_RAW_DATA can have TAGGED_SIZE != TSlot::kSlotDataSize when
        // serializing Smi roots in pointer-compressed builds. In this case, the
        // size in bytes is unconditionally the (full) slot size.
        // DCHECK_IMPLIES(TAGGED_SIZE != TSlot::kSlotDataSize, size_in_slots == 1);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sFixedRawData [%u] :".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), size_in_tagged));
            for i in 0..size_in_tagged {
                printf(c" %0*x".p(), rt::va!(TAGGED_SIZE / 2, *self.source.data().cast::<u32>().offset(i as isize)));
            }
            printf(c"\n".p(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        self.source.copy_slots_u32(slot_accessor.slot().location(), size_in_slots);
        size_in_slots as i32
    }

    pub unsafe fn read_fixed_raw_data_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times TAGGED_SIZE.
        let size_in_tagged =
            <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::decode(data) as u32;
        let size_in_slots = (size_in_tagged as usize / (SLOT_DATA_SIZE_USIZE / TAGGED_SIZE as usize)) as u32;
        // FIXED_RAW_DATA can have TAGGED_SIZE != TSlot::kSlotDataSize when
        // serializing Smi roots in pointer-compressed builds. In this case, the
        // size in bytes is unconditionally the (full) slot size.
        // DCHECK_IMPLIES(TAGGED_SIZE != TSlot::kSlotDataSize, size_in_slots == 1);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sFixedRawData [%u] :".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), size_in_tagged));
            for i in 0..size_in_tagged {
                printf(c" %0*x".p(), rt::va!(TAGGED_SIZE / 2, *self.source.data().cast::<u32>().offset(i as isize)));
            }
            printf(c"\n".p(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        self.source.copy_slots(slot_accessor.slot().location(), size_in_slots);
        size_in_slots as i32
    }

    pub unsafe fn read_extended_map_bitfield_ex(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        let bit_field_ex = self.source.get();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = (*Ptr::to(&mut slot_accessor.slot().base))
            .sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1)
            .location()
            .cast::<ExtendedMap>();
        extended_map.set_bit_field_ex(BitsEx::from_u8(bit_field_ex));
        0
    }

    pub unsafe fn read_extended_map_bitfield_ex_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let bit_field_ex = self.source.get();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = (*Ptr::to(&mut slot_accessor.slot().base))
            .sub_u32_mut::<{ SLOT_DATA_SIZE_U32 }>(1)
            .location()
            .cast::<ExtendedMap>();
        extended_map.set_bit_field_ex(BitsEx::from_u8(bit_field_ex));
        0
    }

    pub unsafe fn read_extended_map_bitfield_ex_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let bit_field_ex = self.source.get();
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = (*Ptr::to(&mut slot_accessor.slot().base))
            .sub_u32_mut::<{ SLOT_DATA_SIZE_USIZE }>(1)
            .location()
            .cast::<ExtendedMap>();
        extended_map.set_bit_field_ex(BitsEx::from_u8(bit_field_ex));
        0
    }

    pub unsafe fn read_fixed_repeat_root<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: ReadRepeatedRoot<SlotAccessor>,
    {
        let repeats = <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_REPEAT_ROOT }, 2, 17>>::decode(data);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sFixedRepeat [%u] : ".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), repeats));
        }
        let ret_ = <Self as ReadRepeatedRoot<SlotAccessor>>::read_repeated_root(self, slot_accessor, repeats);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"\n".p(), rt::va!());
        }
        ret_
    }

    pub unsafe fn read_fixed_backref<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: WriteHeapPointer<SlotAccessor, IsolateT>,
    {
        let index =
            <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_BACKREF }, 0, 127>>::decode_fixed_backref(data)
                as u32;
        sbxcheck_lt!(index, self.num_fixed_back_refs, c"index < num_fixed_back_refs_");
        let heap_object = Handle_2::<HeapObject>::with_location(
            *self.fixed_back_refs.p().cast::<Ptr<usize>>().offset(index as isize),
        );
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%*sFixedBackref [%u]\n".p(), rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index));
        }
        <Self as WriteHeapPointer<SlotAccessor, IsolateT>>::write_heap_pointer(
            self,
            slot_accessor,
            <DirectHandle<HeapObject>>::from_handle(heap_object),
            self.get_and_reset_next_reference_descriptor(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        )
    }

    /// A helper function for read_data for reading external references.
    #[inline]
    pub unsafe fn read_external_reference_case(&self) -> usize
    where
        Self: MainThreadIsolate,
    {
        // DCHECK(InTrustedSection());
        let reference_id = self.source.get_uint30();
        <Self as MainThreadIsolate>::main_thread_isolate(self).external_reference_table().address(reference_id)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_api_reference_address(&self, reference_id: u32) -> usize
    where
        Self: MainThreadIsolate,
    {
        if !<Self as MainThreadIsolate>::main_thread_isolate(self).api_external_references().is_null() {
            // DCHECK_WITH_MSG(reference_id < num_api_references, "too few external references provided through the API");
            return *<Self as MainThreadIsolate>::main_thread_isolate(self)
                .api_external_references()
                .offset(reference_id as isize) as usize;
        }
        rt::fn_address(no_external_references_callback as unsafe fn())
    }

    /// A helper function for reading external pointer tags.
    // DCHECK(InTrustedSection());
    pub unsafe fn read_external_pointer_tag(&self) -> ExternalPointerTag {
        self.source.get_uint30() as ExternalPointerTag
    }
}

impl Deserializer<Isolate> {
    #[inline]
    pub unsafe fn main_thread_isolate(&self) -> Ptr<Isolate> { self.isolate.as_isolate() }

    /// Bytecodes that could corrupt memory outside the sandbox are only allowed in
    /// the trusted and the combined section.
    #[inline(always)]
    pub unsafe fn in_trusted_section(&self) -> bool { (self.section & deserializer_section_isolate::TRUSTED) != 0 }

    /// Create a deserializer from a snapshot byte source.
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        untrusted_payload: Vector<u8>,
        trusted_payload: Vector<u8>,
        magic_number: u32,
        deserializing_user_code: bool,
        can_rehash: bool,
        trust_level: SnapshotTrustLevel,
    ) {
        *self.p().cast::<SerializerDeserializer>().m() = SerializerDeserializer::new();
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZER_ISOLATE_VTABLE));
        self.m().isolate = isolate;
        self.m().attached_objects = <DirectHandleVector<HeapObject>>::new(isolate);
        self.m().source = SnapshotByteSource::new(untrusted_payload);
        self.m().magic_number = magic_number;
        self.m().new_maps = <DirectHandleVector<Map>>::new(isolate);
        self.m().new_instruction_stream_objects = <DirectHandleVector<InstructionStream>>::new(isolate);
        self.m().accessor_infos = <DirectHandleVector<AccessorInfo>>::new(isolate);
        self.m().interceptor_infos = <DirectHandleVector<InterceptorInfo>>::new(isolate);
        self.m().function_template_infos = <DirectHandleVector<FunctionTemplateInfo>>::new(isolate);
        self.m().new_scripts = <DirectHandleVector<Script>>::new(isolate);
        self.m().new_exposed_trusted_objects = <DirectHandleVector<ExposedTrustedObject>>::new(isolate);
        self.m().backing_stores = VectorBackingStore_2::new();
        self.m().back_refs = VectorHeapObjectHandle::new();
        self.m().num_fixed_back_refs = 0;
        self.m().js_dispatch_entries = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::new();
        self.m().unresolved_forward_refs = VectorUnresolvedForwardRef::new();
        self.m().num_unresolved_forward_refs = 0;
        self.m().trusted_payload = trusted_payload;
        self.m().external_references =
            vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::new(
            );
        self.m().trusted_dispatch_handles = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::new();
        self.m().untrusted_back_refs = VectorHeapObjectHandle::new();
        self.m().trusted_export_refs = VectorU32PairUnresolvedForwardRef::new();
        self.m().section = if Self::has_untrusted_section(trust_level) {
            deserializer_section_isolate::UNTRUSTED
        } else {
            deserializer_section_isolate::COMBINED
        };
        self.m().deserializing_user_code = deserializing_user_code;
        self.m().next_reference_is_weak = false;
        self.m().next_reference_is_trusted_pointer = false;
        self.m().next_reference_is_protected_pointer = false;
        self.m().should_rehash = (V8_FLAGS.rehash_snapshot.to_value() && can_rehash) || deserializing_user_code;
        self.m().to_rehash = <DirectHandleVector<HeapObject>>::new(isolate);
        self.m().no_gc_stats = DisableGCStats::<Isolate>::new();
        self.m().depth = 0;
        // DCHECK_NOT_NULL(isolate);
        isolate.register_deserializer_started();
        // We start the indices here at 1, so that we can distinguish between an
        // actual index and an empty backing store (serialized as
        // EMPTY_BACKING_STORE_REF_SENTINEL) in a deserialized object requiring fix-up.
        self.backing_stores.push_back(Ptr::to(&mut rt::scoped(<shared_ptr<BackingStore>>::new()).0));
        self.back_refs.reserve(2048);
        self.js_dispatch_entries.reserve(512);
        let _cmp = self.magic_number == SerializedData::MAGIC_NUMBER;
        rt::check!(_cmp, v8_fatal, c"magic_number_ == SerializedData::kMagicNumber");
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZER_ISOLATE_VTABLE));
        self.isolate.register_deserializer_finished();
        self.no_gc_stats.destroy();
        self.to_rehash.destroy();
        self.trusted_export_refs.destroy();
        self.untrusted_back_refs.destroy();
        self.trusted_dispatch_handles.destroy();
        self.external_references.destroy();
        self.unresolved_forward_refs.destroy();
        self.js_dispatch_entries.destroy();
        self.back_refs.destroy();
        self.backing_stores.destroy_2();
        self.new_exposed_trusted_objects.destroy();
        self.new_scripts.destroy();
        self.function_template_infos.destroy();
        self.interceptor_infos.destroy();
        self.accessor_infos.destroy();
        self.new_instruction_stream_objects.destroy();
        self.new_maps.destroy();
        self.attached_objects.destroy();
        SerializerDeserializer::destroy(self);
    }

    pub unsafe fn log_new_map_events(&self) {
        if !V8_FLAGS.log_maps.to_value() {
            return;
        }
        let begin = self.new_maps.begin();
        let end = self.new_maps.end();
        while !begin.eq(end.p()) {
            let map = *begin.deref();
            // DCHECK(v8_flags.log_maps);
            log!(self.isolate(), map_create(map.deref()));
            log!(self.isolate(), map_details(map.deref()));
            begin.inc();
        }
    }

    pub unsafe fn log_script_events(&self, script: Tagged<Script>) {
        log!(self.isolate(), script_event(ScriptEventType::Deserialize, script.id()));
        log!(self.isolate(), script_details(script));
    }

    pub unsafe fn post_process_exposed_trusted_objects(&self) {
        rt::object!(zone = Zone::construct(self.isolate().allocator(), c"PostProcessExposedTrustedObjects".p()));
        let range = self.new_exposed_trusted_objects();
        for obj in rt::values(range.begin(), range.end()) {
            if is_2::<BytecodeArray, _, _, CastTraitsBytecodeArray, _>(obj.deref()) {
                let bytecode = trusted_cast::<BytecodeArray, ExposedTrustedObject, _, DirectHandle<BytecodeArray>>(obj);
                BytecodeVerifier::verify(
                    IsolateForSandbox::from_isolate(self.isolate()),
                    indirect_handle_with_isolate(bytecode, self.isolate()),
                    zone,
                );
            } else {
                obj.publish(self.isolate());
            }
        }
    }

    /// Should be called only on the main thread (not thread safe).
    pub unsafe fn post_process_new_js_receiver(
        &self,
        map: Tagged<Map>,
        obj: DirectHandle<JSReceiver>,
        instance_type: InstanceType,
        space: SnapshotSpace,
    ) {
        // DCHECK_EQ(map->instance_type(), instance_type);
        if is_js_data_view(instance_type) || is_js_rab_gsab_data_view(instance_type) {
            let data_view =
                cast::<JSDataViewOrRabGsabDataView, JSReceiver, _, Tagged<JSDataViewOrRabGsabDataView>>(obj.deref());
            let buffer = cast::<JSArrayBuffer, JSArrayBuffer, _, Tagged<JSArrayBuffer>>(data_view.buffer());
            if buffer.was_detached() {
                // Directly set the data pointer to point to the empty_backing_store_buffer.
                // Otherwise, we might end up setting it to empty_backing_store_buffer() +
                // byte_offset() which would result in an invalid pointer.
                data_view.set_data_pointer(self.main_thread_isolate(), empty_backing_store_buffer());
            } else {
                let backing_store = buffer.backing_store();
                data_view.set_data_pointer(
                    self.main_thread_isolate(),
                    backing_store.cast::<u8>().add(data_view.byte_offset()).cast(),
                );
            }
        } else if is_js_typed_array(instance_type) {
            let typed_array = cast::<JSTypedArray, JSReceiver, _, Tagged<JSTypedArray>>(obj.deref());
            let store_index = self.source.get_uint30();
            // Note: ByteArray objects must not be deferred s.t. they are
            // available here for is_on_heap(). See also: can_be_deferred.
            // Fixup typed array pointers.
            if typed_array.is_on_heap() {
                typed_array.init_on_heap_data_ptr_after_deserialization(self.main_thread_isolate());
            } else {
                rt::scoped!(shared_ptr<BackingStore>, bs = self.backing_store(store_index as usize));
                if bs.to_bool() && !bs.buffer_start().is_null() {
                    typed_array.set_off_heap_data_ptr(
                        self.main_thread_isolate(),
                        bs.buffer_start(),
                        typed_array.byte_offset(),
                    );
                } else {
                    // Directly set the data pointer to point to the
                    // empty_backing_store_buffer. Otherwise, we might end up setting it to
                    // empty_backing_store_buffer() + byte_offset() which would result in an
                    // invalid pointer.
                    typed_array.set_off_heap_data_ptr(self.main_thread_isolate(), empty_backing_store_buffer(), 0);
                }
            }
        } else if is_js_array_buffer(instance_type) {
            let buffer = cast::<JSArrayBuffer, JSReceiver, _, Tagged<JSArrayBuffer>>(obj.deref());
            let store_index = self.source.get_uint30();
            buffer.init_extension();
            if store_index == SerializerDeserializer::EMPTY_BACKING_STORE_REF_SENTINEL {
                buffer.set_backing_store(self.main_thread_isolate(), empty_backing_store_buffer());
            } else {
                rt::scoped!(shared_ptr<BackingStore>, bs = self.backing_store(store_index as usize));
                let shared: SharedFlag = if bs.to_bool() { bs.is_shared() } else { SharedFlag::new(false) };
                // DCHECK_IMPLIES(bs, buffer->is_resizable_by_js() == bs->is_resizable_by_js());
                let resizable: ResizableFlag =
                    if bs.to_bool() { bs.is_resizable_by_js() } else { ResizableFlag::new(false) };
                buffer.setup(shared, resizable, shared_ptr::new_copy(bs), self.main_thread_isolate(), buffer.views());
            }
        } else if is_js_date(instance_type) {
            cast::<JSDate, JSReceiver, _, Tagged<JSDate>>(obj.deref())
                .update_fields_after_deserialization(self.main_thread_isolate());
        }
    }

    /// Special handling for serialized code like hooking up internalized strings.
    pub unsafe fn post_process_new_object(
        &self,
        map: DirectHandle<Map>,
        obj: Handle_2<HeapObject>,
        space: SnapshotSpace,
    ) {
        let raw_map = map.deref();
        // DCHECK_EQ(raw_map, obj->map());
        let instance_type = raw_map.instance_type();
        let raw_obj = obj.deref_heap_object();
        // DCHECK_IMPLIES(deserializing_user_code(), should_rehash());
        if self.should_rehash() {
            if is_string(instance_type) {
                // Uninitialize hash field as we need to recompute the hash.
                let string = cast::<String, HeapObject, _, Tagged<String>>(raw_obj);
                string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
                // Rehash strings before read-only space is sealed. Strings outside
                // read-only space are rehashed lazily. (e.g. when rehashing dictionaries)
                if matches!(space, SnapshotSpace::ReadOnlyHeap) {
                    self.push_object_to_rehash(DirectHandle::from_handle(obj));
                }
            } else if raw_obj.needs_rehashing_with_instance_type(instance_type) {
                self.push_object_to_rehash(DirectHandle::from_handle(obj));
            }
            if self.deserializing_user_code() {
                if is_internalized_string(instance_type) {
                    // Canonicalize the internalized string. If it already exists in the
                    // string table, set the string to point to the existing one and patch
                    // the deserialized string handle to point to the existing one.
                    // TODO(leszeks): This handle patching is ugly, consider adding an
                    // explicit internalized string bytecode. Also, the new thin string
                    // should be dead, try immediately freeing it.
                    let string = <DirectHandle<InternalizedString>>::from_handle(cast::<
                        InternalizedString,
                        HeapObject,
                        _,
                        Handle_2<InternalizedString>,
                    >(obj));
                    rt::local!(
                        key = StringTableInsertionKey::construct(
                            self.isolate(),
                            string,
                            DeserializingUserCodeOption::IsDeserializingUserCode
                        )
                    );
                    let result = self
                        .isolate()
                        .string_table()
                        .lookup_key_string_table_insertion_key(self.isolate(), key)
                        .deref();
                    if result.base.base.ne(raw_obj.base) {
                        cast::<String, HeapObject, _, Tagged<String>>(raw_obj)
                            .make_thin_isolate(self.isolate(), result);
                        // Mutate the given object handle so that the backreference entry is
                        // also updated.
                        obj.patch_value_heap_object(result.base);
                    }
                    return;
                } else if is_script(instance_type) {
                    self.new_scripts.push_back(<DirectHandle<Script>>::from_handle(cast::<
                        Script,
                        HeapObject,
                        _,
                        Handle_2<Script>,
                    >(obj)));
                } else {
                    // We dont defer ByteArray because JSTypedArray needs the base_pointer
                    // ByteArray immediately if it's on heap.
                    // DCHECK(can_be_deferred(*obj, SlotType::AnySlot) || InstanceTypeChecker::is_byte_array(instance_type));
                }
            }
        }
        if is_instruction_stream(instance_type) {
            // We flush all code pages after deserializing the startup snapshot.
            // Hence we only remember each individual code object when deserializing
            // user code.
            if self.deserializing_user_code() {
                self.new_instruction_stream_objects.push_back(<DirectHandle<InstructionStream>>::from_handle(
                    trusted_cast::<InstructionStream, HeapObject, _, Handle_2<InstructionStream>>(obj),
                ));
            }
        } else if is_code(instance_type) {
            let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(raw_obj);
            if !code.has_instruction_stream() {
                code.set_instruction_start_for_off_heap_builtin(
                    IsolateForSandbox::from_isolate(self.main_thread_isolate()),
                    EmbeddedData::from_blob_with_isolate(self.main_thread_isolate())
                        .instruction_start_of(code.builtin_id()),
                );
            } else {
                code.update_instruction_start(
                    IsolateForSandbox::from_isolate(self.main_thread_isolate()),
                    code.instruction_stream(),
                );
            }
        } else if is_shared_function_info(instance_type) {
            let sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(raw_obj);
            // Reset the id to avoid collisions - it must be unique in this isolate.
            sfi.set_unique_id(self.isolate().get_and_inc_next_unique_sfi_id() as i32);
        } else if is_map(instance_type) {
            if V8_FLAGS.log_maps.to_value() {
                // Keep track of all seen Maps to log them later since they might be only
                // partially initialized at this point.
                self.new_maps
                    .push_back(<DirectHandle<Map>>::from_handle(cast::<Map, HeapObject, _, Handle_2<Map>>(obj)));
            }
        } else if is_accessor_info(instance_type) {
            self.accessor_infos.push_back(<DirectHandle<AccessorInfo>>::from_handle(cast::<
                AccessorInfo,
                HeapObject,
                _,
                Handle_2<AccessorInfo>,
            >(obj)));
        } else if is_interceptor_info(instance_type) {
            self.interceptor_infos.push_back(<DirectHandle<InterceptorInfo>>::from_handle(cast::<
                InterceptorInfo,
                HeapObject,
                _,
                Handle_2<InterceptorInfo>,
            >(obj)));
        } else if is_function_template_info(instance_type) {
            self.function_template_infos.push_back(<DirectHandle<FunctionTemplateInfo>>::from_handle(cast::<
                FunctionTemplateInfo,
                HeapObject,
                _,
                Handle_2<FunctionTemplateInfo>,
            >(
                obj
            )));
        } else if is_external_string(instance_type) {
            post_process_external_string(cast::<ExternalString, HeapObject, _, _>(raw_obj), self.main_thread_isolate());
        } else if is_js_receiver(instance_type) {
            // post_process_new_js_receiver may trigger GC.
            self.post_process_new_js_receiver(
                raw_map,
                DirectHandle::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(obj)),
                instance_type,
                space,
            );
            return;
        } else if is_native_context(instance_type) {
            let context = cast::<NativeContext, HeapObject, _, Tagged<NativeContext>>(raw_obj);
            context.init_microtask_queue(IsolateForPointerCompression::new(self.main_thread_isolate()), Ptr::null());
            self.main_thread_isolate().heap_mut().add_to_weak_native_context_list(Tagged::from_tagged(context));
        } else if is_script(instance_type) {
            self.log_script_events(cast::<Script, HeapObject, _, _>(obj.deref_heap_object()));
        }
    }

    pub unsafe fn read_object_with_space(&self, space: SnapshotSpace) -> Handle_2<HeapObject> {
        // The map can't be a forward ref. If you want the map to be a forward ref,
        // then you're probably serializing the meta-map, in which case you want to
        // use the kNewContextlessMetaMap/kNewContextfulMetaMap bytecode.
        // DCHECK_NE(source()->Peek(), REGISTER_PENDING_FORWARD_REF);
        let map = cast::<Map, HeapObject, _, DirectHandle<Map>>(self.read_object());
        // Fixed-size objects don't serialize their size, see serialize_prologue.
        let instance_size_in_words = map.instance_size_in_words();
        let size_in_tagged: u32 = if instance_size_in_words == VARIABLE_SIZE_SENTINEL {
            self.source.get_uint30()
        } else {
            instance_size_in_words as u32
        };
        let size_in_bytes = size_in_tagged.wrapping_mul(TAGGED_SIZE as u32);
        let mut allocation = space_to_allocation(space);
        // When sharing a string table, all in-place internalizable and internalized
        // strings internalized strings are allocated in the shared heap.
        //
        // TODO(12007): When shipping, add a new SharedOld SnapshotSpace.
        if FlagValues::SHARED_STRING_TABLE.to_value() {
            let instance_type = map.instance_type();
            if is_internalized_string(instance_type) || String::is_in_place_internalizable_instance_type(instance_type)
            {
                allocation = self
                    .isolate()
                    .factory()
                    .refine_allocation_type_for_in_place_internalizable_string(allocation, map.deref());
            }
        }
        // Filling an object's fields can cause GCs and heap walks, so this object has
        // to be in a 'sufficiently initialised' state by the time the next allocation
        // can happen. For this to be the case, the object is carefully deserialized
        // as follows:
        //   * The space for the object is allocated.
        //   * The map is set on the object so that the GC knows what type the object
        //     has.
        //   * The rest of the object is filled with a fixed Smi value
        //     - This is a Smi so that tagged fields become initialized to a valid
        //       tagged value.
        //     - It's a fixed value, "Smi::uninitialized_deserialization_value()", so
        //       that we can DCHECK for it when reading objects that are assumed to be
        //       partially initialized objects.
        //   * The fields of the object are deserialized in order, under the
        //     assumption that objects are laid out in such a way that any fields
        //     required for object iteration (e.g. length fields) are deserialized
        //     before fields with objects.
        //     - We ensure this is the case by DCHECKing on object allocation that the
        //       previously allocated object has a valid size (see `Allocate`).

        let in_shared_space = InSharedSpace::new(is_shared_allocation_type(allocation));
        let raw_obj = self.allocate(
            allocation,
            size_in_bytes,
            HeapObject::required_alignment_in_shared_space(in_shared_space, map.deref()),
        );
        raw_obj.set_map_after_allocation(self.isolate, map.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        memset_tagged_slot_base(
            raw_obj.raw_field(TAGGED_SIZE).base,
            TaggedUnion::from_tagged_smi(Smi::uninitialized_deserialization_value()),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        // DCHECK(raw_obj->check_required_alignment());
        // Make sure BytecodeArrays have a valid age, so that the marker doesn't
        // break when making them older.
        if is_shared_function_info_heap_object(raw_obj) {
            cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(raw_obj).set_age(0);
        } else if is_ephemeron_hash_table(raw_obj) {
            // Make sure EphemeronHashTables have valid HeapObject keys, so that the
            // marker does not break when marking EphemeronHashTable, see
            // MarkingVisitorBase::visit_ephemeron_hash_table.
            let table = cast::<EphemeronHashTable, HeapObject, _, Tagged<EphemeronHashTable>>(raw_obj);
            memset_tagged_slot_base(
                cast::<HeapObject, EphemeronHashTable, _, TaggedHeapObject>(table)
                    .raw_field(*ELEMENTS_START_OFFSET_STATIC.p())
                    .base,
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate()).undefined_value()),
                (size_in_bytes.wrapping_sub(*ELEMENTS_START_OFFSET_STATIC.p() as u32) / TAGGED_SIZE as u32) as usize,
            );
        }
        let obj = handle::<_, Handle_2<HeapObject>>(raw_obj, self.isolate());
        self.back_refs.push_back_copy(obj);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"   %*s(set obj backref %u)\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), self.back_refs.size().wrapping_sub(1) as i32),
            );
        }
        self.read_data_heap_object(obj, 1, size_in_tagged as i32);
        self.post_process_new_object(map, obj, space);
        obj
    }

    pub unsafe fn read_repeated_root_isolate(
        &self,
        slot_accessor: SlotAccessorForHandle<Isolate>,
        repeat_count: i32,
    ) -> i32 {
        // DCHECK(!next_reference_is_weak);
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        check_le!(2, repeat_count, c"2 <= repeat_count");
        let id = self.source.get();
        let root_index = RootIndex::from_raw(id as u16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%s".p(), rt::va!(RootsTable::name(root_index)));
        }
        // DCHECK(RootsTable::is_read_only(root_index));
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        // Roots need no write barrier.
        let slot = slot_accessor.slot();
        for i in 0..repeat_count {
            slot.add(i as u32).relaxed_store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(heap_object));
        }
        repeat_count
    }

    pub unsafe fn read_repeated_root_slot_accessor_for_heap_object(
        &self,
        slot_accessor: SlotAccessorForHeapObject,
        repeat_count: i32,
    ) -> i32 {
        // DCHECK(!next_reference_is_weak);
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        check_le!(2, repeat_count, c"2 <= repeat_count");
        let id = self.source.get();
        let root_index = RootIndex::from_raw(id as u16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%s".p(), rt::va!(RootsTable::name(root_index)));
        }
        // DCHECK(RootsTable::is_read_only(root_index));
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        // Roots need no write barrier.
        let slot = slot_accessor.slot();
        for i in 0..repeat_count {
            slot.add(i as u32).relaxed_store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(heap_object));
        }
        repeat_count
    }

    pub unsafe fn read_repeated_root_slot_accessor_for_root_slots(
        &self,
        slot_accessor: SlotAccessorForRootSlots,
        repeat_count: i32,
    ) -> i32 {
        // DCHECK(!next_reference_is_weak);
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        check_le!(2, repeat_count, c"2 <= repeat_count");
        let id = self.source.get();
        let root_index = RootIndex::from_raw(id as u16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%s".p(), rt::va!(RootsTable::name(root_index)));
        }
        // DCHECK(RootsTable::is_read_only(root_index));
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        // Roots need no write barrier.
        let slot = slot_accessor.slot();
        for i in 0..repeat_count {
            slot.add(i as u32).relaxed_store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(heap_object));
        }
        repeat_count
    }

    /// Stores a new cppgc wrapper of the resource (an API reference) in the slot.
    pub unsafe fn write_external_string_resource(
        &self,
        slot_accessor: SlotAccessorForHandle<Isolate>,
        reference_id: u32,
    ) -> i32 {
        // DCHECK(!next_reference_is_weak && !next_reference_is_trusted_pointer &&
        //     !next_reference_is_protected_pointer);
        // DCHECK(is_external_string(*slot_accessor.object()));
        // DCHECK_EQ(slot_accessor.offset(), Internals::STRING_RESOURCE_OFFSET);
        let api_references = self.main_thread_isolate().api_external_references();
        check_with_msg!(!api_references.is_null(), c"No external references provided via API");
        // DCHECK_WITH_MSG(reference_id < num_api_references, "too few external references provided through the API");
        let resource =
            Ptr::new(*api_references.offset(reference_id as isize) as usize as *mut ExternalStringResourceBase);
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::make(self.main_thread_isolate());
        wrapper.set_resource(resource);
        // resource_data is set up in post_process_external_string().
        Ptr::to(&mut CppHeapObjectWrapper::from_external_string(cast::<ExternalString, HeapObject, _, _>(
            slot_accessor.object().deref_heap_object(),
        )))
        .set_cpp_heap_wrappable(
            IsolateForPointerCompression::new(self.main_thread_isolate()),
            wrapper.cast(),
            EXTERNAL_STRING_RESOURCE_TAG,
        );
        CPP_HEAP_POINTER_SLOT_SIZE / TAGGED_SIZE
    }

    pub unsafe fn write_external_string_resource_slot_accessor_for_heap_object(
        &self,
        slot_accessor: SlotAccessorForHeapObject,
        reference_id: u32,
    ) -> i32 {
        // DCHECK(!next_reference_is_weak && !next_reference_is_trusted_pointer &&
        //     !next_reference_is_protected_pointer);
        // DCHECK(is_external_string(*slot_accessor.object()));
        // DCHECK_EQ(slot_accessor.offset(), Internals::STRING_RESOURCE_OFFSET);
        let api_references = self.main_thread_isolate().api_external_references();
        check_with_msg!(!api_references.is_null(), c"No external references provided via API");
        // DCHECK_WITH_MSG(reference_id < num_api_references, "too few external references provided through the API");
        let resource =
            Ptr::new(*api_references.offset(reference_id as isize) as usize as *mut ExternalStringResourceBase);
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::make(self.main_thread_isolate());
        wrapper.set_resource(resource);
        // resource_data is set up in post_process_external_string().
        Ptr::to(&mut CppHeapObjectWrapper::from_external_string(cast::<ExternalString, HeapObject, _, _>(
            slot_accessor.object().deref_heap_object(),
        )))
        .set_cpp_heap_wrappable(
            IsolateForPointerCompression::new(self.main_thread_isolate()),
            wrapper.cast(),
            EXTERNAL_STRING_RESOURCE_TAG,
        );
        CPP_HEAP_POINTER_SLOT_SIZE / TAGGED_SIZE
    }

    pub unsafe fn write_external_string_resource_slot_accessor_for_root_slots(
        &self,
        slot_accessor: SlotAccessorForRootSlots,
        reference_id: u32,
    ) -> i32 {
        // DCHECK(!next_reference_is_weak && !next_reference_is_trusted_pointer &&
        //     !next_reference_is_protected_pointer);
        // DCHECK(is_external_string(*slot_accessor.object()));
        // DCHECK_EQ(slot_accessor.offset(), Internals::STRING_RESOURCE_OFFSET);
        let api_references = self.main_thread_isolate().api_external_references();
        check_with_msg!(!api_references.is_null(), c"No external references provided via API");
        // DCHECK_WITH_MSG(reference_id < num_api_references, "too few external references provided through the API");
        let resource =
            Ptr::new(*api_references.offset(reference_id as isize) as usize as *mut ExternalStringResourceBase);
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::make(self.main_thread_isolate());
        wrapper.set_resource(resource);
        // resource_data is set up in post_process_external_string().
        Ptr::to(&mut CppHeapObjectWrapper::from_external_string(cast::<ExternalString, HeapObject, _, _>(
            slot_accessor.object().deref_heap_object(),
        )))
        .set_cpp_heap_wrappable(
            IsolateForPointerCompression::new(self.main_thread_isolate()),
            wrapper.cast(),
            EXTERNAL_STRING_RESOURCE_TAG,
        );
        CPP_HEAP_POINTER_SLOT_SIZE / TAGGED_SIZE
    }

    pub unsafe fn read_allocate_js_dispatch_entry_isolate(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        sbxcheck!(self.in_trusted_section(), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let parameter_count = self.source.get_uint30();
        // DCHECK_LE(parameter_count, MAX_UINT16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sAllocateJSDispatchEntry [%u]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), parameter_count),
            );
        }
        let code = trusted_cast::<Code, HeapObject, _, DirectHandle<Code>>(self.read_object());
        let space = self.isolate().get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address());
        let handle = self.isolate().factory().new_js_dispatch_handle(parameter_count as u16, code, space);
        self.js_dispatch_entries.push_back_copy(handle);
        host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_allocate_js_dispatch_entry_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        sbxcheck!(self.in_trusted_section(), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let parameter_count = self.source.get_uint30();
        // DCHECK_LE(parameter_count, MAX_UINT16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sAllocateJSDispatchEntry [%u]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), parameter_count),
            );
        }
        let code = trusted_cast::<Code, HeapObject, _, DirectHandle<Code>>(self.read_object());
        let space = self.isolate().get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address());
        let handle = self.isolate().factory().new_js_dispatch_handle(parameter_count as u16, code, space);
        self.js_dispatch_entries.push_back_copy(handle);
        host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_allocate_js_dispatch_entry_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        sbxcheck!(self.in_trusted_section(), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let parameter_count = self.source.get_uint30();
        // DCHECK_LE(parameter_count, MAX_UINT16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sAllocateJSDispatchEntry [%u]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), parameter_count),
            );
        }
        let code = trusted_cast::<Code, HeapObject, _, DirectHandle<Code>>(self.read_object());
        let space = self.isolate().get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address());
        let handle = self.isolate().factory().new_js_dispatch_handle(parameter_count as u16, code, space);
        self.js_dispatch_entries.push_back_copy(handle);
        host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_trusted_external_ref_isolate(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        // DCHECK(in_untrusted_section());
        let index = self.source.get_uint30();
        let entry = *self.external_references.index_mut(index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = entry.get::<EncodedExternalPointer>();
                let tag = pointer.tag().read_unaligned();
                let address: usize = if pointer.is_api_reference {
                    self.get_api_reference_address(pointer.index().read_unaligned())
                } else {
                    self.main_thread_isolate().external_reference_table().address(pointer.index().read_unaligned())
                };
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, address, tag as i32),
                    );
                }
                self.write_external_pointer(
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = entry.get::<EncodedCppHeapPointer>();
                // External string resources are the only CppHeap pointers allowed.
                // DCHECK_EQ(pointer.tag, EXTERNAL_STRING_RESOURCE_TAG);
                // DCHECK(pointer.is_api_reference);
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, pointer.index().read_unaligned()),
                    );
                }
                self.write_external_string_resource(slot_accessor, pointer.index().read_unaligned())
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = entry.get::<EncodedJSDispatchEntry>();
                let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
                let builtin = dispatch.builtin().read_unaligned() as Builtin;
                let parameter_count = dispatch.parameter_count().read_unaligned();
                let handle = self.trusted_dispatch_handles.index_mut(index as usize);
                if eq_2(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged::<Code, _, Handle_2<Code>>(
                        self.main_thread_isolate().builtins().code(builtin),
                        self.isolate(),
                    );
                    *handle.m() = self.isolate().factory().new_js_dispatch_handle(
                        parameter_count,
                        code,
                        self.isolate()
                            .get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address()),
                    );
                }
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".p(),
                        rt::va!(
                            self.depth,
                            Ptr::new(rt::EMPTY.as_ptr()),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
                WriteBarrier::for_js_dispatch_handle(
                    host.deref_heap_object(),
                    *handle,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                1
            }
        }
    }

    pub unsafe fn read_trusted_external_ref_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // DCHECK(in_untrusted_section());
        let index = self.source.get_uint30();
        let entry = *self.external_references.index_mut(index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = entry.get::<EncodedExternalPointer>();
                let tag = pointer.tag().read_unaligned();
                let address: usize = if pointer.is_api_reference {
                    self.get_api_reference_address(pointer.index().read_unaligned())
                } else {
                    self.main_thread_isolate().external_reference_table().address(pointer.index().read_unaligned())
                };
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, address, tag as i32),
                    );
                }
                self.write_external_pointer(
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = entry.get::<EncodedCppHeapPointer>();
                // External string resources are the only CppHeap pointers allowed.
                // DCHECK_EQ(pointer.tag, EXTERNAL_STRING_RESOURCE_TAG);
                // DCHECK(pointer.is_api_reference);
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, pointer.index().read_unaligned()),
                    );
                }
                self.write_external_string_resource_slot_accessor_for_heap_object(
                    slot_accessor,
                    pointer.index().read_unaligned(),
                )
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = entry.get::<EncodedJSDispatchEntry>();
                let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
                let builtin = dispatch.builtin().read_unaligned() as Builtin;
                let parameter_count = dispatch.parameter_count().read_unaligned();
                let handle = self.trusted_dispatch_handles.index_mut(index as usize);
                if eq_2(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged::<Code, _, Handle_2<Code>>(
                        self.main_thread_isolate().builtins().code(builtin),
                        self.isolate(),
                    );
                    *handle.m() = self.isolate().factory().new_js_dispatch_handle(
                        parameter_count,
                        code,
                        self.isolate()
                            .get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address()),
                    );
                }
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".p(),
                        rt::va!(
                            self.depth,
                            Ptr::new(rt::EMPTY.as_ptr()),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
                WriteBarrier::for_js_dispatch_handle(
                    host.deref_heap_object(),
                    *handle,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                1
            }
        }
    }

    pub unsafe fn read_trusted_external_ref_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // DCHECK(in_untrusted_section());
        let index = self.source.get_uint30();
        let entry = *self.external_references.index_mut(index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = entry.get::<EncodedExternalPointer>();
                let tag = pointer.tag().read_unaligned();
                let address: usize = if pointer.is_api_reference {
                    self.get_api_reference_address(pointer.index().read_unaligned())
                } else {
                    self.main_thread_isolate().external_reference_table().address(pointer.index().read_unaligned())
                };
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, address, tag as i32),
                    );
                }
                self.write_external_pointer(
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = entry.get::<EncodedCppHeapPointer>();
                // External string resources are the only CppHeap pointers allowed.
                // DCHECK_EQ(pointer.tag, EXTERNAL_STRING_RESOURCE_TAG);
                // DCHECK(pointer.is_api_reference);
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, pointer.index().read_unaligned()),
                    );
                }
                self.write_external_string_resource_slot_accessor_for_root_slots(
                    slot_accessor,
                    pointer.index().read_unaligned(),
                )
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = entry.get::<EncodedJSDispatchEntry>();
                let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
                let builtin = dispatch.builtin().read_unaligned() as Builtin;
                let parameter_count = dispatch.parameter_count().read_unaligned();
                let handle = self.trusted_dispatch_handles.index_mut(index as usize);
                if eq_2(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged::<Code, _, Handle_2<Code>>(
                        self.main_thread_isolate().builtins().code(builtin),
                        self.isolate(),
                    );
                    *handle.m() = self.isolate().factory().new_js_dispatch_handle(
                        parameter_count,
                        code,
                        self.isolate()
                            .get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address()),
                    );
                }
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".p(),
                        rt::va!(
                            self.depth,
                            Ptr::new(rt::EMPTY.as_ptr()),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
                WriteBarrier::for_js_dispatch_handle(
                    host.deref_heap_object(),
                    *handle,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                1
            }
        }
    }

    pub unsafe fn read_root_array_constants_isolate(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        // First ROOT_ARRAY_CONSTANTS_COUNT roots are guaranteed to be in
        // the old space.
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        let root_index =
            BytecodeValueEncoder::<{ SerializerDeserializer::ROOT_ARRAY_CONSTANTS }, 0, 31, RootIndex>::decode(data);
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRootArrayConstants [%u] : %s\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType =
            if self.next_reference_is_weak { HeapObjectReferenceType::WEAK } else { HeapObjectReferenceType::STRONG };
        self.m().next_reference_is_weak = false;
        slot_accessor.write_heap_object(heap_object, ref_type, 0, WriteBarrierMode::SKIP_WRITE_BARRIER)
    }

    pub unsafe fn read_root_array_constants_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // First ROOT_ARRAY_CONSTANTS_COUNT roots are guaranteed to be in
        // the old space.
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        let root_index =
            BytecodeValueEncoder::<{ SerializerDeserializer::ROOT_ARRAY_CONSTANTS }, 0, 31, RootIndex>::decode(data);
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRootArrayConstants [%u] : %s\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType =
            if self.next_reference_is_weak { HeapObjectReferenceType::WEAK } else { HeapObjectReferenceType::STRONG };
        self.m().next_reference_is_weak = false;
        slot_accessor.write_heap_object(heap_object, ref_type, 0, WriteBarrierMode::SKIP_WRITE_BARRIER)
    }

    pub unsafe fn read_root_array_constants_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // First ROOT_ARRAY_CONSTANTS_COUNT roots are guaranteed to be in
        // the old space.
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        let root_index =
            BytecodeValueEncoder::<{ SerializerDeserializer::ROOT_ARRAY_CONSTANTS }, 0, 31, RootIndex>::decode(data);
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRootArrayConstants [%u] : %s\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType =
            if self.next_reference_is_weak { HeapObjectReferenceType::WEAK } else { HeapObjectReferenceType::STRONG };
        self.m().next_reference_is_weak = false;
        slot_accessor.write_heap_object(heap_object, ref_type, 0, WriteBarrierMode::SKIP_WRITE_BARRIER)
    }

    pub unsafe fn allocate(
        &self,
        allocation: AllocationType,
        size: u32,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        // The untrusted section can only allocate inside the sandbox. Strings can be
        // allocated in the shared heap, see ReadObject.
        rt::check!(!self.in_untrusted_section() || matches!(allocation, AllocationType::Old | AllocationType::SharedOld), v8_fatal, c"InUntrustedSection() implies allocation == AllocationType::kOld || allocation == AllocationType::kSharedOld");
        // DCHECK_IMPLIES(section_ == Section::kTrusted, allocation == AllocationType::kTrusted);
        let obj = HeapObject::from_address(self.isolate().heap_mut().allocate_raw_or_fail(
            size as i32,
            allocation,
            AllocationOrigin::Runtime,
            alignment,
        ));
        obj
    }
}

impl Deserializer<LocalIsolate> {
    #[inline]
    pub unsafe fn main_thread_isolate(&self) -> Ptr<Isolate> { self.isolate.as_isolate() }

    #[inline(always)]
    pub unsafe fn in_trusted_section(&self) -> bool {
        (self.section & deserializer_section_local_isolate::TRUSTED) != 0
    }

    pub unsafe fn construct(
        &self,
        isolate: Ptr<LocalIsolate>,
        untrusted_payload: Vector<u8>,
        trusted_payload: Vector<u8>,
        magic_number: u32,
        deserializing_user_code: bool,
        can_rehash: bool,
        trust_level: SnapshotTrustLevel,
    ) {
        *self.p().cast::<SerializerDeserializer>().m() = SerializerDeserializer::new();
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZER_LOCAL_ISOLATE_VTABLE));
        self.m().isolate = isolate;
        self.m().attached_objects = <DirectHandleVector<HeapObject>>::from_local_isolate(isolate);
        self.m().source = SnapshotByteSource::new(untrusted_payload);
        self.m().magic_number = magic_number;
        self.m().new_maps = <DirectHandleVector<Map>>::from_local_isolate(isolate);
        self.m().new_instruction_stream_objects = <DirectHandleVector<InstructionStream>>::from_local_isolate(isolate);
        self.m().accessor_infos = <DirectHandleVector<AccessorInfo>>::from_local_isolate(isolate);
        self.m().interceptor_infos = <DirectHandleVector<InterceptorInfo>>::from_local_isolate(isolate);
        self.m().function_template_infos = <DirectHandleVector<FunctionTemplateInfo>>::from_local_isolate(isolate);
        self.m().new_scripts = <DirectHandleVector<Script>>::from_local_isolate(isolate);
        self.m().new_exposed_trusted_objects = <DirectHandleVector<ExposedTrustedObject>>::from_local_isolate(isolate);
        self.m().backing_stores = VectorBackingStore_2::new();
        self.m().back_refs = VectorHeapObjectHandle::new();
        self.m().num_fixed_back_refs = 0;
        self.m().js_dispatch_entries = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::new();
        self.m().unresolved_forward_refs = VectorUnresolvedForwardRef_2::new();
        self.m().num_unresolved_forward_refs = 0;
        self.m().trusted_payload = trusted_payload;
        self.m().external_references =
            vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::new(
            );
        self.m().trusted_dispatch_handles = vector::<JSDispatchHandle, allocator<JSDispatchHandle>>::new();
        self.m().untrusted_back_refs = VectorHeapObjectHandle::new();
        self.m().trusted_export_refs = VectorU32PairUnresolvedForwardRef_2::new();
        self.m().section = if Self::has_untrusted_section(trust_level) {
            deserializer_section_local_isolate::UNTRUSTED
        } else {
            deserializer_section_local_isolate::COMBINED
        };
        self.m().deserializing_user_code = deserializing_user_code;
        self.m().next_reference_is_weak = false;
        self.m().next_reference_is_trusted_pointer = false;
        self.m().next_reference_is_protected_pointer = false;
        self.m().should_rehash = (V8_FLAGS.rehash_snapshot.to_value() && can_rehash) || deserializing_user_code;
        self.m().to_rehash = <DirectHandleVector<HeapObject>>::from_local_isolate(isolate);
        self.m().no_gc_stats = DisableGCStats::<LocalIsolate>::new();
        self.m().depth = 0;
        // DCHECK_NOT_NULL(isolate);
        isolate.register_deserializer_started();
        // We start the indices here at 1, so that we can distinguish between an
        // actual index and an empty backing store (serialized as
        // EMPTY_BACKING_STORE_REF_SENTINEL) in a deserialized object requiring fix-up.
        self.backing_stores.push_back(Ptr::to(&mut rt::scoped(<shared_ptr<BackingStore>>::new()).0));
        self.back_refs.reserve(2048);
        self.js_dispatch_entries.reserve(512);
        let _cmp = self.magic_number == SerializedData::MAGIC_NUMBER;
        rt::check!(_cmp, v8_fatal, c"magic_number_ == SerializedData::kMagicNumber");
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZER_LOCAL_ISOLATE_VTABLE));
        self.isolate.register_deserializer_finished();
        self.no_gc_stats.destroy();
        self.to_rehash.destroy();
        self.trusted_export_refs.destroy();
        self.untrusted_back_refs.destroy();
        self.trusted_dispatch_handles.destroy();
        self.external_references.destroy();
        self.unresolved_forward_refs.destroy();
        self.js_dispatch_entries.destroy();
        self.back_refs.destroy();
        self.backing_stores.destroy_2();
        self.new_exposed_trusted_objects.destroy();
        self.new_scripts.destroy();
        self.function_template_infos.destroy();
        self.interceptor_infos.destroy();
        self.accessor_infos.destroy();
        self.new_instruction_stream_objects.destroy();
        self.new_maps.destroy();
        self.attached_objects.destroy();
        SerializerDeserializer::destroy(self);
    }

    pub unsafe fn log_new_map_events(&self) {
        if !V8_FLAGS.log_maps.to_value() {
            return;
        }
        let begin = self.new_maps.begin();
        let end = self.new_maps.end();
        while !begin.eq(end.p()) {
            let map = *begin.deref();
            // DCHECK(v8_flags.log_maps);
            log!(self.isolate(), map_create(map.deref()));
            log!(self.isolate(), map_details(map.deref()));
            begin.inc();
        }
    }

    pub unsafe fn log_script_events(&self, script: Tagged<Script>) {
        log!(self.isolate(), script_event(ScriptEventType::Deserialize, script.id()));
        log!(self.isolate(), script_details(script));
    }

    pub unsafe fn post_process_exposed_trusted_objects(&self) {
        rt::object!(zone = Zone::construct(self.isolate().allocator(), c"PostProcessExposedTrustedObjects".p()));
        let range = self.new_exposed_trusted_objects();
        for obj in rt::values(range.begin(), range.end()) {
            if is_2::<BytecodeArray, _, _, CastTraitsBytecodeArray, _>(obj.deref()) {
                let bytecode = trusted_cast::<BytecodeArray, ExposedTrustedObject, _, DirectHandle<BytecodeArray>>(obj);
                BytecodeVerifier::verify(
                    IsolateForSandbox::from_local_isolate(self.isolate()),
                    indirect_handle_with_isolate_local_isolate(bytecode, self.isolate()),
                    zone,
                );
            } else {
                obj.publish_isolate_for_sandbox(IsolateForSandbox::from_local_isolate(self.isolate()));
            }
        }
    }

    pub unsafe fn post_process_new_js_receiver(
        &self,
        map: Tagged<Map>,
        obj: DirectHandle<JSReceiver>,
        instance_type: InstanceType,
        space: SnapshotSpace,
    ) {
        unreachable!()
    }

    pub unsafe fn post_process_new_object(
        &self,
        map: DirectHandle<Map>,
        obj: Handle_2<HeapObject>,
        space: SnapshotSpace,
    ) {
        let raw_map = map.deref();
        // DCHECK_EQ(raw_map, obj->map());
        let instance_type = raw_map.instance_type();
        let raw_obj = obj.deref_heap_object();
        // DCHECK_IMPLIES(deserializing_user_code(), should_rehash());
        if self.should_rehash() {
            if is_string(instance_type) {
                // Uninitialize hash field as we need to recompute the hash.
                let string = cast::<String, HeapObject, _, Tagged<String>>(raw_obj);
                string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
                // Rehash strings before read-only space is sealed. Strings outside
                // read-only space are rehashed lazily. (e.g. when rehashing dictionaries)
                if matches!(space, SnapshotSpace::ReadOnlyHeap) {
                    self.push_object_to_rehash(DirectHandle::from_handle(obj));
                }
            } else if raw_obj.needs_rehashing_with_instance_type(instance_type) {
                self.push_object_to_rehash(DirectHandle::from_handle(obj));
            }
            if self.deserializing_user_code() {
                if is_internalized_string(instance_type) {
                    // Canonicalize the internalized string. If it already exists in the
                    // string table, set the string to point to the existing one and patch
                    // the deserialized string handle to point to the existing one.
                    // TODO(leszeks): This handle patching is ugly, consider adding an
                    // explicit internalized string bytecode. Also, the new thin string
                    // should be dead, try immediately freeing it.
                    let string = <DirectHandle<InternalizedString>>::from_handle(cast::<
                        InternalizedString,
                        HeapObject,
                        _,
                        Handle_2<InternalizedString>,
                    >(obj));
                    rt::local!(
                        key = StringTableInsertionKey::construct_local_isolate(
                            self.isolate(),
                            string,
                            DeserializingUserCodeOption::IsDeserializingUserCode
                        )
                    );
                    let result = self
                        .isolate()
                        .string_table()
                        .lookup_key_string_table_insertion_key(self.isolate(), key)
                        .deref();
                    if result.base.base.ne(raw_obj.base) {
                        cast::<String, HeapObject, _, Tagged<String>>(raw_obj)
                            .make_thin_local_isolate(self.isolate(), result);
                        // Mutate the given object handle so that the backreference entry is
                        // also updated.
                        obj.patch_value_heap_object(result.base);
                    }
                    return;
                } else if is_script(instance_type) {
                    self.new_scripts.push_back(<DirectHandle<Script>>::from_handle(cast::<
                        Script,
                        HeapObject,
                        _,
                        Handle_2<Script>,
                    >(obj)));
                } else {
                    // We dont defer ByteArray because JSTypedArray needs the base_pointer
                    // ByteArray immediately if it's on heap.
                    // DCHECK(can_be_deferred(*obj, SlotType::AnySlot) || InstanceTypeChecker::is_byte_array(instance_type));
                }
            }
        }
        if is_instruction_stream(instance_type) {
            // We flush all code pages after deserializing the startup snapshot.
            // Hence we only remember each individual code object when deserializing
            // user code.
            if self.deserializing_user_code() {
                self.new_instruction_stream_objects.push_back(<DirectHandle<InstructionStream>>::from_handle(
                    trusted_cast::<InstructionStream, HeapObject, _, Handle_2<InstructionStream>>(obj),
                ));
            }
        } else if is_code(instance_type) {
            let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(raw_obj);
            if !code.has_instruction_stream() {
                code.set_instruction_start_for_off_heap_builtin(
                    IsolateForSandbox::from_isolate(self.main_thread_isolate()),
                    EmbeddedData::from_blob_with_isolate(self.main_thread_isolate())
                        .instruction_start_of(code.builtin_id()),
                );
            } else {
                code.update_instruction_start(
                    IsolateForSandbox::from_isolate(self.main_thread_isolate()),
                    code.instruction_stream(),
                );
            }
        } else if is_shared_function_info(instance_type) {
            let sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(raw_obj);
            // Reset the id to avoid collisions - it must be unique in this isolate.
            sfi.set_unique_id(self.isolate().get_and_inc_next_unique_sfi_id() as i32);
        } else if is_map(instance_type) {
            if V8_FLAGS.log_maps.to_value() {
                // Keep track of all seen Maps to log them later since they might be only
                // partially initialized at this point.
                self.new_maps
                    .push_back(<DirectHandle<Map>>::from_handle(cast::<Map, HeapObject, _, Handle_2<Map>>(obj)));
            }
        } else if is_accessor_info(instance_type) {
            self.accessor_infos.push_back(<DirectHandle<AccessorInfo>>::from_handle(cast::<
                AccessorInfo,
                HeapObject,
                _,
                Handle_2<AccessorInfo>,
            >(obj)));
        } else if is_interceptor_info(instance_type) {
            self.interceptor_infos.push_back(<DirectHandle<InterceptorInfo>>::from_handle(cast::<
                InterceptorInfo,
                HeapObject,
                _,
                Handle_2<InterceptorInfo>,
            >(obj)));
        } else if is_function_template_info(instance_type) {
            self.function_template_infos.push_back(<DirectHandle<FunctionTemplateInfo>>::from_handle(cast::<
                FunctionTemplateInfo,
                HeapObject,
                _,
                Handle_2<FunctionTemplateInfo>,
            >(
                obj
            )));
        } else if is_external_string(instance_type) {
            post_process_external_string(cast::<ExternalString, HeapObject, _, _>(raw_obj), self.main_thread_isolate());
        } else if is_js_receiver(instance_type) {
            // post_process_new_js_receiver may trigger GC.
            self.post_process_new_js_receiver(
                raw_map,
                DirectHandle::from_handle(cast::<JSReceiver, HeapObject, _, Handle_2<JSReceiver>>(obj)),
                instance_type,
                space,
            );
            return;
        } else if is_native_context(instance_type) {
            let context = cast::<NativeContext, HeapObject, _, Tagged<NativeContext>>(raw_obj);
            context.init_microtask_queue(IsolateForPointerCompression::new(self.main_thread_isolate()), Ptr::null());
            self.main_thread_isolate().heap_mut().add_to_weak_native_context_list(Tagged::from_tagged(context));
        } else if is_script(instance_type) {
            self.log_script_events(cast::<Script, HeapObject, _, _>(obj.deref_heap_object()));
        }
    }

    pub unsafe fn read_object_with_space(&self, space: SnapshotSpace) -> Handle_2<HeapObject> {
        // The map can't be a forward ref. If you want the map to be a forward ref,
        // then you're probably serializing the meta-map, in which case you want to
        // use the kNewContextlessMetaMap/kNewContextfulMetaMap bytecode.
        // DCHECK_NE(source()->Peek(), REGISTER_PENDING_FORWARD_REF);
        let map = cast::<Map, HeapObject, _, DirectHandle<Map>>(self.read_object());
        // Fixed-size objects don't serialize their size, see serialize_prologue.
        let instance_size_in_words = map.instance_size_in_words();
        let size_in_tagged: u32 = if instance_size_in_words == VARIABLE_SIZE_SENTINEL {
            self.source.get_uint30()
        } else {
            instance_size_in_words as u32
        };
        let size_in_bytes = size_in_tagged.wrapping_mul(TAGGED_SIZE as u32);
        let mut allocation = space_to_allocation(space);
        // When sharing a string table, all in-place internalizable and internalized
        // strings internalized strings are allocated in the shared heap.
        //
        // TODO(12007): When shipping, add a new SharedOld SnapshotSpace.
        if FlagValues::SHARED_STRING_TABLE.to_value() {
            let instance_type = map.instance_type();
            if is_internalized_string(instance_type) || String::is_in_place_internalizable_instance_type(instance_type)
            {
                allocation = self
                    .isolate()
                    .factory()
                    .refine_allocation_type_for_in_place_internalizable_string(allocation, map.deref());
            }
        }
        // Filling an object's fields can cause GCs and heap walks, so this object has
        // to be in a 'sufficiently initialised' state by the time the next allocation
        // can happen. For this to be the case, the object is carefully deserialized
        // as follows:
        //   * The space for the object is allocated.
        //   * The map is set on the object so that the GC knows what type the object
        //     has.
        //   * The rest of the object is filled with a fixed Smi value
        //     - This is a Smi so that tagged fields become initialized to a valid
        //       tagged value.
        //     - It's a fixed value, "Smi::uninitialized_deserialization_value()", so
        //       that we can DCHECK for it when reading objects that are assumed to be
        //       partially initialized objects.
        //   * The fields of the object are deserialized in order, under the
        //     assumption that objects are laid out in such a way that any fields
        //     required for object iteration (e.g. length fields) are deserialized
        //     before fields with objects.
        //     - We ensure this is the case by DCHECKing on object allocation that the
        //       previously allocated object has a valid size (see `Allocate`).

        let in_shared_space = InSharedSpace::new(is_shared_allocation_type(allocation));
        let raw_obj = self.allocate(
            allocation,
            size_in_bytes,
            HeapObject::required_alignment_in_shared_space(in_shared_space, map.deref()),
        );
        raw_obj.set_map_after_allocation(self.isolate, map.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        memset_tagged_slot_base(
            raw_obj.raw_field(TAGGED_SIZE).base,
            TaggedUnion::from_tagged_smi(Smi::uninitialized_deserialization_value()),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        // DCHECK(raw_obj->check_required_alignment());
        // Make sure BytecodeArrays have a valid age, so that the marker doesn't
        // break when making them older.
        if is_shared_function_info_heap_object(raw_obj) {
            cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(raw_obj).set_age(0);
        } else if is_ephemeron_hash_table(raw_obj) {
            // Make sure EphemeronHashTables have valid HeapObject keys, so that the
            // marker does not break when marking EphemeronHashTable, see
            // MarkingVisitorBase::visit_ephemeron_hash_table.
            let table = cast::<EphemeronHashTable, HeapObject, _, Tagged<EphemeronHashTable>>(raw_obj);
            memset_tagged_slot_base(
                cast::<HeapObject, EphemeronHashTable, _, TaggedHeapObject>(table)
                    .raw_field(*ELEMENTS_START_OFFSET_STATIC.p())
                    .base,
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_local_isolate(self.isolate()).undefined_value()),
                (size_in_bytes.wrapping_sub(*ELEMENTS_START_OFFSET_STATIC.p() as u32) / TAGGED_SIZE as u32) as usize,
            );
        }
        let obj = handle_local_isolate::<_, Handle_2<HeapObject>>(raw_obj, self.isolate());
        self.back_refs.push_back_copy(obj);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"   %*s(set obj backref %u)\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), self.back_refs.size().wrapping_sub(1) as i32),
            );
        }
        self.read_data_heap_object(obj, 1, size_in_tagged as i32);
        self.post_process_new_object(map, obj, space);
        obj
    }

    pub unsafe fn read_repeated_root_local_isolate(
        &self,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
        repeat_count: i32,
    ) -> i32 {
        // DCHECK(!next_reference_is_weak);
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        check_le!(2, repeat_count, c"2 <= repeat_count");
        let id = self.source.get();
        let root_index = RootIndex::from_raw(id as u16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%s".p(), rt::va!(RootsTable::name(root_index)));
        }
        // DCHECK(RootsTable::is_read_only(root_index));
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        // Roots need no write barrier.
        let slot = slot_accessor.slot();
        for i in 0..repeat_count {
            slot.add(i as u32).relaxed_store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(heap_object));
        }
        repeat_count
    }

    pub unsafe fn read_repeated_root_slot_accessor_for_heap_object(
        &self,
        slot_accessor: SlotAccessorForHeapObject,
        repeat_count: i32,
    ) -> i32 {
        // DCHECK(!next_reference_is_weak);
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        check_le!(2, repeat_count, c"2 <= repeat_count");
        let id = self.source.get();
        let root_index = RootIndex::from_raw(id as u16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%s".p(), rt::va!(RootsTable::name(root_index)));
        }
        // DCHECK(RootsTable::is_read_only(root_index));
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        // Roots need no write barrier.
        let slot = slot_accessor.slot();
        for i in 0..repeat_count {
            slot.add(i as u32).relaxed_store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(heap_object));
        }
        repeat_count
    }

    pub unsafe fn read_repeated_root_slot_accessor_for_root_slots(
        &self,
        slot_accessor: SlotAccessorForRootSlots,
        repeat_count: i32,
    ) -> i32 {
        // DCHECK(!next_reference_is_weak);
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        check_le!(2, repeat_count, c"2 <= repeat_count");
        let id = self.source.get();
        let root_index = RootIndex::from_raw(id as u16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(c"%s".p(), rt::va!(RootsTable::name(root_index)));
        }
        // DCHECK(RootsTable::is_read_only(root_index));
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        // Roots need no write barrier.
        let slot = slot_accessor.slot();
        for i in 0..repeat_count {
            slot.add(i as u32).relaxed_store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(heap_object));
        }
        repeat_count
    }

    pub unsafe fn read_allocate_js_dispatch_entry_local_isolate(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        sbxcheck!(self.in_trusted_section(), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let parameter_count = self.source.get_uint30();
        // DCHECK_LE(parameter_count, MAX_UINT16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sAllocateJSDispatchEntry [%u]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), parameter_count),
            );
        }
        let code = trusted_cast::<Code, HeapObject, _, DirectHandle<Code>>(self.read_object());
        let space = self.isolate().get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address());
        let handle = self.isolate().factory().new_js_dispatch_handle(parameter_count as u16, code, space);
        self.js_dispatch_entries.push_back_copy(handle);
        host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_allocate_js_dispatch_entry_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        sbxcheck!(self.in_trusted_section(), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let parameter_count = self.source.get_uint30();
        // DCHECK_LE(parameter_count, MAX_UINT16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sAllocateJSDispatchEntry [%u]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), parameter_count),
            );
        }
        let code = trusted_cast::<Code, HeapObject, _, DirectHandle<Code>>(self.read_object());
        let space = self.isolate().get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address());
        let handle = self.isolate().factory().new_js_dispatch_handle(parameter_count as u16, code, space);
        self.js_dispatch_entries.push_back_copy(handle);
        host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_allocate_js_dispatch_entry_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        sbxcheck!(self.in_trusted_section(), c"InTrustedSection()");
        // DCHECK_NE(slot_accessor.object()->address(), NULL_ADDRESS);
        let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
        let parameter_count = self.source.get_uint30();
        // DCHECK_LE(parameter_count, MAX_UINT16);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sAllocateJSDispatchEntry [%u]\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), parameter_count),
            );
        }
        let code = trusted_cast::<Code, HeapObject, _, DirectHandle<Code>>(self.read_object());
        let space = self.isolate().get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address());
        let handle = self.isolate().factory().new_js_dispatch_handle(parameter_count as u16, code, space);
        self.js_dispatch_entries.push_back_copy(handle);
        host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
        WriteBarrier::for_js_dispatch_handle(host.deref_heap_object(), handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn read_trusted_external_ref_local_isolate(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        // DCHECK(in_untrusted_section());
        let index = self.source.get_uint30();
        let entry = *self.external_references.index_mut(index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = entry.get::<EncodedExternalPointer>();
                let tag = pointer.tag().read_unaligned();
                let address: usize = if pointer.is_api_reference {
                    self.get_api_reference_address(pointer.index().read_unaligned())
                } else {
                    self.main_thread_isolate().external_reference_table().address(pointer.index().read_unaligned())
                };
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, address, tag as i32),
                    );
                }
                self.write_external_pointer(
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = entry.get::<EncodedCppHeapPointer>();
                // External string resources are the only CppHeap pointers allowed.
                // DCHECK_EQ(pointer.tag, EXTERNAL_STRING_RESOURCE_TAG);
                // DCHECK(pointer.is_api_reference);
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, pointer.index().read_unaligned()),
                    );
                }
                self.write_external_string_resource(slot_accessor, pointer.index().read_unaligned())
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = entry.get::<EncodedJSDispatchEntry>();
                let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
                let builtin = dispatch.builtin().read_unaligned() as Builtin;
                let parameter_count = dispatch.parameter_count().read_unaligned();
                let handle = self.trusted_dispatch_handles.index_mut(index as usize);
                if eq_2(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged_local_isolate::<Code, _, Handle_2<Code>>(
                        self.main_thread_isolate().builtins().code(builtin),
                        self.isolate(),
                    );
                    *handle.m() = self.isolate().factory().new_js_dispatch_handle(
                        parameter_count,
                        code,
                        self.isolate()
                            .get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address()),
                    );
                }
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".p(),
                        rt::va!(
                            self.depth,
                            Ptr::new(rt::EMPTY.as_ptr()),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
                WriteBarrier::for_js_dispatch_handle(
                    host.deref_heap_object(),
                    *handle,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                1
            }
        }
    }

    pub unsafe fn read_trusted_external_ref_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // DCHECK(in_untrusted_section());
        let index = self.source.get_uint30();
        let entry = *self.external_references.index_mut(index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = entry.get::<EncodedExternalPointer>();
                let tag = pointer.tag().read_unaligned();
                let address: usize = if pointer.is_api_reference {
                    self.get_api_reference_address(pointer.index().read_unaligned())
                } else {
                    self.main_thread_isolate().external_reference_table().address(pointer.index().read_unaligned())
                };
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, address, tag as i32),
                    );
                }
                self.write_external_pointer(
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = entry.get::<EncodedCppHeapPointer>();
                // External string resources are the only CppHeap pointers allowed.
                // DCHECK_EQ(pointer.tag, EXTERNAL_STRING_RESOURCE_TAG);
                // DCHECK(pointer.is_api_reference);
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, pointer.index().read_unaligned()),
                    );
                }
                self.write_external_string_resource(slot_accessor, pointer.index().read_unaligned())
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = entry.get::<EncodedJSDispatchEntry>();
                let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
                let builtin = dispatch.builtin().read_unaligned() as Builtin;
                let parameter_count = dispatch.parameter_count().read_unaligned();
                let handle = self.trusted_dispatch_handles.index_mut(index as usize);
                if eq_2(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged_local_isolate::<Code, _, Handle_2<Code>>(
                        self.main_thread_isolate().builtins().code(builtin),
                        self.isolate(),
                    );
                    *handle.m() = self.isolate().factory().new_js_dispatch_handle(
                        parameter_count,
                        code,
                        self.isolate()
                            .get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address()),
                    );
                }
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".p(),
                        rt::va!(
                            self.depth,
                            Ptr::new(rt::EMPTY.as_ptr()),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
                WriteBarrier::for_js_dispatch_handle(
                    host.deref_heap_object(),
                    *handle,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                1
            }
        }
    }

    pub unsafe fn read_trusted_external_ref_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // DCHECK(in_untrusted_section());
        let index = self.source.get_uint30();
        let entry = *self.external_references.index_mut(index as usize);
        match entry.tag() {
            ExternalReferenceKind::ExternalPointer => {
                let pointer = entry.get::<EncodedExternalPointer>();
                let tag = pointer.tag().read_unaligned();
                let address: usize = if pointer.is_api_reference {
                    self.get_api_reference_address(pointer.index().read_unaligned())
                } else {
                    self.main_thread_isolate().external_reference_table().address(pointer.index().read_unaligned())
                };
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, address, tag as i32),
                    );
                }
                self.write_external_pointer(
                    slot_accessor.object().deref_heap_object(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                )
            }
            ExternalReferenceKind::CppHeapPointer => {
                let pointer = entry.get::<EncodedCppHeapPointer>();
                // External string resources are the only CppHeap pointers allowed.
                // DCHECK_EQ(pointer.tag, EXTERNAL_STRING_RESOURCE_TAG);
                // DCHECK(pointer.is_api_reference);
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".p(),
                        rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), index, pointer.index().read_unaligned()),
                    );
                }
                self.write_external_string_resource(slot_accessor, pointer.index().read_unaligned())
            }
            ExternalReferenceKind::JSDispatch => {
                let dispatch = entry.get::<EncodedJSDispatchEntry>();
                let host = <DirectHandle<HeapObject>>::from_handle(slot_accessor.object());
                let builtin = dispatch.builtin().read_unaligned() as Builtin;
                let parameter_count = dispatch.parameter_count().read_unaligned();
                let handle = self.trusted_dispatch_handles.index_mut(index as usize);
                if eq_2(*handle, NULL_JS_DISPATCH_HANDLE) {
                    let code = direct_handle_tagged_local_isolate::<Code, _, Handle_2<Code>>(
                        self.main_thread_isolate().builtins().code(builtin),
                        self.isolate(),
                    );
                    *handle.m() = self.isolate().factory().new_js_dispatch_handle(
                        parameter_count,
                        code,
                        self.isolate()
                            .get_js_dispatch_table_space_for(host.arrow().arrow_heap_object().arrow().address()),
                    );
                }
                if V8_FLAGS.trace_deserialization.to_value() {
                    printf(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".p(),
                        rt::va!(
                            self.depth,
                            Ptr::new(rt::EMPTY.as_ptr()),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                host.relaxed_write_field_u32(slot_accessor.offset() as usize, *handle.value_mut());
                WriteBarrier::for_js_dispatch_handle(
                    host.deref_heap_object(),
                    *handle,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                1
            }
        }
    }

    pub unsafe fn read_root_array_constants_local_isolate(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        // First ROOT_ARRAY_CONSTANTS_COUNT roots are guaranteed to be in
        // the old space.
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        let root_index =
            BytecodeValueEncoder::<{ SerializerDeserializer::ROOT_ARRAY_CONSTANTS }, 0, 31, RootIndex>::decode(data);
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRootArrayConstants [%u] : %s\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType =
            if self.next_reference_is_weak { HeapObjectReferenceType::WEAK } else { HeapObjectReferenceType::STRONG };
        self.m().next_reference_is_weak = false;
        slot_accessor.write_heap_object(heap_object, ref_type, 0, WriteBarrierMode::SKIP_WRITE_BARRIER)
    }

    pub unsafe fn read_root_array_constants_slot_accessor_for_heap_object(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // First ROOT_ARRAY_CONSTANTS_COUNT roots are guaranteed to be in
        // the old space.
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        let root_index =
            BytecodeValueEncoder::<{ SerializerDeserializer::ROOT_ARRAY_CONSTANTS }, 0, 31, RootIndex>::decode(data);
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRootArrayConstants [%u] : %s\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType =
            if self.next_reference_is_weak { HeapObjectReferenceType::WEAK } else { HeapObjectReferenceType::STRONG };
        self.m().next_reference_is_weak = false;
        slot_accessor.write_heap_object(heap_object, ref_type, 0, WriteBarrierMode::SKIP_WRITE_BARRIER)
    }

    pub unsafe fn read_root_array_constants_slot_accessor_for_root_slots(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // First ROOT_ARRAY_CONSTANTS_COUNT roots are guaranteed to be in
        // the old space.
        // DCHECK(!next_reference_is_trusted_pointer);
        // DCHECK(!next_reference_is_protected_pointer);
        let root_index =
            BytecodeValueEncoder::<{ SerializerDeserializer::ROOT_ARRAY_CONSTANTS }, 0, 31, RootIndex>::decode(data);
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root_index));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRootArrayConstants [%u] : %s\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType =
            if self.next_reference_is_weak { HeapObjectReferenceType::WEAK } else { HeapObjectReferenceType::STRONG };
        self.m().next_reference_is_weak = false;
        slot_accessor.write_heap_object(heap_object, ref_type, 0, WriteBarrierMode::SKIP_WRITE_BARRIER)
    }

    pub unsafe fn allocate(
        &self,
        allocation: AllocationType,
        size: u32,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        // The untrusted section can only allocate inside the sandbox. Strings can be
        // allocated in the shared heap, see ReadObject.
        rt::check!(!self.in_untrusted_section() || matches!(allocation, AllocationType::Old | AllocationType::SharedOld), v8_fatal, c"InUntrustedSection() implies allocation == AllocationType::kOld || allocation == AllocationType::kSharedOld");
        // DCHECK_IMPLIES(section_ == Section::kTrusted, allocation == AllocationType::kTrusted);
        let obj = HeapObject::from_address(self.isolate().heap_mut().allocate_raw_or_fail(
            size as i32,
            allocation,
            AllocationOrigin::Runtime,
            alignment,
            AllocationHint::new(),
        ));
        obj
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerVtable<IsolateT> {
    pub destroy: unsafe fn(*mut Deserializer<IsolateT>),
    pub delete: unsafe fn(*mut Deserializer<IsolateT>),
    pub visit_root_pointers: unsafe fn(*mut Deserializer<IsolateT>, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut Deserializer<IsolateT>, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut Deserializer<IsolateT>, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut Deserializer<IsolateT>, usize, usize),
    pub synchronize: unsafe fn(*mut Deserializer<IsolateT>, u32),
    pub collector: unsafe fn(*const Deserializer<IsolateT>) -> i32,
}

pub static DESERIALIZER_ISOLATE_VTABLE: rt::Const<(rt::VTable<DeserializerVtable<Isolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeserializerVtable::<Isolate> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { (*p0).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

pub static DESERIALIZER_LOCAL_ISOLATE_VTABLE: rt::Const<(rt::VTable<DeserializerVtable<LocalIsolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeserializerVtable::<LocalIsolate> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { (*p0).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

rt::forward!(Deserializer<Isolate> as MainThreadIsolate: main_thread_isolate(&self) -> Ptr<Isolate> = Self::main_thread_isolate);
rt::forward!(Deserializer<LocalIsolate> as MainThreadIsolate: main_thread_isolate(&self) -> Ptr<Isolate> = Self::main_thread_isolate);

impl<IsolateT: Copy> NewWith3Values<Handle_2<HeapObject>, i32, ReferenceDescriptor<IsolateT>>
    for UnresolvedForwardRef<IsolateT>
{
    #[inline(always)]
    unsafe fn new(object: Handle_2<HeapObject>, offset: i32, descr: ReferenceDescriptor<IsolateT>) -> Self {
        UnresolvedForwardRef::<IsolateT>::new(object, offset, descr)
    }
}

rt::forward!(Deserializer<Isolate> as InTrustedSection: in_trusted_section(&self) -> bool = Self::in_trusted_section);
rt::forward!(Deserializer<LocalIsolate> as InTrustedSection: in_trusted_section(&self) -> bool = Self::in_trusted_section);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeserializingUserCodeOption {
    NotDeserializingUserCode,
    IsDeserializingUserCode,
}

/// Used to insert a deserialized internalized string into the string table.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableInsertionKey {
    pub base: StringTableKey,
    pub string: DirectHandle<InternalizedString>,
}

rt::derives!(StringTableInsertionKey, base: StringTableKey);

impl StringTableInsertionKey {
    #[inline]
    pub unsafe fn destroy(&self) { StringTableKey::destroy(self); }

    #[inline]
    pub unsafe fn get_handle_for_insertion(&self, isolate: Ptr<Isolate>) -> DirectHandle<InternalizedString> {
        self.string
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableInsertionKeyVtable {
    pub destroy: unsafe fn(*mut StringTableInsertionKey),
    pub delete: unsafe fn(*mut StringTableInsertionKey),
    pub is_thin_string: unsafe fn(*mut StringTableInsertionKey) -> bool,
    pub unwrap_thin_string: unsafe fn(*mut StringTableInsertionKey) -> Tagged<InternalizedString>,
}

pub static STRING_TABLE_INSERTION_KEY_VTABLE: rt::Const<(rt::VTable<StringTableInsertionKeyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringTableInsertionKeyVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_thin_string: |p0| unsafe { Ptr::new(p0 as *mut StringTableKey).is_thin_string() },
            unwrap_thin_string: |p0| unsafe { Ptr::new(p0 as *mut StringTableKey).unwrap_thin_string() },
        },
    },));

// Has to be the last include (doesn't have include guards)

/// A SlotAccessor for a slot in a HeapObject, which abstracts the slot
/// operations done by the deserializer in a way which is GC-safe. In particular,
/// rather than an absolute slot address, this accessor holds a Handle to the
/// HeapObject, which is updated if the HeapObject moves.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotAccessorForHeapObject {
    pub object: Handle_2<HeapObject>,
    pub offset: i32,
}

impl SlotAccessorForHeapObject {
    #[inline]
    pub unsafe fn for_slot_index(object: Handle_2<HeapObject>, index: i32) -> Self {
        Self::new(object, index.wrapping_mul(TAGGED_SIZE))
    }

    #[inline]
    pub unsafe fn for_slot_offset(object: Handle_2<HeapObject>, offset: i32) -> Self { Self::new(object, offset) }

    #[inline]
    pub unsafe fn slot(self) -> CompressedMaybeObjectSlot { self.object.raw_maybe_weak_field(self.offset) }

    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot {
        self.object.raw_external_pointer_field(self.offset, CppHeapPointerTagRange::new(tag))
    }

    #[inline]
    pub unsafe fn object(self) -> Handle_2<HeapObject> { self.object }

    #[inline]
    pub unsafe fn offset(self) -> i32 { self.offset }

    /// Writes the given value to this slot, with an offset (e.g. for repeat
    /// writes). Returns the number of slots written (which is one).
    #[inline]
    pub unsafe fn write(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot_offset: i32,
        mut mode: WriteBarrierMode,
    ) -> i32 {
        let current_slot = self.slot().add(slot_offset as u32);
        current_slot.relaxed_store(value);
        if !matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER)
            && fast_in_read_only_space_or_small_smi_maybe_object(value)
        {
            // TODO(jgruber): Remove this once WriteBarrier::ForValue() contains the
            // same check.
            mode = WriteBarrierMode::SKIP_WRITE_BARRIER;
        }
        WriteBarrier::for_value_maybe_object(self.object.deref_heap_object(), current_slot, value, mode);
        1
    }

    #[inline]
    pub unsafe fn write_heap_object(
        &self,
        value: TaggedHeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        self.write(
            TaggedUnion::from_tagged_union_2::<HeapObjectReference>(TaggedUnion::<
                HeapObjectReference,
                TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
            >::with_other(value, ref_type)),
            slot_offset,
            mode,
        )
    }

    #[inline]
    pub unsafe fn write_heap_object_direct_handle(
        &self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        self.write_heap_object(value.deref_heap_object(), ref_type, slot_offset, mode)
    }

    #[inline]
    pub unsafe fn write_trusted_pointer_to(&self, value: TaggedHeapObject, mode: WriteBarrierMode) -> i32 {
        // Only ExposedTrustedObjects can be referenced via indirect pointers, so
        // we must have one of these objects here. See the comments in
        // trusted-object.h for more details.
        rt::dcheck!(is_exposed_trusted_object(value));
        let object = trusted_cast::<ExposedTrustedObject, HeapObject, _, Tagged<ExposedTrustedObject>>(value);
        let instance_type = value.map().instance_type();
        let shared = SharedFlag::new(HeapLayout::in_any_shared_space(value));
        let tag = trusted_pointer_tag_from_instance_type(instance_type, shared);
        let dest = self.object.raw_trusted_pointer_field(self.offset, CppHeapPointerTagRange::new(tag));
        dest.store(object);
        WriteBarrier::for_trusted_pointer(self.object.deref_heap_object(), dest, value, mode);
        1
    }

    #[inline]
    pub unsafe fn write_protected_pointer_to(&self, value: Tagged<TrustedObject>, mode: WriteBarrierMode) -> i32 {
        rt::dcheck!(is_trusted_object_heap_object(self.object.deref_heap_object()));
        let host = trusted_cast::<TrustedObject, HeapObject, _, Tagged<TrustedObject>>(self.object.deref_heap_object());
        let dest = host.raw_protected_pointer_field(self.offset);
        dest.base.store(TaggedObject::from_tagged_impl(value.base.base));
        WriteBarrier::for_protected_pointer(host, dest, value, mode);
        1
    }

    #[inline]
    pub unsafe fn new(object: Handle_2<HeapObject>, offset: i32) -> Self { Self { object, offset } }
}

/// A SlotAccessor for absolute full slot addresses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotAccessorForRootSlots {
    pub slot: FullMaybeObjectSlot,
}

impl SlotAccessorForRootSlots {
    #[inline]
    pub unsafe fn new(slot: FullMaybeObjectSlot) -> Self { Self { slot } }

    #[inline]
    pub unsafe fn slot(self) -> FullMaybeObjectSlot { self.slot }

    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot { unreachable!() }

    #[inline]
    pub unsafe fn object(self) -> Handle_2<HeapObject> { unreachable!() }

    #[inline]
    pub unsafe fn offset(self) -> i32 { unreachable!() }

    /// Writes the given value to this slot, with an offset (e.g. for repeat
    /// writes). Returns the number of slots written (which is one).
    #[inline]
    pub unsafe fn write(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        let current_slot = self.slot().add(slot_offset as u32);
        current_slot.relaxed_store(value);
        1
    }

    #[inline]
    pub unsafe fn write_heap_object(
        &self,
        value: TaggedHeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        self.write(
            TaggedUnion::from_tagged_union_2::<HeapObjectReference>(TaggedUnion::<
                HeapObjectReference,
                TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
            >::with_other(value, ref_type)),
            slot_offset,
            mode,
        )
    }

    #[inline]
    pub unsafe fn write_heap_object_direct_handle(
        &self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        self.write_heap_object(value.deref_heap_object(), ref_type, slot_offset, mode)
    }

    #[inline]
    pub unsafe fn write_trusted_pointer_to(&self, value: TaggedHeapObject, mode: WriteBarrierMode) -> i32 {
        unreachable!()
    }

    #[inline]
    pub unsafe fn write_protected_pointer_to(&self, value: Tagged<TrustedObject>, mode: WriteBarrierMode) -> i32 {
        unreachable!()
    }
}

/// A SlotAccessor for creating a Handle, which saves a Handle allocation when
/// a Handle already exists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotAccessorForHandle<IsolateT> {
    pub handle: Ptr<DirectHandle<HeapObject>>,
    pub isolate: Ptr<IsolateT>,
}

impl<IsolateT: Copy> SlotAccessorForHandle<IsolateT> {
    #[inline]
    pub unsafe fn new(handle: Ptr<DirectHandle<HeapObject>>, isolate: Ptr<IsolateT>) -> Self {
        Self { handle, isolate }
    }

    #[inline]
    pub unsafe fn slot(self) -> CompressedMaybeObjectSlot { unreachable!() }

    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot { unreachable!() }

    #[inline]
    pub unsafe fn object(self) -> Handle_2<HeapObject> { unreachable!() }

    #[inline]
    pub unsafe fn offset(self) -> i32 { unreachable!() }

    #[inline]
    pub unsafe fn write(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        unreachable!()
    }

    #[inline]
    pub unsafe fn write_heap_object(
        &self,
        value: TaggedHeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32
    where
        TaggedHeapObject: DirectHandleAbstractCode<IsolateT, HeapObject, Handle_2<HeapObject>>,
    {
        // DCHECK_EQ(slot_offset, 0);
        // DCHECK_EQ(ref_type, HeapObjectReferenceType::STRONG);
        *self.handle.m() =
            <TaggedHeapObject as DirectHandleAbstractCode<IsolateT, HeapObject, Handle_2<HeapObject>>>::direct_handle(
                value,
                self.isolate,
            );
        1
    }

    #[inline]
    pub unsafe fn write_heap_object_direct_handle(
        &self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        // DCHECK_EQ(slot_offset, 0);
        // DCHECK_EQ(ref_type, HeapObjectReferenceType::STRONG);
        *self.handle.m() = value;
        1
    }

    #[inline]
    pub unsafe fn write_trusted_pointer_to(&self, value: TaggedHeapObject, mode: WriteBarrierMode) -> i32 {
        unreachable!()
    }

    #[inline]
    pub unsafe fn write_protected_pointer_to(&self, value: Tagged<TrustedObject>, mode: WriteBarrierMode) -> i32 {
        unreachable!()
    }
}

impl<IsolateT: Copy> WriteHeapPointerTagged<SlotAccessorForHandle<IsolateT>, IsolateT> for Deserializer<IsolateT>
where
    TaggedHeapObject: DirectHandleAbstractCode<IsolateT, HeapObject, Handle_2<HeapObject>>,
{
    #[inline(always)]
    unsafe fn write_heap_pointer(
        &self,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
        heap_object: TaggedHeapObject,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        Deserializer::<IsolateT>::write_heap_pointer_slot_accessor_for_handle(
            self,
            slot_accessor,
            heap_object,
            descr,
            mode,
        )
    }
}

impl<IsolateT: Copy> WriteHeapPointerTagged<SlotAccessorForHeapObject, IsolateT> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn write_heap_pointer(
        &self,
        slot_accessor: SlotAccessorForHeapObject,
        heap_object: TaggedHeapObject,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        Deserializer::<IsolateT>::write_heap_pointer(self, slot_accessor, heap_object, descr, mode)
    }
}

impl<IsolateT: Copy> WriteHeapPointerTagged<SlotAccessorForRootSlots, IsolateT> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn write_heap_pointer(
        &self,
        slot_accessor: SlotAccessorForRootSlots,
        heap_object: TaggedHeapObject,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        Deserializer::<IsolateT>::write_heap_pointer_slot_accessor_for_root_slots(
            self,
            slot_accessor,
            heap_object,
            descr,
            mode,
        )
    }
}

impl<IsolateT: Copy> WriteHeapPointer<SlotAccessorForHandle<IsolateT>, IsolateT> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn write_heap_pointer(
        &self,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
        heap_object: DirectHandle<HeapObject>,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        Deserializer::<IsolateT>::write_heap_pointer_direct_handle_slot_accessor_for_handle(
            self,
            slot_accessor,
            heap_object,
            descr,
            mode,
        )
    }
}

impl<IsolateT: Copy> WriteHeapPointer<SlotAccessorForHeapObject, IsolateT> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn write_heap_pointer(
        &self,
        slot_accessor: SlotAccessorForHeapObject,
        heap_object: DirectHandle<HeapObject>,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        Deserializer::<IsolateT>::write_heap_pointer_direct_handle(self, slot_accessor, heap_object, descr, mode)
    }
}

impl<IsolateT: Copy> WriteHeapPointer<SlotAccessorForRootSlots, IsolateT> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn write_heap_pointer(
        &self,
        slot_accessor: SlotAccessorForRootSlots,
        heap_object: DirectHandle<HeapObject>,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        Deserializer::<IsolateT>::write_heap_pointer_direct_handle_slot_accessor_for_root_slots(
            self,
            slot_accessor,
            heap_object,
            descr,
            mode,
        )
    }
}

pub trait MainThreadIsolate: Sized {
    unsafe fn main_thread_isolate(&self) -> Ptr<Isolate>;
}

pub trait RehashBasedOnMap<IsolateT>: Sized {
    unsafe fn rehash_based_on_map(&self, isolate: Ptr<IsolateT>);
}

pub const SYNCHRONIZE_EXPECTED: u8 = SerializerDeserializer::SYNCHRONIZE;

pub trait ReadObject: Sized {
    unsafe fn read_object(&self, space: SnapshotSpace) -> Handle_2<HeapObject>;
}

pub unsafe fn compute_raw_hash_field_isolate(isolate: Ptr<Isolate>, string: Tagged<String>) -> u32 {
    // Make sure raw_hash_field() is computed.
    string.ensure_hash_with_access_guard(Ptr::to(
        &mut rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0,
    ));
    string.raw_hash_field()
}

pub unsafe fn compute_raw_hash_field_local_isolate(isolate: Ptr<LocalIsolate>, string: Tagged<String>) -> u32 {
    // Make sure raw_hash_field() is computed.
    {
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        string.ensure_hash_with_access_guard({
            t.p().construct(isolate);
            t.live()
        });
    }
    string.raw_hash_field()
}

impl StringTableInsertionKey {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        string: DirectHandle<InternalizedString>,
        deserializing_user_code: DeserializingUserCodeOption,
    ) {
        *self.p().cast::<StringTableKey>().m() = StringTableKey::new(
            compute_raw_hash_field_isolate(isolate, Tagged::from_tagged(string.deref())),
            string.length(),
        );
        self.m().vptr = Ptr::new(rt::table!(STRING_TABLE_INSERTION_KEY_VTABLE));
        self.m().string = string;
    }

    pub unsafe fn construct_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        string: DirectHandle<InternalizedString>,
        deserializing_user_code: DeserializingUserCodeOption,
    ) {
        *self.p().cast::<StringTableKey>().m() = StringTableKey::new(
            compute_raw_hash_field_local_isolate(isolate, Tagged::from_tagged(string.deref())),
            string.length(),
        );
        self.m().vptr = Ptr::new(rt::table!(STRING_TABLE_INSERTION_KEY_VTABLE));
        self.m().string = string;
    }

    pub unsafe fn is_match_isolate(&self, isolate: Ptr<Isolate>, string: Tagged<String>) -> bool {
        // We want to compare the content of two strings here.
        self.string.slow_equals_with_access_guard(
            string,
            Ptr::to(&mut rt::scoped(SharedStringAccessGuardIfNeeded::with_isolate(isolate)).0),
        )
    }

    pub unsafe fn is_match_local_isolate(&self, isolate: Ptr<LocalIsolate>, string: Tagged<String>) -> bool {
        // We want to compare the content of two strings here.
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        self.string.slow_equals_with_access_guard(string, {
            t.p().construct(isolate);
            t.live()
        })
    }
}

rt::forward!(StringTableInsertionKey as IsMatch_2<Isolate>: is_match(&self, isolate: Ptr<Isolate>, string: Tagged<String>) -> bool = Self::is_match_isolate);
rt::forward!(StringTableInsertionKey as IsMatch_2<LocalIsolate>: is_match(&self, isolate: Ptr<LocalIsolate>, string: Tagged<String>) -> bool = Self::is_match_local_isolate);

pub unsafe fn no_external_references_callback() {
    // The following check will trigger if a function or object template
    // with references to native functions have been deserialized from
    // snapshot, but no actual external references were provided when the
    // isolate was created.
    fatal!(c"No external references provided via API")
}

pub unsafe fn post_process_external_string(string: Tagged<ExternalString>, isolate: Ptr<Isolate>) {
    string.init_resource_data_after_deserialization(isolate);
    isolate.heap_mut().register_external_string(Tagged::from_tagged(string));
}

rt::forward!(Deserializer<Isolate> as PostProcessNewObject: post_process_new_object(&self, map: DirectHandle<Map>, obj: Handle_2<HeapObject>, space: SnapshotSpace) = Self::post_process_new_object);
rt::forward!(Deserializer<LocalIsolate> as PostProcessNewObject: post_process_new_object(&self, map: DirectHandle<Map>, obj: Handle_2<HeapObject>, space: SnapshotSpace) = Self::post_process_new_object);

pub unsafe fn space_to_allocation(space: SnapshotSpace) -> AllocationType {
    match space {
        SnapshotSpace::Code => AllocationType::Code,
        SnapshotSpace::Old => AllocationType::Old,
        SnapshotSpace::ReadOnlyHeap => AllocationType::ReadOnly,
        SnapshotSpace::Trusted => AllocationType::Trusted,
    }
}

rt::forward!(Deserializer<Isolate> as ReadObject: read_object(&self, space: SnapshotSpace) -> Handle_2<HeapObject> = Self::read_object_with_space);
rt::forward!(Deserializer<LocalIsolate> as ReadObject: read_object(&self, space: SnapshotSpace) -> Handle_2<HeapObject> = Self::read_object_with_space);

pub trait PostProcessNewObject: Sized {
    unsafe fn post_process_new_object(&self, map: DirectHandle<Map>, obj: Handle_2<HeapObject>, space: SnapshotSpace);
}

pub trait Allocate: Sized {
    unsafe fn allocate(
        &self,
        allocation: AllocationType,
        size: u32,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject;
}

rt::forward!(Deserializer<Isolate> as ReadRepeatedRoot<SlotAccessorForHandle<Isolate>>: read_repeated_root(&self, slot_accessor: SlotAccessorForHandle<Isolate>, repeat_count: i32) -> i32 = Self::read_repeated_root_isolate);
rt::forward!(Deserializer<Isolate> as ReadRepeatedRoot<SlotAccessorForHeapObject>: read_repeated_root(&self, slot_accessor: SlotAccessorForHeapObject, repeat_count: i32) -> i32 = Self::read_repeated_root_slot_accessor_for_heap_object);
rt::forward!(Deserializer<Isolate> as ReadRepeatedRoot<SlotAccessorForRootSlots>: read_repeated_root(&self, slot_accessor: SlotAccessorForRootSlots, repeat_count: i32) -> i32 = Self::read_repeated_root_slot_accessor_for_root_slots);
rt::forward!(Deserializer<LocalIsolate> as ReadRepeatedRoot<SlotAccessorForHandle<LocalIsolate>>: read_repeated_root(&self, slot_accessor: SlotAccessorForHandle<LocalIsolate>, repeat_count: i32) -> i32 = Self::read_repeated_root_local_isolate);
rt::forward!(Deserializer<LocalIsolate> as ReadRepeatedRoot<SlotAccessorForHeapObject>: read_repeated_root(&self, slot_accessor: SlotAccessorForHeapObject, repeat_count: i32) -> i32 = Self::read_repeated_root_slot_accessor_for_heap_object);
rt::forward!(Deserializer<LocalIsolate> as ReadRepeatedRoot<SlotAccessorForRootSlots>: read_repeated_root(&self, slot_accessor: SlotAccessorForRootSlots, repeat_count: i32) -> i32 = Self::read_repeated_root_slot_accessor_for_root_slots);

pub trait ReadReadOnlyHeapRef<SlotAccessor>: Sized {
    unsafe fn read_read_only_heap_ref(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadRootArray<SlotAccessor>: Sized {
    unsafe fn read_root_array(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadNewMetaMap<SlotAccessor>: Sized {
    unsafe fn read_new_meta_map(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadExternalReference<SlotAccessor>: Sized {
    unsafe fn read_external_reference(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadRawExternalReference<SlotAccessor>: Sized {
    unsafe fn read_raw_external_reference(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadRegisterPendingForwardRef<SlotAccessor>: Sized {
    unsafe fn read_register_pending_forward_ref(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadResolvePendingForwardRef<SlotAccessor>: Sized {
    unsafe fn read_resolve_pending_forward_ref(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadVariableRawData<SlotAccessor>: Sized {
    unsafe fn read_variable_raw_data(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadApiReference<SlotAccessor>: Sized {
    unsafe fn read_api_reference(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadClearedWeakReference<SlotAccessor>: Sized {
    unsafe fn read_cleared_weak_reference(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadInitializeSelfTrustedPointer<SlotAccessor>: Sized {
    unsafe fn read_initialize_self_trusted_pointer(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadAllocateJsDispatchEntry<SlotAccessor>: Sized {
    unsafe fn read_allocate_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadJsDispatchEntry<SlotAccessor>: Sized {
    unsafe fn read_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadTrustedExportRef<SlotAccessor>: Sized {
    unsafe fn read_trusted_export_ref(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadTrustedExternalRef<SlotAccessor>: Sized {
    unsafe fn read_trusted_external_ref(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadRootArrayConstants<SlotAccessor>: Sized {
    unsafe fn read_root_array_constants(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadFixedRawData<SlotAccessor>: Sized {
    unsafe fn read_fixed_raw_data(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub trait ReadExtendedMapBitfieldEx<SlotAccessor>: Sized {
    unsafe fn read_extended_map_bitfield_ex(&self, data: u8, slot_accessor: SlotAccessor) -> i32;
}

pub unsafe fn snapshot_space_name(space: SnapshotSpace) -> Ptr<i8> {
    match space {
        SnapshotSpace::ReadOnlyHeap => c"ReadOnlyHeap".p(),
        SnapshotSpace::Old => c"Old".p(),
        SnapshotSpace::Code => c"Code".p(),
        SnapshotSpace::Trusted => c"Trusted".p(),
    }
}

pub trait WriteHeapPointer<SlotAccessor, IsolateT>: Sized {
    unsafe fn write_heap_pointer(
        &self,
        slot_accessor: SlotAccessor,
        heap_object: DirectHandle<HeapObject>,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32;
}

pub trait WriteHeapPointerTagged<SlotAccessor, IsolateT>: Sized {
    unsafe fn write_heap_pointer(
        &self,
        slot_accessor: SlotAccessor,
        heap_object: TaggedHeapObject,
        descr: ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32;
}

impl Deserializer<Isolate> {
    pub unsafe fn read_read_only_heap_ref<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: WriteHeapPointerTagged<SlotAccessor, Isolate>,
    {
        let encoded = self.source.get_uint30();
        let chunk_index = encoded >> SerializerDeserializer::READ_ONLY_HEAP_REF_OFFSET_BITS;
        let chunk_offset =
            (encoded & ((1 << SerializerDeserializer::READ_ONLY_HEAP_REF_OFFSET_BITS) - 1)) << OBJECT_ALIGNMENT_BITS;
        let read_only_space = self.isolate().heap_mut().read_only_space();
        let page = *read_only_space.pages().index(chunk_index as usize);
        let address = page.offset_to_address(chunk_offset as usize);
        let heap_object = HeapObject::from_address(address);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sReadOnlyHeapRef [%u, %u] : ".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), chunk_index, chunk_offset),
            );
            short_print(heap_object.base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        <Self as WriteHeapPointerTagged<SlotAccessor, Isolate>>::write_heap_pointer(
            self,
            slot_accessor,
            heap_object,
            self.get_and_reset_next_reference_descriptor(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_root_array<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: WriteHeapPointer<SlotAccessor, Isolate>,
    {
        let id = self.source.get_uint30();
        let _cmp = (id as usize) < RootsTable::ENTRIES_COUNT;
        rt::check!(_cmp, v8_fatal, c"id < RootsTable::kEntriesCount");
        let root_index = RootIndex::from_raw(id as u16);
        let heap_object = <DirectHandle<HeapObject>>::from_handle(cast::<HeapObject, Object, _, Handle_2<HeapObject>>(
            self.isolate().root_handle(root_index),
        ));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRootArray [%u] : %s\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), id, RootsTable::name(root_index)),
            );
        }
        <Self as WriteHeapPointer<SlotAccessor, Isolate>>::write_heap_pointer(
            self,
            slot_accessor,
            heap_object,
            self.get_and_reset_next_reference_descriptor(),
            if RootsTable::is_read_only(root_index) {
                WriteBarrierMode::SKIP_WRITE_BARRIER
            } else {
                WriteBarrierMode::UPDATE_WRITE_BARRIER
            },
        )
    }
}

impl Deserializer<LocalIsolate> {
    pub unsafe fn read_read_only_heap_ref<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: WriteHeapPointerTagged<SlotAccessor, LocalIsolate>,
    {
        let encoded = self.source.get_uint30();
        let chunk_index = encoded >> SerializerDeserializer::READ_ONLY_HEAP_REF_OFFSET_BITS;
        let chunk_offset =
            (encoded & ((1 << SerializerDeserializer::READ_ONLY_HEAP_REF_OFFSET_BITS) - 1)) << OBJECT_ALIGNMENT_BITS;
        let read_only_space = self.isolate().heap_mut().read_only_space();
        let page = *read_only_space.pages().index(chunk_index as usize);
        let address = page.offset_to_address(chunk_offset as usize);
        let heap_object = HeapObject::from_address(address);
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sReadOnlyHeapRef [%u, %u] : ".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), chunk_index, chunk_offset),
            );
            short_print(heap_object.base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        <Self as WriteHeapPointerTagged<SlotAccessor, LocalIsolate>>::write_heap_pointer(
            self,
            slot_accessor,
            heap_object,
            self.get_and_reset_next_reference_descriptor(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn read_root_array<SlotAccessor: Copy>(&self, data: u8, slot_accessor: SlotAccessor) -> i32
    where
        Self: WriteHeapPointer<SlotAccessor, LocalIsolate>,
    {
        let id = self.source.get_uint30();
        let _cmp = (id as usize) < RootsTable::ENTRIES_COUNT;
        rt::check!(_cmp, v8_fatal, c"id < RootsTable::kEntriesCount");
        let root_index = RootIndex::from_raw(id as u16);
        let heap_object = <DirectHandle<HeapObject>>::from_handle(cast::<HeapObject, Object, _, Handle_2<HeapObject>>(
            self.isolate().root_handle(root_index),
        ));
        if V8_FLAGS.trace_deserialization.to_value() {
            printf(
                c"%*sRootArray [%u] : %s\n".p(),
                rt::va!(self.depth, Ptr::new(rt::EMPTY.as_ptr()), id, RootsTable::name(root_index)),
            );
        }
        <Self as WriteHeapPointer<SlotAccessor, LocalIsolate>>::write_heap_pointer(
            self,
            slot_accessor,
            heap_object,
            self.get_and_reset_next_reference_descriptor(),
            if RootsTable::is_read_only(root_index) {
                WriteBarrierMode::SKIP_WRITE_BARRIER
            } else {
                WriteBarrierMode::UPDATE_WRITE_BARRIER
            },
        )
    }

    pub unsafe fn write_external_string_resource<SlotAccessor: Copy>(
        &self,
        slot_accessor: SlotAccessor,
        reference_id: u32,
    ) -> i32 {
        // DCHECK(!next_reference_is_weak && !next_reference_is_trusted_pointer &&
        //     !next_reference_is_protected_pointer);
        // DCHECK(is_external_string(*slot_accessor.object()));
        // DCHECK_EQ(slot_accessor.offset(), Internals::STRING_RESOURCE_OFFSET);
        // This is unsupported currently - the wrapper is a cppgc object, which
        // can't be allocated from a background thread.
        fatal!(c"External strings are not supported in off-thread deserialization")
    }
}

impl<SlotAccessor: Copy> ReadReadOnlyHeapRef<SlotAccessor> for Deserializer<Isolate>
where
    Self: WriteHeapPointerTagged<SlotAccessor, Isolate>,
{
    #[inline(always)]
    unsafe fn read_read_only_heap_ref(&self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        Deserializer::<Isolate>::read_read_only_heap_ref::<SlotAccessor>(self, data, slot_accessor)
    }
}

impl<SlotAccessor: Copy> ReadReadOnlyHeapRef<SlotAccessor> for Deserializer<LocalIsolate>
where
    Self: WriteHeapPointerTagged<SlotAccessor, LocalIsolate>,
{
    #[inline(always)]
    unsafe fn read_read_only_heap_ref(&self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        Deserializer::<LocalIsolate>::read_read_only_heap_ref::<SlotAccessor>(self, data, slot_accessor)
    }
}

impl<SlotAccessor: Copy> ReadRootArray<SlotAccessor> for Deserializer<Isolate>
where
    Self: WriteHeapPointer<SlotAccessor, Isolate>,
{
    #[inline(always)]
    unsafe fn read_root_array(&self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        Deserializer::<Isolate>::read_root_array::<SlotAccessor>(self, data, slot_accessor)
    }
}

impl<SlotAccessor: Copy> ReadRootArray<SlotAccessor> for Deserializer<LocalIsolate>
where
    Self: WriteHeapPointer<SlotAccessor, LocalIsolate>,
{
    #[inline(always)]
    unsafe fn read_root_array(&self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        Deserializer::<LocalIsolate>::read_root_array::<SlotAccessor>(self, data, slot_accessor)
    }
}

#[cfg(not(feature = "libv8.so"))]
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

#[cfg(not(feature = "libv8.so"))]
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

#[cfg(not(feature = "libv8.so"))]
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

pub trait InTrustedSection: Sized {
    unsafe fn in_trusted_section(&self) -> bool;
}

impl<IsolateT: Copy> ReadExternalReference<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_external_reference(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_external_reference(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadExternalReference<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_external_reference(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_external_reference_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadExternalReference<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    Self: InTrustedSection + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_external_reference(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_external_reference_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadRawExternalReference<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_raw_external_reference(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_raw_external_reference(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadRawExternalReference<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_raw_external_reference(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_raw_external_reference_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadRawExternalReference<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    Self: InTrustedSection + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_raw_external_reference(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_raw_external_reference_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadRegisterPendingForwardRef<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_register_pending_forward_ref(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        Deserializer::<IsolateT>::read_register_pending_forward_ref(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadRegisterPendingForwardRef<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_register_pending_forward_ref(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_register_pending_forward_ref_slot_accessor_for_heap_object(
            self,
            data,
            slot_accessor,
        )
    }
}

impl<IsolateT: Copy> ReadRegisterPendingForwardRef<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    __split_buffer<UnresolvedForwardRef<IsolateT>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_register_pending_forward_ref(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_register_pending_forward_ref_slot_accessor_for_root_slots(
            self,
            data,
            slot_accessor,
        )
    }
}

impl<IsolateT: Copy> ReadResolvePendingForwardRef<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_resolve_pending_forward_ref(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_resolve_pending_forward_ref(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadResolvePendingForwardRef<SlotAccessorForHeapObject> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_resolve_pending_forward_ref(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_resolve_pending_forward_ref_slot_accessor_for_heap_object(
            self,
            data,
            slot_accessor,
        )
    }
}

impl<IsolateT: Copy> ReadResolvePendingForwardRef<SlotAccessorForRootSlots> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_resolve_pending_forward_ref(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_resolve_pending_forward_ref_slot_accessor_for_root_slots(
            self,
            data,
            slot_accessor,
        )
    }
}

impl<IsolateT: Copy> ReadVariableRawData<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_variable_raw_data(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_variable_raw_data(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadVariableRawData<SlotAccessorForHeapObject> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_variable_raw_data(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_variable_raw_data_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadVariableRawData<SlotAccessorForRootSlots> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_variable_raw_data(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_variable_raw_data_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

pub trait ReadRepeatedRoot<SlotGetter>: Sized {
    unsafe fn read_repeated_root(&self, slot_accessor: SlotGetter, repeat_count: i32) -> i32;
}

#[cfg(not(feature = "libv8.so"))]
impl<IsolateT: Copy> ReadApiReference<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_api_reference(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_api_reference(self, data, slot_accessor)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<IsolateT: Copy> ReadApiReference<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_api_reference(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_api_reference_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<IsolateT: Copy> ReadApiReference<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    Self: InTrustedSection + MainThreadIsolate,
{
    #[inline(always)]
    unsafe fn read_api_reference(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_api_reference_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

pub trait WriteExternalStringResource<SlotAccessor>: Sized {
    unsafe fn write_external_string_resource(&self, slot_accessor: SlotAccessor, reference_id: u32) -> i32;
}

rt::forward!(Deserializer<Isolate> as WriteExternalStringResource<SlotAccessorForHandle<Isolate>>: write_external_string_resource(&self, slot_accessor: SlotAccessorForHandle<Isolate>, reference_id: u32) -> i32 = Self::write_external_string_resource);
rt::forward!(Deserializer<Isolate> as WriteExternalStringResource<SlotAccessorForHeapObject>: write_external_string_resource(&self, slot_accessor: SlotAccessorForHeapObject, reference_id: u32) -> i32 = Self::write_external_string_resource_slot_accessor_for_heap_object);
rt::forward!(Deserializer<Isolate> as WriteExternalStringResource<SlotAccessorForRootSlots>: write_external_string_resource(&self, slot_accessor: SlotAccessorForRootSlots, reference_id: u32) -> i32 = Self::write_external_string_resource_slot_accessor_for_root_slots);

impl<SlotAccessor: Copy> WriteExternalStringResource<SlotAccessor> for Deserializer<LocalIsolate> {
    #[inline(always)]
    unsafe fn write_external_string_resource(&self, slot_accessor: SlotAccessor, reference_id: u32) -> i32 {
        Deserializer::<LocalIsolate>::write_external_string_resource::<SlotAccessor>(self, slot_accessor, reference_id)
    }
}

impl<IsolateT: Copy> ReadClearedWeakReference<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_cleared_weak_reference(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_cleared_weak_reference(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadClearedWeakReference<SlotAccessorForHeapObject> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_cleared_weak_reference(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_cleared_weak_reference_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadClearedWeakReference<SlotAccessorForRootSlots> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_cleared_weak_reference(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_cleared_weak_reference_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadInitializeSelfTrustedPointer<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    ExposedTrustedObject: InitDontPublish<IsolateT>,
{
    #[inline(always)]
    unsafe fn read_initialize_self_trusted_pointer(
        &self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        Deserializer::<IsolateT>::read_initialize_self_trusted_pointer(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadInitializeSelfTrustedPointer<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    ExposedTrustedObject: InitDontPublish<IsolateT>,
{
    #[inline(always)]
    unsafe fn read_initialize_self_trusted_pointer(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_initialize_self_trusted_pointer_slot_accessor_for_heap_object(
            self,
            data,
            slot_accessor,
        )
    }
}

impl<IsolateT: Copy> ReadInitializeSelfTrustedPointer<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
    ExposedTrustedObject: InitDontPublish<IsolateT>,
{
    #[inline(always)]
    unsafe fn read_initialize_self_trusted_pointer(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_initialize_self_trusted_pointer_slot_accessor_for_root_slots(
            self,
            data,
            slot_accessor,
        )
    }
}

rt::forward!(Deserializer<Isolate> as ReadAllocateJsDispatchEntry<SlotAccessorForHandle<Isolate>>: read_allocate_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessorForHandle<Isolate>) -> i32 = Self::read_allocate_js_dispatch_entry_isolate);
rt::forward!(Deserializer<Isolate> as ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>: read_allocate_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 = Self::read_allocate_js_dispatch_entry_slot_accessor_for_heap_object);
rt::forward!(Deserializer<Isolate> as ReadAllocateJsDispatchEntry<SlotAccessorForRootSlots>: read_allocate_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 = Self::read_allocate_js_dispatch_entry_slot_accessor_for_root_slots);
rt::forward!(Deserializer<LocalIsolate> as ReadAllocateJsDispatchEntry<SlotAccessorForHandle<LocalIsolate>>: read_allocate_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessorForHandle<LocalIsolate>) -> i32 = Self::read_allocate_js_dispatch_entry_local_isolate);
rt::forward!(Deserializer<LocalIsolate> as ReadAllocateJsDispatchEntry<SlotAccessorForHeapObject>: read_allocate_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 = Self::read_allocate_js_dispatch_entry_slot_accessor_for_heap_object);
rt::forward!(Deserializer<LocalIsolate> as ReadAllocateJsDispatchEntry<SlotAccessorForRootSlots>: read_allocate_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 = Self::read_allocate_js_dispatch_entry_slot_accessor_for_root_slots);

impl<IsolateT: Copy> ReadJsDispatchEntry<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
{
    #[inline(always)]
    unsafe fn read_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_js_dispatch_entry(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadJsDispatchEntry<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
{
    #[inline(always)]
    unsafe fn read_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_js_dispatch_entry_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadJsDispatchEntry<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    Self: InTrustedSection,
{
    #[inline(always)]
    unsafe fn read_js_dispatch_entry(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_js_dispatch_entry_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadTrustedExportRef<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT>
where
    __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_trusted_export_ref(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_trusted_export_ref(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadTrustedExportRef<SlotAccessorForHeapObject> for Deserializer<IsolateT>
where
    __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_trusted_export_ref(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_trusted_export_ref_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadTrustedExportRef<SlotAccessorForRootSlots> for Deserializer<IsolateT>
where
    __split_buffer<pair<u32, UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn read_trusted_export_ref(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_trusted_export_ref_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

rt::forward!(Deserializer<Isolate> as ReadTrustedExternalRef<SlotAccessorForHandle<Isolate>>: read_trusted_external_ref(&self, data: u8, slot_accessor: SlotAccessorForHandle<Isolate>) -> i32 = Self::read_trusted_external_ref_isolate);
rt::forward!(Deserializer<Isolate> as ReadTrustedExternalRef<SlotAccessorForHeapObject>: read_trusted_external_ref(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 = Self::read_trusted_external_ref_slot_accessor_for_heap_object);
rt::forward!(Deserializer<Isolate> as ReadTrustedExternalRef<SlotAccessorForRootSlots>: read_trusted_external_ref(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 = Self::read_trusted_external_ref_slot_accessor_for_root_slots);
rt::forward!(Deserializer<LocalIsolate> as ReadTrustedExternalRef<SlotAccessorForHandle<LocalIsolate>>: read_trusted_external_ref(&self, data: u8, slot_accessor: SlotAccessorForHandle<LocalIsolate>) -> i32 = Self::read_trusted_external_ref_local_isolate);
rt::forward!(Deserializer<LocalIsolate> as ReadTrustedExternalRef<SlotAccessorForHeapObject>: read_trusted_external_ref(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 = Self::read_trusted_external_ref_slot_accessor_for_heap_object);
rt::forward!(Deserializer<LocalIsolate> as ReadTrustedExternalRef<SlotAccessorForRootSlots>: read_trusted_external_ref(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 = Self::read_trusted_external_ref_slot_accessor_for_root_slots);
rt::forward!(Deserializer<Isolate> as ReadRootArrayConstants<SlotAccessorForHandle<Isolate>>: read_root_array_constants(&self, data: u8, slot_accessor: SlotAccessorForHandle<Isolate>) -> i32 = Self::read_root_array_constants_isolate);
rt::forward!(Deserializer<Isolate> as ReadRootArrayConstants<SlotAccessorForHeapObject>: read_root_array_constants(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 = Self::read_root_array_constants_slot_accessor_for_heap_object);
rt::forward!(Deserializer<Isolate> as ReadRootArrayConstants<SlotAccessorForRootSlots>: read_root_array_constants(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 = Self::read_root_array_constants_slot_accessor_for_root_slots);
rt::forward!(Deserializer<LocalIsolate> as ReadRootArrayConstants<SlotAccessorForHandle<LocalIsolate>>: read_root_array_constants(&self, data: u8, slot_accessor: SlotAccessorForHandle<LocalIsolate>) -> i32 = Self::read_root_array_constants_local_isolate);
rt::forward!(Deserializer<LocalIsolate> as ReadRootArrayConstants<SlotAccessorForHeapObject>: read_root_array_constants(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 = Self::read_root_array_constants_slot_accessor_for_heap_object);
rt::forward!(Deserializer<LocalIsolate> as ReadRootArrayConstants<SlotAccessorForRootSlots>: read_root_array_constants(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 = Self::read_root_array_constants_slot_accessor_for_root_slots);

impl<IsolateT: Copy> ReadFixedRawData<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_fixed_raw_data(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_fixed_raw_data(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadFixedRawData<SlotAccessorForHeapObject> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_fixed_raw_data(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_fixed_raw_data_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadFixedRawData<SlotAccessorForRootSlots> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_fixed_raw_data(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_fixed_raw_data_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadExtendedMapBitfieldEx<SlotAccessorForHandle<IsolateT>> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_extended_map_bitfield_ex(&self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        Deserializer::<IsolateT>::read_extended_map_bitfield_ex(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadExtendedMapBitfieldEx<SlotAccessorForHeapObject> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_extended_map_bitfield_ex(&self, data: u8, slot_accessor: SlotAccessorForHeapObject) -> i32 {
        Deserializer::<IsolateT>::read_extended_map_bitfield_ex_slot_accessor_for_heap_object(self, data, slot_accessor)
    }
}

impl<IsolateT: Copy> ReadExtendedMapBitfieldEx<SlotAccessorForRootSlots> for Deserializer<IsolateT> {
    #[inline(always)]
    unsafe fn read_extended_map_bitfield_ex(&self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        Deserializer::<IsolateT>::read_extended_map_bitfield_ex_slot_accessor_for_root_slots(self, data, slot_accessor)
    }
}

rt::forward!(Deserializer<Isolate> as Allocate: allocate(&self, allocation: AllocationType, size: u32, alignment: AllocationAlignment) -> TaggedHeapObject = Self::allocate);
rt::forward!(Deserializer<LocalIsolate> as Allocate: allocate(&self, allocation: AllocationType, size: u32, alignment: AllocationAlignment) -> TaggedHeapObject = Self::allocate);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/deserializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
